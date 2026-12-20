<div align="center">

<img src="https://raw.githubusercontent.com/sunsetcomp/LarpX/main/release-banner-430.png" alt="LarpX Next" width="100%" />

<h2 align="center">LarpX Next 4.3.1 — bug fix update</h2>

[![⬇️ DOWNLOAD Windows x64](https://img.shields.io/badge/%E2%AC%87%EF%B8%8F%20DOWNLOAD-Windows%20x64-f97316?style=for-the-badge&logo=windows&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/releases/download/v4.3.1/LarpXNext-4.3.1-win64.zip)
[![📦 SOURCE CODE](https://img.shields.io/badge/%F0%9F%93%A6%20SOURCE-CODE-3b82f6?style=for-the-badge&logo=github&logoColor=white&labelColor=1e3a8a)](https://github.com/sunsetcomp/LarpX/releases/download/v4.3.1/LarpXNext-Source-4.3.1.zip)
[![🔐 SHA256 CHECKSUMS](https://img.shields.io/badge/%F0%9F%94%90%20SHA256-CHECKSUMS-22c55e?style=for-the-badge&logo=shield&logoColor=white&labelColor=166534)](https://github.com/sunsetcomp/LarpX/releases/download/v4.3.1/SHA256SUMS.txt)
[![🗂️ ALL RELEASES](https://img.shields.io/badge/%F0%9F%97%82%EF%B8%8F%20ALL-RELEASES-64748b?style=for-the-badge&logo=bookstack&logoColor=white&labelColor=334155)](https://github.com/sunsetcomp/LarpX/releases)

[![💜 FLUXER SUBSCRIBE & JOIN](https://img.shields.io/badge/%F0%9F%92%9C%20FLUXER-SUBSCRIBE%20%26%20JOIN-5865F2?style=for-the-badge&logoColor=white&labelColor=3b3fb6)](https://fluxer.gg/lwgea7Sl)
[![🌐 WEBSITE OPEN](https://img.shields.io/badge/%F0%9F%8C%90%20WEBSITE-OPEN-ec4899?style=for-the-badge&logo=googlechrome&logoColor=white&labelColor=7c3aed)](https://sunsetcomp.github.io/LarpX/)
[![⭐ STAR LarpX](https://img.shields.io/badge/%E2%AD%90%20STAR-LarpX-facc15?style=for-the-badge&logo=github&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/stargazers)

</div>

---

### 4.3.1 — analyzed and fixed

**Fixes**
- **Settings → Interface (skin and theme switches)** — the generic profile segment handler no longer intercepts the skin/theme buttons; switching the interface design or theme no longer writes an empty `profile[""]` key or clears the active highlight.
- **Russian Settings tabs** — «Профиль игры», «Быстрые пресеты», «Интерфейс», «Папки», «Дополнительно» now display in Russian instead of English fallback text.
- **Quick presets / Auto-tune label** — the `speed` preset (60 fps, 2200 MB, DLSS Performance) is now labelled **Performance / Производительность** instead of MAX FPS, matching the actual applied profile.
- **Video toggle sync** — toggling Settings → Interface → Video now also updates the top-bar video icon state.
- **Home reset / Custom** — resetting settings now clears `profile.extra` too, so old graphics extras no longer stay behind; button text is «Сбросить настройки / Reset settings».
- **Confirmation dialogs** — fixed the malformed Cancel button label, added Escape-to-close, and prevented double resolve / stale backdrop click handling.

### Downloads

- **LarpXNext-4.3.1-win64.zip** — ready-to-run launcher (unpack and run `LarpXNext.exe`).
- **LarpXNext-Source-4.3.1.zip** — source code.
- **SHA256SUMS.txt** — checksums for both archives and the executable.

**Upgrade from 4.3.0** — unpack the new build over the old folder or replace `LarpXNext.exe`; your `data/` folder with settings, profiles, tweaks and chat cache stays intact.
