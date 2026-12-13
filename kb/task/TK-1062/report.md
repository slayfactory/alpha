# TK-1062 — memory audit (read-only), 14.12.2026

Owner words (14.12): «все что у нас есть связанное с памятью работает хорошо? не костыли? новая память появляется и старая не устаревает?» · «прогрессивная память - … я назвал управление памятью в проекте прогрессивной» · «ну вот кажется чем то прогрессивным я называл 3 [the kb cards layer] но судя по всему надо делать анализ заново».
All numbers: измерено (one Python pass over `kb/**` front matter + body, one `git log --name-status` pass over `kb docs/plan .claude AGENTS.md tools/portable-workflow`, `chron.py hyp list --json` on srv). Today = 14.12.2026, weeks start Monday. Scripts were in the scratchpad, not in the branch (one-off).

## Headline

1. Rule-home coverage: 94 of 505 decisions (19 %) are cited from AGENTS.md / hooks / agent files / skills / RULEBOOK / CRITICAL-THINKING / portable-workflow; with `preferences.md` 104 (21 %). Last 30 days: 60 of 121 (50 %), 65 with preferences; last 7 days: 36 of 48 (75 %).
2. Supersession is declared for 12 of 60 replace / amend relations written in prose (20 %); 45 undeclared relations point onto 37 older cards that stay `done` with no pointer; 12 cards say «Partially superseded by …» in text (all `done`); `kb.py check` = 0 errors, 0 warnings on 986 cards.
3. The `finding` layer is dead (3 cards, all dated 20–21.11, 0 since) and the «State» section is in 54 % of task cards, 45 % in the last two weeks (Next: 92 %).

## Q1. New memory appears

Cards created per week by `date:` front-matter (decision = date of the decision; the kb exists since 16.11, so no task / finding / runbook card is dated earlier; git-add of 229 decisions + 35 protocols = the import 16.11, commit cd07cb78 20.11):

| week | decision | task | protocol | finding | source | runbook | machine | rule |
|---|---|---|---|---|---|---|---|---|
| 12.10 | 49 | 0 | 6 | 0 | 0 | 0 | 0 | 0 |
| 19.10 | 12 | 0 | 9 | 0 | 0 | 0 | 0 | 0 |
| 26.10 | 29 | 0 | 2 | 0 | 0 | 0 | 0 | 0 |
| 02.11 | 21 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| 09.11 | 51 | 0 | 3 | 0 | 0 | 0 | 0 | 0 |
| 16.11 | 21 | 72 | 1 | 3 | 0 | 8 | 3 | 2 |
| 23.11 | 24 | 77 | 0 | 0 | 0 | 1 | 0 | 0 |
| 30.11 | 26 | 141 | 0 | 0 | 0 | 0 | 0 | 0 |
| 07.12 | 44 | 126 | 0 | 0 | 9 | 1 | 0 | 0 |
| 14.12 (1 day) | 4 | 3 | 0 | 0 | 0 | 0 | 0 | 0 |
| older | 224 | 0 | 13 | 0 | 0 | 0 | 0 | 0 |

Task cards (419 files; 551 entries in `kb/task/` include 132 result directories), by week of `date:`. «State» = section State / Состояние with > 20 chars after removing placeholders; «Next» = Next / Дальше / Development likewise:

| week | tasks | State filled | Next filled | has result dir | done |
|---|---|---|---|---|---|
| 16.11 | 72 | 66 (92 %) | 65 (90 %) | 0 | 69 |
| 23.11 | 77 | 41 (53 %) | 64 (83 %) | 1 | 69 |
| 30.11 | 141 | 58 (41 %) | 132 (94 %) | 42 | 135 |
| 07.12 | 126 | 57 (45 %) | 120 (95 %) | 89 | 118 |
| 14.12 | 3 | 3 | 3 | 0 | 3 |
| all | 419 | 225 (54 %) | 384 (92 %) | 132 (31 %) | 394 |

