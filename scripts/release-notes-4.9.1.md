<div align="center">

<img src="https://raw.githubusercontent.com/sunsetcomp/LarpX/main/release-banner-477.png" alt="LarpX Next" width="100%" />

<h2 align="center">LarpX Next 4.9.1 — PS5 Pro fixes</h2>

[![в¬‡пёЏ DOWNLOAD Windows x64](https://img.shields.io/badge/%E2%AC%87%EF%B8%8F%20DOWNLOAD-Windows%20x64-f97316?style=for-the-badge&logo=windows&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/releases/download/v4.9.1/LarpXNext-4.9.1-win64.zip)
[![рџ“¦ SOURCE CODE](https://img.shields.io/badge/%F0%9F%93%A6%20SOURCE-CODE-3b82f6?style=for-the-badge&logo=github&logoColor=white&labelColor=1e3a8a)](https://github.com/sunsetcomp/LarpX/releases/download/v4.9.1/LarpXNext-Source-4.9.1.zip)
[![рџ”ђ SHA256 CHECKSUMS](https://img.shields.io/badge/%F0%9F%94%90%20SHA256-CHECKSUMS-22c55e?style=for-the-badge&logo=shield&logoColor=white&labelColor=166534)](https://github.com/sunsetcomp/LarpX/releases/download/v4.9.1/SHA256SUMS.txt)
[![рџ—‚пёЏ ALL RELEASES](https://img.shields.io/badge/%F0%9F%97%82%EF%B8%8F%20ALL-RELEASES-64748b?style=for-the-badge&logo=bookstack&logoColor=white&labelColor=334155)](https://github.com/sunsetcomp/LarpX/releases)

[![рџ’њ FLUXER SUBSCRIBE & JOIN](https://img.shields.io/badge/%F0%9F%92%9C%20FLUXER-SUBSCRIBE%20%26%20JOIN-5865F2?style=for-the-badge&logoColor=white&labelColor=3b3fb6)](https://fluxer.gg/lwgea7Sl)
[![рџЊђ WEBSITE OPEN](https://img.shields.io/badge/%F0%9F%8C%90%20WEBSITE-OPEN-ec4899?style=for-the-badge&logo=chrome&logoColor=white&labelColor=7c3aed)](https://sunsetcomp.github.io/LarpX/)
[![в­ђ STAR LarpX](https://img.shields.io/badge/%E2%AD%90%20STAR-LarpX-facc15?style=for-the-badge&logo=github&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/stargazers)

</div>

---

### 4.9.1 — PS5 Pro fixes

LarpX Next is a launcher for launching GTA VI port runners: it starts the active runner, passes it the selected settings and shows the game log.

**Fixes**
- On non-NVIDIA GPUs, choosing PS5 Pro no longer forces Ray Reconstruction off — the override is reset to its default value instead.
- Ray Reconstruction is switched on for PS5 Pro only when an NVIDIA GPU is detected; Reflex Boost is set on NVIDIA as well.
- Leaving PS5 Pro removes only the overrides that still match their Pro values, so manual tweaks are kept.

**Stability**
- Fixed a rare test failure (`profile_draft_roundtrip_without_runtime`) caused by two parallel tests sharing a temporary folder.

**Checks**
- `npm run build`, `npm test` (8 tests), `node scripts/check-i18n.mjs`, `cargo test --release` (28 tests), `cargo clippy --release -- -D warnings` — all pass.

### Downloads

- **LarpXNext-4.9.1-win64.zip** — ready-to-run launcher (unpack and run `LarpXNext.exe`).
- **LarpXNext-Source-4.9.1.zip** — source code.
- **SHA256SUMS.txt** — checksums for both archives and the executable.

**Upgrade from 4.9.0** — unpack the new build over the old folder or replace `LarpXNext.exe`; your `data/` folder with settings, profiles, tweaks, draft profile and chat cache stays intact.
