# TK-1073 v2 — turbo-critic: the owner's workflow on master after the wave of fixes

14.12.2026, 17:15 GMT+4. Read-only, master at `d395b6f5c` (TK-1089 was landing while I read; it is not in this state). Verdict: **FIX** — 9 items, 1 already in flight. The direction held: 6 of his 14 points now sit on a mechanism (4 in v1), 1 is still not served.

Owner words (14.12): «мне не нужны бестолковые записи в память или обещания мне нужно чтобы это работалоне с вероятность а работало» · «что нужно сделать для того чтобы у меня был четкий гладкий воркфлоу, без костылей» · «форма отчета детей - мне все равно главное экономия токенов и эффективность решения задач.» · «ключевое, что мне нужно было, что память держитм механические проверки, а не твоя память. То, что дубли в чате,— это плохо.»

Scope vs owner words: the 4 items of the brief, one record file, nothing committed, no hook or setting changed. Not done: the effort actually used per executor spawn (not in the child meta), a clean count of children live at once (my interval method over-counts resumed children), the registry of 128 rule lines re-classed (it is the 04:22 snapshot).
Speed first: stdlib scans of the block log (518 rows) and of 102 child transcripts, seconds each; the meter once per window (scan 86 s, in the background, cached); `chron.py check` 47 s; four dry runs of installed hooks; no suite, no engine, no landing.
False positive: the wave's «it works» leans on fixtures and on one kind of work. Live counts: the card at a child's start reached 0 of 11 children; the one live session-start state hid the one live child (12 stale worktrees shown, 20 cut); after «form goes count» 33 report refusals remained and 33 of 33 were followed by zero tool calls; a hook diff selects 689 of 690 tests (27 min under load); of 21 landings since v1, 18 are workflow machinery and 0 of the last 15 are research.
Owner task not waiting: his three research tasks last moved 05:59–07:00; since then 15 workflow landings and no executor live in 144 of 540 minutes (27 %, v1 25 %). TK-1055 waits for his line by its own card; the other two: not checked.
False negative: three things v1 marked weak now hold by count — the trunk guard (21 of 21 trunk commits through `land.sh`; 2 of 2 foreign moves refused in a dry run of the installed copy), the seven moves (6 of 6 verifier / critic starts, 0 of 2 critics in v1), `chron.py check` (22 errors → 0). Steadier variants still untried: the child writes only the card and the hook reads the card; the landing suite on srv; the two text parsers deleted behind the git hook. Their cost is not measured.

## 0. What v1 got wrong

| v1 claim | measured now |
|---|---|
| queue item 7 «refuse plain-text owner replies, or accept that it is voluntary» | the refusal was built (TK-1081): 9 hard rows 14:40–17:04, one repeated reply per 16 min in his chat; he reversed it. My variant, his cost |
| point 3 «distorted: counts all children» | his answer: «4 - все дети + 1 плавающий» — the hook was right |
| «report-form refusals ≈ 10 % of child spend» | by the meter at list prices: $2.66 = 1.8 % of the period; v1 counted new tokens, not USD |
| «delete wall / pre-check / words-per-line» | they became counts (100 count rows since 04:30); the code stayed |

## 1. His 14 points

