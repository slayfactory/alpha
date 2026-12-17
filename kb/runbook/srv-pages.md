---
id: srv-pages
type: runbook
status: running
title: "Страницы на srv: каталог /data/pages/<имя>, юнит <имя>-page, порт"
date: 2026-11-20
links: [srv, TK-629, tools/p42/ml_page_update.sh, tools/p42/tk1125/wick_page_update.sh, page-8088-health, page-8090-ml, docs/archive/kb-page-8091-site-2026-12-12.md]
supersedes: []
---

Каждая страница — статический каталог `/data/pages/<имя>`, раздаётся `python3 -m http.server <порт> --directory <каталог>` как transient-юнит `systemd-run` с `Restart=always` (образец — `ml-page-8090`).

| порт | юнит | каталог | что |
|---|---|---|---|
| 8088 | — | — | здоровье коллекторов |
| 8090 | `ml-page-8090` | `/data/pages/ml` | П-42, обновление — [[tools/p42/ml_page_update.sh]] |
| 8090 `/wick/` | `ml-page-8090` (same unit) | `/data/pages/ml/wick` | TK-1125: every trade of the wick base on interactive charts, update — [[tools/p42/tk1125/wick_page_update.sh]] |

## База знаний (было :8091, `kb-page`)

Снято 12.12.2026 (TK-1019): сайт базы знаний и летописи не нужен агентам. Юнит `kb-page` остановлен, строка убрана из `/root/alpha-restore.sh` (при перезагрузке не поднимется); каталог `/data/pages/kb` (21 МБ) не удалён. Читать карточки — `python tools/kb.py find / show / list`, летопись — `python tools/chron.py`; старый runbook — [[docs/archive/kb-page-8091-site-2026-12-12.md]]; машина — [[srv]].

## The wick section `/wick/` on :8090 (TK-1125)

Static files in `/data/pages/ml/wick/` (served by the same unit, no restart needed): `index.html`, `app.js`, `style.css`, `vendor/` (uPlot 1.6.31, MIT, no CDN), `data/`. The link «Шпили · сделки» is in the top bar of `index.html` (the template `tools/p42/tk593_template.html` has it, `tools/p42/tk1125/wick_link_patch.py` puts it into the live file without a rebuild).
Navigation coin → episode → trade; filters: coin, exit kind, winners / losers, «was in plus then closed in minus», «only at the wick», wick class A / B / C; months 14.10 – 13.11 and 14.09 – 13.10.2026 (GMT+4), seen data only.
Data: `bash tools/p42/tk1125/wick_page_update.sh` (export on srv under `systemd-run`, Nice=19, `tools/p42/tk1125/wick_page_export.py`: `data/ep/<coin>_<start>.bin.gz` per armed episode — a series per second, the kernel centre and sigma, the ladder, the wicks —, `data/<layer>/index.json` with every trade, `data/layers.json`).
Another exit set (a later trailing-stop result) = a second layer: `bash tools/p42/tk1125/wick_page_update.sh --layer trail --fills-local <csv with the columns of casebook-fills.csv> --title "..."`; the page shows the layer switch when there is more than one layer. The page alone: `--page-only`. The browser check runs on Sofia only (`tools/p42/tk1125/wick_test/page_check.js`, `precheck.py`).
