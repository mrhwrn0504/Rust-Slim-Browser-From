<div align="center">

<img src="../../branding/form_logo.png" alt="Form Logo" width="96" height="96" />

# Form

**포슬린 화이트 UI · Microsoft 시작 페이지 · 초저메모리 Rust Win32 브라우저**

[English](../../README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · **한국어** · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt-BR.md) · [Русский](README.ru.md) · [العربية](README.ar.md)

</div>

---

## ✨ 주요 특징
- **초경량 메모리 및 빠른 실행**: 유휴 작업 집합 메모리 **`73.55 MB`**, 웜 실행 **`171.0 ms`**, LZX 디스크 압축 **`398.2 MB`** 달성.
- **미니멀 포슬린 UI**: 플로팅 둥근 탭, 3색 윈도우 포인트, 호버 시 확장되는 스크롤바 및 단일 패스 [`userChrome.css`](../../theme/chrome/userChrome.css) 제공.
- **다국어 & Microsoft 시작 페이지**: **Bing / Google / Baidu** 검색 전환 및 다국어 자동 현지화 지원.
- **Windows 7 SP1 지원**: Win8/Win10+ API 의존성이 없는 `#![no_std]` 네이티브 Win7 런처 [`launcher-win7`](../../launcher-win7/src/main.rs) (`SubsystemVer 6.1`) 및 Firefox 115 ESR 가이드를 제공합니다 ([WINDOWS_7.md](../WINDOWS_7.md)).
