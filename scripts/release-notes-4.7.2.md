<div align="center">

<img src="https://raw.githubusercontent.com/sunsetcomp/LarpX/main/release-banner-472.png" alt="LarpX Next" width="100%" />

<h2 align="center">LarpX Next 4.7.2 — faster & smoother</h2>

[![⬇️ DOWNLOAD Windows x64](https://img.shields.io/badge/%E2%AC%87%EF%B8%8F%20DOWNLOAD-Windows%20x64-f97316?style=for-the-badge&logo=windows&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/releases/download/v4.7.2/LarpXNext-4.7.2-win64.zip)
[![📦 SOURCE CODE](https://img.shields.io/badge/%F0%9F%93%A6%20SOURCE-CODE-3b82f6?style=for-the-badge&logo=github&logoColor=white&labelColor=1e3a8a)](https://github.com/sunsetcomp/LarpX/releases/download/v4.7.2/LarpXNext-Source-4.7.2.zip)
[![🔐 SHA256 CHECKSUMS](https://img.shields.io/badge/%F0%9F%94%90%20SHA256-CHECKSUMS-22c55e?style=for-the-badge&logo=shield&logoColor=white&labelColor=166534)](https://github.com/sunsetcomp/LarpX/releases/download/v4.7.2/SHA256SUMS.txt)
[![🗂️ ALL RELEASES](https://img.shields.io/badge/%F0%9F%97%82%EF%B8%8F%20ALL-RELEASES-64748b?style=for-the-badge&logo=bookstack&logoColor=white&labelColor=334155)](https://github.com/sunsetcomp/LarpX/releases)

[![💜 FLUXER SUBSCRIBE & JOIN](https://img.shields.io/badge/%F0%9F%92%9C%20FLUXER-SUBSCRIBE%20%26%20JOIN-5865F2?style=for-the-badge&logoColor=white&labelColor=3b3fb6)](https://fluxer.gg/lwgea7Sl)
[![🌐 WEBSITE OPEN](https://img.shields.io/badge/%F0%9F%8C%90%20WEBSITE-OPEN-ec4899?style=for-the-badge&logo=chrome&logoColor=white&labelColor=7c3aed)](https://sunsetcomp.github.io/LarpX/)
[![⭐ STAR LarpX](https://img.shields.io/badge/%E2%AD%90%20STAR-LarpX-facc15?style=for-the-badge&logo=github&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/stargazers)

</div>

---

### 4.7.2 — faster & smoother

**Performance**
- **Chat:** full re-render on the 4 s tick is skipped when chat data, online count, typing list and reply target are unchanged — no pointless innerHTML rebuilds.
- **Play log:** `.logbox` is updated only when the log text/path actually changed; background check 3 s → 4.5 s.
- **Game status** poll 1.5 s → 2 s.
- **Startup:** community/telemetry init deferred 400 ms after the first screen so the window paints instantly.
- **Faster release build:** `opt-level = 3`, thin LTO, `codegen-units = 1`, `strip = true`.

**Animations**
- New `motion.css`: spring-eased buttons, nav items, cards and chips; refined page transitions; pop-in modals; message fade-up; smooth scrolling; respects `prefers-reduced-motion`.
- All animations use GPU-friendly `transform`/`opacity` only.

**Checks**
- `npm run build`, `npm test` (8 tests), `npm run check:i18n`, `cargo test` (27 tests) — all pass.

### Downloads

- **LarpXNext-4.7.2-win64.zip** — ready-to-run launcher (unpack and run `LarpXNext.exe`).
- **LarpXNext-Source-4.7.2.zip** — source code.
- **SHA256SUMS.txt** — checksums for both archives and the executable.

**Upgrade from 4.7.1** — unpack the new build over the old folder or replace `LarpXNext.exe`; your `data/` folder with settings, profiles, tweaks, draft profile and chat cache stays intact.
