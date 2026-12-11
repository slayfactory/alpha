# kb — the project's knowledge base

Markdown cards in git (`kb/<type>/<id>.md`) are the only source of truth. `tools/kb.py` (one file, standard Python 3 only) builds sqlite/FTS5 from them (`kb/.kb.sqlite`, not in git), checks the cross-linking and builds the site: http://5.231.25.224:8091/ (cards, search, filters type/status/task, backlinks, graph). Moving to another repository — [PORTING.md](PORTING.md).

## A card

```markdown
---
id: TK-625              # = the file name; letters, digits, «.», «-», «_»
type: task              # decision | task | finding | protocol | runbook | rule | machine  (= the directory)
status: done            # open | running | done | dropped | superseded
title: "A short title"
date: 2026-11-20
links: [P-42, docs/ARCHITECTURE.md]   # cards by id, repository files by path
supersedes: []          # ids of the cards this one replaces
---
The body is Markdown. A link to a card in the text: [[P-42]]; to a file: [[docs/ARCHITECTURE.md]].
```

A new card from a template (`kb/_templates/<type>.md`): `python tools/kb.py new task TK-630 "title"`.

## Commands

| command | what it does |
|---|---|
| `new <type> <id> "<title>"` | creates a card from the template |
| `build` | rebuilds `kb/.kb.sqlite` (find / show / list do it themselves if the cards are newer) |
| `find "<query>"` | full-text search (prefixes, case, ё = е) |
| `show <id>` | the card + the links from it and to it |
| `list [--type T] [--status S] [--link ID]` | a list; `--link` — those linked with the id in either direction |
| `check` | broken links, orphans, duplicate ids, wrong front matter, `superseded` without a replacement; exit code 1 on errors |
| `site <directory>` · `serve` | a static site with no external dependencies · a local server (`--port 8095`) |
| `precommit [--changed]` · `install-hook` | `check` only if `kb/` got into the commit · installing the git hook |

## Rules for threads

1. **A result = a card.** The outcome of work is a card in `kb/` (`finding`, `decision`, `runbook`, `rule`…), not a new «dump» file: the report and its data go beside the task card (`kb/task/TK-NNN/`); `docs/findings/` is frozen and takes no new files (TK-1007).
2. **The status and «Next» live in the task card** (`kb/task/TK-NNN.md`, sections «State» and «Next»); we do not create new `handoff-vN`.
3. Every card links to at least one other; `docs/**` files — by path, numbers — with a source (`[[docs/…]]`).
4. **`python tools/kb.py check` before a commit.** The git pre-commit hook (`python tools/kb.py install-hook`, TK-1005) runs it by itself if `kb/` is in the commit; red — the commit does not pass.
5. A replaced card — `status: superseded`, and the replacing one lists it in `supersedes:`. There is no need to delete cards.

## Decisions and protocols (TK-632)

- The owner's decisions are `decision` cards in `kb/decision/`, **the only registry** (since 20.11.2026): **В-N** (formerly `.claude/decisions.md`, [[decisions-registry]]) and **S-N** (formerly `docs/plan/SETTLED.md`, [[settled-registry]]); the files themselves are frozen in `docs/archive/` (the pointer stubs at the old paths were removed on 10.12.2026, TK-982). In briefs and code «SETTLED В-NNN» = the card `S-NNN`, «В-NNN» = the card `В-NNN` (the Cyrillic «В»); the numbers of the two registries overlap, the ids do not. To find: `python tools/kb.py find "<words>"`, `python tools/kb.py show В-NNN`.
- The importer `tools/kb_import_decisions.py` is one-off (it reads the frozen registries from `docs/archive/`); over existing cards it writes only with `--force` and wipes their edits — do not run.

### How to record a decision

1. The next number: `python tools/kb.py list --type decision | awk '{print $1}' | grep '^В-' | sort -t- -k2 -n | tail -1` → +1 (now **В-162**). The number with the Cyrillic «В», id = the file name.
2. `python tools/kb.py new decision В-162 "В-162 — the essence in one line"` → `kb/decision/В-162.md` from the template `kb/_templates/decision.md`. In the header: `status: done`, `date:` — the day of the decision, `links:` — at least one card (a task, a protocol, a neighboring decision; files — by path).
3. The body: «Owner's words» — a quote verbatim, in Russian, not a retelling; «Summary» — what was decided; «Supersedes» — `—` or numbers. Do not attribute consent the owner did not give.
4. Replaces fully: the new one has `supersedes: [В-M]`, В-M gets `status: superseded`. Replaces «in part …» — a caveat in «Supersedes», the old card gets a line «Partially superseded by В-N», the status does not change.
5. `python tools/kb.py check` → commit. The owner's words in an old card are edited only for a typo; a change of decision — a new card.
6. **Memory (TK-1017).** The owner's memory digest (`~/.claude/projects/<repo>/memory/*.md`, outside git; skipped when absent, `KB_MEMORY_DIR` overrides) tags every line with the cards it rests on. A new card that changes an old rule lists it in `links:` / `supersedes:`; `kb.py check` then names the memory line to update (`memory MEMORY.md:N cites В-X, replaced by В-Y`, error; a newer linking card = warning), and the commit does not pass until the line is updated.
7. Every decision card dated from `memory_from` (`kb.toml`, 2026-12-12) carries `memory: none` or `memory: MEMORY.md:<line>` (the line updated in the same change); `kb.py new decision` writes `memory: ?`, `check` fails until it is filled.
- Protocols — a card `P-NN` for each `docs/research/P-<NN>-*.md` ([[research-protocols]]); tasks — `TK-NNN`; machines and pages — `machine` / `runbook`.

## The Chronicle (TK-646)

Conclusions, the journal, the registry of experiments and the texts of protocols are **not cards and not md, but a DB on srv** (`/data/chron/chron.sqlite`): `python tools/chron.py add` (a new verdict / step), `chron.py psec add` (a protocol section; `--prereg` — before the run, immutable), `find` / `show` / `links` / `check`. The site is the same :8091, the section http://5.231.25.224:8091/chron/; the kb cards are the Chronicle's linked index (`chron.py sync-kb`, done by `tools/kb_deploy.sh`), the links from entries to cards (`TK-NNN`, `В-NNN`, `P-NN`…) are checked by `chron.py check`. A task card still holds «State» and «Next»; a conclusion is a Chronicle entry with a link to the card. The procedure — [[docs/research/CHRONICLE.md]].

## Publishing and tests

- The site on srv: `bash tools/kb_deploy.sh` (unit `kb-page`, port 8091, directory `/data/pages/kb`; how the pages are built — `kb/runbook/srv-pages.md`).
- Tests: `python tools/tests/test_kb.py`.
- Settings (types, statuses, the site title, strictness of the orphan check) — `kb/kb.toml`. Sections `[site]` (main page base and its chain), `[keep]` (tasks kept in the working view) and `[archive]` (explicit archive list) — how the site decides what is archived: `kb/runbook/page-8091-kb.md`. A decision in force carries `topic: strategy|money|method|process|infra|paused` (main page grouping). An order already executed carries `kind: one-off` (archived).
