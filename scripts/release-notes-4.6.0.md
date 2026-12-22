<div align="center">

<img src="https://raw.githubusercontent.com/sunsetcomp/LarpX/main/release-banner-460.png" alt="LarpX Next" width="100%" />

<h2 align="center">LarpX Next 4.6.0 — bug fixes for counters, update badge &amp; preset vault</h2>

[![⬇️ DOWNLOAD Windows x64](https://img.shields.io/badge/%E2%AC%87%EF%B8%8F%20DOWNLOAD-Windows%20x64-f97316?style=for-the-badge&logo=windows&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/releases/download/v4.6.0/LarpXNext-4.6.0-win64.zip)
[![📦 SOURCE CODE](https://img.shields.io/badge/%F0%9F%93%A6%20SOURCE-CODE-3b82f6?style=for-the-badge&logo=github&logoColor=white&labelColor=1e3a8a)](https://github.com/sunsetcomp/LarpX/releases/download/v4.6.0/LarpXNext-Source-4.6.0.zip)
[![🔐 SHA256 CHECKSUMS](https://img.shields.io/badge/%F0%9F%94%90%20SHA256-CHECKSUMS-22c55e?style=for-the-badge&logo=shield&logoColor=white&labelColor=166534)](https://github.com/sunsetcomp/LarpX/releases/download/v4.6.0/SHA256SUMS.txt)
[![🗂️ ALL RELEASES](https://img.shields.io/badge/%F0%9F%97%82%EF%B8%8F%20ALL-RELEASES-64748b?style=for-the-badge&logo=bookstack&logoColor=white&labelColor=334155)](https://github.com/sunsetcomp/LarpX/releases)

[![💜 FLUXER SUBSCRIBE & JOIN](https://img.shields.io/badge/%F0%9F%92%9C%20FLUXER-SUBSCRIBE%20%26%20JOIN-5865F2?style=for-the-badge&logoColor=white&labelColor=3b3fb6)](https://fluxer.gg/lwgea7Sl)
[![🌐 WEBSITE OPEN](https://img.shields.io/badge/%F0%9F%8C%90%20WEBSITE-OPEN-ec4899?style=for-the-badge&logo=chrome&logoColor=white&labelColor=7c3aed)](https://sunsetcomp.github.io/LarpX/)
[![⭐ STAR LarpX](https://img.shields.io/badge/%E2%AD%90%20STAR-LarpX-facc15?style=for-the-badge&logo=github&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/stargazers)

</div>

---

### 4.6.0 — bug fixes for counters, update badge & preset vault

**Fixed**
- **Unique users counter:** Statistics no longer skip `register_user` when the shared chat already shows live users. The device is always registered in the shared unique-users store, so the counter stays consistent.
- **Update badge:** The side-panel update label (`#vkUpdate`) now shows the available version when an update is found instead of repeating the installed version.
- **Preset vault:** `vault_apply` now accepts only real `.ini` files from `data/presets`. File names like `..`, `.` or paths are rejected, and a read error aborts the apply. Previously a bad name passed validation, resolved to the `data` folder and could overwrite the runner's `settings.ini` with empty content.

**Tests**
- Added a Rust test for preset vault file-name validation (`preset_vault_only_accepts_ini_file_names`).

**Checks**
- `npm run build`, `npm test` (8 tests), `npm run check:i18n` (359 keys), `cargo test` (26 tests), `cargo clippy -- -D warnings` — all pass.

### Downloads

- **LarpXNext-4.6.0-win64.zip** — ready-to-run launcher (unpack and run `LarpXNext.exe`).
- **LarpXNext-Source-4.6.0.zip** — source code.
- **SHA256SUMS.txt** — checksums for both archives and the executable.

**Upgrade from 4.5.0** — unpack the new build over the old folder or replace `LarpXNext.exe`; your `data/` folder with settings, profiles, tweaks, draft profile and chat cache stays intact.
