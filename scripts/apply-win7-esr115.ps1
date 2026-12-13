param(
    [Parameter(Mandatory = $true)]
    [string]$Esr115Dir
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot

Write-Host "1/3 Building Windows 7 native (#![no_std] NT 6.1) launcher..."
Push-Location (Join-Path $RepoRoot "launcher-win7")
cargo build --release
if ($LASTEXITCODE -ne 0) { Pop-Location; exit 1 }
Pop-Location

$Win7Exe = Join-Path $RepoRoot "launcher-win7\target\release\form-launcher-win7.exe"
Copy-Item $Win7Exe (Join-Path $Esr115Dir "Form.exe") -Force

Write-Host "2/3 Applying porcelain UI themes, Form branding & Win7 low-RAM profile..."
New-Item -ItemType Directory -Path (Join-Path $Esr115Dir "profile\chrome") -Force | Out-Null
Copy-Item (Join-Path $RepoRoot "theme\chrome\*") (Join-Path $Esr115Dir "profile\chrome\") -Force

$BasePrefs = Get-Content (Join-Path $RepoRoot "config\user.js") -Raw -Encoding UTF8
$Win7Prefs = Get-Content (Join-Path $RepoRoot "config\user-win7-esr115.js") -Raw -Encoding UTF8
Set-Content -Path (Join-Path $Esr115Dir "profile\user.js") -Value ($BasePrefs + "`r`n" + $Win7Prefs) -Encoding UTF8
Copy-Item (Join-Path $RepoRoot "branding\form_browser.ico") (Join-Path $Esr115Dir "form_browser.ico") -Force

Write-Host "3/3 Done! Launch Form.exe inside $Esr115Dir (supports native Windows 7 SP1 x64 with Firefox 115 ESR)."
