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

& $Python $Script generate-xlsm `
    --output (Join-Path $ScriptDir "generated.xlsm") `
    --password "encrypted" `
    --pass-name "__xlmacro_pass"
