<div align="center">

<img src="../../branding/form_logo.png" alt="Form Logo" width="96" height="96" />

# Form

**Interface minimalista branco porcelana · Página inicial Microsoft · Navegador Rust Win32 de baixa memória**

[English](../../README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **Português** · [Русский](README.ru.md) · [العربية](README.ar.md)

</div>

---

## ✨ Recursos principais
- **Memória reduzida e inicialização rápida**: Working set ocioso de **`73.55 MB`**, abertura em **`171.0 ms`** e ocupação em disco de **`398.2 MB`** com compressão LZX.
- **Visual limpo**: [`userChrome.css`](../../theme/chrome/userChrome.css) consolidado, abas flutuantes arredondadas e barras de rolagem expansíveis ao passar o mouse.
- **Página inicial Microsoft multilíngue**: Alternância rápida entre **Bing / Google / Baidu** e detecção automática de idioma.
- **Suporte ao Windows 7 SP1**: Inclui inicializador puro Win32 `#![no_std]` [`launcher-win7`](../../launcher-win7/src/main.rs) (`SubsystemVer 6.1`, zero APIs do Win8+) para Firefox 115 ESR ([WINDOWS_7.md](../WINDOWS_7.md)).
