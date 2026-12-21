<div align="center">

<img src="https://raw.githubusercontent.com/sunsetcomp/LarpX/main/release-banner-450.png" alt="LarpX Next" width="100%" />

<h2 align="center">LarpX Next 4.5.0 — fixes for counters, overlay &amp; release tooling</h2>

[![⬇️ DOWNLOAD Windows x64](https://img.shields.io/badge/%E2%AC%87%EF%B8%8F%20DOWNLOAD-Windows%20x64-f97316?style=for-the-badge&logo=windows&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/releases/download/v4.5.0/LarpXNext-4.5.0-win64.zip)
[![📦 SOURCE CODE](https://img.shields.io/badge/%F0%9F%93%A6%20SOURCE-CODE-3b82f6?style=for-the-badge&logo=github&logoColor=white&labelColor=1e3a8a)](https://github.com/sunsetcomp/LarpX/releases/download/v4.5.0/LarpXNext-Source-4.5.0.zip)
[![🔐 SHA256 CHECKSUMS](https://img.shields.io/badge/%F0%9F%94%90%20SHA256-CHECKSUMS-22c55e?style=for-the-badge&logo=shield&logoColor=white&labelColor=166534)](https://github.com/sunsetcomp/LarpX/releases/download/v4.5.0/SHA256SUMS.txt)
[![🗂️ ALL RELEASES](https://img.shields.io/badge/%F0%9F%97%82%EF%B8%8F%20ALL-RELEASES-64748b?style=for-the-badge&logo=bookstack&logoColor=white&labelColor=334155)](https://github.com/sunsetcomp/LarpX/releases)

[![💜 FLUXER SUBSCRIBE & JOIN](https://img.shields.io/badge/%F0%9F%92%9C%20FLUXER-SUBSCRIBE%20%26%20JOIN-5865F2?style=for-the-badge&logoColor=white&labelColor=3b3fb6)](https://fluxer.gg/lwgea7Sl)
[![🌐 WEBSITE OPEN](https://img.shields.io/badge/%F0%9F%8C%90%20WEBSITE-OPEN-ec4899?style=for-the-badge&logo=chrome&logoColor=white&labelColor=7c3aed)](https://sunsetcomp.github.io/LarpX/)
[![⭐ STAR LarpX](https://img.shields.io/badge/%E2%AD%90%20STAR-LarpX-facc15?style=for-the-badge&logo=github&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/stargazers)

</div>

---

### 4.5.0 — fixes for counters, overlay & release tooling

**Fixed**
- **Unique users counter:** Statistics now call `register_user` with `{ userId: ... }` (Tauri's camelCase argument). Previously the snake_case `user_id` key was rejected, so the backend never received the device ID and the shared unique-user counter was not updated.
- **Overlay language/theme sync:** The overlay now defaults to **English** (matching the launcher default) instead of Russian when `larpx.lang` is missing. Changing language, theme, custom palette or skin in the launcher now reloads an open overlay, so it no longer stays on old labels and colors.
- **Site version & archive name:** Replaced stale `4.3.x` version placeholders with the current version and fixed the FAQ archive name to `LarpXNext-4.5.0-win64.zip` instead of the old unversioned name.
- **Tweak count corrected:** README, ARCHITECTURE and the site now report the actual **339 HKCU tweaks** from `data/tweaks.json`; the old 341 figure predated removing two ineffective tweaks in 4.2.0.
- **Release tooling:** `release.ps1` now picks the version-specific `release-banner-<version>.png` (new 4.5.0 banner included) with fallbacks. `bump-version.mjs` also keeps site version placeholders and the `LarpXNext-<version>-win64.zip` filename in sync automatically, so they won't drift on the next release.
- Added the new 4.5.0 release banner and updated the site OG image.

**Code quality**
- Removed unused imports, dead variables and unused UI helpers from `main.ts` and `overlay.ts`.
- Enabled `noUnusedLocals` and `noUnusedParameters` in `launcher/tsconfig.json`; TypeScript now fails the build on dead locals/parameters.

**Checks**
- `npm run build`, `npm test` (8 tests), `npm run check:i18n` (359 keys), `cargo test` (25 tests), `cargo clippy -- -D warnings` — all pass.

### Downloads

- **LarpXNext-4.5.0-win64.zip** — ready-to-run launcher (unpack and run `LarpXNext.exe`).
- **LarpXNext-Source-4.5.0.zip** — source code.
- **SHA256SUMS.txt** — checksums for both archives and the executable.

**Upgrade from 4.4.0** — unpack the new build over the old folder or replace `LarpXNext.exe`; your `data/` folder with settings, profiles, tweaks, draft profile and chat cache stays intact.