| # | his words (short) | status | mechanism · evidence |
|---|---|---|---|
| 1 | «постановщик > исполнитель > проверяющий > постановщик» | mechanism | `land.sh` + SHA-keyed LAND record + git `reference-transaction` + `idle-verifier`. 21 of 21 first-parent commits since 04:30 are `land.sh` merges; installed guard, dry run: move without a token refused, delete refused, no-op and a topic ref pass; 2 real landings went through the installed hook; `idle-verifier` 5 rows; landings refused 3 of 13 since 11:27 (unmapped path, unmapped test, a timing test) |
| 2 | «новые вводные … учтено оркестратором» | label | unchanged: `child-relay` 0 rows since v1 (1 in 4 days), the escape line always passes |
| 3 | «не более 4 … +1 плавающий» | mechanism | `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS=5`, depth 1 in project and user settings; `child-limit` 2 rows. `child_limit.py` grew 528 → 567 lines beside the native cap |
| 4 | «сперва думаем о скорости … аксиома» | partly | touched-module selection: of 13 landing attempts since 11:27, 8 selected, 3 whole suite, 1 none, 1 refused at selection. A hook diff selects 689 of 690 tests: 1 632 s under load. No wall time is printed on PASS (0 of 15 landed logs). `Speed:` is still a label (0 rows) |
| 5 | «двумя исполнителями» | as said | `SKILL.md:16` against `:37` resolved; `spawn-split-none` still refuses: 3 spawns since 08:00 |
| 6 | «сообщающиеся сосуды» | mechanism | `chron.py check`: 7 774 links, 0 errors (22 in v1); `known` columns landed |
| 7 | «двух осей» | label | unchanged: the hook sees two labelled lines; `record-lines` 16 rows since v1, all on non-research records |
| 8 | «критическое мышление - документ» | mechanism | `SubagentStart` puts the seven moves into the child: 6 of 6 since install (mine included); the document itself opened by 2 of 6 |
| 9 | «прогрессивная память» | partly | `SessionStart` fired live 1 of 1 (12:06, after a compaction, 2 763 characters) and listed 12 stale worktrees, not the live TK-1080 branch; the task card at child start 0 of 11 |
| 10 | «запрет на … обещания» | label | unchanged: the 8-phrase regex has 0 rows ever; a zero that cannot tell «no promises» from «blind» |
| 11 | «найти то, что будет устойчиво» | text + second reader | his definition is recorded (В-313, `VESSELS.md` §7, `critic.md:33`); his 3 research tasks landed once (06:04–07:11), then 0 of 15 landings |
| 12 | orchestrator model is his | served | stale «now Opus» clause removed |
| 13 | executor xhigh, high without «сложные вычисления» | mechanism | frontmatter `effort: xhigh`, В-315; `spawn-effort` 0 rows since v1. The effort each spawn really got: not counted |
| 14 | own servers | not served | every landing and all 32 children active since 07:57 ran on his PC; suite 226 s … 1 632 s by load; the trunk guard is not installed in the srv / VPS clones (its card; not measured) |

Sum: mechanism 6 (1, 3, 6, 8, 12, 13) · as said 1 (5) · partly 2 (4, 9) · label or text 4 (2, 7, 10, 11) · not served 1 (14). v1: served 4 · partly 1 · label 4 · distorted 3 · not served 2.
Points 2, 7, 10, 11 are judgment rules: no hook meets «не с вероятностью» there, the mechanism is a second reader. That stays true; I list no FIX for them.

Landed tasks, measured (not from the cards):

| task | holds | count |
|---|---|---|
| TK-1074 block log | yes | text kept in 215 of 245 rows since the field appeared; 0 rows from fake sessions since 06:42 (61 before). The 22 shell rows keep command heads only, 8 rows have no field |
| TK-1076 hooks deletion | partly | wall / pre-check / line cap became counts; `child-items`, `record-lines`, `child-language` still refuse: 33 refusals in 22 of 32 children (69 %; v1 88 %) |
| TK-1072, TK-1078, TK-1083 landing | yes, with the point-4 limits | 3 of 13 attempts refused, each with a real cause |
| TK-1077, TK-1082 chron | yes | 0 errors, 47 s |
| TK-1079 native cap + SessionStart | cap yes; state: fires, shows the wrong 12 | §2b |
| TK-1080, TK-1085 trunk guard | yes | installed copy = source apart from the trunk name; `install.py --check --repo .` in sync |
| TK-1081 plain-reply gate | worked as built, against his words | 9 repeated replies; TK-1089 reverses it |
| TK-1084 SubagentStart | moves yes, card no | 6 of 6 · 0 of 11 |
| TK-1086 meter | cumulative window only | exits 1 on any window that starts after the coordinator's first call |
| TK-1087 token cuts | n = 1 | first-call context of the one child spawned after it: 12 587 tokens against 23.3–25.4k medians (−49 %) |
| TK-1088 rule deletion | 6 preferences lines | rule text as a whole grew, §2d |
| sweep | done, refilling | 20 merged local branches and 32 worktrees stand now; the sweep keeps anything younger than 24 h |

## 2. The crutches left

**a. Refusals that cost a repeated message.**

| hook | count since 08:00 | what each cost | measured value |
|---|---|---|---|
| `plain-reply` (Stop) | 9 | one repeated reply in his chat | 0: he allowed plain replies |
| `idle-verifier` → `hash` | 1 + 1 | 14:49 «на перепроверке» refused, the escape line then refused for a commit hash: 2 extra replies | not counted: whether the verifier was already running |
| `child-items` | 19 | a child's report rewritten | 37 item lines added: 34 «done», 1 «not done» (dropped by the coordinator, so known), 2 other |
| `record-lines` «Speed first» | 11 | same | of 10 read: 6 gave a value, 4 «n/a» |
| `child-language` | 6 | same | 6 of 6 hold the project's own labels `измерено`, `модель`, `не посчитано`; 5 of 6 hold nothing else Russian |
| `spawn-title`, `spawn-split-none` | 7 + 3 | a brief re-issued at a 200k-token coordinator context | not counted |
| `land-records`, token name guard | 11 since 04:30 | a command re-issued | 2 of my 3 read-only commands were refused (a `grep` pattern, an `ls` glob); ≥ 2 log rows are read-only by their command heads |
| `trunk-move` | 8 | same | 4 of 8 name `git init` or a guard probe (`update-ref`, `pack-refs`) by their heads; no text kept, so not judged |

