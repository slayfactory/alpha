---
id: srv-pages
type: runbook
status: running
title: "Страницы на srv: каталог /data/pages/<имя>, юнит <имя>-page, порт"
date: 2026-11-20
links: [srv, TK-629, tools/p42/ml_page_update.sh, page-8088-health, page-8090-ml, docs/archive/kb-page-8091-site-2026-12-12.md]
supersedes: []
---

Каждая страница — статический каталог `/data/pages/<имя>`, раздаётся `python3 -m http.server <порт> --directory <каталог>` как transient-юнит `systemd-run` с `Restart=always` (образец — `ml-page-8090`).

| порт | юнит | каталог | что |
|---|---|---|---|
| 8088 | — | — | здоровье коллекторов |
| 8090 | `ml-page-8090` | `/data/pages/ml` | П-42, обновление — [[tools/p42/ml_page_update.sh]] |

## База знаний (было :8091, `kb-page`)

Снято 12.12.2026 (TK-1019): сайт базы знаний и летописи не нужен агентам. Юнит `kb-page` остановлен, строка убрана из `/root/alpha-restore.sh` (при перезагрузке не поднимется); каталог `/data/pages/kb` (21 МБ) не удалён. Читать карточки — `python tools/kb.py find / show / list`, летопись — `python tools/chron.py`; старый runbook — [[docs/archive/kb-page-8091-site-2026-12-12.md]]; машина — [[srv]].
