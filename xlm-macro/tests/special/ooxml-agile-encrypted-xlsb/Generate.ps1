[CmdletBinding()]
param()

$ErrorActionPreference = "Stop"
$ScriptDir = if ($PSScriptRoot) {
    $PSScriptRoot
} else {
    Split-Path -Parent $MyInvocation.MyCommand.Path
}
$Python = "python"
$Script = Join-Path $ScriptDir "..\scripts\ooxml-agile\main.py"

function Release-ComObject {
    param([Parameter(ValueFromPipeline = $true)] $Object)
    process {
        if ($null -ne $Object) {
            [void] [System.Runtime.InteropServices.Marshal]::FinalReleaseComObject($Object)
        }
    }
}

$xlExcel4MacroSheet = 3
$xlExcel12 = 50
$plain = [System.IO.Path]::GetFullPath((Join-Path $ScriptDir "generated.plain.xlsb"))
$output = [System.IO.Path]::GetFullPath((Join-Path $ScriptDir "generated.xlsb"))
$excel = $null
$workbook = $null
$macroSheet = $null

try {
    $excel = New-Object -ComObject Excel.Application
    $excel.Visible = $false
    $excel.DisplayAlerts = $false

    $workbook = $excel.Workbooks.Add()
    $missing = [Type]::Missing
    $macroSheet = $workbook.Sheets.Add($missing, $missing, 1, $xlExcel4MacroSheet)
    $macroSheet.Name = "XLM_XLSB"
    $macroSheet.Cells.Item(1, 1).Formula = '=SET.NAME("__xlmacro_pass",TRUE)'
    $macroSheet.Cells.Item(2, 1).Formula = '=HALT()'
    $workbook.Names.Add("Auto_Open", "='XLM_XLSB'!`$A`$1") | Out-Null

    if (Test-Path -LiteralPath $plain) {
        Remove-Item -LiteralPath $plain -Force
    }
    if (Test-Path -LiteralPath $output) {
        Remove-Item -LiteralPath $output -Force
    }
    $workbook.SaveAs($plain, $xlExcel12)
}
finally {
    if ($null -ne $workbook) {
        $workbook.Close($false)
    }
    $macroSheet | Release-ComObject
    $workbook | Release-ComObject
    if ($null -ne $excel) {
        $excel.Quit()
    }
    $excel | Release-ComObject
    [GC]::Collect()
    [GC]::WaitForPendingFinalizers()
}

& $Python $Script encrypt `
    --input $plain `
    --output $output `
    --password "encrypted"
Write-Output "wrote $output"
