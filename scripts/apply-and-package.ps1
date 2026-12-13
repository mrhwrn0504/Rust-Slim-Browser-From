param(
    [Parameter(Mandatory = $true)]
    [string]$TargetDir
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot

Write-Host "1/4 Building Rust Win32 launcher..."
Push-Location (Join-Path $RepoRoot "launcher")
cargo test
if ($LASTEXITCODE -ne 0) { Pop-Location; exit 1 }
cargo build --release
if ($LASTEXITCODE -ne 0) { Pop-Location; exit 1 }
Pop-Location

$LauncherOut = Join-Path $RepoRoot "launcher\target\release\launcher.exe"
Copy-Item $LauncherOut (Join-Path $TargetDir "AetherBrowser.exe") -Force

Write-Host "2/4 Syncing themes, preferences & branding..."
New-Item -ItemType Directory -Path (Join-Path $TargetDir "profile\chrome") -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $TargetDir "browser\defaults\preferences") -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $TargetDir "defaults\pref") -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $TargetDir "distribution") -Force | Out-Null

Copy-Item (Join-Path $RepoRoot "theme\chrome\*") (Join-Path $TargetDir "profile\chrome\") -Force
Copy-Item (Join-Path $RepoRoot "config\user.js") (Join-Path $TargetDir "profile\user.js") -Force
Copy-Item (Join-Path $RepoRoot "config\aether-defaults.js") (Join-Path $TargetDir "browser\defaults\preferences\aether-defaults.js") -Force
Copy-Item (Join-Path $RepoRoot "config\aether-defaults.js") (Join-Path $TargetDir "defaults\pref\aether-defaults.js") -Force
Copy-Item (Join-Path $RepoRoot "config\policies.json") (Join-Path $TargetDir "distribution\policies.json") -Force
Copy-Item (Join-Path $RepoRoot "branding\form_logo.png") (Join-Path $TargetDir "form_logo.png") -Force
Copy-Item (Join-Path $RepoRoot "branding\form_browser.ico") (Join-Path $TargetDir "form_browser.ico") -Force

Write-Host "3/4 Applying Windows LZX compression on static runtime binaries..."
compact /c /exe:lzx (Join-Path $TargetDir "AetherBrowser.exe") | Out-Null

Write-Host "4/4 Done! Target synced at: $TargetDir"
