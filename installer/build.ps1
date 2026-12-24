# Makes installer\Output\localChrome-setup.exe from target\release\localChrome.exe.
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot
$version = (cargo metadata --no-deps --format-version 1 --manifest-path "$root\Cargo.toml" | ConvertFrom-Json).packages[0].version
function Find-Iscc {
    Get-ChildItem "${env:ProgramFiles(x86)}\Inno Setup *\ISCC.exe", "$env:ProgramFiles\Inno Setup *\ISCC.exe" -ErrorAction SilentlyContinue |
        Select-Object -First 1 -ExpandProperty FullName
}
$iscc = Find-Iscc
if (-not $iscc) {
    choco install innosetup --yes --no-progress
    $iscc = Find-Iscc
}
if (-not $iscc) { throw "Inno Setup is not installed" }
& $iscc "/DVersion=$version" "$PSScriptRoot\localChrome.iss"
if ($LASTEXITCODE) { throw "iscc failed" }
