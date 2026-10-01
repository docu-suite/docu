[CmdletBinding()]
param(
    [string] $FixturePath = "",
    [string] $Root = "",
    [switch] $Visible,
    [switch] $Interactive,
    [switch] $List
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

function Read-SimpleCaseYaml {
    param([string] $Path)

    $case = [ordered]@{
        name = Split-Path -Leaf (Split-Path -Parent $Path)
        workbook = "generated.xls"
        excel_check = $true
        excel_check_category = ""
        interactive = $false
        excel_wait_ms = 0
        description = ""
        success_flags = @()
        fail_flags = @()
    }
    $activeList = $null

    foreach ($rawLine in Get-Content -Path $Path -Encoding UTF8) {
        $line = $rawLine.Trim()
        if ([string]::IsNullOrWhiteSpace($line) -or $line.StartsWith("#")) {
            continue
        }
        if ($line -match '^([A-Za-z_]+):\s*(.*)$') {
            $key = $Matches[1]
            $value = $Matches[2].Trim().Trim('"')
            $activeList = $null
            if ($key -eq "success_flags" -or $key -eq "fail_flags") {
                $activeList = $key
                continue
            }
            if ($case.Contains($key)) {
                if ($key -eq "interactive" -or $key -eq "excel_check") {
                    $case[$key] = $value -ieq "true" -or $value -eq "1" -or $value -ieq "yes"
                }
                elseif ($key -eq "excel_wait_ms") {
                    $case[$key] = [int] $value
                }
                else {
                    $case[$key] = $value
                }
            }
            continue
        }
        if ($null -ne $activeList -and $line -match '^-\s*(.*)$') {
            $value = $Matches[1].Trim().Trim('"')
            $case[$activeList] = @($case[$activeList]) + $value
        }
    }

    [pscustomobject] $case
}

function Get-GeneratedCaseInfo {
    param([string] $CaseDir)

    [pscustomobject]@{
        Dir = $CaseDir
        Metadata = Read-SimpleCaseYaml -Path (Join-Path $CaseDir "case.yml")
    }
}

function Show-InteractiveWarning {
    param([int] $Count)

    Add-Type -AssemblyName System.Windows.Forms
    $message = "About to execute $Count interactive generated Excel fixture(s). Manual Excel macro-error interaction may be required; for known User(...) cases click Continue to let the checker finish."
    [void] [System.Windows.Forms.MessageBox]::Show(
        $message,
        "Generated XLM Interactive Fixtures",
        [System.Windows.Forms.MessageBoxButtons]::OK,
        [System.Windows.Forms.MessageBoxIcon]::Warning
    )
}

function Write-CaseList {
    param(
        [string] $Header,
        [object[]] $Cases
    )

    Write-Output "$Header ($($Cases.Count))"
    foreach ($case in $Cases) {
        $category = $case.Metadata.excel_check_category
        if ([string]::IsNullOrWhiteSpace($category)) {
            Write-Output "  $($case.Metadata.name)"
        }
        else {
            Write-Output "  [$category] $($case.Metadata.name)"
        }
        if (-not [string]::IsNullOrWhiteSpace($case.Metadata.description)) {
            Write-Output "    $($case.Metadata.description)"
        }
    }
}

function Find-GeneratedCases {
    param(
        [string] $Root,
        [string] $FixturePath
    )

    if (-not [string]::IsNullOrWhiteSpace($FixturePath)) {
        $fullPath = [System.IO.Path]::GetFullPath($FixturePath)
        if (Test-Path -LiteralPath $fullPath -PathType Leaf) {
            $fullPath = Split-Path -Parent $fullPath
        }
        if (-not (Test-Path -LiteralPath (Join-Path $fullPath "case.yml") -PathType Leaf)) {
            throw "case.yml not found under $fullPath"
        }
        return @($fullPath)
    }

    $fullRoot = [System.IO.Path]::GetFullPath($Root)
    if (-not (Test-Path -LiteralPath $fullRoot -PathType Container)) {
        throw "generated fixture root not found: $fullRoot"
    }

    @(Get-ChildItem -Path $fullRoot -Recurse -File -Filter "case.yml" | ForEach-Object {
        $_.DirectoryName
    } | Sort-Object)
}

function Get-WorkbookNameValue {
    param(
        [object] $Workbook,
        [string] $Name
    )

    try {
        $definedName = $Workbook.Names.Item($Name)
        $refersTo = [string] $definedName.RefersTo
        $definedName | Release-ComObject
        $refersTo
    }
    catch {
        $null
    }
}

function Test-TruthyNameValue {
    param([string] $Value)

    if ($null -eq $Value) {
        return $false
    }
    $trimmed = $Value.Trim()
    $trimmed -ne "" -and
        $trimmed -ne "=0" -and
        $trimmed -ine "=FALSE" -and
        $trimmed -ine '="false"'
}

function Invoke-ExcelCaseCheck {
    param(
        [object] $Excel,
        [string] $CaseDir
    )

    $metadata = Read-SimpleCaseYaml -Path (Join-Path $CaseDir "case.yml")
    $workbookPath = [System.IO.Path]::GetFullPath((Join-Path $CaseDir $metadata.workbook))
    if (-not (Test-Path -LiteralPath $workbookPath -PathType Leaf)) {
        throw "generated workbook is missing: $workbookPath"
    }

    $workbook = $null
    try {
        $workbook = $Excel.Workbooks.Open($workbookPath, 0, $false, 5, "", "", $true)
        Write-Output "open ok: $($metadata.name)"

        $Excel.Run("'$($workbook.Name)'!Auto_Open") | Out-Null
        if ($metadata.excel_wait_ms -gt 0) {
            Start-Sleep -Milliseconds $metadata.excel_wait_ms
        }
        foreach ($failFlag in $metadata.fail_flags) {
            $value = Get-WorkbookNameValue -Workbook $workbook -Name $failFlag
            if ($null -ne $value) {
                throw "case $($metadata.name) set failure flag $failFlag=$value"
            }
        }
        foreach ($successFlag in $metadata.success_flags) {
            $value = Get-WorkbookNameValue -Workbook $workbook -Name $successFlag
            if (-not (Test-TruthyNameValue -Value $value)) {
                throw "case $($metadata.name) missing truthy success flag $successFlag"
            }
        }
        Write-Output "macro checked: $($metadata.name)"
    }
    finally {
        if ($null -ne $workbook) {
            $workbook.Close($false)
        }
        $workbook | Release-ComObject
    }
}

$msoAutomationSecurityLow = 1
$excel = $null

try {
    $cases = Find-GeneratedCases -Root $Root -FixturePath $FixturePath | ForEach-Object {
        Get-GeneratedCaseInfo -CaseDir $_
    }
    $excelCases = @($cases | Where-Object { $_.Metadata.excel_check })
    $disabledCases = @($cases | Where-Object { -not $_.Metadata.excel_check })
    $nonInteractiveCases = @($excelCases | Where-Object { -not $_.Metadata.interactive })
    $interactiveCases = @($excelCases | Where-Object { $_.Metadata.interactive })

    if ($List) {
        Write-CaseList -Header "non-interactive Excel cases" -Cases $nonInteractiveCases
        Write-CaseList -Header "interactive Excel cases" -Cases $interactiveCases
        $disabledGroups = @($disabledCases | Group-Object -Property {
            if ([string]::IsNullOrWhiteSpace($_.Metadata.excel_check_category)) {
                "uncategorized"
            }
            else {
                $_.Metadata.excel_check_category
            }
        } | Sort-Object Name)
        foreach ($group in $disabledGroups) {
            Write-CaseList -Header "Excel-disabled cases: $($group.Name)" -Cases @($group.Group)
        }
        return
    }

    $excel = New-Object -ComObject Excel.Application
    $excel.Visible = [bool] $Visible
    $excel.DisplayAlerts = $false
    $excel.EnableEvents = $false
    $excel.AskToUpdateLinks = $false
    $excel.AutomationSecurity = $msoAutomationSecurityLow

    $failures = 0
    foreach ($case in $nonInteractiveCases) {
        try {
            Invoke-ExcelCaseCheck -Excel $excel -CaseDir $case.Dir
        }
        catch {
            $failures++
            Write-Output "case failed: $($case.Dir)"
            Write-Output "  $($_.Exception.Message)"
        }
    }

    if ($Interactive) {
        if ($interactiveCases.Count -gt 0) {
            Show-InteractiveWarning -Count $interactiveCases.Count
            $excel.Visible = $true
        }
        foreach ($case in $interactiveCases) {
            try {
                Invoke-ExcelCaseCheck -Excel $excel -CaseDir $case.Dir
            }
            catch {
                $failures++
                Write-Output "case failed: $($case.Dir)"
                Write-Output "  $($_.Exception.Message)"
            }
        }
    }
    elseif ($interactiveCases.Count -gt 0) {
        foreach ($case in $interactiveCases) {
            Write-Output "skipping interactive case: $($case.Metadata.name)"
        }
        Write-Output "run with -Interactive to execute interactive cases after the non-interactive set"
    }
    if ($disabledCases.Count -gt 0) {
        foreach ($case in $disabledCases) {
            $category = $case.Metadata.excel_check_category
            if ([string]::IsNullOrWhiteSpace($category)) {
                Write-Output "skipping Excel-disabled case: $($case.Metadata.name)"
            }
            else {
                Write-Output "skipping Excel-disabled case [$category]: $($case.Metadata.name)"
            }
            if (-not [string]::IsNullOrWhiteSpace($case.Metadata.description)) {
                Write-Output "  $($case.Metadata.description)"
            }
        }
    }

    if ($failures -gt 0) {
        throw "$failures generated Excel check(s) failed"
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
