# Changelog

## 4.9.2 — 02.01.2027

- **Servers page (AmericasM multiplayer) — contributed by Dom-in (#1005)**
  - New **Servers** tab in the top menu (in the Americas design — a Play section item): public AmericasM servers with player counts, tags, description, Whitelist/Full marks and search; texts in RU/EN/UK/DE/ES.
  - Join opens the installed AmericasM via `americasm://connect/<id>`; if AmericasM is not installed the button opens its download page in the browser. LarpX does not download or bundle it, and joining is blocked while the game is running from LarpX.
  - One new request via `net::client` to `https://americasm.tech/v1/directory` when the page is opened (not more than once a minute) or on Refresh; server-written texts are cleaned and shown as plain text only.
- Special thanks to **Dom-in** for the contribution.
- Version **4.9.2**; TypeScript build, Vitest (13 tests), i18n check (377 keys) and Rust tests (33 tests) pass.

## 4.9.1 — 02.01.2027

- **PS5 Pro profile fixes**
  - On non-NVIDIA GPUs entering PS5 Pro no longer forces Ray Reconstruction off: the override is reset to the default value.
  - Ray Reconstruction is only switched on for PS5 Pro when an NVIDIA GPU is detected.
- **Launcher tests**
  - Temporary test directories now include an atomic counter, fixing the intermittent failure of `profile_draft_roundtrip_without_runtime` when tests ran in parallel.
- Version **4.9.1**; TypeScript build, Vitest, i18n check, Rust tests and strict clippy pass.

## 4.9.0 — 28.12.2026

- **PS5 Pro console profile**
  - The console profile selector now offers **Series S**, **Series X** and **PS5 Pro** (home, Play page and Settings). PS5 Pro = Series X plus the Pro detail overrides (Ray Reconstruction and Reflex Boost on NVIDIA) written to the runner's settings; leaving Pro removes the overrides still at their Pro values.
  - For runners that keep their settings in launcher-config.json, the launcher writes series-x for PS5 Pro; the --console flag of Larp runners treats it as Series X.
- Version **4.9.0**; TypeScript build, Vitest, i18n check, Rust tests and strict clippy pass.

## 4.8.0 — 26.12.2026

- **Settings profiles (import / export)**
  - Settings → Game profile now has a settings profile bar: pick a named profile, create / rename / delete it, **import** a profile from JSON and **export** it to JSON.
  - Named profiles are stored in `<data>\profiles.json`; switching a profile applies it to the runner's settings. The importer accepts LarpX profile JSON and exported VODKA 0.9.2 profiles (`launch` / `settings`).
- Version **4.8.0**; TypeScript build, Vitest, i18n check, Rust tests and strict clippy pass.

## 4.7.7 — 25.12.2026


- **Performance**
  - The launcher's system chip no longer runs `nvidia-smi` every 4 seconds: `system_info` (GPU name, VRAM, power) is now cached and refreshed at most every 15 s, while CPU load and RAM come from the lightweight `quick_metrics` command on each 4 s tick.
- Version **4.7.7**; TypeScript build, Vitest, i18n check, Rust tests and strict clippy pass.

## 4.7.6 — 25.12.2026

- **Launcher polling**
  - The main-window poll loops (`game_status` every 2 s, system chip every 4 s, play log every 4.5 s, update check every 10 min) are now chained with `setTimeout` after the previous request finishes instead of `setInterval`, so a slow `system_info` / `nvidia-smi` or update request can no longer pile up overlapping ticks.
  - Hidden windows skip the same work as before (`document.hidden`), including the update check.
- Version **4.7.6**; TypeScript build, Vitest, i18n check, Rust tests and strict clippy pass.

## 4.7.5 — 25.12.2026

- **In-game overlay**
  - The GPU load chart and the Average / Peak / Lowest stats now track the current game session: the history is cleared whenever the game starts or exits, and no samples are collected while the game is not running.
  - Overlay polling (`game_status` every 1 s, system metrics every 1.5 s) is now chained with `setTimeout` after the previous request finishes, so a slow `system_info` (nvidia-smi) call no longer piles up overlapping polls.
- **Cleanup**
  - Removed the dead overlay `storage` listener (the overlay reloads on language, theme or palette changes) and unused variables left from the old language-sync code.
- Version **4.7.5**; TypeScript build, Vitest, i18n check, Rust tests and strict clippy pass.

## 4.7.4 — 24.12.2026

- **In-game overlay**
  - Session timer now comes from the backend: `AppState` records when the game session started and `game_status` returns `elapsed_secs`, so opening the overlay mid-session shows the real play time instead of `00:00`.
  - The GPU load chart draws a dot on the first sample, so the chart is no longer blank for the first poll.
  - The session start is stored on every launch path (VODKA, Larp, direct) and cleared when the game exits or is stopped.
- Version **4.7.4**; TypeScript build, Vitest, i18n check, Rust tests and strict clippy pass.

## 4.7.3 — 23.12.2026

- **Internal performance**
  - `sys::tasklist` now enumerates processes through the Win32 Toolhelp32 API (`CreateToolhelp32Snapshot` + `GetProcessMemoryInfo`) instead of spawning `tasklist.exe` — the Tools / TURBO process list opens without a console process spawn.
  - `processes_cmd` became an async command running on `spawn_blocking` (no UI-thread blocking).
  - In-game overlay: CPU/RAM come from the lightweight `quick_metrics` every 1.5 s; the heavier `system_info` (nvidia-smi) is refreshed at most every 2.5 s and reused in between.
- Version **4.7.3**; TypeScript build, Vitest, i18n check, Rust tests and strict clippy pass.

## 4.7.2 — 23.12.2026

- **Performance & animations**
  - Chat (`uchatRenderMsgs`): skips the full innerHTML rebuild on 4 s ticks when the chat data, online count, typing list and reply target are unchanged — no more needless repaints.
  - Play log (`refreshLog`): updates `.logbox` only when the log text or path actually changed; background check interval 3 s → 4.5 s.
  - Game status poll interval 1.5 s → 2 s.
  - Startup: community/telemetry network init deferred 400 ms after the first screen so the launcher paints immediately.
  - New `motion.css` with smoother, GPU-friendly animations: spring-eased buttons, nav items and cards; refined page transition; animated modals and messages; smooth scrolling; respects `prefers-reduced-motion`.
- Version **4.7.2**; TypeScript build, Vitest, i18n check and Rust tests pass.

## 4.7.1 — 23.12.2026

- **Performance hotfix (faster, smoother UI)**
  - System polling no longer blocks the UI thread: `system_info` and `quick_metrics` are now async and run on `spawn_blocking`, so the `nvidia-smi` call and CPU sampling never stall rendering.
  - CPU usage is computed from the delta between two `GetSystemTimes` samples instead of a 160 ms `sleep` on every poll (repeat calls within 150 ms reuse the last value).
  - GPU metrics are cached for 2.5 s, so boot + first poll no longer spawn `nvidia-smi` twice.
  - Startup: removed artificial `sleep` delays between splash steps and cut the minimum splash time from 1900 ms to 700 ms; the system chip now loads in parallel instead of delaying the first screen.
  - Background system chip refresh interval 3 s → 4 s.
  - Release profile switched from size (`opt-level = "s"`) to speed (`opt-level = 3`), keeping thin LTO, `codegen-units = 1` and `strip`.
- Version **4.7.1**; TypeScript build, Vitest, i18n check and Rust tests pass.

## 4.7.0 — 22.12.2026

- **New: network check in install diagnostics**
  - Added `net_check_cmd` (Rust, `maint.rs`): checks reachability and latency of the services the launcher uses (GitHub API, TextDB, Fluxer) through the shared IPv4 client (`net::client`, 4 s timeout) and returns status and milliseconds per host.
  - The "Install diagnostics" card on Tools now has a "Check network" button that shows a ✓/✕ chip with latency for every host.
  - Added a Rust test for the target list (`net_check_targets_are_unique_https`).
- Version **4.7.0**; TypeScript build, Vitest, i18n check, Rust tests and strict clippy pass.

## 4.6.0 — 22.12.2026

- **Bug fixes**
  - Fixed the unique-users counter in Statistics: `register_user` is no longer skipped when the shared chat already shows live users, so the device is always registered and the counter stays consistent.
  - Fixed the update badge in the side panel (`#vkUpdate`): when an update is available it now shows the new version instead of repeating the installed one.
  - Fixed the preset vault (`vault_apply`): only real `.ini` files from `data/presets` are accepted; names like `..`, `.` or paths are rejected, and a read error aborts the apply. Previously a bad name could pass validation, resolve to the `data` folder and overwrite `settings.ini` with empty content.
- **Tests**
  - Added a Rust test for preset vault file-name validation (`preset_vault_only_accepts_ini_file_names`).
- Version **4.6.0**; TypeScript build, Vitest (8 tests), i18n check, Rust tests (26) and strict clippy pass.

## 4.5.0 — 21.12.2026

- **Bug fixes**
  - Fixed the unique-users counter in Statistics: `register_user` now passes `{ userId: ... }` (Tauri camelCase) instead of `user_id`, so the backend actually receives the device ID and the shared counter updates.
  - Fixed the overlay defaulting to Russian when `larpx.lang` was missing — it now defaults to English, matching the launcher default. Changing language, theme, custom palette or skin now reloads an open overlay so it doesn't stay on old labels/colors.
  - Fixed stale `4.3.x` version placeholders and the old unversioned archive name in the site FAQ (`LarpXNext-4.5.0-win64.zip`).
  - Corrected the current tweak count in README, ARCHITECTURE and the site: **339 HKCU tweaks** (actual `data/tweaks.json`; the old 341 figure predated removing two ineffective tweaks in 4.2.0).
  - Fixed release tooling: `release.ps1` now picks the version-specific `release-banner-<version>.png` (new `release-banner-450.png`) with fallbacks; `bump-version.mjs` now updates site version placeholders and the `LarpXNext-<version>-win64.zip` filename automatically.
  - Updated the release banner and site OG image for 4.5.0.
- **Code quality**
  - Removed unused imports, dead variables and unused UI helpers from `main.ts` and `overlay.ts`.
  - Enabled `noUnusedLocals` and `noUnusedParameters` in `launcher/tsconfig.json` — dead code now fails the TypeScript build and CI.
- Version **4.5.0**; TypeScript build, Vitest (8 tests), i18n check, Rust tests (25) and strict clippy pass.

## 4.4.0 — 20.12.2026

- **Refactor & cleanup**
  - Extracted profile presets and matching logic into `launcher/src/presets.ts`; removed duplicated preset maps from the home screen, footer summary, quick presets and auto-tune.
  - Extracted pure UI helpers into `launcher/src/helpers.ts` (`esc`, `mdLite`, `portInfo`, runner path dedup, `fmtBytes`, `hexRgba`, `sleep`).
  - Removed dead legacy VODKA home renderer/bindings (`renderHomeVodka`, `bindVodkaHome`, `vkIcon`, `buildSysChip`) and unused CSS/JS leftovers.
  - Added Vitest test suite (8 tests) for presets and helpers; `npm test` is part of CI.
- **UI fixes**
  - «Показать изменения» on Home now shows human-readable localized field names instead of raw keys.
  - Switching the active runner now shows «Активный раннер: …» instead of the misleading «Порт добавлен».
  - Footer summary now includes the FPS limit; VRAM decimal formatting follows the selected language.
  - Settings → Quick presets now has all five profiles: Max FPS, Performance, Balanced, Quality and Custom.
  - Settings changes on Home/Settings are saved as a draft (`data/profile-draft.json`) even when no runner is selected; the draft is restored on next launch.
  - Added the missing `no_game` translation key; `check-i18n.mjs` now also checks static `t("...")` keys in source files.
- **Backend & security**
  - `open_url` validates URLs and opens them through `rundll32 url.dll,FileProtocolHandler` without `cmd.exe` shell interpolation; added URL safety tests.
  - Centralised allowed language/theme/skin/profile/AI-provider values in `state.rs`.
  - Added Rust tests for profile draft round-trip, empty profile state and resolution validation (25 tests total); fixed all clippy warnings — CI now runs clippy with `-D warnings`.
- **CI, release & docs**
  - `packages.yml` reads the version from `launcher/package.json` automatically instead of hardcoding it.
  - Added the CI workflow to the repository (frontend build + tests + i18n, Rust tests + strict clippy, script syntax).
  - `bump-version.mjs` now also updates `README.md` and `site/index.html`; `build.ps1` finds Node/npm/cargo via `PATH`/`NPM_CMD`; `release.ps1` uses the current release banner.
  - Updated `ARCHITECTURE.md` for the new modules, tests and security notes.

## 4.3.1 — 20.12.2026

- **Bug fixes after 4.3.0**:
  - Fixed **Settings → Interface** skin and theme switches: the generic game-profile segment handler no longer intercepts `#segSkin` / `#segTheme`, so switching the interface design or theme no longer writes an empty `profile[""]` field or resets the active highlight.
  - Fixed **Russian Settings tab labels** — «Профиль игры», «Быстрые пресеты», «Интерфейс», «Папки», «Дополнительно» are now shown in Russian instead of falling back to English.
  - Fixed the **Quick presets / Auto-tune label mismatch**: the `speed` preset (60 fps, 2200 MB, DLSS Performance) is now labelled **Performance / Производительность** instead of MAX FPS, matching the applied values in v8 Home.
  - Fixed **Settings → Interface → Video** checkbox not syncing the top-bar video button state after toggling.
  - Fixed **Home reset / Custom preset** leaving old `extra` graphics values behind — resetting settings now also clears `profile.extra`, and the button is renamed to «Сбросить настройки / Reset settings».
  - Fixed **confirmation dialogs**: corrected the malformed Cancel button label, added Escape-to-close, and prevented duplicate resolution / stale backdrop handlers.
- Version **4.3.1**; TypeScript typecheck, i18n check, Rust tests (20) and frontend build pass.

## 4.3.0 — 19.12.2026

- **Single-window design update** — the whole launcher is rebuilt around a new single-window layout. Top navigation with white active tab pills (**HOME / SETTINGS / RUNNERS / TOOLS / COMMUNITY**), a secondary sub-tab row, Fluxer/GitHub buttons, compact utility icons, and a bottom status bar with **v4.3.0 · Check for updates**, “All set to play” summary and a large white **▶ PLAY** split button.
- **Home as a modern settings screen** — five pattern-baked preset cards (**MAX FPS / Performance / Balanced / Quality / Custom**), Console profile selector, stepper controls with option dots, VRAM budget slider, live **VRAM** meter and info panel, runner chips and quick action tiles.
- **Settings, community & chrome** — settings sections use horizontal tabs with label-left/control-right rows; General chat, quests, achievements and admin panel are restyled in monochrome; buttons, inputs, cards, modals and the boot splash follow the black/white design. The default interface skin adopts the new design; the Americas skin is untouched.
- **Polish** — polished update and Fluxer modals (version badges, "What's new" bullet list, download spinner/progress, copy-invite button, Escape/backdrop close), updated icons and localized texts across RU/EN/DE/ES.

## 4.2.0 — 19.12.2026

- **Studio interface redesign** — the default LarpX design is rebuilt from scratch: quiet charcoal surfaces, warm accent, thin rules, no gradients/glows. Sidebar with the new **LarpX wordmark (large metallic X with sparkles)**, section labels and line icons; a clean “Grand Theft Auto VI” home with three metric cards (FPS cap, upscaler, VRAM budget), quick settings with plain-language descriptions and segmented controls, compact runner list, a compact bottom action bar (status + TURBO + Launch), and consistent restyling for Settings, Tools, Tweaks, Runners, chat and news. The theme is brought a little closer to VODKA: dark blue-charcoal base with subtle star dust, outlined active nav item, purple Fluxer tile and compact shortcuts card. The old VODKA/Americas skins remain available in Settings → Interface.
- **New boot splash** — dark backdrop with subtle glow and star dust, the LarpX wordmark, version, thin accent progress bar with live percentage and step status; each boot stage now animates smoothly before the window fades into the launcher. New standalone logos: `media/logo-larpx.svg`, `media/logo-larpx-mark.svg`, `media/logo-larpx-dark.svg`.
- **Icons & motion pass** — titlebar (theme, sound, video, overlay, window controls), settings tabs, chat header/actions, tweaks and quick actions now use a consistent set of crisp line icons instead of emoji/glyphs. Added calm, staggered page entrance, button press feedback, runner hover, live status pulse, modal/toast transitions, overlay entrance, splash logo reveal, progress shimmer and slow star-dust drift; quick-setting changes no longer replay the page entrance animation. Hero shortcuts shortened so the home screen fits cleanly above the action bar.
- **Game overlay redesigned** — compact vertical glass panel (368×456) with the LarpX avatar (same as the exe icon): big GPU load with a live graph (average/peak/lowest), a plain-language bottleneck verdict (GPU / CPU / balanced), rows for GPU, CPU, VRAM, RAM and temperature, and a footer with GPU name, power draw and core clock. `nvidia-smi` now also reads memory utilization, power, fan and clocks (fixed temperature index). Removed the noisy neon border, tiny tiles and unused elements.

- **Optimization center (Tools → Optimization)**:
  - **Free memory** — trims working sets of safe background apps and the launcher itself, reports trimmed processes and freed RAM.
  - **Boost priority** — manually raises the game and runner processes to High priority; the same watcher now tracks the game for up to 90 seconds after launch so priority is applied even when the game process starts later.
  - **Power plans** — switch between High performance and Balanced, saves the original plan GUID to `data/power-plan-backup.txt`, and restores it with one click.
  - **Flush DNS** — clears the Windows DNS cache from the app.
  - **Undo TURBO tweaks** — restores the original registry values saved in `data/backup/turbo-backup.json`; the backup is kept if any value could not be restored.
- **Settings now actually change the game (real FPS impact)**:
  - For **VODKA**, the profile is written into the runner's real `settings.ini` (auto-detected from VODKA's data dir in `%APPDATA%` — previously it was never written there), `options.ini`, and `launcher-config.json` (`console`, `resolution`, `streamBudget`, `rt`, `vsync`; the original config is backed up once as `launcher-config.json.larpx-original`).
  - `settings.ini` receives `frame_rate`, `desired_fps`, `upscaler`, `upscaler_mode`, `frame_generation`, `frame_generator`, `reflex`, `texture_detail` and all graphics extras (`draw_scale`, `crowd_density`, `traffic_density`, shadows, GI, lighting, reflections, particles, volumetrics, water, BVH, texture quality, vehicle HD/LOD, etc.).
  - **Quick presets and Auto-tune** now set those graphics extras as well (MAX FPS: 75% draw scale, low effects, RT off; BALANCE: 85%; QUALITY: 100%), so every preset has a real effect on performance.
  - New Extra settings: render scale, pedestrian/traffic density, motion blur, DoF, vignette, heat haze, dark edges, aim vignette, and (for VODKA) Ray Tracing and V-Sync.
  - Resolution is now applied in VODKA's `launcher-config.json`; the UI explains that Larp/CNF use the in-game F10 menu.
  - TURBO applies the full speed profile including graphics extras, 10 registry tweaks, switches the power plan to High performance, turns VODKA RT off, trims memory and boosts priority; **Undo TURBO** now also restores the original VODKA RT setting and the previous power plan.
