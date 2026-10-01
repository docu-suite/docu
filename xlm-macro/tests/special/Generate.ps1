[CmdletBinding()]
param(
    [string] $Root = ""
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

Get-ChildItem -Path $Root -Directory | ForEach-Object {
    $generator = Join-Path $_.FullName "Generate.ps1"
    if (Test-Path -LiteralPath $generator -PathType Leaf) {
        Write-Output "running $generator"
        & $generator
    }
}
