[CmdletBinding()]
param(
    [string] $FixturePath = "",
    [string] $OutputPath = "",
    [string] $Root = "",
    [switch] $Visible
)

$ErrorActionPreference = "Stop"
$ScriptDir = if ($PSScriptRoot) {
    $PSScriptRoot
} else {
    Split-Path -Parent $MyInvocation.MyCommand.Path
}
if ([string]::IsNullOrWhiteSpace($Root)) {
    $Root = $ScriptDir
}

function Release-ComObject {
    param([Parameter(ValueFromPipeline = $true)] $Object)

    process {
        if ($null -ne $Object) {
            [void] [System.Runtime.InteropServices.Marshal]::FinalReleaseComObject($Object)
        }
    }
}

function ConvertTo-ColumnName {
    param([int] $Column)

    if ($Column -lt 1) {
        throw "column index must be 1 or greater"
    }

    $name = ""
    $value = $Column
    while ($value -gt 0) {
        $value--
        $name = [char] (65 + ($value % 26)) + $name
        $value = [math]::Floor($value / 26)
    }
    $name
}

function ConvertTo-AbsoluteReference {
    param(
        [string] $SheetName,
        [int] $X,
        [int] $Y
    )

    if ($Y -lt 1) {
        throw "row index must be 1 or greater"
    }
    $escapedSheet = $SheetName.Replace("'", "''")
    $column = ConvertTo-ColumnName $X
    "='$escapedSheet'!`$$column`$$Y"
}

function ConvertTo-AbsoluteRangeReference {
    param(
        [string] $SheetName,
        [int] $StartX,
        [int] $StartY,
        [int] $EndX,
        [int] $EndY
    )

    if ($StartX -lt 1 -or $StartY -lt 1 -or $EndX -lt 1 -or $EndY -lt 1) {
        throw "range coordinates must be 1-based positive integers"
    }
    $escapedSheet = $SheetName.Replace("'", "''")
    $startColumn = ConvertTo-ColumnName $StartX
    $endColumn = ConvertTo-ColumnName $EndX
    "='$escapedSheet'!" + '$' + $startColumn + '$' + $StartY + ':' + '$' + $endColumn + '$' + $EndY
}

function ConvertFrom-CellPosition {
    param(
        [string] $Text,
        [int] $LineNumber
    )

    $value = $Text.Trim()
    if ($value -match '^([A-Za-z]+)([1-9][0-9]*)$') {
        $x = 0
        foreach ($ch in $Matches[1].ToUpperInvariant().ToCharArray()) {
            $x = ($x * 26) + ([int] [char] $ch - [int] [char] 'A' + 1)
        }
        return [pscustomobject]@{
            X = $x
            Y = [int] $Matches[2]
        }
    }
    if ($value -match '^([1-9][0-9]*),([1-9][0-9]*)$') {
        return [pscustomobject]@{
            X = [int] $Matches[1]
            Y = [int] $Matches[2]
        }
    }

    throw "line ${LineNumber}: invalid cell position '$Text'"
}

function ConvertFrom-CellRange {
    param(
        [string] $Text,
        [int] $LineNumber
    )

    $parts = $Text.Trim() -split ':', 2
    if ($parts.Count -ne 2) {
        throw "line ${LineNumber}: invalid cell range '$Text'"
    }
    $start = ConvertFrom-CellPosition -Text $parts[0] -LineNumber $LineNumber
    $end = ConvertFrom-CellPosition -Text $parts[1] -LineNumber $LineNumber
    [pscustomobject]@{
        StartX = $start.X
        StartY = $start.Y
        EndX = $end.X
        EndY = $end.Y
    }
}

