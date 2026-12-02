# Read-only: previews (never applies) the rules policy.ps1 builds for a signed app, awkward names and paths, and a Store
# app, and saves the apps and the preview as the case the guard's own AppLocker mode must reproduce rule for rule
# (crates\still-guard\src\applock, test rules_match_the_powershell_preview). Needs scripts\build.ps1 first.
#   powershell -File tests\applocker-rules.ps1
#   $env:STILL_APPLOCKER_PREVIEW = (Resolve-Path test-results\applocker-rules\case.json); cargo test -p still-guard --release -- --ignored rules_match --nocapture
param([string]$Out = (Join-Path (Split-Path $PSScriptRoot -Parent) 'test-results\applocker-rules'))
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
New-Item -ItemType Directory -Force $Out | Out-Null
$still = Join-Path $root 'dist\Still\Still.exe'
if (!(Test-Path -LiteralPath $still)) { throw 'dist\Still\Still.exe is missing. Run scripts\build.ps1.' }
$odd = Join-Path $Out "Tom & Jerry's Cafe$([char]0xe9)"
New-Item -ItemType Directory -Force $odd | Out-Null
$copy = Join-Path $odd "G$([char]0xe4)me's & Co.exe"
Copy-Item -LiteralPath $still -Destination $copy -Force
$signed = Get-ChildItem $env:ProgramFiles, ${env:ProgramFiles(x86)}, "$env:LOCALAPPDATA\Programs" -Filter *.exe -Recurse -File -ErrorAction SilentlyContinue | Select-Object -First 400 |
    Where-Object { (Get-AuthenticodeSignature $_.FullName).Status -eq 'Valid' -and $_.VersionInfo.ProductName } | Select-Object -First 1 -ExpandProperty FullName
$apps = @(
    @{ name = 'Plain app'; path = $still },
    @{ name = "Tom & Jerry's <Game> `"quoted`""; path = $copy }
)
if ($signed) { $apps += @{ name = 'Signed app'; path = $signed } }
$package = Get-AppxPackage | Where-Object { !$_.IsFramework -and !$_.IsResourcePackage -and !$_.NonRemovable -and $_.InstallLocation -and !$_.InstallLocation.StartsWith($env:WINDIR, [StringComparison]::OrdinalIgnoreCase) -and $_.Name -notmatch 'Microsoft\.(WindowsStore|DesktopAppInstaller|SecHealthUI|WindowsTerminal)|OpenAI\.Codex' } | Select-Object -First 1
if ($package) { $apps += @{ name = "Store $($package.Name)"; path = 'appx:' + $package.PackageFamilyName } }
$owner = [Security.Principal.WindowsIdentity]::GetCurrent().User.Value
$payload = [Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes((@{ owner = $owner; apps = $apps } | ConvertTo-Json -Depth 5 -Compress)))
$preview = Join-Path $Out 'preview.xml'
[IO.File]::WriteAllText($preview, (& "$root\native\policy.ps1" -Action preview -Payload $payload), [Text.UTF8Encoding]::new($false))
[IO.File]::WriteAllText((Join-Path $Out 'case.json'), (@{ owner = $owner; apps = $apps; preview = $preview } | ConvertTo-Json -Depth 5), [Text.UTF8Encoding]::new($false))
"case with $($apps.Count) apps written to $Out"
