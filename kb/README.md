# kb — the project's knowledge base

Markdown cards in git (`kb/<type>/<id>.md`) are the only source of truth. `tools/kb.py` (one file, standard Python 3 only) builds sqlite/FTS5 from them (`kb/.kb.sqlite`, not in git) and checks the cross-linking. There is no site (TK-1019): agents read through the commands below. Moving to another repository — [PORTING.md](PORTING.md).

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
amends: []             # ids of the cards this one replaces only in part (the old card stands, status unchanged; TK-1064)
---
The body is Markdown. A link to a card in the text: [[P-42]]; to a file: [[docs/ARCHITECTURE.md]].
```

A new card from a template (`kb/_templates/<type>.md`): `python tools/kb.py new task TK-630 "title"`.

## Commands

| command | what it does |
|---|---|
| `new <type> <id> "<title>"` | creates a card from the template |
| `build` | rebuilds `kb/.kb.sqlite` (find / show / list do it themselves if the cards are newer) |
| `find "<query>" [--all]` | full-text search (prefixes, case, ё = е); archived cards are hidden, `--all` shows them |
| `show [--all] <id>` | the card + the links from it and to it; an archived card prints its reason and needs `--all`, backlinks from the archive are counted |
| `list [--type T] [--status S] [--link ID] [--all]` | a list (archive hidden unless `--all`); `--link` — those linked with the id in either direction |
| `check` | broken links, orphans, duplicate ids, wrong front matter, `superseded` without a replacement; exit code 1 on errors |
| `precommit [--changed]` · `install-hook` | `check` only if `kb/` got into the commit · installing the git hook |

## Rules for threads

1. **A result = a card.** The outcome of work is a card in `kb/` (`task`, `decision`, `runbook`, `rule`…), not a new «dump» file: the report and its data go beside the task card (`kb/task/TK-NNN/`); `docs/findings/` is frozen and takes no new files (TK-1007). What was learned about an idea is settled by vessel in the hypothesis bank (`chron.py hyp set --vessel`, В-312), not in a new `finding` card (task card + Chronicle instead); the 3 old `finding` cards stay readable.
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
4. Replaces fully: the new one has `supersedes: [В-M]`, В-M gets `status: superseded`. Replaces «in part …» — a caveat in «Supersedes», the old card gets a line «Partially superseded by В-N», the status does not change. A new or changed decision card carries both `supersedes:` and `amends:` (an empty list is a valid answer; `kb.py check` / `precommit`, error `decision-fields`); `kb.py relations` is only a report of replacements named in prose and not declared (no gate, exit code 0).
5. `python tools/kb.py check` → commit. The owner's words in an old card are edited only for a typo; a change of decision — a new card.
6. **Home (TK-1017 rework).** Rules live in files, not in the owner's memory. Every decision card dated from `home_from` (`kb.toml`, 2026-12-12) carries `home: none` or `home: <path>[:<anchor>]` — the operative file that enforces it (hook, agent file, skill, RULEBOOK, AGENTS.md); `kb.py new decision` writes `home: ?` and `check` fails until it is filled. `check` verifies the path exists and the file mentions the card id (and the anchor). Reverse check: a rule home (`AGENTS.md`, `.claude/agents/*.md`, `.claude/skills/**/*.md`, `docs/research/RULEBOOK.md`, `.claude/hooks/*.py`) citing a replaced decision card = error `home-stale`.
7. `kb.py precommit` blocks a task card set to done when its shape breaks a rule: a `Development|Next|Дальше` heading; a «no» needs `Not checked`; a «yes» needs `Trials: N` + `Unseen:`; median with trades; a run card needs `without top 3`, `Data:`, ≥ 3 monthly rows, `Robustness`, `deposit`. `Metrics: n/a — reason` exempts a card with no run.
- Protocols — a card `P-NN` for each `docs/research/P-<NN>-*.md` ([[research-protocols]]); tasks — `TK-NNN`; machines and pages — `machine` / `runbook`.

## The Chronicle (TK-646)

Conclusions, the journal, the registry of experiments and the texts of protocols are **not cards and not md, but a DB on srv** (`/data/chron/chron.sqlite`): `python tools/chron.py add` (a new verdict / step), `chron.py psec add` (a protocol section; `--prereg` — before the run, immutable), `find` / `show` / `links` / `check`. the kb cards are the Chronicle's linked index (`python tools/chron.py sync-kb` after new cards, otherwise `chron.py check` does not know them), the links from entries to cards (`TK-NNN`, `В-NNN`, `P-NN`…) are checked by `chron.py check`. A task card still holds «State» and «Next»; a conclusion is a Chronicle entry with a link to the card. The procedure — [[docs/research/CHRONICLE.md]].

## Tests and settings

- Tests: `python tools/tests/test_kb.py`.
- Settings (types, statuses, strictness of the orphan check) — `kb/kb.toml`; the old human site (TK-629, TK-1018) is archived: [docs/archive/kb-page-8091-site-2026-12-12.md](../docs/archive/kb-page-8091-site-2026-12-12.md).
- **Archive (TK-1018 v2): a flag computed on every index build (`archive_map`); the files do not move, every link stays alive.** `find` / `show` / `list` hide archived cards, `--all` shows them with the reason. A decision is archived when superseded, dropped, or marked `kind: one-off` (an order already executed) and not named in any `[view] cited_in` file (named = stays); a task stays only when open / running, linked from a `[view] base_chain` card, or listed in `[keep]` (the latest card of a live line); a protocol stays when running or linked from the base chain / an open task; runbooks, rules, findings — the explicit list `[archive]` of `kb/kb.toml`. The `topic:` lines in decision cards (the old main-page grouping) are unused.
