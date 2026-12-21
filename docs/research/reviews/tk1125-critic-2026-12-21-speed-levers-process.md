# TK-1125 critic: where the evening's wall time went (21.12.2026, 17:30–22:35 GMT+4) and the levers ranked

Owner words: «короче найди все рычаги для ускорения в том числе тупорылые процессы типа - ждём пока вольётся в гитхаб, ждём очереди какой то бессмысленной»; «почему так долго. не рассаз а обоснование почему нельзя x10 быстрее».

Role: critic, Type: read. Nothing was changed outside this file. Times are GMT+4 unless marked UTC (srv and GitHub log in UTC).

Scope vs owner words: the owner asked for every lever, the stupid waits included (GitHub merge, queues), and for a reason why not 10×. Covered: commit timeline of every branch since 17:30 (111 non-checkpoint commits), 13 land logs, 100 GitHub runs, 5 Equiv records, 30 srv release builds (`/opt/rbuild/res`), the srv journal of the run units, `tools/land.sh` and `land_weight.py` gates. Not covered: the coordinator's own thread (dispatch decisions are seen only as gaps between commits), agent turn times inside a child, srv RAM.

Speed first: the audit itself is a read of logs (≈ 25 min); no run.

## 1. Sources and how the minutes were counted

- Commits: `git log --all --since="2026-12-21 17:30"` without the T3 checkpoint commits.
- Landings and refusals: `land-*.log` in the main checkout (mtime = the attempt).
- CI: `gh run list --limit 100` (createdAt / updatedAt, UTC), jobs of the run on `da5713e6b`.
- srv builds: `/opt/rbuild/res/*.{start,rc,out}` (start = scope start, rc mtime = end, `Finished release … in Xm`), srv journal `rbuild-*.scope` and `tk1125-*.service` start / Consumed lines.
- Engine lock: the Equiv records (`tk1125-equiv-2026-12-21-*.md`) and `kb/task/TK-1125/fill-cap/README.md:60`. The «656 s» wait named in the brief was not found in any record or log read; the measured waits are 148 s, 228 s and 143 s (below).

## 2. The five tasks: critical path to the owner's numbers vs bookkeeping after them