function Read-XlmFixture {
    param([string] $Path)

    $sheet = "XLM"
    $autoOpen = $null
    $cells = New-Object System.Collections.Generic.List[object]
    $names = New-Object System.Collections.Generic.List[object]
    $worksheets = New-Object System.Collections.Generic.List[string]
    $lineNumber = 0

    foreach ($rawLine in Get-Content -Path $Path -Encoding UTF8) {
        $lineNumber++
        $line = $rawLine.Trim()
        if ([string]::IsNullOrWhiteSpace($line) -or $line.StartsWith("#")) {
            continue
        }

        $parts = $line -split '\s+', 2
        if ($parts.Count -lt 2) {
            throw "line ${lineNumber}: expected '<cell> <formula>' or '<key> <value>'"
        }

        $key = $parts[0]
        $value = $parts[1]
        if ($key -ieq "sheet") {
            if ([string]::IsNullOrWhiteSpace($value)) {
                throw "line ${lineNumber}: sheet name is empty"
            }
            $sheet = $value.Trim()
            continue
        }
        if ($key -ieq "auto_open") {
            $autoOpen = ConvertFrom-CellPosition -Text $value -LineNumber $lineNumber
            continue
        }
        if ($key -ieq "name") {
            $nameParts = $value -split '\s+', 2
            if ($nameParts.Count -lt 2) {
                throw "line ${lineNumber}: expected 'name <name> <cell>'"
            }
            $target = ConvertFrom-CellPosition -Text $nameParts[1] -LineNumber $lineNumber
            $names.Add([pscustomobject]@{
                Name = $nameParts[0]
                X = $target.X
                Y = $target.Y
            }) | Out-Null
            continue
        }
        if ($key -ieq "name_range") {
            $nameParts = $value -split '\s+', 2
            if ($nameParts.Count -lt 2) {
                throw "line ${lineNumber}: expected 'name_range <name> <start>:<end>'"
            }
            $target = ConvertFrom-CellRange -Text $nameParts[1] -LineNumber $lineNumber
            $names.Add([pscustomobject]@{
                Name = $nameParts[0]
                StartX = $target.StartX
                StartY = $target.StartY
                EndX = $target.EndX
                EndY = $target.EndY
                IsRange = $true
            }) | Out-Null
            continue
        }
        if ($key -ieq "name_worksheet") {
            $nameParts = $value -split '\s+', 3
            if ($nameParts.Count -lt 3) {
                throw "line ${lineNumber}: expected 'name_worksheet <name> <sheet> <cell>'"
            }
            $target = ConvertFrom-CellPosition -Text $nameParts[2] -LineNumber $lineNumber
            $worksheets.Add($nameParts[1]) | Out-Null
            $names.Add([pscustomobject]@{
                Name = $nameParts[0]
                Sheet = $nameParts[1]
                X = $target.X
                Y = $target.Y
                IsWorksheet = $true
            }) | Out-Null
            continue
        }
        if ($key -ieq "worksheet_formula") {
            $worksheetParts = $value -split '\s+', 3
            if ($worksheetParts.Count -lt 3) {
                throw "line ${lineNumber}: expected 'worksheet_formula <sheet> <cell> <formula>'"
            }
            $position = ConvertFrom-CellPosition -Text $worksheetParts[1] -LineNumber $lineNumber
            $worksheets.Add($worksheetParts[0]) | Out-Null
            $cells.Add([pscustomobject]@{
                X = $position.X
                Y = $position.Y
                Formula = $worksheetParts[2]
                Value = $null
                Sheet = $worksheetParts[0]
                IsWorksheet = $true
            }) | Out-Null
            continue
        }
        if ($key -ieq "value") {
            $valueParts = $value -split '\s+', 2
            if ($valueParts.Count -lt 2) {
                throw "line ${lineNumber}: expected 'value <cell> <text>'"
            }
            $position = ConvertFrom-CellPosition -Text $valueParts[0] -LineNumber $lineNumber
            $cells.Add([pscustomobject]@{
                X = $position.X
                Y = $position.Y
                Formula = $null
                Value = $valueParts[1]
            }) | Out-Null
            continue
        }
        if ($key -ieq "blank") {
            $position = ConvertFrom-CellPosition -Text $value -LineNumber $lineNumber
            $cells.Add([pscustomobject]@{
                X = $position.X
                Y = $position.Y
                Formula = $null
                Value = $null
                Blank = $true
            }) | Out-Null
            continue
        }

        $position = ConvertFrom-CellPosition -Text $key -LineNumber $lineNumber
        if ([string]::IsNullOrWhiteSpace($value)) {
            throw "line ${lineNumber}: formula is empty"
        }
        $cells.Add([pscustomobject]@{
            X = $position.X
            Y = $position.Y
            Formula = $value
            Value = $null
        }) | Out-Null
    }

    if ($cells.Count -eq 0) {
        throw "fixture must define at least one cell"
    }

    [pscustomobject]@{
        Sheet = $sheet
        AutoOpen = $autoOpen
        Cells = $cells
        Names = $names
        Worksheets = $worksheets | Select-Object -Unique
    }
}

