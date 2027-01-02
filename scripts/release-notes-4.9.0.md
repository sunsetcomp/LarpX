<div align="center">

<img src="https://raw.githubusercontent.com/sunsetcomp/LarpX/main/release-banner-477.png" alt="LarpX Next" width="100%" />

<h2 align="center">LarpX Next 4.9.0 — PS5 Pro console profile</h2>

[![в¬‡пёЏ DOWNLOAD Windows x64](https://img.shields.io/badge/%E2%AC%87%EF%B8%8F%20DOWNLOAD-Windows%20x64-f97316?style=for-the-badge&logo=windows&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/releases/download/v4.9.0/LarpXNext-4.9.0-win64.zip)
[![рџ“¦ SOURCE CODE](https://img.shields.io/badge/%F0%9F%93%A6%20SOURCE-CODE-3b82f6?style=for-the-badge&logo=github&logoColor=white&labelColor=1e3a8a)](https://github.com/sunsetcomp/LarpX/releases/download/v4.9.0/LarpXNext-Source-4.9.0.zip)
[![рџ”ђ SHA256 CHECKSUMS](https://img.shields.io/badge/%F0%9F%94%90%20SHA256-CHECKSUMS-22c55e?style=for-the-badge&logo=shield&logoColor=white&labelColor=166534)](https://github.com/sunsetcomp/LarpX/releases/download/v4.9.0/SHA256SUMS.txt)
[![рџ—‚пёЏ ALL RELEASES](https://img.shields.io/badge/%F0%9F%97%82%EF%B8%8F%20ALL-RELEASES-64748b?style=for-the-badge&logo=bookstack&logoColor=white&labelColor=334155)](https://github.com/sunsetcomp/LarpX/releases)

[![рџ’њ FLUXER SUBSCRIBE & JOIN](https://img.shields.io/badge/%F0%9F%92%9C%20FLUXER-SUBSCRIBE%20%26%20JOIN-5865F2?style=for-the-badge&logoColor=white&labelColor=3b3fb6)](https://fluxer.gg/lwgea7Sl)
[![рџЊђ WEBSITE OPEN](https://img.shields.io/badge/%F0%9F%8C%90%20WEBSITE-OPEN-ec4899?style=for-the-badge&logo=chrome&logoColor=white&labelColor=7c3aed)](https://sunsetcomp.github.io/LarpX/)
[![в­ђ STAR LarpX](https://img.shields.io/badge/%E2%AD%90%20STAR-LarpX-facc15?style=for-the-badge&logo=github&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/stargazers)

</div>

---

### 4.9.0 — PS5 Pro console profile

**Console profiles**
- The console profile selector now offers **Series S**, **Series X** and **PS5 Pro** вЂ” on the home page, the Play page and in Settings.
- **PS5 Pro** = Series X plus the Pro detail overrides (BVH ultra, GI/lighting/particles/water high, reflection ultra, texture streaming high, etc.) written to the runner's settings; on NVIDIA GPUs Ray Reconstruction is switched on and Reflex set to Boost.
- Leaving PS5 Pro removes only the overrides that are still at their Pro values, so manual edits are kept.
- For runners that keep their settings in `launcher-config.json`, the launcher writes `series-x` there; Larp runners use the Series X `--console` mode.

**Checks**
- `npm run build`, `npm test` (8 tests), `npm run check:i18n`, `cargo test`, `cargo clippy -- -D warnings` вЂ” all pass.

### Downloads

- **LarpXNext-4.9.0-win64.zip** вЂ” ready-to-run launcher (unpack and run `LarpXNext.exe`).
- **LarpXNext-Source-4.9.0.zip** вЂ” source code.
- **SHA256SUMS.txt** вЂ” checksums for both archives and the executable.

**Upgrade from 4.8.0** вЂ” unpack the new build over the old folder or replace `LarpXNext.exe`; your `data/` folder with settings, profiles, tweaks, draft profile and chat cache stays intact.