17 cards have neither section; 16 have a Next with «none / —». 371 cards have a Next with content; of the `done` ones dated before 30.11, 115 still carry Next items (whether they were executed: не посчитано, free text). 7 Next lines name a TK id that has no card (5 cards, e.g. TK-625 → TK-609 / TK-594, TK-993 → TK-975).

Results: `kb/finding` = 3 cards (p42-forward-refreeze, p42-hypotheses-bank, p42-successful-breakouts; 20–21.11), none since. Result files went to `docs/findings/` until its freeze (TK-1007, 11.12): 105 files added 05.–11.12, 0 added since 12.12 (2 days; freeze is text only, see Q4). Task cards with a directory: 132 of 419; files inside task directories: 711 md, 292 png, 252 csv; 24 files named `report*`; 222 files added to `kb/task/TK-*/` since 12.12. Task cards linking to a finding path (`kb/finding`, `docs/findings`, `[[F-`): 98 of 419.

## Q2. Old memory goes stale

| measure | count |
|---|---|
| decisions | 505: done 241, superseded 252 (S 182, В 70), open 11, dropped 1 |
| superseded by month of decision | Sep 128, Oct 111, Nov 13, Dec 0 (Dec decisions: 72) |
| cards with `supersedes:` non-empty | 25 (252 targets, all 252 marked superseded; `kb.py check` enforces both ways) |
| decision prose sections «Заменяет / Replaces / Supersedes / Amends / Замены» naming another decision | 60 relations |
| ... declared in `supersedes:` | 12 (20 %) |
| ... not declared, target still `done` | 45 relations onto 37 cards (16 are the «Amends» of В-282, which says nothing is superseded whole; 29 are replace-type) |
| keyword scan («replaces / вместо / отменяет / правка В-N / supersedes») near an id | 107 distinct pairs, 82 target not superseded; about half are false hits («Заменяет — Nothing»), so 45 is the floor and 82 the ceiling |
| «Partially superseded by …» written in the older card | 12 cards, all `done` |
| task cards open / running | 3 open + 4 running; 0 untouched > 14 days (oldest 5 days) |
| protocols open / running | 11; 8 have no non-bulk commit > 14 days (P-01: 80 days; P-11, P-30, P-31, P-33, P-40, P-41, P-42: 20 days) |
| decisions open | 11, all dated 07–13.12 |

Handoff files (the only ones: `docs/plan/coord-handoff.md` 72 lines, `docs/plan/harness-handoff-2026-12-13.md` 52 lines; `.claude/handoff-*.md` do not exist; auto-memory = `MEMORY.md` + 1 fact file, 90 files moved to `archive/`):

| file | last change | state vs the task cards |
|---|---|---|
| coord-handoff.md | 13.12 | append log of 6 stacked blocks (12.12 05:30 … 13.12 late); first block says «Running: nothing»; the newest «Running:» line names TK-1053 (card `done`) + TK-1054 (running): 1 of 2 stale; the «Running» and «Next» lines name 10 TK ids: 9 are `done` now, 1 running (TK-1054) |
| harness-handoff-2026-12-13.md | 13.12 | task table of 3 rows: TK-1054 running (ok), TK-1055 and TK-1056 have no card in the repo (state only in uncommitted worktrees): 2 of 3 |

## Q3. Decisions reach work

Reference = the id (В-N / S-N) appears in text. Homes E = `.claude/hooks|agents|skills`, `tools/portable-workflow`, AGENTS.md, CLAUDE.md, RULEBOOK.md, CRITICAL-THINKING.md; pref = `.claude/preferences.md`; other = `docs/ tools/ src/` outside archive; kb-only = only other kb cards cite it.

| set | n | in E | pref only | other only | kb only | nowhere |
|---|---|---|---|---|---|---|
| all decisions | 505 | 94 | 10 | 190 | 204 | 7 |
| done + open (live) | 252 | 93 | 10 | 98 | 44 | 7 |
| superseded | 252 | 1 (S-115, allowed example) | 0 | 91 | 160 | 0 |
| last 30 days (date ≥ 14.11) | 121 | 60 | 5 | 43 | 13 | 0 |
| last 30 days, done | 108 | 53 | 5 | 39 | 11 | 0 |
| last 7 days | 48 | 36 | 0 | 8 | 4 | 0 |

