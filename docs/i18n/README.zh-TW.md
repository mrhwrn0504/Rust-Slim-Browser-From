<div align="center">

<img src="../../branding/form_logo.png" alt="Form Logo" width="96" height="96" />

# Form

**極簡瓷白視覺 · 微軟三引擎起始頁 · Rust Win32 低記憶體桌面瀏覽器**

[English](../../README.md) · [简体中文](README.zh-CN.md) · **繁體中文** · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt-BR.md) · [Русский](README.ru.md) · [العربية](README.ar.md)

</div>

---

## ✨ 核心特色
- **品牌與介面**：桌面捷徑保留「瀏覽器」，內部品牌統一為 **Form**；起始頁中央採用經典 **Microsoft** 標誌並支援 **Bing / Google / Baidu** 即時切換與自訂捷徑。
- **極低記憶體與極速啟動**：熱啟動視窗彈出 **`171.0 ms`**，閒置工作集記憶體最低 **`73.55 MB`**，LZX 壓縮後磁碟佔用壓至 **`398.2 MB`**。
- **Windows 7 SP1 支援**：內附 `#![no_std]` 純 Win32 Win7 啟動器（[`launcher-win7`](../../launcher-win7/src/main.rs)，無 Win8+ API 依賴）與 Firefox 115 ESR 設定腳本（詳見 [WINDOWS_7.md](../WINDOWS_7.md)）。
