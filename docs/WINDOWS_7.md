# Windows 7 SP1 Support Guide

Form provides two Windows 7 compatibility paths depending on which Gecko engine binary you pair with the repository:

## 1. Native Windows 7 SP1 x64 (`launcher-win7` + Firefox 115 ESR) — Recommended

- **Why**: Upstream Mozilla Firefox / Gecko 116+ (including the Gecko 160 `xul.dll` runtime) compiles binaries with `SubsystemVersion = 10.0` and requires Windows 8/10+ APIs (`WaitOnAddress`, `SetThreadDescription`, `GetDpiForWindow`, `ProcessPrng`).
- **How Form supports Windows 7 natively**:
  1. `launcher-win7/` is a zero-`std` (`#![no_std]`, `#![no_main]`) pure Win32 Rust launcher compiled with `/SUBSYSTEM:WINDOWS,6.01` (Windows 7 SP1) that imports **only** Windows 7 `kernel32.dll` and `user32.dll` APIs.
  2. `config/user-win7-esr115.js` disables Windows 11-specific overlay scrollbar / DirectComposition flags and configures D3D11/Basic-safe compositing for Windows 7 SP1 graphics drivers.
  3. Install or extract **Firefox 115 ESR x64** (the last official Mozilla Gecko release supporting native Windows 7 SP1) into a folder and run:
     ```powershell
     .\scripts\apply-win7-esr115.ps1 -Esr115Dir "D:\Form-Win7"
     ```
  4. Launch `Form.exe` directly or create a desktop shortcut named `浏览器`.

## 2. Running the Main Gecko 160 Build on Windows 7 (Experimental / Community Shim)

- If you run the Windows 10/11 Gecko 160 runtime (`zen.exe` / `xul.dll`) on Windows 7 SP1, Windows will reject `SubsystemVersion = 10.0` unless you run it under a Windows 7 API extension shim such as **VxKex** (with Windows 10 API spoofing enabled for `zen.exe` and `AetherBrowser.exe`).
- Note that upstream Gecko 160 under VxKex is unofficial; **Path 1 (Firefox 115 ESR + `launcher-win7`)** is recommended for daily stability on Windows 7.
