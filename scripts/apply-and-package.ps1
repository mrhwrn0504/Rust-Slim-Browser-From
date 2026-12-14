param([Parameter(Mandatory=$true)][string]$TargetDir)
$ErrorActionPreference="Stop"; $R=Split-Path -Parent $PSScriptRoot
Push-Location "$R\launcher"; cargo test --offline; if($LASTEXITCODE){Pop-Location;exit 1}; cargo build --release --offline; if($LASTEXITCODE){Pop-Location;exit 1}; Pop-Location
Copy-Item "$R\launcher\target\release\launcher.exe" "$TargetDir\AetherBrowser.exe" -Force
New-Item -ItemType Directory -Path "$TargetDir\profile\chrome","$TargetDir\browser\defaults\preferences","$TargetDir\defaults\pref","$TargetDir\distribution" -Force | Out-Null
Copy-Item "$R\theme\chrome\*" "$TargetDir\profile\chrome\" -Force; Copy-Item "$R\config\user.js" "$TargetDir\profile\user.js" -Force
Copy-Item "$R\config\aether-defaults.js" "$TargetDir\browser\defaults\preferences\aether-defaults.js" -Force; Copy-Item "$R\config\aether-defaults.js" "$TargetDir\defaults\pref\aether-defaults.js" -Force
Copy-Item "$R\config\policies.json" "$TargetDir\distribution\policies.json" -Force; Copy-Item "$R\branding\form_logo.png" "$TargetDir\form_logo.png" -Force; Copy-Item "$R\branding\form_browser.ico" "$TargetDir\form_browser.ico" -Force
compact /c /exe:lzx "$TargetDir\AetherBrowser.exe" | Out-Null; Write-Host "Synced Form target: $TargetDir"
