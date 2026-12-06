---
id: storage-box
type: machine
status: running
title: "Storage Box u677479@u677479.your-storagebox.de:23 — холодное хранилище сырья"
date: 2026-11-20
links: [srv, srv-offload, TK-900, AGENTS.md, docs/archive/findings/srv-offload-2026-11-18.md]
supersedes: []
---
## Что это

`u677479@u677479.your-storagebox.de`, порт 23, вход по ключу. Урезанный набор команд: `ls`, `du`, `df`, `rsync`, `sftp`.

## Что лежит

- `alpha/collect/<биржа>/` — **empty since 06.12 (TK-895, owner: collector data of all exchanges and of Binance deleted; upload timers disabled)** — [[srv-offload]].
- **Binance public raw deleted 06.12 (TK-900, В-258):** `alpha/aggtrades/binance`, `alpha/klines/binance` (only own top-level json/csv left), `offload-srv-2026-11-23/*/{aggtrades,klines,klines-csv}` (only logs + zipstub manifests left), `offload-srv-2026-11-22/{p42-book/zip, p42-holdout/{aggtrades,klines}, p42v2/src12, tk594/aug/klines, tk592/klines}`; box 38 % → 10 % — [[TK-900]].
- `/home/offload-srv-2026-11-18/<каталог>` — холодные каталоги `/data/<имя>`, снятые с [[srv]] 18.11; манифест — [[docs/archive/findings/srv-offload-2026-11-18.md]].
- Датасеты на srv и боксе удалять по слову владельца ([[В-131]], [[В-132]]); без слова — не удалять (`preferences.md` п. 3).
