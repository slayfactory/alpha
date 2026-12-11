---
id: page-8091-kb
type: runbook
status: running
title: "База знаний http://5.231.25.224:8091/ (юнит kb-page)"
date: 2026-11-20
links: [srv, srv-pages, TK-629, tools/kb_deploy.sh, kb/README.md]
supersedes: []
---
Статический сайт из карточек `kb/` (поиск, фильтры тип / статус / задача, обратные ссылки, граф): каталог `/data/pages/kb`, `python3 -m http.server 8091` как `kb-page` на [[srv]] ([[srv-pages]]).

- Обновление: `bash tools/kb_deploy.sh` ([[tools/kb_deploy.sh]]) — `kb check`, сборка `python tools/kb.py site`, заливка, юнит создаётся при первом запуске.
- Тесты: `python tools/tests/test_kb.py`; правила карточек — [[kb/README.md]]; создана в [[TK-629]].

## Menu, main page, archive (TK-1018)

- Menu (`site_nav` in `tools/kb.py`, shared with the Chronicle pages of `chron_site.py`): Главная · Карточки · Летопись · Для агентов ▾ (Протоколы, Гипотезы, Числа) · Архив. Dark theme only (В-193). A menu change reaches `/chron/` pages only through `bash tools/chron_deploy.sh` (it ships `kb.py` and `chron_site.py`); `kb_deploy.sh` alone updates the static pages.
- Main page (`index.html`): «База стратегии» (card `[site] base`, the line with `base_numbers` shown as written, never recomputed), «Сейчас в работе» (open / running tasks with their `## Next` / `## Дальше` section), «Решения в силе» by the decision's `topic:` field (`strategy|money|method|process|infra|paused`; `kb.py check` warns when a decision in force has none).
- Archive = a flag computed at build time (`archive_map`), files do not move, every link stays alive. Default view `cards.html` hides it, `archive.html` shows it with the reason. Rules: a decision is archived when superseded or dropped; a task stays when open / running, when the base or an open task links it, when an in-force decision cites it, or when it is dated within `[site] recent_days` of the newest task; a protocol stays when running or linked from the base / an open task; runbooks, rules, findings — the list `[archive]` of `kb/kb.toml`. «Граф» and «Карта признаков» are off the menu (no agent file uses them) and listed on the archive page.
