[CmdletBinding()]
param(
    [string] $FixturePath = "",
    [string] $Root = "",
    [switch] $Visible,
    [switch] $List,
    [switch] $NoCompile,
    [switch] $KeepWorkbooks,
    [string] $OutputRoot = ""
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
if ([string]::IsNullOrWhiteSpace($OutputRoot)) {
    $OutputRoot = Join-Path ([System.IO.Path]::GetTempPath()) "docu-generated-vba-workbooks"
}

$vbextCtStdModule = 1
$vbextCtClassModule = 2
$msoAutomationSecurityLow = 1
$xlOpenXmlWorkbookMacroEnabled = 52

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
        vba_check = $true
        description = ""
        run_macros = @()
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
            if ($key -eq "run_macros" -or $key -eq "success_flags" -or $key -eq "fail_flags") {
                $activeList = $key
                continue
            }
            if ($case.Contains($key)) {
                if ($key -eq "vba_check") {
                    $case[$key] = $value -ieq "true" -or $value -eq "1" -or $value -ieq "yes"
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

function Write-CaseList {
    param(
        [string] $Header,
        [object[]] $Cases
    )

    Write-Output "$Header ($($Cases.Count))"
    foreach ($case in $Cases) {
        Write-Output "  $($case.Metadata.name)"
        if (-not [string]::IsNullOrWhiteSpace($case.Metadata.description)) {
            Write-Output "    $($case.Metadata.description)"
        }
    }
}

function Get-SafeFileName {
    param([string] $Value)

    $safe = $Value -replace '[^A-Za-z0-9._-]+', '-'
    $safe = $safe.Trim('-')
    if ([string]::IsNullOrWhiteSpace($safe)) {
        return "fixture"
    }
    $safe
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
        while (-not [string]::IsNullOrWhiteSpace($fullPath) -and
            -not (Test-Path -LiteralPath (Join-Path $fullPath "case.yml") -PathType Leaf)) {
            $parent = Split-Path -Parent $fullPath
            if ($parent -eq $fullPath) {
                break
            }
            $fullPath = $parent
        }
        if (-not (Test-Path -LiteralPath (Join-Path $fullPath "case.yml") -PathType Leaf)) {
            throw "case.yml not found for $FixturePath"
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

function Get-ModuleName {
    param([string] $ScriptPath)

    foreach ($rawLine in Get-Content -Path $ScriptPath -Encoding UTF8) {
        if ($rawLine -match '^\s*Attribute\s+VB_Name\s*=\s*"([^"]+)"') {
            return $Matches[1]
        }
    }
    [System.IO.Path]::GetFileNameWithoutExtension($ScriptPath)
}

function Get-CodeText {
    param([string] $ScriptPath)

    $lines = New-Object System.Collections.Generic.List[string]
    foreach ($rawLine in Get-Content -Path $ScriptPath -Encoding UTF8) {
        if ($rawLine -match '^\s*Attribute\s+') {
            continue
        }
        if ($rawLine -match '^\s*VERSION\s+') {
            continue
        }
        $lines.Add($rawLine)
    }
    [string]::Join("`r`n", $lines)
}

function Get-ComponentType {
    param([string] $ScriptPath)

    $ext = [System.IO.Path]::GetExtension($ScriptPath)
    if ($ext -ieq ".cls") {
        return $vbextCtClassModule
    }
    if ($ext -ieq ".bas" -or $ext -ieq ".vba") {
        return $vbextCtStdModule
    }
    if ($ext -ieq ".frm") {
        return $null
    }
    throw "unsupported generated VBA fixture script extension: $ScriptPath"
}

function Add-VbaScript {
    param(
        [object] $Workbook,
        [string] $ScriptPath
    )

    $moduleName = Get-ModuleName -ScriptPath $ScriptPath
    $vbProject = $null
    try {
        $vbProject = $Workbook.VBProject
    }
    catch {
        throw "Excel did not expose Workbook.VBProject. Enable 'Trust access to the VBA project object model' for the test host. Original error: $($_.Exception.Message)"
    }
    if ($null -eq $vbProject) {
        throw "Excel did not expose Workbook.VBProject. Enable 'Trust access to the VBA project object model' for the test host."
    }
    $components = $vbProject.VBComponents
    if ($null -eq $components) {
        throw "Excel did not expose VBProject.VBComponents. Enable 'Trust access to the VBA project object model' for the test host."
    }
    $component = $null
    try {
        if ([System.IO.Path]::GetExtension($ScriptPath) -ieq ".frm") {
            $component = $components.Import($ScriptPath)
        }
        else {
            $componentType = Get-ComponentType -ScriptPath $ScriptPath
            $codeText = Get-CodeText -ScriptPath $ScriptPath
            $component = $components.Add($componentType)
            $component.Name = $moduleName
            if (-not [string]::IsNullOrWhiteSpace($codeText)) {
                $component.CodeModule.AddFromString($codeText)
            }
        }
        Write-Output "  loaded $moduleName"
    }
    finally {
        $component | Release-ComObject
        $components | Release-ComObject
        $vbProject | Release-ComObject
    }
}

function Invoke-VbaCompile {
    param([object] $Excel)

    $compileControl = $Excel.VBE.CommandBars.FindControl(1, 578)
    if ($null -eq $compileControl) {
        throw "VBE Compile command was not found"
    }
    try {
        $compileControl.Execute() | Out-Null
    }
    finally {
        $compileControl | Release-ComObject
    }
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

function Invoke-VbaFixtureMacros {
    param(
        [object] $Excel,
        [object] $Workbook,
        [object] $Metadata
    )

    foreach ($macro in $Metadata.run_macros) {
        Write-Output "  run $macro"
        $Excel.Run("'$($Workbook.Name)'!$macro") | Out-Null
    }
    foreach ($failFlag in $Metadata.fail_flags) {
        $value = Get-WorkbookNameValue -Workbook $Workbook -Name $failFlag
        if ($null -ne $value) {
            throw "case $($Metadata.name) set failure flag $failFlag=$value"
        }
    }
    foreach ($successFlag in $Metadata.success_flags) {
        $value = Get-WorkbookNameValue -Workbook $Workbook -Name $successFlag
        if (-not (Test-TruthyNameValue -Value $value)) {
            throw "case $($Metadata.name) missing truthy success flag $successFlag"
        }
    }
}

function Invoke-VbaCaseCheck {
    param(
        [object] $Excel,
        [string] $CaseDir,
        [bool] $Compile,
        [bool] $KeepWorkbook,
        [string] $WorkbookOutputRoot
    )

    $metadata = Read-SimpleCaseYaml -Path (Join-Path $CaseDir "case.yml")
    $scriptsRoot = Join-Path $CaseDir "scripts"
    if (-not (Test-Path -LiteralPath $scriptsRoot -PathType Container)) {
        throw "scripts directory missing: $scriptsRoot"
    }
    $scripts = @(Get-ChildItem -Path $scriptsRoot -Recurse -File |
        Where-Object { $_.Extension -match '^\.(bas|cls|frm|vba)$' } |
        Sort-Object @{ Expression = { if ($_.Extension -ieq ".frm") { 0 } else { 1 } } }, FullName)
    if ($scripts.Count -eq 0) {
        throw "no generated VBA scripts found under $scriptsRoot"
    }

    $workbook = $null
    $tempPath = Join-Path ([System.IO.Path]::GetTempPath()) ("vba-fixture-" + [Guid]::NewGuid().ToString("N") + ".xlsm")
    try {
        $workbook = $Excel.Workbooks.Add()
        $workbook.SaveAs($tempPath, $xlOpenXmlWorkbookMacroEnabled)
        Write-Output "case: $($metadata.name)"
        foreach ($script in $scripts) {
            Add-VbaScript -Workbook $workbook -ScriptPath $script.FullName
        }
        if ($Compile) {
            Invoke-VbaCompile -Excel $Excel
            Write-Output "  compile ok"
        }
        else {
            Write-Output "  load ok"
        }
        Invoke-VbaFixtureMacros -Excel $Excel -Workbook $workbook -Metadata $metadata
        if ($metadata.run_macros.Count -gt 0 -or $metadata.success_flags.Count -gt 0 -or $metadata.fail_flags.Count -gt 0) {
            Write-Output "  macro checked"
        }
        if ($KeepWorkbook) {
            $outputDir = [System.IO.Path]::GetFullPath($WorkbookOutputRoot)
            if (-not (Test-Path -LiteralPath $outputDir -PathType Container)) {
                New-Item -ItemType Directory -Path $outputDir -Force | Out-Null
            }
            $outputPath = Join-Path $outputDir ((Get-SafeFileName -Value $metadata.name) + ".xlsm")
            if (Test-Path -LiteralPath $outputPath -PathType Leaf) {
                Remove-Item -LiteralPath $outputPath -Force
            }
            $workbook.Save()
            $workbook.SaveCopyAs($outputPath)
            Write-Output "  saved $outputPath"
        }
    }
    finally {
        if ($null -ne $workbook) {
            $workbook.Close($false)
        }
        $workbook | Release-ComObject
        if (Test-Path -LiteralPath $tempPath -PathType Leaf) {
            Remove-Item -LiteralPath $tempPath -Force
        }
    }
}

$excel = $null
try {
    $cases = Find-GeneratedCases -Root $Root -FixturePath $FixturePath | ForEach-Object {
        Get-GeneratedCaseInfo -CaseDir $_
    }
    $enabledCases = @($cases | Where-Object { $_.Metadata.vba_check })
    $disabledCases = @($cases | Where-Object { -not $_.Metadata.vba_check })

    if ($List) {
        Write-CaseList -Header "VBA Excel-check cases" -Cases $enabledCases
        Write-CaseList -Header "VBA Excel-disabled cases" -Cases $disabledCases
        return
    }

    $excel = New-Object -ComObject Excel.Application
    $excel.Visible = [bool] $Visible
    $excel.DisplayAlerts = $false
    $excel.EnableEvents = $false
    $excel.AskToUpdateLinks = $false
    $excel.AutomationSecurity = $msoAutomationSecurityLow

    $failures = 0
    foreach ($case in $enabledCases) {
        try {
            Invoke-VbaCaseCheck `
                -Excel $excel `
                -CaseDir $case.Dir `
                -Compile (-not [bool] $NoCompile) `
                -KeepWorkbook ([bool] $KeepWorkbooks) `
                -WorkbookOutputRoot $OutputRoot
        }
        catch {
            $failures++
            Write-Output "case failed: $($case.Dir)"
            Write-Output "  $($_.Exception.Message)"
        }
    }

    if ($failures -gt 0) {
        throw "$failures generated VBA fixture(s) failed Excel COM check"
    }
    Write-Output "checked $($enabledCases.Count) generated VBA fixture(s)"
}
finally {
    if ($null -ne $excel) {
        $excel.Quit()
    }
    $excel | Release-ComObject
    [GC]::Collect()
    [GC]::WaitForPendingFinalizers()
}
