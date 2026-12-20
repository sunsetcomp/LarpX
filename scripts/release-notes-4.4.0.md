<div align="center">

<img src="https://raw.githubusercontent.com/sunsetcomp/LarpX/main/release-banner-440.png" alt="LarpX Next" width="100%" />

<h2 align="center">LarpX Next 4.4.0 — refactor, bug fixes &amp; CI</h2>

[![⬇️ DOWNLOAD Windows x64](https://img.shields.io/badge/%E2%AC%87%EF%B8%8F%20DOWNLOAD-Windows%20x64-f97316?style=for-the-badge&logo=windows&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/releases/download/v4.4.0/LarpXNext-4.4.0-win64.zip)
[![📦 SOURCE CODE](https://img.shields.io/badge/%F0%9F%93%A6%20SOURCE-CODE-3b82f6?style=for-the-badge&logo=github&logoColor=white&labelColor=1e3a8a)](https://github.com/sunsetcomp/LarpX/releases/download/v4.4.0/LarpXNext-Source-4.4.0.zip)
[![🔐 SHA256 CHECKSUMS](https://img.shields.io/badge/%F0%9F%94%90%20SHA256-CHECKSUMS-22c55e?style=for-the-badge&logo=shield&logoColor=white&labelColor=166534)](https://github.com/sunsetcomp/LarpX/releases/download/v4.4.0/SHA256SUMS.txt)
[![🗂️ ALL RELEASES](https://img.shields.io/badge/%F0%9F%97%82%EF%B8%8F%20ALL-RELEASES-64748b?style=for-the-badge&logo=bookstack&logoColor=white&labelColor=334155)](https://github.com/sunsetcomp/LarpX/releases)

[![💜 FLUXER SUBSCRIBE & JOIN](https://img.shields.io/badge/%F0%9F%92%9C%20FLUXER-SUBSCRIBE%20%26%20JOIN-5865F2?style=for-the-badge&logoColor=white&labelColor=3b3fb6)](https://fluxer.gg/lwgea7Sl)
[![🌐 WEBSITE OPEN](https://img.shields.io/badge/%F0%9F%8C%90%20WEBSITE-OPEN-ec4899?style=for-the-badge&logo=chrome&logoColor=white&labelColor=7c3aed)](https://sunsetcomp.github.io/LarpX/)
[![⭐ STAR LarpX](https://img.shields.io/badge/%E2%AD%90%20STAR-LarpX-facc15?style=for-the-badge&logo=github&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/stargazers)

</div>

---

### 4.4.0 — refactor, bug fixes & CI

**Refactor & cleanup**
- Moved profile presets and matching into `presets.ts`; removed duplicated preset maps from Home, footer, quick presets and auto-tune.
- Moved pure helpers into `helpers.ts` (`esc`, `mdLite`, `portInfo`, runner dedup, `fmtBytes`, `hexRgba`, `sleep`).
- Removed dead legacy VODKA home renderer/bindings (`renderHomeVodka`, `bindVodkaHome`, `vkIcon`, `buildSysChip`).
- Added Vitest suite (8 tests) and `npm test` in CI.

**Fixed**
- Home «Show changes» now shows readable localized field names instead of raw keys.
- Switching the active runner shows «Active runner: …» instead of «Port added».
- Footer summary includes the FPS limit; VRAM decimal formatting follows the selected language.
- Settings → Quick presets now has all five profiles: Max FPS, Performance, Balanced, Quality, Custom.
- Settings changes are saved as a draft (`data/profile-draft.json`) even without a selected runner and restored on next launch.
- Added the missing `no_game` translation key; `check-i18n.mjs` now verifies static `t("...")` keys in source code.

**Backend & security**
- `open_url` validates links and opens them via `rundll32 url.dll,FileProtocolHandler` without `cmd.exe` shell interpolation; URL safety tests added.
- Centralised allowed language/theme/skin/profile/AI-provider values in `state.rs`.
- Added Rust tests for profile draft round-trip, empty profile state and resolution validation (25 tests total); fixed all clippy warnings — CI now runs `clippy -D warnings`.

**CI, release & docs**
- `packages.yml` reads the version from `launcher/package.json` automatically.
- Added `.github/workflows/ci.yml`: frontend build + tests + i18n, Rust tests + strict clippy, script syntax.
- `bump-version.mjs` updates README and site automatically; `build.ps1` finds Node/npm/cargo via `PATH`/`NPM_CMD`; `release.ps1` uses the current release banner.
- Updated `ARCHITECTURE.md`.

### Downloads

- **LarpXNext-4.4.0-win64.zip** — ready-to-run launcher (unpack and run `LarpXNext.exe`).
- **LarpXNext-Source-4.4.0.zip** — source code.
- **SHA256SUMS.txt** — checksums for both archives and the executable.

**Upgrade from 4.3.x** — unpack the new build over the old folder or replace `LarpXNext.exe`; your `data/` folder with settings, profiles, tweaks, draft profile and chat cache stays intact.