| task | start → numbers (measured) | numbers → landed (bookkeeping, measured) | what filled the path |
|---|---|---|---|
| Rule P on 0.1-s bars | 17:30 critic FIX on the prereg → 19:50 run tables = **140 min** | 20:09 reading fix → 21:25 landed = **76 min** | prereg loop 79 min (FIX → amendment → re-check FIX → amendment 2, 17:30–18:49); srv test gate 1 249 s «most of it the srv queue» (`bar100-fix.md:18`); build 6 min; run 21 min (15:26–15:47 UTC). After: land refused by the speed gate 20:22, Equiv 27 min, master moved (coin ban landed 20:45), merge + re-Equiv 18 min, CI 8 min, land 2.5 min |
| Coin ban in Rust | 18:36 code → 19:31 engine pass = **55 min**; reviewed reading 20:31 | 20:31 → 20:45 = **14 min** | three failed srv test rounds (14:31, 14:38, 14:55 UTC: test, format, test) before the CI gate; critic 13 min; reading fix 47 min |
| Fill cap | 20:06 code → 20:41 pass; final labels 21:52 = **106 min** | 21:52 → 22:10 = **18 min** | 6 srv builds (16:15–17:21 UTC); lock waits 228 s + 143 s (offstop held the lock); critic FIX 14 min, fix 35 min, re-check FIX 15 min, labels 7 min; after: red CI on `f10d55c79` (master's new struct fields), CI 7 min, land 2 min |
| Engine dump-site (+ loud-fail) | 19:50 stage clock → 21:18 bench = **88 min** | 21:18 → 21:41 = **23 min**; loud-fail 21:34 code → not landed at 22:35 (**≥ 60 min**) | 6 dump-site builds (16:02–16:53 UTC); after: land refused 21:29 (Equiv line not in `docs/research/reviews/`), the record commit voided the LAND, new verifier 21:38, land 21:41. Loud-fail: master merge 21:43 → red CI (semantic conflict) → fix → Equiv 22:14 (builds 17:51–18:09 UTC, 23 min) → master moved again (fill cap 22:10) → merge 22:24 → red CI again (field twice) → re-Equiv pending |
| Offstop run | 19:44 prereg PASS → 21:46 LYN-out tables = **122 min** | reading critic FIX 21:58, fix 22:02; S-coin / S-part still running at 22:35 | gap 19:44 → 20:42 before the run branch existed (**58 min**; rule-P code was ready at 19:50, its reading fix at 20:09); build 20:50–20:57; run 33 min (20:57–21:30); LYN-out set run after it, 23 min (21:23–21:46) |

Fill realism (landed 19:01) is outside the five; its land cost a conflict refusal 18:57 and a new verifier for the merge commit (18:58 → 18:59:49).

## 3. Levers ranked by minutes

Columns: minutes lost tonight (label) · on the path to numbers (P) or bookkeeping after numbers (B) · what the current step protects · the change · risk.

| # | lever | minutes tonight | P / B | what it protects | the change | risk |
|---|---|---|---|---|---|---|
| 1 | Critic → fix → re-check loops are serial; 5 of 5 result readings came back FIX the first time | ≈ 250 min of branch wall (measured: rule-P prereg 79, offstop prereg last loop 26, coin-ban reading 60, fill-cap reading 71, offstop reading 16); avoidable ≈ 60 (model: one re-check round of ≈ 15 min fewer per result) | P | wrong labels to the owner: tonight's findings were real (C4 hidden by a precondition, split-exit rest uncapped, 448 stop exits over 100 %, selected-only leg read as inside) | executor checklist in the agent file from tonight's recurring findings (every rule's label printed, FP / FN axes, every exit kind stated capped / uncapped, selected-only legs capped at «partly»); the critic writes its record lines (scope, speed, FP / FN, drop basis) in the first commit (5 extra format commits tonight, each cancelled a CI run); text-only FIX items of a prereg recorded as an amendment while the build runs | checklist becomes box-ticking; the critic stays mandatory, only the repeat round goes |
| 2 | Re-merge after every landing + semantic conflicts from struct literals in tests (`RunArgs`, `Fill`, `PosIn` built by hand) | 4 red CI runs (master `53309a3ae`, `3abcf78a9`, `f10d55c79`, `1797a205d`); master red 34 min (17:47 → 18:21 UTC), when the rule is «red = a fix task before more merges»; each red branch ≈ 12 min (fail 2 + fix 3 + rerun 7, model) → ≈ 70 min | B (master red blocks every landing) | nothing: a new field breaking every test literal is noise, not a check | test constructors (`RunArgs::for_test()`, `..Default::default()`) in `pool_tests.rs`, `barsdump_tests.rs`, retune tests; land.sh refuses a head whose CI ran on a tree that does not contain the current master (land merges master, pushes, waits once) — this catches what landed `53309a3ae` red | low; one more CI cycle when master moved, instead of a red master |
| 3 | Coordinator dispatch: a run waits for its dependency to be reviewed / landed instead of its code commit | offstop: 58 min measured gap (19:44 PASS → 20:42 branch); 52 min of it after the rule-P code commit (19:50) | P | the run uses reviewed code | rule: a run depends on a code SHA, never on a landing or a reading; spawn when the SHA exists (the offstop branch was in fact cut from the unlanded `9d90b3d9e`, 33 min after it) | a later code fix in the dependency → rerun (tonight's rule-P reading fix was text only) |
| 4 | land.sh speed gate (gate 3) fires on the word «speed» in any commit subject of the branch, critic records included, and on non-speedup engine branches | rule P: 27 + 18 = 45 min (measured; the trigger was `1f8f71b0b` «record lines (scope, speed, FP / FN, drop basis)»); dump-site: 12 min (record had to move into `docs/research/reviews/`, which voided the LAND); loud-fail: 23 min measured + one re-Equiv pending (≈ 20, model). The offstop-lyn branch carries the same trigger (`cfbfe5c3a`) and Rust (`--lot-drop-file`) — it will be refused next | B | a speedup must keep output byte-equal (row #58) | gate 3 reads only the subjects of commits whose own diff touches `.rs` / `Cargo.*` / `src/`, plus the branch name; an Equiv line stays valid across a master merge that is a clean `git merge-tree` of (Equiv sha, master) with no `src/` change of its own; Equiv line accepted from `kb/task/TK-N/**` READMEs too | a real speedup under a neutral subject passes without Equiv — possible today as well; the verifier still reads the diff |
| 5 | Engine lock + «one engine at a time» while passes use 2.1–4.6 of 8 cores | lock waits 148 + 228 + 143 s = 8.7 min (measured); offstop sets ran one after another: 33 + 23 + 15 min wall at 70 / 69 / 67 CPU-min (measured CPU / wall = 2.1 / 3.0 / 4.6 cores); two sets at once ≈ −25 min on the offstop path (model) | P | wall numbers comparable as speed measurements; RAM | slot semaphore (2–3 slots, threads sum ≤ 8) in place of the exclusive `flock /data/p42-engine.lock`; exclusive only for a run whose wall is the measured result. Open owner question already on record («allow 3 engine passes at once», coordinator's model 1.5 h → 35 min) | wall numbers become flags, not speed numbers (already so for Equiv); peak RAM 5–7 GB a pass × 3 (MemoryMax 40G, srv RAM not checked) |
| 6 | CI wait before each land | 5 GitHub-gated landings × 7–8.5 min = ≈ 38 min (measured), +7 min re-run for the record-only head `40f536c4d` | B | a red master | (a) docs / kb / reviews-only commits after a green code SHA inherit its CI (the `anchored_line` rule land.sh already uses for Equiv); (b) branch gate = ubuntu GC + Quality; windows and the one-worker job on master only (windows tests are the floor job: build 1 m 56 s + tests 179 s, job 6 m 41 s vs ubuntu 5 m 02 s) → ≈ −1.5 min a landing; (c) «land without waiting for GitHub» is the owner's open question — tonight 1 of 5 landings turned master red (measured) | (b) a windows-only break found after the merge; (c) a red master |
| 7 | srv release builds: 2 slots, no cache by tree | 30 release builds 14:00–18:31 UTC, 219 slot-min (measured); both slots busy back-to-back 16:19–16:57 UTC (12 builds in 38 min); 2 identical binaries built twice (md5 `e0ec8636…` at 16:07 and 16:43, `a28f50d3…` at 18:01 and 18:08) = 13 slot-min; one build is 5.5–10.7 min on the path of every run and every Equiv | P | the binary matches the tree | rbuild cache keyed by `git rev-parse HEAD^{tree}` + profile (install a copy if the md5 exists); land.sh starts one build of the new master right after a landing, so an Equiv builds only its head; a third slot when free RAM allows | none for the cache (the tree fixes the source, the toolchain is pinned on srv) |
| 8 | land.sh local checks run after CI is green | 8 landings, check walls 109 + 82 + 56 + 118 + 131 + 152 + 127 + 124 s = 15 min (measured; `land_pytest` 33–138 s) | B | python tools tests on the head | run `land_pytest` while CI runs (same SHA), land = merge + record only | none if the SHA is pinned |
| 9 | A new verifier after a record-only commit or a clean master merge | fill realism 2 min, dump-site refusal cycle 12 min (21:29 → 21:41), rule P new LAND after the merge (21:21) → ≈ 15–20 min (measured gaps) | B | a verifier read every byte that lands | `land_weight.py` docs-weight allowlist gets NEW files under `docs/research/reviews/` (added, not modified); a LAND carries over a clean `git merge-tree` master merge when the head's CI is green | a review record lands unread by a verifier; its Equiv line is machine-checked anyway |
| 10 | srv test gate before В-355 (until 19:50) | rule P 1 249 s mostly queue (measured); coin ban 3 failed srv rounds | P | — | done: the gate is GitHub CI since 19:50 | — |
| 11 | Children restarted at the 265k context limit | 4 commit subjects since 13:00 mention context / resume (measured count); cost per restart not measured (5–10 min, guess) | P | — | split a task at brief time (> 5 files or 2 independent parts), as the workflow already says | — |

## 4. What tonight's five tasks would take with the safe levers (model)

Safe = 1 (checklist, one re-check fewer), 2, 3, 4, 6a/b, 7, 8, 9 and 5 if the owner allows it.

| task | to numbers now (measured) | with levers (model) | after numbers now → with levers |
|---|---|---|---|
| rule P | 140 min | ≈ 70 (prereg loop 79 → 40, CI 7 in place of the srv gate 21, build 6, run 21 → 12 with two passes at once) | 76 → ≈ 12 (no Equiv, CI 6, land 1) |
| coin ban | 55 (+60 reading) | ≈ 40 (+45) | 14 → ≈ 8 |
| fill cap | 106 | ≈ 75 (no lock waits, cached builds, one re-check fewer) | 18 → ≈ 8 (no red CI) |
| engine dump-site | 88 | ≈ 75 (bench builds in a free queue) | 23 → ≈ 8; loud-fail ≥ 60 → ≈ 15 |
| offstop | 122 | ≈ 50 (dispatch 58 → 5, two sets at once 56 → 30) | — |

The evening (17:30 → 22:35, 5 h with tasks in parallel) → ≈ 3 h to the same numbers (model), ≈ 1.7×. Bookkeeping after the numbers drops from ≈ 3 h of branch wall to ≈ 1 h (model); most of it is off the owner's path already, except where a red master or a pending land blocks the next run.

## 5. Why not 10× (the floors, per result)

- Engine CPU: offstop 67–70 CPU-min a set, bar100 76 CPU-min (measured) → ≥ 9–10 min each on 8 cores even at 100 % use.
- One release build of new code: 5.5–10.7 min (measured, single crate, srv); a new code state needs one.
- CI: ≥ 5 min (ubuntu job measured 5 m 02 s; windows tests alone 179 s) per code SHA, partly parallel to the run.
- Critic reading 12–15 min (measured 19:31 → 19:44, 20:41 → 20:55, 21:46 → 21:58), and every result tonight needed one fix (10–35 min) plus a re-check (≈ 15 min).
- Owner decisions are sequential: LYN excluded (В-356, 21:19) after seeing fill realism and coin ban → the LYN-out runs follow it.

Floor for one result ≈ build 7 + run 10 + critic 13 + one fix 15 + re-check 10 ≈ 55 min (model), against 88–140 min tonight: ≈ 2× per result, not 10×. 10× would need the critic loop and the build gone; that removes the checks that found an error in each of tonight's five results.

## 6. Seven moves

1. Speaker off: the brief's «known waits» were counted, not taken: the speed-gate trigger confirmed (`1f8f71b0b`), the «656 s» lock wait not found (measured waits 148 / 228 / 143 s), «CI 6–8 min» confirmed (7–8.5 min), «srv builds 6.5 min» confirmed as 5.5–10.7 min.
2. The question vs the number: the owner asked why it is slow; minutes on the path to numbers and minutes of bookkeeping are split, because only the first delays what he sees.
3. The object: wall minutes of commits and units; a child's thinking time inside a gap is not visible, so gaps 3 and 11 carry their cause as partly unseen.
4. Whose words: «speed» inside critic subjects is our own record-form word (the hook asks for a speed line), and it is what trips our own gate.
5. What the bar sees: land logs exist only for attempts; a land never tried is not counted.
6. The sum opened: § 2 by task, § 3 by lever; branch-wall minutes overlap across parallel tasks and do not add to the evening's wall.
7. Pushed the other way: the critic loops look like the biggest waste but they caught a real error in 5 of 5 results; they are the floor, not a lever to cut.

False positive: 1 lever of 11 counts protection as lost time — the critic loops (≈ 250 min branch wall); only ≈ 60 min (one repeat round) is marked avoidable.
False negative: n/a — not countable from logs: coordinator thinking, agent turns and the rbuild queue wait before a scope starts leave no timestamp, so the lost minutes are a lower bound.

Drop basis: nothing dropped; levers 10 and 11 stay in the table with their labels.

Verdict: an audit record, no PASS / FIX on a result; the lever minutes are measured where marked, the five-task totals are a model.