- **Honest FPS labels for tweaks**: every tweak has an `impact` mark (high/medium/low/none); the Tweaks page shows `FPS ↑↑` / `FPS ↑` badges, has a “FPS-affecting only” filter, and “Select recommended (19)” picks only safe tweaks with real FPS impact. Removed two ineffective power-plan registry tweaks (`tw106`, `tw206`).
- **Clear optimization guide** — Tools → Optimization now shows four plain-language steps (game profile → TURBO → power/memory/priority → tweaks) with shortcut buttons; the Tweaks page opens with a 3-step “How to optimize your game” card, a one-click **Select recommended (35 safe Gaming tweaks)** button, risk legend, category filter, selected counter, and a confirmation before applying “caution” tweaks. Home has a direct “How to optimize the game? 3-step guide →” link, and Quick presets explains Auto-tune.
- **Auto memory cleanup before launch** — new Settings → Behavior toggle (`auto_trim`) trims safe background working sets before starting the game.
- **Bug fixes**:
  - Fixed **launch priority for VODKA** — the `turbo` flag was ignored in the VODKA launch branch; priority is now applied for VODKA, Larp and direct launches via the delayed watcher.
  - Fixed **custom and Ember themes resetting to Vice after restart** — `state.rs` now accepts all five theme values (`vice`, `ember`, `violet`, `ice`, `custom`).
  - **TURBO rollback** is now actually available; previously `turbo-backup.json` was written but never restored.
  - TURBO now also trims safe background working sets and reports it in the toast summary.
  - **Tweak backup no longer overwritten** on repeated applies — the original registry value is preserved until a successful rollback; rollback keeps the backup file if some values failed.
  - **Tweak/setup safety** — registry name lookup no longer panics on non-ASCII names; setup file names are validated against path traversal in `setup_apply`/`setup_delete`.
  - **Close selected processes** now counts only processes that were actually terminated and never targets the launcher itself.
