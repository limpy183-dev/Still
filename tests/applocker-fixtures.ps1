# Read-only: asks the AppLocker cmdlets for the identity (hash, signer, product, binary name) of about 150 executables on
# this PC, as the JSON the guard's own AppLocker mode is checked against (crates\still-guard\src\applock\identity.rs).
#   powershell -File tests\applocker-fixtures.ps1 -Out test-results\applocker-fixtures.json
#   $env:STILL_APPLOCKER_FIXTURES = (Resolve-Path test-results\applocker-fixtures.json); cargo test -p still-guard --release -- --ignored fixtures --nocapture
param([string]$Out = (Join-Path (Split-Path $PSScriptRoot -Parent) 'test-results\applocker-fixtures.json'))
$ErrorActionPreference = 'Continue'
$root = Split-Path $PSScriptRoot -Parent
New-Item -ItemType Directory -Force (Split-Path $Out) | Out-Null
$roots = @($env:ProgramFiles, ${env:ProgramFiles(x86)}, "$env:LOCALAPPDATA\Programs", "$env:WINDIR\System32", "$env:WINDIR\SysWOW64", (Join-Path $root 'dist\Still'))
$files = foreach ($r in $roots) {
    if ($r -and (Test-Path $r)) { Get-ChildItem -LiteralPath $r -Filter *.exe -Recurse -File -ErrorAction SilentlyContinue | Select-Object -First 400 -ExpandProperty FullName }
}
# A fixed pseudo-random spread, so every folder and size class is covered and a rerun picks the same files.
$files = @($files | Sort-Object { Get-Random -SetSeed ($_.GetHashCode()) } | Select-Object -First 150)
$rows = foreach ($file in $files) {
    try {
        $info = Get-AppLockerFileInformation -Path $file -ErrorAction Stop
        [pscustomobject]@{
            path = $file
            hash = [string]$info.Hash.HashDataString
            length = [string]$info.Hash.SourceFileLength
            publisher = if ($info.Publisher) { [string]$info.Publisher.PublisherName } else { $null }
            product = if ($info.Publisher) { [string]$info.Publisher.ProductName } else { $null }
            binary = if ($info.Publisher) { [string]$info.Publisher.BinaryName } else { $null }
        }
    } catch { }
}
$rows | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $Out -Encoding UTF8
"$(@($rows).Count) executables written to $Out"
