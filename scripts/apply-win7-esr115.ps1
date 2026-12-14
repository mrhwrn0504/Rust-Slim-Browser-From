param([Parameter(Mandatory=$true)][string]$Esr115Dir)
$ErrorActionPreference="Stop"; $R=Split-Path -Parent $PSScriptRoot
Push-Location "$R\launcher-win7"; cargo build --release --offline; if($LASTEXITCODE){Pop-Location;exit 1}; Pop-Location
Copy-Item "$R\launcher-win7\target\release\form-launcher-win7.exe" "$Esr115Dir\Form.exe" -Force
New-Item -ItemType Directory -Path "$Esr115Dir\profile\chrome" -Force | Out-Null; Copy-Item "$R\theme\chrome\*" "$Esr115Dir\profile\chrome\" -Force
Set-Content "$Esr115Dir\profile\user.js" ((Get-Content "$R\config\user.js" -Raw)+"`r`n"+(Get-Content "$R\config\user-win7-esr115.js" -Raw)) -Encoding UTF8
Copy-Item "$R\branding\form_browser.ico" "$Esr115Dir\form_browser.ico" -Force; Write-Host "Synced Win7 ESR115: $Esr115Dir"
