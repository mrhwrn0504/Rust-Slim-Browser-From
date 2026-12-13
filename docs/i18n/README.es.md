<div align="center">

<img src="../../branding/form_logo.png" alt="Form Logo" width="96" height="96" />

# Form

**Interfaz minimalista blanco porcelana · Página de inicio Microsoft · Navegador Rust Win32 de bajo consumo**

[English](../../README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · **Español** · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt-BR.md) · [Русский](README.ru.md) · [العربية](README.ar.md)

</div>

---

## ✨ Características principales
- **Memoria mínima y arranque veloz**: Conjunto de trabajo en reposo de **`73.55 MB`**, apertura en caliente en **`171.0 ms`** y ocupación en disco de **`398.2 MB`** mediante compresión LZX.
- **Interfaz limpia de un solo paso**: [`userChrome.css`](../../theme/chrome/userChrome.css) sin selectores universales `*`, pestañas flotantes redondeadas y barras de desplazamiento adaptativas.
- **Inicio Microsoft multilingüe**: Selector instantáneo entre **Bing / Google / Baidu** y traducción automática según el idioma del navegador.
- **Soporte para Windows 7 SP1**: Incluye lanzador puro Win32 `#![no_std]` [`launcher-win7`](../../launcher-win7/src/main.rs) (`SubsystemVer 6.1`, cero APIs de Win8+) y perfil para Firefox 115 ESR ([WINDOWS_7.md](../WINDOWS_7.md)).