Child rows are refusals read in the transcripts since 07:57 (the log has 18 + 11 + 5 since 08:00). After TK-1089 the hard Stop rows on the coordinator fall from 11 in 9 h to 2 (model from the same rows). The child-side refusals are small in money ($1.00 = 1.5 % of the period) and total in kind: 33 of 33 changed wording only.

**b. Memory that looks mechanical and is not, live.**
1. `session_state.py:137` prints the first 12 worktrees in creation order. Live at 12:06: 12 stale ones, «… and 20 more», the live branch absent. Dry run at 17:10: the live TK-1089 branch is 17th of 32, absent again. `:148` uses `--merges`: 5 of the «last 10 landings» are merges of master into a branch.
2. `subagent_start.py`: 0 of 11 children got a task card. For verifiers the card is on the branch, not on the trunk (by construction). For me the card exists on the trunk and a replay of my own start after the fact returns it, so the lookup depends on files not yet written at start time (cause not isolated; the card of TK-1084 names this as unproven). No error log file exists: the miss is silent.
3. `install.py` is still a remembered step. In sync now (measured), nothing in `land.sh` or `SessionStart` checks it; an absent trunk guard is silent (TK-1085 card). Every mechanism above acts only as an installed copy.

**c. Duplicate homes.**
- Machines safety block: 7 homes (`AGENTS.md` + 6 agent files, from TK-1087), no test compares them.
- Trunk: the git hook holds the ref and both text parsers stayed (+82 lines) as «first layer»; they produce the 8 `trunk-move` rows.
- Child cap: native setting + 567 lines of hook with a lock.
- Two dispatchers for 7 events (user and project settings; one silences itself): two python starts per event.
- Two landing scripts (295 + 113 lines), two gate modules (220 + 371), two record files, `--cleanup` and `--sweep`; 4 `LAND_*` env knobs remain (`LAND_TRUNK`, `LAND_REMOTE`, `LAND_NO_PUSH`, `LAND_LIVE_DAYS`).

**d. Size, against «без костылей».** Hooks + landing scripts: 3 883 → 5 396 lines (+39 %) in 12.5 h, 12 → 17 files; 1 541 lines added, 121 deleted. Their tests 4 359 → 7 290 lines, 5 → 9 files. Rule text (`AGENTS.md`, preferences, 6 agent files): 51.2k → 61.2k characters (+19 %); preferences 59 → 53 lines. The wave replaced weak guards with stronger ones and deleted almost nothing.

**e. Wall-clock bounds inside the landing gate.** `test_alpha_hooks.py:496`, `:875` (one run under 1.0 s) and `:1466` (minimum of 3 under 2.0 s). One landing was refused after 27 min by 2.64 s against 2.0 s. On a PC whose suite time moves 7-fold with load this is a probability inside the gate.

## 3. Cost — what the meter says now

- One cumulative window only (13.12 23:18 → 14.12 17:02, list prices): **$218.00**. Coordinator $60.22 (27.6 %), executors $90.08 (41.3 %), verifiers $47.31 (21.7 %), critics $20.14 (9.2 %).
- Split at 07:57 (form checks → counts) by my own cut of the meter's scan, since the report script cannot: before $149.45 in 8.65 h, 22 landings = $6.8 a landing; after $65.33 in 8.95 h, 12 landings = $5.4 (−20 %). Not a clean pair: the first window holds his three research tasks.
- Report refusals: 99 rounds over 74 children started (1.34 each) → 33 over 27 (1.22 each); $2.66 → $1.00. The form change removed about a tenth of the refusals per child, not most of them.
- Boot: −49 % on n = 1 (this child, a different role and model from the executors the card measured).
- Coordinator: one session, 812 calls, $58.09; a `since` cut is not possible in the tool, so «the coordinator after the fixes» has no number.
- Catches after v1: not re-counted (verifier RETURN rows need the records file, which the guard does not let me read; the landing logs show 3 real refusals of 12).

