# Builds the release binary and the Windows installer (needs NSIS 3).
$ErrorActionPreference = "Stop"
$root = Resolve-Path "$PSScriptRoot\..\.."
$makensis = (Get-Command makensis -ErrorAction SilentlyContinue).Source
if (-not $makensis) { $makensis = "${env:ProgramFiles(x86)}\NSIS\makensis.exe" }
if (-not (Test-Path $makensis)) { throw "makensis not found: https://nsis.sourceforge.io" }

Push-Location $root
try {
    cargo build --release -p musiq-app
    if ($LASTEXITCODE) { throw "cargo build failed" }
    $meta = cargo metadata --no-deps --format-version 1 | ConvertFrom-Json
    $version = ($meta.packages | Where-Object name -eq "musiq-app").version
    $target = $meta.target_directory
    $out = "$target\package"
    New-Item -ItemType Directory -Force $out | Out-Null
    & $makensis /V2 /INPUTCHARSET UTF8 "/DVERSION=$version" "/DOUTDIR=$out" "/DBINARY=$target\release\musiq.exe" "$PSScriptRoot\musiq.nsi"
    if ($LASTEXITCODE) { throw "makensis failed" }
    Get-Item "$out\MusiQ-windows-x64-setup.exe"
}
finally {
    Pop-Location
}
