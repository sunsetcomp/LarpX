<div align="center">

<img src="https://raw.githubusercontent.com/sunsetcomp/LarpX/main/release-banner-474.png" alt="LarpX Next" width="100%" />

<h2 align="center">LarpX Next 4.7.4 — overlay internals</h2>

[![⬇️ DOWNLOAD Windows x64](https://img.shields.io/badge/%E2%AC%87%EF%B8%8F%20DOWNLOAD-Windows%20x64-f97316?style=for-the-badge&logo=windows&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/releases/download/v4.7.4/LarpXNext-4.7.4-win64.zip)
[![📦 SOURCE CODE](https://img.shields.io/badge/%F0%9F%93%A6%20SOURCE-CODE-3b82f6?style=for-the-badge&logo=github&logoColor=white&labelColor=1e3a8a)](https://github.com/sunsetcomp/LarpX/releases/download/v4.7.4/LarpXNext-Source-4.7.4.zip)
[![🔐 SHA256 CHECKSUMS](https://img.shields.io/badge/%F0%9F%94%90%20SHA256-CHECKSUMS-22c55e?style=for-the-badge&logo=shield&logoColor=white&labelColor=166534)](https://github.com/sunsetcomp/LarpX/releases/download/v4.7.4/SHA256SUMS.txt)
[![🗂️ ALL RELEASES](https://img.shields.io/badge/%F0%9F%97%82%EF%B8%8F%20ALL-RELEASES-64748b?style=for-the-badge&logo=bookstack&logoColor=white&labelColor=334155)](https://github.com/sunsetcomp/LarpX/releases)

[![💜 FLUXER SUBSCRIBE & JOIN](https://img.shields.io/badge/%F0%9F%92%9C%20FLUXER-SUBSCRIBE%20%26%20JOIN-5865F2?style=for-the-badge&logoColor=white&labelColor=3b3fb6)](https://fluxer.gg/lwgea7Sl)
[![🌐 WEBSITE OPEN](https://img.shields.io/badge/%F0%9F%8C%90%20WEBSITE-OPEN-ec4899?style=for-the-badge&logo=chrome&logoColor=white&labelColor=7c3aed)](https://sunsetcomp.github.io/LarpX/)
[![⭐ STAR LarpX](https://img.shields.io/badge/%E2%AD%90%20STAR-LarpX-facc15?style=for-the-badge&logo=github&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/stargazers)

</div>

---

### 4.7.4 — overlay internals

**In-game overlay**
- **Accurate session timer:** the backend records the game-session start (`AppState::started`) on every launch path and `game_status` returns `elapsed_secs`; opening the overlay mid-session shows the real play time instead of restarting from `00:00`.
- **CPU/GPU chart first sample:** the chart now draws a dot for the first GPU sample, so it is not blank during the first poll.
- **Clean session state:** stopping the game or the process exiting clears the stored start time.

**Checks**
- `npm run build`, `npm test` (8 tests), `npm run check:i18n` (359 keys), `cargo test` (28 tests), `cargo clippy -- -D warnings` — all pass.

### Downloads

- **LarpXNext-4.7.4-win64.zip** — ready-to-run launcher (unpack and run `LarpXNext.exe`).
- **LarpXNext-Source-4.7.4.zip** — source code.
- **SHA256SUMS.txt** — checksums for both archives and the executable.

**Upgrade from 4.7.3** — unpack the new build over the old folder or replace `LarpXNext.exe`; your `data/` folder with settings, profiles, tweaks, draft profile and chat cache stays intact.