- Version **4.2.0**; TypeScript typecheck, i18n check and Rust tests (20 tests) pass.

## 4.1.1 — 18.12.2026

- **Extra modules fixes**:
  - Python detection no longer mistakes the Windows Store stub for a working runtime: `python --version` / `py --version` must exit successfully.
  - Running the Lua module without any plugins now returns a clear message (`No Lua plugins found. Add .lua files to data/plugins`) instead of a confusing “plugin not found: hello”.
  - Lua plugin errors are now shown as a toast, and “Run all” reports how many modules failed instead of always playing the success cue.
- **Website redesign**: new responsive homepage with a hero preview, feature cards, screenshot gallery with lightbox, live telemetry charts (days, hours, versions, platforms, runners, events), repository activity and contributors, searchable/filterable release table with expandable asset lists, FAQ, theme toggle (dark/light), share buttons and direct download links.
- Version **4.1.1**; TypeScript typecheck, i18n check and Rust tests pass.

## 4.1.0 — 18.12.2026

- **New languages and tools**: alongside Rust and TypeScript, LarpX Next now ships optional modules in **C++**, **C#**, **Go**, **Python** and **Lua 5.4**.
  - **C++ (MSVC, Win32)** — `tools/bin/larpx-probe-cpp.exe`: native Windows version, CPU count, RAM, page size, drives, process count and uptime probe.
  - **C# (.NET Framework)** — `tools/bin/larpx-probe-cs.exe`: managed runtime, process working set, threads, OS/CPU and drives probe.
  - **Go** — `tools/bin/larpx-probe-go.exe`: Go runtime, drives, file metadata, directory scan and SHA-256 integrity mode.
  - **Python** — `tools/python/larpx_doctor.py`: Python runtime, drives, environment and `--check <file>`/`--pretty` diagnostics.
  - **Lua 5.4 (mlua, vendored)** — Lua plugin host in Rust; plugins live in `data/plugins/*.lua` and can return JSON-friendly tables.