function Find-XlmFixtureCases {
    param(
        [string] $Root,
        [string] $FixturePath,
        [string] $OutputPath
    )

    if (-not [string]::IsNullOrWhiteSpace($FixturePath)) {
        $fullFixture = [System.IO.Path]::GetFullPath($FixturePath)
        if (Test-Path -LiteralPath $fullFixture -PathType Container) {
            $fullFixture = Join-Path $fullFixture "fixture.xlmfix"
        }
        if (-not (Test-Path -LiteralPath $fullFixture -PathType Leaf)) {
            throw "fixture not found: $fullFixture"
        }
        $fixtureDir = Split-Path -Parent $fullFixture
        $caseOutput = if ([string]::IsNullOrWhiteSpace($OutputPath)) {
            Join-Path $fixtureDir "generated.xls"
        }
        else {
            [System.IO.Path]::GetFullPath($OutputPath)
        }
        return @([pscustomobject]@{
            Fixture = $fullFixture
            Output = $caseOutput
        })
    }

    if (-not [string]::IsNullOrWhiteSpace($OutputPath)) {
        throw "-OutputPath can only be used with -FixturePath"
    }

    $fullRoot = [System.IO.Path]::GetFullPath($Root)
    if (-not (Test-Path -LiteralPath $fullRoot -PathType Container)) {
        throw "generated fixture root not found: $fullRoot"
    }

    $cases = @(Get-ChildItem -Path $fullRoot -Directory | ForEach-Object {
        $fixture = Join-Path $_.FullName "fixture.xlmfix"
        if (Test-Path -LiteralPath $fixture -PathType Leaf) {
            [pscustomobject]@{
                Fixture = $fixture
                Output = Join-Path $_.FullName "generated.xls"
            }
        }
    })
    if ($cases.Count -eq 0) {
        throw "no fixture.xlmfix files found under $fullRoot"
    }
    $cases
}

