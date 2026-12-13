<div align="center">

<img src="../../branding/form_logo.png" alt="Form Logo" width="96" height="96" />

# Form

**Минималистичный фарфоровый интерфейс · Стартовая страница Microsoft · Экономичный браузер на Rust Win32**

[English](../../README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt-BR.md) · **Русский** · [العربية](README.ar.md)

</div>

---

## ✨ Ключевые особенности
- **Минимальное потребление ОЗУ и быстрый старт**: Рабочий набор в простое **`73.55 МБ`**, горячий запуск за **`171.0 мс`**, размер на диске **`398.2 МБ`** (сжатие LZX).
- **Аккуратный интерфейс**: Единый [`userChrome.css`](../../theme/chrome/userChrome.css) без тяжёлых селекторов `*`, парящие скруглённые вкладки и адаптивные полосы прокрутки.
- **Мультиязычная страница Microsoft**: Мгновенное переключение **Bing / Google / Baidu** и автоматическая локализация под язык системы.
- **Поддержка Windows 7 SP1**: Отдельный лаунчер `#![no_std]` [`launcher-win7`](../../launcher-win7/src/main.rs) (`SubsystemVer 6.1`, без вызовов Win8/10+) для сборки на базе Firefox 115 ESR ([WINDOWS_7.md](../WINDOWS_7.md)).