- **Tools → Extra modules**: new panel lists every module, shows availability, runs a single module or all of them, and runs Lua plugins; JSON output is shown in the card.
- New Rust commands: `extra_status`, `extra_run`, `extra_plugins`, `extra_run_plugin`; Rust test suite extended with Lua table/array conversion (17 tests).
- `scripts/release.ps1` now bundles `tools/` and `data/plugins/` into the Windows archive; `bump-version.mjs` updates both version fields in `packages.yml`.

## 4.0.1 — 18.12.2026

- **Play time fix**: if the launcher or game was closed unexpectedly, the stale session is now closed on the next start — play time is no longer inflated by offline hours.
- **Americas theme fixes**: added the missing **Larpcity (Community)** runner card on the Launch page so all six runner cards are always shown; runner selection is also safe if the list is empty.
- **Backend cleanup**: removed an unused HTTP client from the telemetry summary and cleaned up Rust dead-code warnings (`profile_for_ui`, `publish_raw`, `AppState::log`).
- Version **4.0.1**; TypeScript typecheck, i18n check and Rust tests pass.

## 4.0.0 — 17.12.2026

- **VODKA-style design switch**: Settings → Interface → Interface design → **VODKA**. The whole launcher switches to the VODKA launcher look (pure black, big bold titles, narrow icon rail with Fluxer / GitHub / version tiles, flat settings rows with white segmented controls, big white split Play button) while keeping the **LarpX** name and all LarpX features.
- VODKA skin home screen ("Play"): huge title, GPU/VRAM line, status dots (game folder, components, shaders, PC recommendations), GRAPHICS section with Profile (Performance / Balanced / Quality), Console profile (Series S / X), Resolution, Upscaler + mode, texture quality, frame generation + Reflex, frame limit, port selection and runner pills; update banner appears when a new version is available.
- New `skin` setting in `ui.json` (`larpx` / `vodka`), saved on the backend; the default LarpX design is untouched and switches back instantly from the same button.
- **VODKA-style "by sunsetcomp"** caption under the LARPX wordmark, VODKA-style UE «Play» screen (Profile / Console profile / Resolution / Upscaler-TAAU / Textures / Frame generation / Reflex / Frame rate / Port rows + PC recommendations card) and matching settings layout.
- Micro-fixes: profile save no longer resets budget when the budget slider is not on screen; GPU/VRAM is loaded before the first paint so the GPU line is filled immediately.
- VODKA skin: AI chat is now monochrome and readable — dark assistant bubbles, white user bubbles with black text, monochrome AI avatar, dark input/chips/send button, no white-on-white; chat auto-scrolls after new messages.
- **Americas Launcher theme**: third design in Settings → Interface → Interface design → **Americas**. Southern-style dark UI: 260px sidebar with LarpX Launcher logo/version, Home, Play (Launch → Larp Based / Darner), Library (Save, Mods, Runtime, Game), More (Release Notes, Port Status, Settings, Support the project), Extra (Tools, Tweaks, AI Chat, General Chat, Statistics, Logs), bottom GitHub/Fluxer/power; home with video hero, Quick Play, Start setup, Recommended Runners (NVIDIA/AMD chips), Play time and Planned / Future Updates cards; Launch page with runner cards (Vodka, Larpcity (Community), Original CNF, Larp-AMD, Gimzzy, MiniXS), runner details, Install Source, Already have it?, warning and command box (help, launch, settings, update, runtime, home, clear).
- Play time tracking (minutes + last played date) and Americas window title bar with current page; Desktop\launcher\LarpXNext.exe updated.
## 3.9.0 — 17.12.2026