Live decisions cited in code files (`src/ tools/` .rs .py .sh .toml): 123 of 252; last 30 days 73 of 119. Share of live decisions in E or pref by decision week: 12.10 5/11, 19.10 3/5, 26.10 3/13, 02.11 5/13, 09.11 11/47, 16.11 13/21, 23.11 4/23, 30.11 10/26, 07.12 32/43. The weeks 23.11–30.11 are the П-42 engine / base decisions (В-160 … В-257); they live in protocols, engine code and the Chronicle, not in a rule home, so «other» there is not necessarily a gap (whether the engine really obeys each: не проверено).
`home:` front matter exists on 28 of 505 decisions (all from 12.12; 8 are `home: none`), `topic:` on 253.

## Q4. Crutches

**Why the spawn hook demanded `effort: high` for this read-only audit** (`.claude/hooks/alpha_hooks.py:374,502-508`): the hook has no notion of «read-only». `spawn_effort_verdict` treats the line `Row: n/a` (regex `ROW_NA`, line 374) as «code / doc / config edit» and demands `effort: high`; the brief said `Row: n/a — process audit, no trading conclusion`. The portable twin (`tools/portable-workflow/hooks/workflow_hooks.py:400-413`) honours the escape «Effort: frontmatter — <run|analysis>», the alpha copy does not (it only checks `RUN_BRIEF` keywords `--prereg|engine run|on srv|run it strictly|registered run`, line 375), so a non-trading analysis has no way to get the frontmatter xhigh, and a read-only audit has no class at all. `Row: n/a` was meant as «no trading row», the hook reads it as «code».

Same rule in 2+ homes, different wording / code:

| # | rule | homes | difference |
|---|---|---|---|
| 1 | effort per task class | `alpha_hooks.py:502`, `workflow_hooks.py:405`, `~/.claude/CLAUDE.md` line «Executor effort», `SKILL.md:37`, `preferences.md:57` (item 50) | code differs (above); the user-level text says the line «Effort: frontmatter — run / analysis», the alpha hook ignores it |
| 2 | hook code | `alpha_hooks.py` (997 lines) vs `tools/portable-workflow/hooks/workflow_hooks.py` (691) + `shared_checks.py` (576) | 34 same-named functions, 9 byte-identical, 25 differ; `RUN_BRIEF` defined twice with different patterns (`alpha_hooks.py:375` vs `shared_checks.py:270`); 7 of 21 shared constants differ |
| 3 | tests | `AGENTS.md:60` «tests once, by the executor, touched module» · `executor.md:17` «tests of touched modules AND the project check run BEFORE the report, the same gates the verifier runs» · `verifier.md:11` «tests are not rerun» · `preferences.md` item 38 | the project check in executor.md is not in AGENTS.md; three homes, three wordings |
| 4 | PC compute | `executor.md:23` «PC ≤ 2 python processes, no pools, no cargo / browsers (hook)» · `preferences.md` item 8 · `alpha_hooks.py:422,433` | the hook has only `local-cargo` and `local-browser`; «≤ 2 python, no pools» is text with a «(hook)» claim and no hook |
| 5 | fee | `RULEBOOK.md:35`, `preferences.md` item 12, В-239 (1,26 / 3,15) | consistent now: В-269 replaced В-239's line and В-239 carries «Partially superseded by В-269» (text only, not in `supersedes:`) |
| 6 | handoff threshold 265k | `alpha_hooks.py:80`, `workflow_hooks.py:36`, portable `CLAUDE.md:34`, `preferences.md` 19 | same number in 4 places, 2 are code copies (no conflict now) |