Re-measure, with the trigger:
1. After 20 finished children spawned after 16:54 on 14.12: first-call context by role (was 23.3–25.4k), report refusals per child (1.22), share of Bash results in child USD (24.8 %) under the 11 000-character cap, and «Output too large» results followed by a second read of the same thing.
2. One day after TK-1089 is installed: hard Stop rows on the coordinator per day (model: 2 in 9 h) and the `plain-reply` count rows.
3. The first night with a research run: every count here is workflow work; `spawn-thesis`, `spawn-critic`, `Wall:`, `Pre-check:` have 0 rows since v1 because no run was spawned.
4. After FIX 9: the coordinator's spend per turn before and after a restart from `SessionStart` state (48.5 % of its calls were above 200k tokens in the card's window).

## 4. Verdict: FIX, ranked

1. `tools/portable-workflow/hooks/workflow_hooks.py:965` → `plain-reply` counts, never refuses; then install. In flight (TK-1089). Evidence: 9 repeated replies in 2 h 24 min.
2. `tools/portable-workflow/hooks/session_state.py:137` → newest commit first, a branch with a record before one without; `:148` → `--first-parent`. Evidence: §2b.1, live 0 of 1 and dry run 0 of 1.
3. `tools/land.sh` (precondition block, near `:243`) → `install.py --check --repo .` must be in sync, else refuse; a landed diff under `tools/portable-workflow/` or `.claude/hooks/` runs the install as its last step. Evidence: §2b.3.
4. `tools/portable-workflow/hooks/subagent_start.py:32` and the card half → write one row per start (agent, source found or none); in one day fix by that count or delete the card half (≈ 200 of 304 lines): the briefs already name the card path (28 of 28 executor, 47 of 48 verifier briefs, TK-1086). The moves half stays. Evidence: 0 of 11.
5. `tools/portable-workflow/hooks/workflow_hooks.py:248-249` → the three source labels pass, or the agent files give them in English. Evidence: 6 of 6.
6. `.claude/hooks/land_gate.py:142,144` and `tools/portable-workflow/hooks/land_gate.py:178,180` → the name guards refuse writes only; `workflow_hooks.py:794` → keep the command text of a refused shell row. Evidence: 11 + 8 rows that cannot be judged, 2 of my 3 reads refused.
7. `tools/portable-workflow/bin/land_pytest.py:137` and `tools/land.sh` → on PASS print the test count and the wall seconds into the landing log. Evidence: 0 of 15; without it point 4 at the landing is a label.
8. `tools/tests/test_alpha_hooks.py:496,875,1466` → out of the landing set, or a count of calls instead of seconds. Evidence: `land-1085.log`, 27 min lost.
9. `tools/p42/tk1086/tokens_breakdown.py:432` and `tokens_report.py:403` → the coordinator is cut call by call at `since` as at `until`; an empty group prints «none». Evidence: exit 1 twice on `--since 2026-12-14T03:57:00Z`.

By count, no change today: `child-items` and the verifier's «Speed first» go to counts if re-measure 1 still shows more than 0.3 refusals per child (the agent files got the checklist only at 16:54). One test for §2c: each agent file's Machines line equals the `AGENTS.md` section. Point 14 needs his word, not a patch: «Гонять проверку слияния на srv, а не на ПК?».

## Development

- What works and why: the invariant moved from command text to the object. The git hook sees the ref, the native cap sees the spawn, `chron.py` sees the links. Each of these has a clean count; each text-level check beside them has refusals nobody can judge.
- What part of the weak pieces works: `SessionStart` fires and reads the right sources, only the order of 12 lines is wrong; the moves half of `SubagentStart` is 6 of 6; `child-items` gave 1 real «not done» in 19 and `Speed first` 6 values in 10 — both stay alive as counts, not deleted.
- Next variants: (a) the child writes the card, the stop hook reads `status` and the item boxes from the card, no report form (also removes the label collision); (b) the landing suite on srv with the PC running only the kb check; (c) both text parsers off for one day behind the git hook, counting what the hook refuses; (d) `child_limit.py` reduced to the T3 and resume paths the native cap does not cover; (e) the user-level dispatcher kept only for projects without their own.
- Outsider kept: a `prompt`-type Stop hook for points 2 and 10, measured against the critic on the same 20 replies — probabilistic, so only as a comparison.
- Not checked: any research night under the new hooks; srv / POSIX for the trunk guard; whether the cap was ever exceeded through a resumed child; TK-1089 itself.