- **Product telemetry**: anonymous installs and unique devices, **DAU / WAU / MAU**, peak online per hour, launcher opens, local activity by days, version and platform breakdown, runner usage and product events. Aggregates live in a daily store (`textdb.online`, `larpx_telemetry_v1_<day>`) and in retained MQTT topics under `larpx/stats/*`; the backend (`telemetry.rs`) computes the summary in parallel (up to 10 workers).
- **Statistics page is now public** for every user and shows a new product-telemetry dashboard (KPI tiles, daily activity bars, hourly heartbeat chart, versions / platforms / events / runners) on top of the familiar GitHub download and repo counters.
- **Telemetry opt-out**: Settings → Interface → "Send anonymous statistics (version, OS, runner)". Only a random equipment tag and aggregates are sent — no paths, nicknames or personal data.
- **Install diagnostics** in Tools: checks `data/` files (ui.json, tweaks.json, lang, presets, saves, logs), active runner, game folder, Windows build and copies a JSON report to the clipboard with one click (`self_diagnostics`, `crash_summary`).
- **Auto-tune settings** in Settings → Quick presets: picks Speed / Balance / Quality from the detected GPU VRAM and RAM and applies it in one click.
- **Site improvements**: the GitHub Pages site now has a "Launcher users" panel fed from the same anonymous aggregates (stats.json is enriched by `update-stats.mjs`); deployments also trigger on new releases.
- **Fixes & infrastructure**:
  - VODKA launches are now counted in the launch/session counters (previously only larpcity and direct launches were counted).
  - Unified network layer: AI chat, AnyModel and feedback now use `net::client` (forced IPv4), fixing timeouts for providers with broken IPv6.
  - MQTT client reworked: queued publishing, ping keepalive, reconnects, and consolidated transport for chat, presence and telemetry; fixed self-presence pings (presence is refreshed every 15 s so users are counted online correctly).
  - `windows_version()` reports Windows 11 correctly (build parsed from the third version segment).
  - `quick_metrics` command for lightweight CPU/RAM sampling; `bump-version.mjs` now updates Cargo.lock and packages.yml too; CI extended with concurrency, cache, Node syntax checks, clippy; workflows `pages.yml` and `packages.yml` added to the repository.
  - 14 Rust unit tests (telemetry aggregation, date formatting, tag validation, MQTT topic checks, update URLs, users storage, network helpers).
