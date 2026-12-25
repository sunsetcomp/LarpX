<div align="center">

<img src="https://raw.githubusercontent.com/sunsetcomp/LarpX/main/release-banner-475.png" alt="LarpX Next" width="100%" />

<h2 align="center">LarpX Next 4.7.5 — overlay polish</h2>

[![⬇️ DOWNLOAD Windows x64](https://img.shields.io/badge/%E2%AC%87%EF%B8%8F%20DOWNLOAD-Windows%20x64-f97316?style=for-the-badge&logo=windows&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/releases/download/v4.7.5/LarpXNext-4.7.5-win64.zip)
[![📦 SOURCE CODE](https://img.shields.io/badge/%F0%9F%93%A6%20SOURCE-CODE-3b82f6?style=for-the-badge&logo=github&logoColor=white&labelColor=1e3a8a)](https://github.com/sunsetcomp/LarpX/releases/download/v4.7.5/LarpXNext-Source-4.7.5.zip)
[![🔐 SHA256 CHECKSUMS](https://img.shields.io/badge/%F0%9F%94%90%20SHA256-CHECKSUMS-22c55e?style=for-the-badge&logo=shield&logoColor=white&labelColor=166534)](https://github.com/sunsetcomp/LarpX/releases/download/v4.7.5/SHA256SUMS.txt)
[![🗂️ ALL RELEASES](https://img.shields.io/badge/%F0%9F%97%82%EF%B8%8F%20ALL-RELEASES-64748b?style=for-the-badge&logo=bookstack&logoColor=white&labelColor=334155)](https://github.com/sunsetcomp/LarpX/releases)

[![💜 FLUXER SUBSCRIBE & JOIN](https://img.shields.io/badge/%F0%9F%92%9C%20FLUXER-SUBSCRIBE%20%26%20JOIN-5865F2?style=for-the-badge&logoColor=white&labelColor=3b3fb6)](https://fluxer.gg/lwgea7Sl)
[![🌐 WEBSITE OPEN](https://img.shields.io/badge/%F0%9F%8C%90%20WEBSITE-OPEN-ec4899?style=for-the-badge&logo=chrome&logoColor=white&labelColor=7c3aed)](https://sunsetcomp.github.io/LarpX/)
[![⭐ STAR LarpX](https://img.shields.io/badge/%E2%AD%90%20STAR-LarpX-facc15?style=for-the-badge&logo=github&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/stargazers)

</div>

---

### 4.7.5 — overlay polish

**In-game overlay**
- **Session-scoped GPU chart:** the GPU load chart and the Average / Peak / Lowest stats now belong to the current game session — the history is cleared whenever the game starts or exits, and no samples are collected while the game is not running.
- **No overlapping polls:** the overlay's poll loops (`game_status` every 1 s, system metrics every 1.5 s) are chained with `setTimeout` after the previous request finishes, so a slow `system_info` / `nvidia-smi` call no longer piles up overlapping ticks.

**Cleanup**
- Removed the dead overlay `storage` listener (the overlay reloads on language, theme or palette changes) and unused variables from the old language-sync code.

**Checks**
- `npm run build`, `npm test` (8 tests), `npm run check:i18n` (359 keys), `cargo test` (28 tests), `cargo clippy -- -D warnings` — all pass.

### Downloads

- **LarpXNext-4.7.5-win64.zip** — ready-to-run launcher (unpack and run `LarpXNext.exe`).
- **LarpXNext-Source-4.7.5.zip** — source code.
- **SHA256SUMS.txt** — checksums for both archives and the executable.

**Upgrade from 4.7.4** — unpack the new build over the old folder or replace `LarpXNext.exe`; your `data/` folder with settings, profiles, tweaks, draft profile and chat cache stays intact.