function Write-XlmWorkbook {
    param(
        [object] $Excel,
        [string] $FixturePath,
        [string] $OutputPath
    )

    $fixture = Read-XlmFixture -Path $FixturePath
    $fullOutput = [System.IO.Path]::GetFullPath($OutputPath)
    $outputDir = Split-Path -Parent $fullOutput
    if (-not (Test-Path -LiteralPath $outputDir)) {
        New-Item -ItemType Directory -Path $outputDir -Force | Out-Null
    }

    $workbook = $null
    $macroSheet = $null
    $worksheetObjects = @{}
    try {
        $workbook = $Excel.Workbooks.Add()
        try {
            $Excel.Calculation = $script:xlCalculationManual
            $Excel.CalculateBeforeSave = $false
        }
        catch {
            Write-Verbose "unable to switch Excel calculation mode after workbook creation: $($_.Exception.Message)"
        }
        $missing = [Type]::Missing
        $macroSheet = $workbook.Sheets.Add($missing, $missing, 1, $script:xlExcel4MacroSheet)
        $macroSheet.Name = [string] $fixture.Sheet

        foreach ($worksheetName in $fixture.Worksheets) {
            if ([string]::IsNullOrWhiteSpace($worksheetName)) {
                continue
            }
            if ($worksheetObjects.ContainsKey($worksheetName)) {
                continue
            }
            $worksheet = $workbook.Worksheets.Add()
            $worksheet.Name = [string] $worksheetName
            $worksheetObjects[$worksheetName] = $worksheet
        }

        foreach ($cell in $fixture.Cells) {
            $x = [int] $cell.X
            $y = [int] $cell.Y
            if ($x -lt 1 -or $y -lt 1) {
                throw "cell coordinates must be 1-based positive integers"
            }
            $targetSheet = $macroSheet
            if ($cell.PSObject.Properties.Name -contains "IsWorksheet" -and $cell.IsWorksheet) {
                $targetSheet = $worksheetObjects[[string] $cell.Sheet]
                if ($null -eq $targetSheet) {
                    throw "worksheet '$($cell.Sheet)' was not created"
                }
            }
            if ($null -ne $cell.Formula) {
                if ([string]::IsNullOrWhiteSpace($cell.Formula)) {
                    throw "cell at x=$x y=$y must define a formula"
                }
                try {
                    $targetSheet.Cells.Item($y, $x).Formula = [string] $cell.Formula
                }
                catch {
                    throw "failed to write formula at $FixturePath R$y`C$x '$($cell.Formula)': $($_.Exception.Message)"
                }
                continue
            }
            if ($cell.PSObject.Properties.Name -contains "Blank" -and $cell.Blank) {
                $range = $targetSheet.Cells.Item($y, $x)
                $range.NumberFormat = "@"
                $range.ClearContents()
                continue
            }
            $targetSheet.Cells.Item($y, $x).Value2 = [string] $cell.Value
        }

        if ($null -ne $fixture.AutoOpen) {
            $autoOpen = ConvertTo-AbsoluteReference `
                -SheetName ([string] $fixture.Sheet) `
                -X ([int] $fixture.AutoOpen.X) `
                -Y ([int] $fixture.AutoOpen.Y)
            $workbook.Names.Add("Auto_Open", $autoOpen) | Out-Null
        }
        foreach ($name in $fixture.Names) {
            $target = if ($name.PSObject.Properties.Name -contains "IsRange" -and $name.IsRange) {
                ConvertTo-AbsoluteRangeReference `
                    -SheetName ([string] $fixture.Sheet) `
                    -StartX ([int] $name.StartX) `
                    -StartY ([int] $name.StartY) `
                    -EndX ([int] $name.EndX) `
                    -EndY ([int] $name.EndY)
            }
            elseif ($name.PSObject.Properties.Name -contains "IsWorksheet" -and $name.IsWorksheet) {
                ConvertTo-AbsoluteReference `
                    -SheetName ([string] $name.Sheet) `
                    -X ([int] $name.X) `
                    -Y ([int] $name.Y)
            }
            else {
                ConvertTo-AbsoluteReference `
                    -SheetName ([string] $fixture.Sheet) `
                    -X ([int] $name.X) `
                    -Y ([int] $name.Y)
            }
            $workbook.Names.Add([string] $name.Name, $target) | Out-Null
        }

        if (Test-Path -LiteralPath $fullOutput) {
            Remove-Item -LiteralPath $fullOutput -Force
        }
        $workbook.SaveAs($fullOutput, $script:xlExcel8)

        Write-Output "fixture $FixturePath"
        Write-Output "wrote $fullOutput"
    }
    finally {
        if ($null -ne $workbook) {
            $workbook.Close($false)
        }
        foreach ($worksheet in $worksheetObjects.Values) {
            $worksheet | Release-ComObject
        }
        $macroSheet | Release-ComObject
        $workbook | Release-ComObject
    }
}

$xlExcel4MacroSheet = 3
$xlExcel8 = 56
$xlA1 = 1
$xlCalculationManual = -4135

$excel = $null

try {
    $cases = Find-XlmFixtureCases -Root $Root -FixturePath $FixturePath -OutputPath $OutputPath

    $excel = New-Object -ComObject Excel.Application
    $excel.Visible = [bool] $Visible
    $excel.DisplayAlerts = $false
    $excel.EnableEvents = $false
    $excel.AskToUpdateLinks = $false
    try {
        $excel.Calculation = $xlCalculationManual
        $excel.CalculateBeforeSave = $false
    }
    catch {
        Write-Verbose "unable to switch Excel calculation mode before workbook creation: $($_.Exception.Message)"
    }
    $excel.ReferenceStyle = $xlA1

    foreach ($case in $cases) {
        Write-XlmWorkbook -Excel $excel -FixturePath $case.Fixture -OutputPath $case.Output
    }
}
finally {
    if ($null -ne $excel) {
        $excel.Quit()
    }

    $excel | Release-ComObject
    [GC]::Collect()
    [GC]::WaitForPendingFinalizers()
}