## 3.8.0 — 17.12.2026

- **New interface inspired by Americas Launcher**: sidebar split into **Play / Library / Community** sections; the home page now has a runner rail on the left and a large hero card of the active runner (status, settings pills, launch/TURBO/overlay buttons) with the log and links underneath.
- **Settings redesigned** with a left section menu: Game profile, Quick presets, Interface, Folders, Extra settings — one panel at a time.
- **Window size** is now 1120×640 by default (minimum 980×560), so the launcher fits comfortably on any screen.
- **Fixed duplicate VODKA port**: copies like `vodka-win64 (2)` are no longer listed twice.
- **Port avatars**: larpcity, CNF Larp, VODKA, Pivo and generic SVG avatars are shown in the runner rail and on the Runners page.
- **GTA 6 trailer background**: the video background is back, stretched full-screen behind the whole launcher (faststart MP4 so playback starts reliably in WebView2).
- Compact sidebar (Fluxer + GitHub in one row) and a new 3.8.0 entry in the news feed.

## 3.7.0 — 17.12.2026

- **English is now the default interface language for everyone** (including existing installs — the language is switched to English once on update; you can still pick RU / DE / ES in Settings at any time).
- **Improved English translation**: polished wording across the whole interface (78 updated strings) and localized the remaining hardcoded chat buttons and tooltips.
- **General chat improvements**: more reliable chat actions, visible confirmations (toasts) and a slightly refreshed chat admin panel.
- Smaller fixes and wording consistency in the general chat and splash screen.

