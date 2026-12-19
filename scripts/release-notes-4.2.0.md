<div align="center">

<img src="https://raw.githubusercontent.com/sunsetcomp/LarpX/main/release-banner.png" alt="LarpX Next" width="100%" />

<h2 align="center">LarpX Next 4.2.0</h2>

[![⬇️ DOWNLOAD Windows x64](https://img.shields.io/badge/%E2%AC%87%EF%B8%8F%20DOWNLOAD-Windows%20x64-f97316?style=for-the-badge&logo=windows&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/releases/download/v4.2.0/LarpXNext-4.2.0-win64.zip)
[![📦 SOURCE CODE](https://img.shields.io/badge/%F0%9F%93%A6%20SOURCE-CODE-3b82f6?style=for-the-badge&logo=github&logoColor=white&labelColor=1e3a8a)](https://github.com/sunsetcomp/LarpX/releases/download/v4.2.0/LarpXNext-Source-4.2.0.zip)
[![🔐 SHA256 CHECKSUMS](https://img.shields.io/badge/%F0%9F%94%90%20SHA256-CHECKSUMS-22c55e?style=for-the-badge&logo=shield&logoColor=white&labelColor=166534)](https://github.com/sunsetcomp/LarpX/releases/download/v4.2.0/SHA256SUMS.txt)
[![🗂️ ALL RELEASES](https://img.shields.io/badge/%F0%9F%97%82%EF%B8%8F%20ALL-RELEASES-64748b?style=for-the-badge&logo=bookstack&logoColor=white&labelColor=334155)](https://github.com/sunsetcomp/LarpX/releases)

[![💜 FLUXER SUBSCRIBE & JOIN](https://img.shields.io/badge/%F0%9F%92%9C%20FLUXER-SUBSCRIBE%20%26%20JOIN-5865F2?style=for-the-badge&logoColor=white&labelColor=3b3fb6)](https://fluxer.gg/lwgea7Sl)
[![🌐 WEBSITE OPEN](https://img.shields.io/badge/%F0%9F%8C%90%20WEBSITE-OPEN-ec4899?style=for-the-badge&logo=googlechrome&logoColor=white&labelColor=7c3aed)](https://sunsetcomp.github.io/LarpX/)
[![⭐ STAR LarpX](https://img.shields.io/badge/%E2%AD%90%20STAR-LarpX-facc15?style=for-the-badge&logo=github&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/stargazers)

</div>

---

### 4.2.0 — optimization center & bug fixes

**Tools → Optimization**
- **Free memory** — trims working sets of safe background apps and the launcher; shows trimmed process count and freed RAM.
- **Boost priority** — raises game and runner processes to High priority on demand.
- **Power plans** — one-click High performance / Balanced switch, saves the original plan GUID and restores it later.
- **Flush DNS** — clears the Windows DNS cache from the launcher.
- **Undo TURBO tweaks** — restores every registry value backed up in `data/backup/turbo-backup.json`.

**Settings**
- New toggle **Free memory before launch** (`auto_trim`): safely trims background working sets right before the game starts.

**Fixes**
- **VODKA launch priority** now works — the priority watcher runs for VODKA launches too and keeps watching up to 90 seconds for `game_scarlett_master.exe`, so the game gets High priority even when it starts after the runner.
- **Ember and Custom themes** no longer reset to Vice after restarting the launcher.
- **TURBO rollback** is now implemented; TURBO also reports memory cleanup in its result.

### Downloads

- **LarpXNext-4.2.0-win64.zip** — ready-to-run launcher (unpack and run `LarpXNext.exe`).
- **LarpXNext-Source-4.2.0.zip** — source code.
- **SHA256SUMS.txt** — file checksums.

**Please subscribe to our Fluxer community: https://fluxer.gg/lwgea7Sl** — updates, support and news are posted there.

Thanks for using LarpX Next!
