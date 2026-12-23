<div align="center">

<img src="https://raw.githubusercontent.com/sunsetcomp/LarpX/main/release-banner-471.png" alt="LarpX Next" width="100%" />

<h2 align="center">LarpX Next 4.7.1 — performance hotfix</h2>

[![⬇️ DOWNLOAD Windows x64](https://img.shields.io/badge/%E2%AC%87%EF%B8%8F%20DOWNLOAD-Windows%20x64-f97316?style=for-the-badge&logo=windows&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/releases/download/v4.7.1/LarpXNext-4.7.1-win64.zip)
[![📦 SOURCE CODE](https://img.shields.io/badge/%F0%9F%93%A6%20SOURCE-CODE-3b82f6?style=for-the-badge&logo=github&logoColor=white&labelColor=1e3a8a)](https://github.com/sunsetcomp/LarpX/releases/download/v4.7.1/LarpXNext-Source-4.7.1.zip)
[![🔐 SHA256 CHECKSUMS](https://img.shields.io/badge/%F0%9F%94%90%20SHA256-CHECKSUMS-22c55e?style=for-the-badge&logo=shield&logoColor=white&labelColor=166534)](https://github.com/sunsetcomp/LarpX/releases/download/v4.7.1/SHA256SUMS.txt)
[![🗂️ ALL RELEASES](https://img.shields.io/badge/%F0%9F%97%82%EF%B8%8F%20ALL-RELEASES-64748b?style=for-the-badge&logo=bookstack&logoColor=white&labelColor=334155)](https://github.com/sunsetcomp/LarpX/releases)

[![💜 FLUXER SUBSCRIBE & JOIN](https://img.shields.io/badge/%F0%9F%92%9C%20FLUXER-SUBSCRIBE%20%26%20JOIN-5865F2?style=for-the-badge&logoColor=white&labelColor=3b3fb6)](https://fluxer.gg/lwgea7Sl)
[![🌐 WEBSITE OPEN](https://img.shields.io/badge/%F0%9F%8C%90%20WEBSITE-OPEN-ec4899?style=for-the-badge&logo=chrome&logoColor=white&labelColor=7c3aed)](https://sunsetcomp.github.io/LarpX/)
[![⭐ STAR LarpX](https://img.shields.io/badge/%E2%AD%90%20STAR-LarpX-facc15?style=for-the-badge&logo=github&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/stargazers)

</div>

---

### 4.7.1 — performance hotfix

**Performance**
- **UI thread is never blocked by system polling anymore:** `system_info` and `quick_metrics` became async commands running on `spawn_blocking`. Previously every 3 s poll ran `nvidia-smi` and a 160 ms `sleep` on the main thread — the launcher visibly stuttered while the system chip refreshed.
- **CPU usage without the sleep:** computed from the delta of two `GetSystemTimes` samples; calls within 150 ms reuse the last value.
- **GPU cache (2.5 s):** boot and the first poll no longer launch `nvidia-smi` twice in a row.
- **Faster startup:** removed artificial `sleep` delays between splash steps, minimum splash time cut from 1900 ms to 700 ms, and the system chip loads in parallel with the shell instead of delaying the first screen.
- **Lighter idle:** system chip refresh interval 3 s → 4 s.
- **Release build:** `opt-level = 3` (speed) instead of `"s"` (size), thin LTO, `codegen-units = 1`, `strip = true`.

**Checks**
- `npm run build`, `npm test` (8 tests), `npm run check:i18n`, `cargo test`, `cargo clippy -- -D warnings` — all pass.

### Downloads

- **LarpXNext-4.7.1-win64.zip** — ready-to-run launcher (unpack and run `LarpXNext.exe`).
- **LarpXNext-Source-4.7.1.zip** — source code.
- **SHA256SUMS.txt** — checksums for both archives and the executable.

**Upgrade from 4.7.0** — unpack the new build over the old folder or replace `LarpXNext.exe`; your `data/` folder with settings, profiles, tweaks, draft profile and chat cache stays intact.