## 3.6.6 — 16.12.2026

- General chat: added motivation to post — XP and levels, daily streak, daily bonus for the first message, daily quests, question of the day, achievements, chat leaderboard and a level chip next to the nickname.
- Fixed launcher statistics: the unique users counter is filled again via MQTT and no longer resets because of an external storage error.
- Local statistics: the game sessions counter now shows a real value instead of a dash.
- The Telegram button has been replaced with **Fluxer** linking to https://fluxer.gg/lwgea7Sl; the startup popup also invites users to Fluxer.
- For the English language, the flag of England is now replaced with the United Kingdom flag (Union Jack).
- README: added the Fluxer link, a request to star the repository on GitHub, and an English interface screenshot `screenshot-en.png`.

## 3.6.5 — 16.12.2026

- New **LX** brand logo: application icon, loading splash, window header and launcher sidebar.
- Updated the monitoring website logo and favicon.
- Carefully rewritten changelog and fixed its encoding.
- Release sources now include the correct `owner_pc_hash` placeholder.

## 3.6.4 — 16.12.2026

- Fixed visibility of the Statistics tab: accessible to the owner only (via chat code or PC binding).

## 3.6.3 — 16.12.2026

- Fixed the MQTT CONNACK — general chat shows online users again.
- Owner statistics by PC and a reliable local chat cache.

