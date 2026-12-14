# TK-1073 v3 — turbo-critic: the nine fixes of v2, and the whole against the owner's speed order

14.12.2026, 22:05–22:40 GMT+4. Read-only on the branch heads (`git show`, `git diff master...<sha>`, `git merge-tree`); master was `53c889dec` when I started and `c168de093` (TK-1091 landed 22:25:59) when I finished. Verdict, on part A only (what blocks today's landings; the coordinator's split after the owner's «звучит разумно» to finish the branches in flight and freeze the workflow): **FIX — 4 items, three one-line commits on two branches.** Part B (12 items) is a backlog list, nothing to do now. Of the nine v2 items: 5 closed, 3 closed with a hole, 1 not closed by count.

Owner words (14.12): «проверь за этим дауном блять все ли быстро и будет готово» · «надо все ускорить все рычаги» · «и сделать так чтобы скорость сразу была аксиомой» · earlier the same evening: «а че долго так?» · «долго еще? по времени» · «почему на моём? сервер же есть» · «30 минут уже что то идёт. без исполнителей. это простой или че это?» · «почему ничего не посчитано?» · «сколько времени до конца теперь» · «с этими всеми ускорениями сделаем к 23 30?»

Scope vs owner words: the nine items closed / not closed with file:line, the speed attack (a) and the check (b) of the brief, one record file; nothing committed, no hook or setting changed, no srv command. Beyond the brief by one step, because his word is «будет готово»: I built the merged tree the landing queue will produce (4 unreferenced merge commits, no ref moved) and ran two test selections on it. Not done: RETURN causes classified one by one; the meter (`tokens_report.py --since`) rerun; the rest of the suite on the projected tree (that is B3, on srv).
Speed first: stdlib scans of 2 coordinator transcripts and 22 child transcripts (seconds each); 12 dry runs of the TK-1090 `session_state.build` against the live repo (0.6–2.3 s each); a replay of 58 refused shell commands through the TK-1092 rules (seconds); on the PC, while it stood at 100 % of 8 logical cores, one tree extraction (42 s) and two narrow selections, never a suite: 2 tests of `test_map_covers.py` (61 s wall) and the 9 tests of `SessionStartCost` (36 s wall). That is 2 min 19 s of load I added beside the TK-1091 landing.
False positive: «9 items fixed, each with a verifier LAND» leans on the verdict, not on a landing. Since 17:00: 7 landing attempts — 2 landed, 4 refused (three on the PC after 26 min 51 s, 36 min 31 s and 44 min 53 s of pytest, 108 min 15 s for nothing; one on srv after 92.6 s), 1 lost with no exit row. All 4 refused ones held a LAND record. Of the 3 heads still waiting with LAND, 2 fail `test_map_covers` on the projected tree. So a LAND record was followed by a landing in 2 of 6 finished attempts.
False negative: three things that look slow and are not, by count: hook cost per call (0.06–0.09 s a process, about 0.4 s a shell call; about 9 min over 1 358 child tool calls in 5 h, 3 %); spawn refusals (12 of 34 attempts, about 5 min summed by the transcript clock); the suite on srv itself (83 s, 90–170 s with the push). Steadier variants not tried: one suite run for the union of the queue instead of one per branch; a projection run at every LAND record. Their gain is in §3.
Owner task not waiting: 22 of 22 children started since 17:00 are workflow tasks; research landings 0 since 07:11 (v2: 0 of the last 15; now 0 of 17).

## 1. The nine items

| # | v2 item | status | where (branch head) | measured |
|---|---|---|---|---|
| 1 | `plain-reply` counts, never refuses | closed | master `tools/portable-workflow/hooks/workflow_hooks.py:959-961` | installed copy in sync (22:05 and 22:27); `plain-reply` Stop refusals: 2 before the landing (17:04, 17:41), 0 in the 4 h 35 min after 17:49 |
| 2 | session state: newest first, record first, `--first-parent` | closed in logic, not under load | a6de0d461 `tools/portable-workflow/hooks/session_state.py:202` (`--first-parent`), `:243-246` (rank), `:24` (`BUDGET_S = 1.6`) | 12 dry runs against the live repo: 6 clean (0.63–0.93 s; the five LAND heads are lines 1–5, 24 stale ones folded into one line); 6 of 6 at the load peak 22:08–22:09 degraded at 1.81–2.27 s: no stale fold in 6 (41 «live» instead of 17), empty subjects and creation order in 4, zero worktrees in 1, the live TK-1093 branch outside the 12 lines in 3. The degraded block says nothing about being degraded. «Live children» showed 2 `t3` entries 100 min old and none of the native children then live |
| 3 | landing refuses an out-of-sync install, installs as its last step | closed | 94b7b6f25 `tools/land.sh:179` (check), `:292` (probe on the merged tree), `:315` (install after); `tools/portable-workflow/bin/land_lib.sh:113, :123, :140`; the same three calls in `bin/land.sh` | on master since 22:25:59; `install.py --check --repo .` in sync at 22:27. First live use is the next landing |
| 4 | one row per child start; then fix by the count or delete the card half | row half closed; card half fixed before any count | a6de0d461 `tools/portable-workflow/hooks/subagent_start.py:58` (`ROWS`), `:437` (`log_row`), `:46` (`POLL_S = 2.5`) | the file grew 304 → 477 lines; no row exists yet (not installed). On the old installed hook my own start got the card of TK-1073: 1 of 1 (v2: 0 of 11) |
| 5 | the three source labels pass | closed | 6e00c48b7 `tools/portable-workflow/hooks/workflow_hooks.py:55`, `:248-252` | not installed; under the old rule 2 `child-language` refusals in 22 children since 17:00 (their text not read) |
| 6 | name guards refuse writes only; keep the text of a refused shell row | not closed by count | 6e00c48b7 `tools/portable-workflow/hooks/shared_checks.py:238-264`, `.claude/hooks/land_gate.py:140`, `tools/portable-workflow/hooks/land_gate.py:193`, `workflow_hooks.py:742-754` | replay of the 14.12 refused shell commands (2 sessions and their children): the records / token guards refused 33; under the allow-list 0 of 33 pass (all 33 start with `cd … &&`, and `&` is in `NOT_PLAIN`); 1 of 33 with the leading `cd` stripped; 1 of 33 judged per segment. Text kept: 2 of 33 + 6 of 25 other refusals = 8 of 58 (14 %). 32 of the 33 came from children, most of them working on the guard itself |
| 7 | PASS prints the test count and wall seconds | closed | 94b7b6f25 `tools/portable-workflow/bin/land_pytest.py:142`, `bin/land_lib.sh:85-100`, `tools/land.sh:288` | on master since 22:25:59; seen live at 22:30 on the REFUSED line of `land-TK-1090.log` («(wall 84.8 s)», «land_remote: wall 92.6 s»); no PASS log yet |
| 8 | wall-clock bounds out of the landing set | closed for the three named lines, reopened by TK-1090 | a3586056b `tools/tests/conftest.py:14-20` (`timing` skipped), `tools/tests/test_alpha_hooks.py:499, :882, :1482` | on the merged tree of TK-1093 + TK-1090 two unmarked upper bounds are in the landing set: a6de0d461 `tools/tests/test_subagent_start.py:342` (`assertLess(dt, 0.4)`) and `:375` (`< 1.0`). Until TK-1093 lands, master keeps the 2.0 s bound that refused TK-1090 at 18:53 after 44 min 53 s — the second landing lost to it |
| 9 | the meter cuts the coordinator at `since`; an empty group prints «none» | closed by reading | a3586056b `tools/p42/tk1086/tokens_breakdown.py` (`cut_coordinator(trs, since, until)`), `tools/p42/tk1086/tokens_report.py` (`min_med_max`, `coordinator_context`) | not rerun by me |

Sum: closed 5 (1, 3, 5, 7, 9) · closed with a hole 3 (2, 4, 8) · not closed by count 1 (6).

## 2. Will it land: the queue, projected

I merged the queue in order with `git merge-tree` (no checkout, no ref): master + 94b7b6f25 (TK-1091) + a3586056b (TK-1093) + a6de0d461 (TK-1090) + 6e00c48b7 (TK-1092) = commit `7306822d7` (unreferenced). All four merges are textually clean. Two selections run on that tree:

| gate | result | cause | whose |
|---|---|---|---|
| `test_map_covers.py::MapCovers::test_every_path_a_test_reads_routes_to_that_test` | FAILED, 3 missing rows | `test_subagent_start.py reads kb/task/TK-1073.md` (twice) | TK-1090, a6de0d461 `tools/tests/test_subagent_start.py:202` |
| same | | `test_workflow_hooks.py reads tools/kb.py` | TK-1092, 6e00c48b7 `tools/tests/test_workflow_hooks.py:1433` (the literal `python tools/kb.py check`) |
| `test_alpha_hooks.py::SessionStartCost` | 2 failed of 9: «more than 3 git processes (worktree list, subjects of all heads, landings): 4» | TK-1090's `build` starts 4 git processes (counted on the live repo: `worktree list`, `log --no-walk`, `rev-list --max-count=3000`, `log --first-parent`); TK-1093's guard allows 3 (a3586056b `tools/tests/test_alpha_hooks.py:1697`) | the pair TK-1090 × TK-1093: whichever lands second |

The TK-1090 map failure is the one its own landing log named at 18:53 (`land-1090.log`); the head has not moved since 18:04. So TK-1090 was re-queued for landing three times on a commit whose refusal was already written down.
Observed while I wrote this: the coordinator started the TK-1090 landing at 22:27:41, on srv through the new path. Result at 22:30 (`land-TK-1090.log`): «land.sh REFUSED: the full suite fails on the merged tree: …test_map_covers.py::MapCovers::test_every_path_a_test_reads_routes_to_that_test» — 737 collected, 736 passed, 1 failed; pytest 84.8 s, `land_remote` wall 92.6 s (preflight 1.2, ship 2.2, srv 89.2). The projection named this refusal before the run; the new path reported it in 93 s instead of 45 min, and the PASS / REFUSED line now carries the count and the wall (item 7 seen live).

## 3. Where his wall time went (17:00–22:26, counted from transcripts, landing logs and git)

Lead time per task, spawn → now, and the part after the first LAND verdict:

| task | spawn | first LAND | after first LAND until 22:25 | share |
|---|---|---|---|---|
| TK-1090 | 17:17 | 18:04 | 4 h 21 min (refused 18:53; relanded, no exit row) | 85 % |
| TK-1091 | 17:18 | 20:51 | 1 h 34 min (refused 21:20; landed 22:25:59) | 31 % |
| TK-1092 | 17:18 | 18:38 | 3 h 47 min (no landing attempt at all) | 74 % |
| TK-1093 | 17:18 | 18:35 | 3 h 50 min (refused 19:33; LAND again 20:08 and 22:09) | 75 % |
| TK-1094 | 18:40 | 19:34 | 2 h 51 min (folded into TK-1091) | 76 % |

Sum: 16 h 23 min of 24 h 14 min of task time (68 %) passed after a verifier had said LAND. The levers in flight (narrower selection, one ssh session, xdist tuning, the `Speed:` base) act on the test seconds, which on srv are 83–170 s a landing. None acts on the 68 %.

What is not on the in-flight list, each with its count and the mechanical fix:

1. **A LAND verdict the landing then refuses.** 4 of 4 refused landings and 2 of 3 waiting heads held LAND. Cost: 108 min 15 s of pytest plus one executor and one verifier round each. Fix: the LAND row is written only when the landing's own preconditions and static gates pass on the merged tree (B2).
2. **No projection of the queue.** A cross-branch failure (4 > 3 git processes) is visible only at the second landing; on the projected tree it took 36 s. Fix: one projection and one srv run per new LAND record (B3); the same run allows landing the union once: 1 suite run instead of 4.
3. **The queue lives in a session's background shell.** The chain of 18:53–19:34 (`until grep exit…` loops) was lost at the session change 20:07: TK-1092 and TK-1094 never started, TK-1090b ran 42 min with no exit row. At 18:53 two full suites (716 and 856 tests) ran on the PC at once with 4 executors live. Fix: B5.
4. **The one landing everything waited for shared the PC with the children.** TK-1091 full suite: 28 min 32 s with no executor live (20:51–21:20); 50 min 46 s with 5 children live and the CPU at 100 % (21:35–22:25). The two earlier runs with 4 executors live: 44 and 49 min. About +20 min (+70 %) per PC landing. This ended at 22:25:59 with the srv path; it returns with every `--local`.
5. **Refusals arrive at the end of the suite.** The 3 refused runs failed on a static map test, a 2.0 s bound and two tests of the diff's own files; each was reported after the last test. On srv this is 83 s, on `--local` it stays 27–51 min. Fix: B2 moves the static ones to second 1.
6. **Verifier round trips.** 8 distinct RETURN (branch, sha) pairs on 6 tasks in the verifier transcripts since 17:00 (TK-1089 1, TK-1090 2, TK-1091 1, TK-1092 1, TK-1093 2, TK-1094 1; the brief says 9 on 5 — not reconciled, I did not read the records file). RETURN → next verdict: 2, 4, 7, 12, 16, 21, 38, 70 min; sum 170 min, median 14. The causes I read are real defects. No fix proposed without a classification of all 8.
7. **Stop-hook refusals on the coordinator: 11, not 3.** By reason: `idle-verifier` 4 (2 of them at 21:52 and 22:00 took the session's temp directory name `8454f16901d6feb2` for a commit), `plain-reply` 2 (before 17:49), child relay 2, deadline form 2, first-line form 1. 9 of the 11 came after TK-1089. Three of them (20:47, 21:55, 21:56) refused the answer to his own «сколько времени». In flight as TK-1098, which stands at RETURN. Fix: B9.
8. **Spawn refusals: 12 of 34 attempts.** 4 «After two attempts not a third» (three on the re-merge of TK-1093 and its re-verification at 22:01–22:06, one on a Windows-only fix), 4 file ownership (3 on a scratchpad path, closed by TK-1092 once installed), 2 `Speed:` line, 1 title, 1 split. About 5 min summed; each re-sends a brief from a large context. Fix: B10.
9. **Levers on the list that are worth less than a landing.** Removing 59 duplicate tests saves 3.2 summed seconds (0.6 % of 540); its own landing costs one srv run (90–170 s) and one verifier round (median 14 min). Narrowing the selection changes nothing for today's queue: TK-1091 and TK-1093 select the whole suite by the test-infrastructure rule, TK-1096 will too. Its gain starts with the first research landing.

Checked and small, so not a lever: hook start-up (3 PreToolUse + 2 PostToolUse processes a shell call at 0.06–0.09 s each).

## 4. (b) Is «speed is an axiom» checkable as proposed

No. A `Speed:` line with «a measured base» is a number the coordinator types; a regex sees a digit and a unit, not where it came from. Counts: of the cards TK-1089…TK-1094, 4 carry a `Speed:` line and 3 of the 4 say «n/a» (TK-1090 «hook plumbing», TK-1091 «script plumbing», TK-1092 «hook text rules») — on the three tasks whose landings then burned the 108 minutes; TK-1091 is the landing script itself. v2 counted 4 «n/a» in 10 `Speed first` record lines. The check already refused 2 spawns today (18:40, the same brief twice) and changed no wall time.

Framing: his «скорость» is the time until it is done («долго еще? по времени», «сколько времени до конца», «сделаем к 23 30?») — his. «Speed = seconds of the test pass, named in a line of the brief» — ours, and it changes the object: 68 % of the time sat after LAND, outside any test pass. That is B4 (his reading measured beside ours), not a question to him.

The smallest check that cannot be satisfied by a pasted number: **the step that spends the time measures itself and holds its own ceiling; nobody types anything.**
- `land_suite_step` (`tools/portable-workflow/bin/land_lib.sh:85`) runs the check under `timeout` with a constant in the script (600 s on the default path). The script comes from the trunk commit, so a branch cannot raise it. Over the ceiling = refused at minute 10 with the line «run on srv or narrow the selection», not at minute 45. Today: 6 PC attempts of 28–51 min would each have stopped at 10.
- The script's EXIT trap appends one row per attempt (start, end, wall, tests, srv or PC, result) to a file only it writes — the same trust class as the LAND records. A run that dies leaves a start with no end, which is visible (TK-1090b today left nothing).
- `SessionStart` prints from that file and from git, per open task: minutes since spawn, minutes since LAND, landing attempts, last wall. All four are machine-stamped (transcript timestamp, record time, merge commit time).
- The typed `Speed:` base and the typed `Wall:` line are then dropped, not tightened: two form checks fewer, and the number shown to him is one no agent wrote.
`--local` stays the one way around the ceiling; it is an explicit flag and the row says «PC».

## 5. Verdict — part A: FIX (blocks a landing of today; fix before the freeze)

Strict rule used: an A item is a failure already measured on the tree that will land, with its cost. Everything that is a new mechanism is in B.

| # | concrete failure | cost if left | change |
|---|---|---|---|
| A1 | TK-1090 at a6de0d461 is refused at landing: `test_map_covers.py::MapCovers::test_every_path_a_test_reads_routes_to_that_test` — «test_subagent_start.py reads kb/task/TK-1073.md - no map row». Measured on the projected tree (`tcv3-map.log`); the same line is in `land-1090.log` of 18:53, head unchanged since 18:04. Observed again at 22:30 on srv (`land-TK-1090.log`) | one refused landing (90–170 s on srv), one commit, one verifier round (median 14 min today); v2 items 2 and 4 stay off master | `.claude/land-test-map:57` (`^kb/task/`) → add `tools/tests/test_subagent_start.py`; or a6de0d461 `tools/tests/test_subagent_start.py:202` → a fixture copy of the card, not the live `kb/task/TK-1073.md` |
| A2 | TK-1092 at 6e00c48b7 is refused at landing by the same test: «test_workflow_hooks.py reads tools/kb.py - no map row» (the literal `python tools/kb.py check`) | the same: one refused landing, one commit, one verifier round; v2 items 5 and 6 stay off master | `.claude/land-test-map:45` (`^tools/kb\.py$`) → add `tools/tests/test_workflow_hooks.py`; or a `NOT_READS` entry in `tools/tests/test_map_covers.py` for 6e00c48b7 `tools/tests/test_workflow_hooks.py:1433` |
| A3 | TK-1090 and TK-1093 cannot both land: `test_alpha_hooks.py::SessionStartCost` fails 2 of 9 on the merged tree — «more than 3 git processes …: 4» (`tcv3-cost.log`). Each passes alone, so each holds LAND | the second of the two is refused (90–170 s), plus a commit and a verifier round | a3586056b `tools/tests/test_alpha_hooks.py:1697` → the bound is 4, the fourth call named (trunk membership); or a6de0d461 `tools/portable-workflow/hooks/session_state.py:128-132` → no fourth process. Put it in the branch that lands second |
| A4 | TK-1090 brings two seconds-bounds into the landing set after TK-1093 took the old ones out: a6de0d461 `tools/tests/test_subagent_start.py:342` (`dt < 0.4`) and `:375` (`< 1.0`). This class already lost two landings (27 min, `land-1085.log`; 44 min 53 s, `land-1090.log`) | a landing refused by machine load: 90–170 s on srv, 28–51 min on `--local`; after the freeze nobody removes it | `@pytest.mark.timing` on both (or `tools/tests/fakeclock.py`). Same file and same commit as A1: no extra round |

Order that needs the fewest rounds: TK-1093 lands as it is (its tree is master + TK-1091, which I did not test beyond these two selections); one commit on TK-1090 with A1 + A3 + A4, one verifier pass; one commit on TK-1092 with A2, one verifier pass. Three landings on srv at 90–170 s each.

Not in A, though it lands today: the silent degraded mode of the TK-1090 session state (item 2; 6 of 6 runs at the load peak). It refuses nothing and costs no landing; what it costs is a wrong branch list after a compaction on a loaded PC, with no line saying so. One printed line would fix the silence; I leave it to the coordinator whether it rides in the A1 commit. It is B1 below.

## 6. Part B: backlog (a list, not done now)

Under the owner's freeze rule a B item becomes a task only when its failure costs measured research time. Each line carries the count that would trigger it.

- B1. a6de0d461 `tools/portable-workflow/hooks/session_state.py:47-56, :243, :149` → a «degraded» line when the git budget is spent, order by the mtime of each worktree's `HEAD` file, native children in «Live children». Count: 6 of 6 degraded at the load peak, 6 of 6 clean off it.
- B2. `tools/land.sh:179` + `.claude/hooks/land_gate.py:48` → the LAND row is written only when `land.sh --check` with the static gates passes on the merged tree. Count: 4 of 4 refused landings and 2 of 3 waiting heads held LAND. On srv the price of this hole fell from 27–51 min to 90–170 s a time.
- B3. `tools/land.sh --preflight` → projection of every LAND head, one srv run. Count: 1 cross-branch failure today (A3).
- B4. `tools/portable-workflow/bin/land_lib.sh:85` → a constant `timeout` ceiling on the check and one row per attempt from the EXIT trap; the per-task line in `SessionStart` (§4). Count: 6 PC attempts of 28–51 min today; 0 expected on the srv path.
- B5. `tools/land.sh` → a queue file with one runner under a lock. Count: one chain lost at a session change, 2 landings never started, 1 run with no exit row, 2 suites at once on the PC.
- B6. TK-1092 item 6: 0–1 of 33 of the day's refusals removed; 8 of 58 refused rows keep their text. `shared_checks.py:264` could strip one leading `cd <path> &&`. Re-measure on the first research day: 32 of 33 came from work on the guard. Until then the card (`kb/task/TK-1092.md`, State) should say «safe, not yet shown to remove refusals», not «closed».
- B7. Item 4: the card half of `subagent_start.py` has no count yet. Trigger: after 20 child starts read the rows file; under 15 of 20 matched → delete the card half, as v2 said.
- B8. The typed `Speed:` base as a spawn refusal: do not build it (§4). It is not in the TK-1098 diff at `b4fe5400a`. The existing check gave 2 of today's 12 spawn refusals and 3 of 4 card lines «n/a».
- B9. Stop-hook refusals on the coordinator (11 since 17:00, 2 on a directory name read as a commit): covered by TK-1098 in flight («shown text counted not refused», «SHA is a repo commit»), which stands at RETURN. Nothing to add.
- B10. «After two attempts not a third» fires on a trunk re-merge and its re-verification: 4 of 12 spawn refusals, about 1 min each.
- B11. The 59 duplicate tests (3.2 summed seconds): fold into the next edit of those files, no task of their own.
- B12. Verifier round trips: 8 RETURNs, 170 min summed, median 14. Causes not classified; no change proposed.

## Development

- What works and why: the test step on srv (859 tests in 83 s against 27–51 min on the PC) and the install gate are on master since 22:25:59; from here a refused landing costs minutes, so the price of every item above fell 10–20 times. The pattern that held in v2 holds again: a check that sees the object (the merged tree, the clock of the script, the ref) gives a count; a check that reads text (a `Speed:` line, a LAND line, a command string) gives a label.
- What part of the weak pieces works: the TK-1090 session state is right in 6 of 6 runs off the load peak and puts the five LAND heads on top — only the degraded mode is silent. The TK-1092 allow-list is sound against every probe of its verifier — it just meets no command an agent really sends. The `timing` marker of TK-1093 is the right home for the two TK-1090 bounds.
- Next variants: (a) land the union of the queue once after one srv run, the branches' merge commits kept in order; (b) the verifier works on the projected tree instead of the branch head, so LAND means «lands»; (c) the name guards off for reads for one day behind the trunk guard, counting what the git hook refuses; (d) the verifier's probe set saved as a test file at the first RETURN, so round two is a run, not a review; (e) the per-task lead-time line shown to the owner at every status answer, taken from the file, never typed.
- Outsider kept: the PC path. With children idle it ran the suite in 28 min; as `--local` with a ceiling and a narrow selection it is the fallback for an engine campaign on srv (the lock is held for hours) — not measured in that role.
- Not checked: the remaining tests of the projected tree; TK-1096, TK-1097, TK-1098 (in flight, two at RETURN); the RETURN causes one by one; the srv queue under two landings at once; whether 23:30 holds — it needs A1–A4 before the queue reaches TK-1090 and TK-1092, then 5 or more landings at 90–170 s each and a verifier round (median 14 min today) for every new commit.

Evidence files (scratchpad of the session): `tcv3-map.log`, `tcv3-cost.log`, `scan1.py`, `scan2.py`, `scan2.out`, `scan3.py`, `scan4.py`.
