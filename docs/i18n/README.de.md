<div align="center">

<img src="../../branding/form_logo.png" alt="Form Logo" width="96" height="96" />

# Form

**Minimalistische Porzellan-Oberfläche · Microsoft-Startseite · Speichersparender Rust-Win32-Browser**

[English](../../README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · **Deutsch** · [Português](README.pt-BR.md) · [Русский](README.ru.md) · [العربية](README.ar.md)

</div>

---

## ✨ Hauptmerkmale
- **Geringer Arbeitsspeicher & schneller Start**: Leerlauf-Working-Set bei **`73.55 MB`**, Warmstart in **`171.0 ms`** und komprimierte Datenträgerbelegung von **`398.2 MB`** (NTFS LZX).
- **Klares UI-Design**: Optimierte [`userChrome.css`](../../theme/chrome/userChrome.css) ohne `*`-Selektoren, schwebende abgerundete Tabs und adaptive Bildlaufleisten.
- **Mehrsprachige Microsoft-Startseite**: Direkter Wechsel zwischen **Bing / Google / Baidu** sowie automatische Sprachanpassung.
- **Windows 7 SP1 Unterstützung**: Nativer `#![no_std]` Win7-Launcher [`launcher-win7`](../../launcher-win7/src/main.rs) (`SubsystemVer 6.1`, ohne Win8+-APIs) inklusive Firefox-115-ESR-Anleitung ([WINDOWS_7.md](../WINDOWS_7.md)).
