<div align="center">

<img src="../../branding/form_logo.png" alt="Form Logo" width="96" height="96" />

# Form

**ポーセリンホワイトUI · Microsoft スタートページ · 低メモリ Rust Win32 ブラウザ**

[English](../../README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · **日本語** · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt-BR.md) · [Русский](README.ru.md) · [العربية](README.ar.md)

</div>

---

## ✨ 主な特長
- **軽量な起動と低メモリ**：アイドル時のワーキングセットを **`73.55 MB`** まで削減し、ウォーム起動 **`171.0 ms`** を実現。
- **洗練された UI**：単一パスの [`userChrome.css`](../../theme/chrome/userChrome.css)、フローティング角丸タブ、ホバー時に展開するオーバーレイスクロールバーを採用。
- **多言語スタートページ**：**Bing / Google / Baidu** 検索エンジン切替とブラウザ言語に応じた自動ローカライズを搭載。
- **Windows 7 SP1 対応**：Win8/Win10+ API を一切使わない `#![no_std]` ランチャー [`launcher-win7`](../../launcher-win7/src/main.rs)（`MinOS 6.1`）と Firefox 115 ESR 用スクリプトを収録（[WINDOWS_7.md](../WINDOWS_7.md)）。
