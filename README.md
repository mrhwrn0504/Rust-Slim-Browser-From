<div align="center">

<img src="branding/form_logo.png" alt="Form Logo" width="96" height="96" />

# Form

**Architectural Porcelain White UI · Microsoft 3-Engine Startpage · Low-Memory Rust Win32 Launcher for Gecko**

**English** · [简体中文](docs/i18n/README.zh-CN.md) · [繁體中文](docs/i18n/README.zh-TW.md) · [日本語](docs/i18n/README.ja.md) · [한국어](docs/i18n/README.ko.md) · [Español](docs/i18n/README.es.md) · [Français](docs/i18n/README.fr.md) · [Deutsch](docs/i18n/README.de.md) · [Português](docs/i18n/README.pt-BR.md) · [Русский](docs/i18n/README.ru.md) · [العربية](docs/i18n/README.ar.md)

[![Platform](https://img.shields.io/badge/Platform-Windows%207%20SP1%20%7C%2010%20%7C%2011%20x64-0078D4?style=flat-square&logo=windows)](#)
[![Engine](https://img.shields.io/badge/Engine-Gecko%20160%20%7C%20115%20ESR-FF7139?style=flat-square&logo=firefox)](#)
[![Launcher](https://img.shields.io/badge/Launcher-Rust%20Win32-DEA584?style=flat-square&logo=rust)](#)
[![CI](https://img.shields.io/github/actions/workflow/status/mrhwrn0504/Rust-Slim-Browser-From/launcher-ci.yml?label=CI&style=flat-square)](https://github.com/mrhwrn0504/Rust-Slim-Browser-From/actions)
[![License](https://img.shields.io/badge/License-MPL--2.0-5B21B6?style=flat-square)](LICENSE)

[Features](#-features) · [Benchmarks](#-performance--memory-benchmarks) · [Windows 7 Support](#-windows-7-sp1-support) · [Architecture](#-architecture) · [Build & Package](#-build--deployment) · [License](#-license)

</div>

---

## ✨ Features

### 🎨 Porcelain White Minimalist Chrome
- **Borderless Viewport & Floating Squircle Tabs**: Consolidated single-pass [`userChrome.css`](theme/chrome/userChrome.css) delivers a misty pastel header, detached floating rounded tabs, crisp contrast borders, and zero universal `*` selector overhead.
- **Traffic Lights & Crisp Vector Icons**: Clean top-left 3-dot window accent with custom vector SVG toolbar controls and Windows 11 adaptive overlay scrollbars (slim at rest, expanding smoothly to `16px` on hover).

### 🔍 Microsoft Startpage & Multi-Language Switching
- **Zero-Network Static Startpage**: [`blanktab.html`](startpage/blanktab.html) features the classic Microsoft center mark, instant switching between **Bing**, **Google**, and **Baidu**, customizable shortcuts, and a toggleable 30fps crystal snow animation (auto-paused when hidden).
- **Global Localization Ready**: Built-in startpage i18n in [`startpage.js`](startpage/startpage.js) automatically adapts across **English, 简体中文, 繁體中文, 日本語, 한국어, Español, Français, Deutsch, Português, Русский, and العربية** based on browser locale, with 11-language repository documentation above.

### ⚡ Sub-200ms Launch & Low-Memory Architecture
- **Zero-Warning Rust Win32 Launcher**: [`launcher/src/main.rs`](launcher/src/main.rs) cleans stale `parent.lock`, binds window icons/branding (`Form` internal name, `浏览器` desktop entry) cleanly, and releases all `HICON` handles.
- **3-Stage Post-Startup & Idle Working-Set Trimming**: Keeps cold startup free of foreground interference, then gently reclaims dormant working-set pages (`4.5s / 9.0s / 14.0s`, minimized, or idle `>= 4s`).
- **Tuned SpiderMonkey & WebRender Bounds**: Enables `javascript.options.discardSystemSource`, `6ms` incremental GC slices, a `1 MB` nursery cap, and balanced cache ceilings for zero-jank scrolling.

---

## 📊 Performance & Memory Benchmarks

> Measured locally on Windows x64 (desktop launch with no external websites open; binary assets compacted via native Windows NTFS LZX compression).

| Metric | Initial Baseline | Optimized Build | Notes |
| :--- | :---: | :---: | :--- |
| **Warm Launch to Window** | `639 ms` | **`171.0 ms`** (`142.7–238.9 ms`) | Eliminated synchronous `autoconfig` I/O & skeleton stall |
| **Idle Working Set (+6s)** | `518.60 MB` | **`96.42 MB`** | Active process tree after startup settle trim |
| **Idle Working Set (+16s)** | — | **`73.55 MB`** | Total working set across parent & child processes |
| **Runtime Disk Footprint** | `2928.1 MB` | **`398.2 MB`** (on disk) | Removed 600+ junk files + applied NTFS LZX compression |
| **Rust Launcher Build** | `5` warnings | **`0` warnings · `2/2` tests** | Verified via `cargo test` & `--release` |

---

## 🪟 Windows 7 SP1 Support

Form includes dedicated native Windows 7 SP1 x64 support via **`launcher-win7/`** and **`config/user-win7-esr115.js`**:

1. **Zero-`std` Native NT 6.1 Launcher ([`launcher-win7`](launcher-win7/src/main.rs))**: Compiled with `#![no_std]`, `#![no_main]`, and `/SUBSYSTEM:WINDOWS,6.01` (`53 KB`, **`MinOS = 6.1`**, **zero Win8/Win10+ API imports** like `WaitOnAddress` or `SetThreadDescription`).
2. **Win7 ESR 115 Profile & Script**: Pair with **Firefox 115 ESR x64** (the final upstream Gecko release supporting native Windows 7 SP1) using [`scripts/apply-win7-esr115.ps1`](scripts/apply-win7-esr115.ps1) and [`config/user-win7-esr115.js`](config/user-win7-esr115.js).
3. See [`docs/WINDOWS_7.md`](docs/WINDOWS_7.md) for full setup instructions (including experimental VxKex details if running Gecko 160 on Win7).

---

## 🏗 Architecture

```mermaid
flowchart LR
    A["Desktop Shortcut (浏览器.lnk)"] --> B["Rust Win32 Launcher (Form)"]
    B -->|"Lock Cleanup · Branding · HICON RAII"| C["Gecko Engine (zen.exe / firefox.exe)"]
    B -->|"4.5s / 9.0s / 14s & Idle Trim"| D["OS Working-Set Compaction"]
    C --> E["Porcelain UI Theme (userChrome.css)"]
    C --> F["Low-RAM Config (user.js / Win7 Preset)"]
    C --> G["Multilingual Microsoft Startpage"]
```

---

## 📁 Repository Structure

```text
.
├── .github/                  # CI workflows, Bug/Feature issue templates & PR template
├── branding/                 # Unified Form ICO / PNG / SVG brand assets
├── config/                   # Tuned low-RAM user.js, aether-defaults.js & Win7 ESR115 preset
├── docs/
│   ├── i18n/                 # 10 translated READMEs (zh-CN, zh-TW, ja, ko, es, fr, de, pt-BR, ru, ar)
│   └── WINDOWS_7.md          # Native Windows 7 SP1 x64 setup guide
├── launcher/                 # Zero-warning Windows 10/11 Rust Win32 launcher (cargo test 2/2)
├── launcher-win7/            # Pure Win32 #![no_std] Windows 7 SP1 launcher (MinOS 6.1, 0 Win8+ APIs)
├── scripts/                  # apply-and-package.ps1 & apply-win7-esr115.ps1
├── startpage/                # Multilingual Microsoft startpage (Bing / Google / Baidu + Snow)
├── theme/chrome/             # Consolidated single-pass userChrome.css & userContent.css
├── .gitignore
├── LICENSE
└── README.md
```

---

## 🛠 Build & Deployment

### Windows 10 / 11 (Main Launcher)
Requires Rust (`edition = 2024`) and Windows 10/11 SDK (`rc.exe`):

```powershell
git clone https://github.com/mrhwrn0504/Rust-Slim-Browser-From.git
cd Rust-Slim-Browser-From\launcher
cargo test
cargo build --release
```

Apply themes, low-RAM preferences, and LZX compression to your runtime folder:

```powershell
.\scripts\apply-and-package.ps1 -TargetDir "$env:LOCALAPPDATA\Browser"
```

### Windows 7 SP1 x64 (Native Launcher + Firefox 115 ESR)

```powershell
.\scripts\apply-win7-esr115.ps1 -Esr115Dir "D:\Form-Win7"
```

---

## 📜 License

Custom launcher code, themes, preferences, startpage, and scripts are licensed under the [Mozilla Public License 2.0 (MPL-2.0)](LICENSE). Upstream Gecko and Firefox components remain copyright of Mozilla Foundation and Zen Browser contributors under MPL-2.0.
