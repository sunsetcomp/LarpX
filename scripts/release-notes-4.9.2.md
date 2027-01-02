<div align="center">

<img src="https://raw.githubusercontent.com/sunsetcomp/LarpX/main/release-banner-477.png" alt="LarpX Next" width="100%" />

<h2 align="center">LarpX Next 4.9.2 — PS5 Pro fixes</h2>

[![в¬‡пёЏ DOWNLOAD Windows x64](https://img.shields.io/badge/%E2%AC%87%EF%B8%8F%20DOWNLOAD-Windows%20x64-f97316?style=for-the-badge&logo=windows&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/releases/download/v4.9.2/LarpXNext-4.9.2-win64.zip)
[![рџ“¦ SOURCE CODE](https://img.shields.io/badge/%F0%9F%93%A6%20SOURCE-CODE-3b82f6?style=for-the-badge&logo=github&logoColor=white&labelColor=1e3a8a)](https://github.com/sunsetcomp/LarpX/releases/download/v4.9.2/LarpXNext-Source-4.9.2.zip)
[![рџ”ђ SHA256 CHECKSUMS](https://img.shields.io/badge/%F0%9F%94%90%20SHA256-CHECKSUMS-22c55e?style=for-the-badge&logo=shield&logoColor=white&labelColor=166534)](https://github.com/sunsetcomp/LarpX/releases/download/v4.9.2/SHA256SUMS.txt)
[![рџ—‚пёЏ ALL RELEASES](https://img.shields.io/badge/%F0%9F%97%82%EF%B8%8F%20ALL-RELEASES-64748b?style=for-the-badge&logo=bookstack&logoColor=white&labelColor=334155)](https://github.com/sunsetcomp/LarpX/releases)

[![рџ’њ FLUXER SUBSCRIBE & JOIN](https://img.shields.io/badge/%F0%9F%92%9C%20FLUXER-SUBSCRIBE%20%26%20JOIN-5865F2?style=for-the-badge&logoColor=white&labelColor=3b3fb6)](https://fluxer.gg/lwgea7Sl)
[![рџЊђ WEBSITE OPEN](https://img.shields.io/badge/%F0%9F%8C%90%20WEBSITE-OPEN-ec4899?style=for-the-badge&logo=chrome&logoColor=white&labelColor=7c3aed)](https://sunsetcomp.github.io/LarpX/)
[![в­ђ STAR LarpX](https://img.shields.io/badge/%E2%AD%90%20STAR-LarpX-facc15?style=for-the-badge&logo=github&logoColor=white&labelColor=7c3aed)](https://github.com/sunsetcomp/LarpX/stargazers)

</div>

---

### 4.9.2 — Серверы AmericasM (вклад Dom-in)

Огромное спасибо [Dom-in](https://github.com/Dom-in) за вклад в проект — страницу «Серверы» с мультиплеером AmericasM (PR #1005).

**Что добавлено**
- Новая вкладка **«Серверы»** в верхнем меню (в дизайне Americas — пункт в разделе Play).
- Список публичных серверов AmericasM: число игроков, теги, описание, пометки «Вайтлист» и «Заполнен», поиск. Тексты на RU/EN/UK/DE/ES.
- Кнопка **«Играть»** открывает установленный AmericasM по ссылке `americasm://connect/<id>`; если AmericasM не установлен, кнопка открывает его страницу загрузки в браузере. LarpX ничего не скачивает и не содержит.
- Пока игра запущена из LarpX, вход на сервер не начинается.
- Один новый запрос через `net::client` к `https://americasm.tech/v1/directory` — при открытии страницы (не чаще раза в минуту) или по кнопке «Обновить».
- Названия и описания серверов очищаются от управляющих символов и выводятся только текстом.

**Проверки**
- `npm run build`, `npm test` (13 тестов), `node scripts/check-i18n.mjs` (377 ключей), `cargo test --release` (33 теста) — всё проходит.

### Downloads

- **LarpXNext-4.9.2-win64.zip** — готовый к запуску лаунчер (распакуйте и запустите `LarpXNext.exe`).
- **LarpXNext-Source-4.9.2.zip** — исходный код.
- **SHA256SUMS.txt** — контрольные суммы обоих архивов и исполняемого файла.

**Обновление с 4.9.1** — распакуйте новый билд поверх старой папки или замените `LarpXNext.exe`; папка `data/` с настройками, профилями, твиками, черновиком профиля и кэшем чата сохранится.