## 3.6.2 — 16.12.2026

- Internal member badges for the team; public release notes remain neutral.

## 3.6.1 — 16.12.2026

- Fixed the in-app updater: fallback download link, safe archive extraction, reliable restart.

## 3.6.0 — 16.12.2026

- Anti-flood in the general chat: rate limits and protection against duplicate and spam messages.

## 3.5.0 — 16.12.2026

- General chat moved to MQTT: messages, online users, “typing…” and reactions in real time.
- Unique users and statistics on the server.

## 3.4.1 — 16.12.2026

- The Statistics tab is visible to the owner only.

## 3.4.0 — 16.12.2026

- Unique users counter and internal statistics.

## 3.3.0 — 16.12.2026

- Modular architecture: `net.rs`, `community.rs`, `update.rs`, `aiConfig.ts`, CI, scripts and documentation.

## 3.2.2 — 16.12.2026

- Messenger-style chat: bubbles, reactions, replies, avatars.

## 3.2.1 — 16.12.2026

- Removed the “Ask AI about FPS” button; the general chat has been renamed to “General chat”.

## 3.2.0 — 16.12.2026

- Claude Haiku 5.5 and token saving; anti-spam and off-topic filter in AI chat; 14 quick questions.
- General chat: reactions, replies, online users, “typing…”, moderation.
- News feed; in-app updates.

## 3.1.2 — 16.12.2026

- Free and low-cost AI models, paid message limit, provider selection.

## 3.1.1 — 16.12.2026

- AnyModel instead of Ollama and GigaChat, new website link, IPv4 connections.

## 3.1.0 — 16.12.2026

- Fully rewritten launcher in Rust + Tauri 2 + TypeScript (Vite, WebView2).
- Built-in AI chat with PC diagnostics, in-game overlay, loading splash, notifications.
- Settings, disks, game and runner discovery, 341 tweaks, presets, dark themes.
- Auto-updates, news feed, logs and statistics.

