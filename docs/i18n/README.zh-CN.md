<div align="center">

<img src="../../branding/form_logo.png" alt="Form Logo" width="96" height="96" />

# Form

**极简瓷白桌面界面 · 微软三引擎起始页 · Rust Win32 低内存桌面浏览器**

[English](../../README.md) · **简体中文** · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt-BR.md) · [Русский](README.ru.md) · [العربية](README.ar.md)

[![Platform](https://img.shields.io/badge/Platform-Windows%207%20SP1%20%7C%2010%20%7C%2011%20x64-0078D4?style=flat-square&logo=windows)](#)
[![License](https://img.shields.io/badge/License-MPL--2.0-5B21B6?style=flat-square)](../../LICENSE)

</div>

---

## ✨ 核心特性
- **品牌与入口分工**：桌面快捷方式名称保持 **「浏览器」**，浏览器内部名称统一为 **Form**；起始页中心保留经典 **Microsoft** 标识与 **Bing / Google / Baidu** 一键切换。
- **单通道精简瓷白 UI**：[userChrome.css](../../theme/chrome/userChrome.css) 消除样式冲突与全局 `*` 通配符开销，配备悬浮圆角标签、顶部三色圆点与 Windows 11 自适应收放滚动条。
- **全球多国语言自动适配**：内置起始页与多国语言文档支持（英语、简/繁中文、日、韩、西、法、德、葡、俄、阿语）。
- **低内存与秒开调优**：Rust Win32 启动器在后台分三段温和修剪工作集并释放 `HICON` 句柄，未开网页稳态工作集低至 **`73.55 MB`**，热启弹出 **`171.0 ms`**。
- **Windows 7 SP1 原生支持**：额外提供零标准库（`#![no_std]`）Win7 启动器 [`launcher-win7`](../../launcher-win7/src/main.rs)（`SubsystemVer = 6.1`，零 Win8/Win10+ API 依赖）及 ESR 115 适配方案（详见 [WINDOWS_7.md](../WINDOWS_7.md)）。
