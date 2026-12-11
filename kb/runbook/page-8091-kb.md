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
- Main page (`index.html`): «База стратегии» (card `[site] base` = the current accepted line; its numbers are read at build time from the Chronicle entry `base_entry` via `tools/chron.py show`, never typed or recomputed, and the block says so when the Chronicle is unreachable; `base_chain` = the steps in order), «Сейчас в работе» (open / running tasks with their `## Next` / `## Дальше` section), «Решения в силе» by the decision's `topic:` field (`strategy|money|method|process|infra|paused`; `kb.py check` warns when a decision in force has none).
- Archive = a flag computed at build time (`archive_map`), files do not move, every link stays alive. Default view `cards.html` hides it, `archive.html` shows it with the reason. Rules (v2): a decision is archived when superseded, dropped, or marked `kind: one-off` (an order already executed; the list came from `kb/task/TK-1008/decisions-in-force-2026-12-11.md` section 3, then every body was read in TK-1018 v3) and not named in any `[site] cited_in` file or the memory digest (named = stays); a task stays only when open / running, linked from a `base_chain` card, or listed in `[keep]` (the latest card of a live line); a protocol stays when running or linked from the base chain / an open task; runbooks, rules, findings — the list `[archive]` of `kb/kb.toml`. «Граф» and «Карта признаков» are off the menu (no agent file uses them) and listed on the archive page.
