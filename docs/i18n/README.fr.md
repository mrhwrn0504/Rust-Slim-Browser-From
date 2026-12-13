<div align="center">

<img src="../../branding/form_logo.png" alt="Form Logo" width="96" height="96" />

# Form

**Interface minimaliste blanc porcelaine · Page d'accueil Microsoft · Navigateur Rust Win32 basse mémoire**

[English](../../README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · **Français** · [Deutsch](README.de.md) · [Português](README.pt-BR.md) · [Русский](README.ru.md) · [العربية](README.ar.md)

</div>

---

## ✨ Points forts
- **Empreinte mémoire réduite & lancement instantané** : Mémoire de travail au repos à **`73.55 MB`**, ouverture à chaud en **`171.0 ms`** et taille sur disque réduite à **`398.2 MB`** (compression LZX).
- **Interface épurée** : Feuille de style unifiée [`userChrome.css`](../../theme/chrome/userChrome.css), onglets flottants arrondis et barres de défilement adaptatives au survol.
- **Page d'accueil multilingue Microsoft** : Changement rapide entre **Bing / Google / Baidu** et localisation automatique selon la langue du système.
- **Compatibilité Windows 7 SP1** : Lanceur natif `#![no_std]` [`launcher-win7`](../../launcher-win7/src/main.rs) (`SubsystemVer 6.1`, sans API Win8/10+) et profil Firefox 115 ESR ([WINDOWS_7.md](../WINDOWS_7.md)).