Rules that exist only as text (no check found by grep in hooks / kb.py):
- `preferences.md`: 49 items, 16 tagged «(hook …)» or «→ hook», 33 untagged (several have a home elsewhere, e.g. 12 → RULEBOOK; not all are checkable). Items 39 (equity with compounding), 41 (terms), 42 ($1 500 position), 44 (one position at a time), 46 (no devaluation of results): no hit for their keywords in `alpha_hooks.py`, `kb.py`, `workflow_hooks.py` (grep, a weak test).
- `docs/findings/` freeze (TK-1007): AGENTS.md text only; no hook / kb check.
- «≤ 2 python processes, no pools» (row 4).
- `kb/README.md:55` shape rules exist as `kb.py precommit` (checked), but «State» is not among them: State is in 54 % of tasks.

## Q5. Chronicle (srv reachable, measured 14.12)

`chron.py hyp stats`: 419 hypotheses.

| status | n | updated ≤ 7 d | > 14 d | never changed since creation | no next step |
|---|---|---|---|---|---|
| не работает | 158 | 158 | 0 | n/a | 152 |
| не ясно | 84 | 84 | 0 | 45 | 61 |
| dropped | 58 | 58 | 0 | n/a | 56 |
| new | 46 | 46 | 0 | 18 | 27 |
| postponed | 39 | 39 | 0 | 36 | 0 |
| кандидат | 22 | 22 | 0 | 20 | 11 |
| работает | 7 | 7 | 0 | 4 | 7 |
| superseded | 5 | 5 | 0 | n/a | 5 |

Age is not a usable signal yet: 366 of 419 rows were created in one import on 09.12 (354 updated that day); 284 of those 366 never changed afterwards. So «0 stale > 14 d» only reflects the bank being 5 days old as a DB. Source dates: 20 of 22 `кандидат` and 36 of 84 `не ясно` come from sources older than 30 days (src_date), status unchanged since import. Hypotheses created per week: 07.12 = 419 (all). Verdict empty: 4 of 158 «не работает», 6 of 84 «не ясно», 3 of 22 «кандидат».

## What works / what is a crutch

Works: one id per card, `kb.py check` is a real gate (broken links, superseded-without-replacement, a rule home citing a replaced card = error, plan-stale 7 days, card shape on done) and shows 0 / 0 over 986 cards; fresh decisions do reach rule homes (75 % last 7 days); open / running cards are all touched within 5 days; every rule that was moved out of auto-memory has a home (`TK-1057` map). Crutch: supersession is checked only for what the author wrote into `supersedes:` — real relations are written in prose («Заменяет», «Amends», «Partially superseded by»), up to 57 (45 + 12, may overlap) invisible to the check; the hook set exists in two diverging copies and its classifier for spawn effort is a keyword proxy; a handoff is an append log whose «Running» lines are not reconciled with the cards; «State» is optional in practice; the `finding` layer was replaced by task directories without being retired, and the Chronicle bank has not yet lived long enough to show staleness. The owner's «3» (the kb cards) is the strongest layer on structure and the weakest on «old does not go stale» for partial replacement.

## Three fixes, ranked by effect

1. Make replacement mechanical both ways (up to 57 relations now invisible): add `amends:` next to `supersedes:`, and a `kb.py check` error when a decision section «Заменяет / Replaces / Supersedes / Amends» or the text «Partially superseded by» names an id that is in neither field; backfill 45 + 12 once; require `home:` on a new `done` decision (28 of 505 now) so «reaches work» is read, not grepped.
2. One hook source: `alpha_hooks.py` imports `shared_checks.py` / the portable module instead of 34 copies; classify the executor brief by an explicit `Effort:` line (parsed in both) plus a `Kind: read-only|edit|run` line, not by `Row: n/a`; add a `kb.py check` rule that every «(hook)» / «→ hook» claim in agents / preferences / AGENTS names an existing pattern id (catches «≤ 2 python processes»).
3. Handoff and State from the cards: `kb.py check` error when a Running / Next line of `coord-handoff.md` / `harness-handoff-*.md` names a TK id whose card is `done` or missing (TK-1053, TK-1055, TK-1056 today); make «State» a precommit requirement for `done` task cards (46 % without it); one file, newest block replaces older, older goes to `docs/archive/plan/`.
