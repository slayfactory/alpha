# TK-1116 · turbo-critic · scope of the speed work: which planes the morning test reaches, K's keying, the answer on «при базовых устоях» (16.12.2026)

Owner words: «нет я скорее не про это. в пробоя тоже можно переебать все сверху на голову при базовых устоях» · «я хочу выбрать например новые признаки с новым кодом и чтобы это было невъебенно быстро» · «потом как я приду утром - поставим что то считаться проверим как это быстро, если например другую плоскоть берем незнакомую» · «все вопросы мне закрывает критик. важные и сложные - супер критик».

Object reviewed: the scope question of my record `tk1108-turbo-critic-idea2answer-2026-12-16.md` (framing check, row «при базовых устоях»), against the X note (`kb/task/TK-1115/ext-entries-check.md`, branch `worktree-agent-af9af4bc581eb8fa1`), the L card and build log (`kb/task/TK-1115.md`, `kb/task/TK-1115/build-u16.log`, branch `worktree-agent-a6fea7bc0712c07b4`), and K's uncommitted tree (`.claude/worktrees/agent-a5ffddb5175e2be7d`: `src/breakout/xgrid/cube.rs` 930 lines, `cube_tests.rs` 486, `tools/p42/tk1116/`). A design review of a tool; no trading result.

Labels: «измерено» = read from a log, a file or a count named here; «модель» = counted from measured inputs; «не проверено» = not run.

## Verdict

**FIX (one addition to K, one missing link for X), DO on the rest. No re-key of K.**

1. The question does not block anything and I close it with a default (section 3). The two readings differ by 2–3 executor-hours, so both are served.
2. K as written is not tied to «the current signal set». `xcols --table <any table> --cube <dir>` writes the cube in the producer pass, stamped with the table's `rows_key`. A new signal set needs that pass anyway for its native columns, so the cube adds only its file writes and disk.
3. K's real gap is resolution before the signal. Of ≤ 22 GB a set, 0.1 GB (the 1-min pre bars) is data a `signal`-class feature may read. The 1-s detail is all after the entry. A new entry feature that needs ticks finer than a minute falls back to the 158–371 s native lane.
4. The list lane (X) does not yet reach the idea lane. `idea.sh` reads batch directories (`{w}/batch/super`); X proved `P42_XTABLE` only, on 2 windows.

Cell of «a level definition or a trigger is an input file»: true+ for a list made by phase 1 (279 signals, 2 windows, md5-equal); not placed for a list from new code. A label, not a closure.

## What was read and counted for this review

- srv at 00:47 UTC: load 11.3, `/data` 120 GB free of 394. `/data/tk1116/` holds the lane scripts only, no cube yet. K's tests exited 0 at 04:41 local and its binary was queued at 04:42. X's chain 5 with the branch binary is running.
- Tick stores by `ls`: 93 329 + 107 831 + 195 132 day files (the first two are symlink trees); 571–593 coins; BTC 187 + 367 days. Distinct coin-days ≈ 277 000 («модель»: the two real stores minus about 11 000 of overlap).
- L's set `u16` (`build-u16.log`, «измерено», load 7–20): 16 batch tables 222.6 s (7.3–16.9 s each), native columns 106.2 s, 1 944 rows, y10 table 250.9 MB.
- X (`ext-entries-check.md`, «измерено»): y10 34–40 s by phase 1 and 30–40 s by list; m03 12–14 s and 11–13 s.
- The phase-1 dump `short-sigsx.csv` of y10: 238 candidates with `dist_e8, level_px_e8, born, end, first_bar, natr_e8, members`.
- Inputs of phase 1: daily aggTrades zips and `.b42` stubs of 61–69 bytes per coin. No bar panel readable from numpy was found («не проверено» that none exists).
- `idea.sh:69` imports through `--from-ftab` only (a value column as a mask); it has no fire mode and no `wt` mode.

## 1. The planes and the clock of each, by morning

| # | plane | route | save → answer | status |
|---|---|---|---|---|
| 1 | filter: value column from a file or the signal list | L, `idea.sh` | **7.7–11.9 s** (10 runs, 16 windows) | «измерено»; reachable once the rework lands |
| 2 | portfolio keys `c m mm s_glob w ww p busy reentry ln cd` | spec axes | **6.2–6.6 s** for 72 576 variants | «измерено»; reachable |
| 3 | exit by the existing grid and the 115 native rule columns | spec axes, `xr` | 6–7 s, +8.7–9.7 % a rule value | «измерено»; reachable |
| 4 | stake: a weight column, axis `wt` | same import as 1 + one spec line | 8–13 s («модель»; +5.45 % a weight value «измерено») | reachable by hand; a `wt` mode in `idea.sh` is 0.5–1 h |
| 5 | feature from ticks before the signal, 1-min detail, and BTC | K pre bars → `feature(w)` | 8–12 s («модель»: 0.2 s numpy on synthetic + lane 1) | borderline: the cube pass, its gate and the wiring are 3–5 h |
| 6 | feature from ticks before the signal, finer than 1 min | not in the cube | 158–371 s, native lane | **gap**; closed by `pre1s` below, about 1 h |
| 7 | new exit rule from new code (fire column) | `--from-xe`, by hand | 89–105 s + 1–5 s («модель») | reachable slowly; seconds only after the fill index is wired at `plug.rs:473–510` |
| 8 | level by a new key value of phase 1 (`tf k d n_bounce tau e …`) | `build_set.sh` | **328.8 s = 5.5 min** a value, then 8–12 s a feature | «измерено»; reachable today |
| 9 | level or trigger from new code as a list `id,sym,sig_ms,side,lp_e8` | X → tables → producer | 5–12 min a list («модель»: 16 × 12–37 s + 106 s); 2 tables «измерено» | reachable if the two links of the FIX list are done (2–3 h) |
| 10 | NATR stop, moving ladder, trail, third lot, limit or maker entry, second leg, long side, order book | format + kernel | days each | not a plug |

Count: 4 clocks measured (1, 2, 3, 8), 4 model (4, 5, 7, 9), 2 absent (6, 10).

- If the owner picks from row 10, the answer is hours of work, not a clock. Say this before the test starts.
- Row 9 has a second limit: the author's program needs an input. Today that is the phase-1 candidate dump, or after K the `tk_t` index (exact print ms after the entry, for a delayed or retest trigger). A level found by its own scan of all coins needs the bar panel (4–6 h «модель», source unresolved).
- The morning clock is fragile in three places. A lock wait of 28.8 s was measured in L when another executor held the engine. The tables (2.4 GB) and the cube must be in the page cache. A first-ever run of a plane is slower.

## 2. K's keying: change it or not

| design | GB | executor-hours | what a new signal set costs |
|---|---|---|---|
| K v1 as written (per table row, in the producer pass) | path 6.05 + pre 0.10 + index ≤ 16 («модель», upper) = ≤ 22 a set of 1 944 rows; 4–5 sets fit 120 GB | in flight, 1 416 lines written, tests green | one producer pass, 106 s «измерено» without the cube writes; the writes are not measured |
| dense 1-s store of every coin-day | 277 000 × 86 400 × 36 B = **862 GB** | — | does not fit, ×7 the free disk |
| lazy 1-s store of the coin-days touched | 7.9–9.7 GB for this set (2 541–3 100 coin-days × 3.11 MB) | 8–12, a rewrite of the writer and a slicer | saves ≤ 106 s a set, and 0 s while the native columns are produced |
| 1-min panel of every coin-day | 277 000 × 1 440 × 36 B = 14.4 GB | 4–6 + a decode pass of 6–90 min («модель») | serves row 9's input and market-state features; not a replacement for K |

**Decision: do not re-key.**
- The lazy coin-day store loses the bit-equal gate on the path (wall-clock seconds instead of entry-anchored bins, a partial first bin).
- It saves nothing while a new table still needs the producer pass and the table build (222.6 s).
- The overlap of coin-days between two signal sets is «не проверено».
- The term that dominates a new set is the table build and the tick decode, not the cube's keying.

**Tell the K executor now, to apply after the v1 gate is green (not an interrupt):**
- Add `pre1s_{last,hi,lo,sell,buy,cnt}`: 1-s bins of the 60 min before `sig_ms`, anchored at `sig_ms` and not at the entry. Size 1 944 × 3 600 × 36 B = 252 MB a set. `bars()` at `cube.rs:640` already takes a step, so this is about 1 h.
- Write the measured `tk_len`, `xs_len`, GB a row, and the pass wall with and without `--cube` into the card.

**After v1, not now:**
- A part selection flag, because a 10× superset table is 60 GB of path and does not fit with the index.
- The producer reading `btc/btc_close.bin` instead of decoding BTC days (−30 % of ticks, changes the default pass, md5 gate).
- One cube directory per set name, and a keep-last-N rule.

## 3. The answer to the owner's question (≤ 3 lines)

Fixed («устои»): the trade tape as data, the fill model (taker entry at the signal + latency, slippage, fees, funding), one coin a position, the short side, two lots, the 72 h horizon, the calendar and the isolation line.
Open at seconds: everything above the entry — filters, exits by rule, stake, portfolio.
Open at minutes, since X: the level definition and the trigger moment are a five-column file (5–12 min a list, 5.5 min a key value); nothing more is built for them until he names such a plane.

## Framing check (conditions the owner never said)

| condition | whose | effect |
|---|---|---|
| «устои» = data + fill model + position shape, with level and trigger left open | ours; his sentence also reads «the level and the breakout stay» | both readings get the same work except the two links of row 9 (2–3 h); done as a variant beside the literal reading |
| the list of «planes» (rows 1–10) | ours | he may name a plane outside it; rows 9 and 10 are the catch-alls, and a trigger without a level still has to write an `lp_e8` («не проверено» how the entry rule treats a pseudo-level) |
| the clock = saved file → answer | ours | his «проверим как это быстро» will be timed from his sentence; writing the feature is minutes of an executor on top. State both in the morning |
| «by morning» = 4–5 executor-hours from 04:50 local | ours | rows 5 and 9 are borderline on it |
| the set = one entry config, 1 944 rows, 16 windows, short | ours | a second set is 5.5 min and ≤ 22 GB |

## The claim, move by move

1. *Speaker off:* every clock of section 1 is tied to a log or marked «модель»; 4 of 8 clocks are measured.
2. *The question the number answers:* 7.7–11.9 s answers «a file-fed filter on a fixed signal set». The question asked is an unfamiliar plane, and for six of the ten rows the clock is not seconds.
3. *The object and the data:* a `signal`-class feature sees 0.1 GB of the cube; an exit rule sees the rest.
4. *Whose words:* «plane», «устои» as a list, and the save → answer clock are ours.
5. *What the bar can see:* X's «equal» was possible to fail and did fail on 5 of 7 list variants before the cause was found. It says nothing about a list from new code (`sig_ms` on a real trade, `lp_e8`, one `id` a level are the author's).
6. *The sum opened:* a new set is 222.6 s of tables + 106.2 s of producer, 68 % + 32 %; the cube's keying is in neither term.
7. *Pushed the other way:* the nearest working variant of «a new level fast» is not X but row 8 (a key value, measured, today), and the phase-1 dump as a ready candidate superset (238 rows for 199 signals on y10).

## FIX list

- `src/breakout/tick_cli/ext.rs:76–78` → the pair check: `(sym, id)` with an equal `lp_e8` accepted, a different price refused; add the repeated-level test (in flight; land it).
- `tools/p42/tk1115/build_set.sh` → a list mode: per-window csv through `--ext-entries`, no `--sig-cache`, with a helper epoch ms → grid ms.
- Before the list mode: one run of `P42_XBATCH` with `--ext-entries` on y10. `compute.rs:68–90` does not refuse the pair, but it was never run.
- `src/breakout/xgrid/cube.rs:182–200` → add the `pre1s_*` arrays (section 2), after the v1 gate.
- `tools/p42/tk1115/idea.sh:69` → after K: `feature(w)` gets `w.pre`, `w.pre1s`, `w.btc`; add a `wt` plan mode.
- Morning protocol: engine lock free during his test; tables and cube read once before it; one timed rehearsal of rows 1, 4, 5, 8, 9; the table of section 1 handed to him with the row-10 list.
- To the owner in the morning, one line: «Уровень и триггер оставил открытыми как файл из пяти колонок (минуты на вариант), сверху всё за секунды; если устои для тебя — именно уровень и пробой, скажи, и список-лейн останется как есть без развития.»

## Record lines

Scope vs owner words: the minimal version for «новые признаки с новым кодом … невъебенно быстро» and an unfamiliar plane in the morning is L + K v1 + `pre1s` + the two links of row 9. No re-key of the cube, no coin-day store, no bar panel, no superset table and no kernel work until he names the plane.

Speed first: no engine run, no build and no decode was started. The counts came from `ls` of three store roots, one `du` through `systemd-run` at idle priority, two logs and K's working tree; about 10 s of srv time in all.

Common part not blocked: the question on «при базовых устоях» holds nothing. L, K and the parser change are the same under both readings; the readings differ by rows 8–9 only.

False positive: n/a — a tool review, no trading result. The analogue, graded: of the 8 clocks, 4 are measured and 4 are model. The «by morning» of rows 5 and 9 rests on work not yet run (the cube pass; the batch mode with a list). X's «equal» covers 279 signals of 2 windows on one entry line.

False negative: n/a — no trading variants. The analogue: the slower routes that must not be dropped for being minutes — row 8 (a phase-1 key value, 5.5 min, measured, works today) and the phase-1 candidate dump as input of a list. Both are steadier than the list lane from new code and lose only generality.

## Development

- **What works and why.** Everything above the entry is a column or a spec axis, so its cost is the sweep. The level and the trigger are a file, because the table path after phase 1 does not depend on how the signal stream was made (X, md5-equal).
- **Next, in order.** Land the parser change. Run the `P42_XBATCH` + list check on y10. Add the list mode of `build_set.sh`. Finish K v1 with its gate, then `pre1s`, then the `feature(w)` wiring. Rehearse the morning rows.
- **After his morning words.** If he names a level plane: the phase-1 dump as a superset with level attributes as columns (a level definition becomes a mask, seconds), then the 1-min panel (14.4 GB) for levels found by new code. If he names an exit shape of row 10: a part of its own, with the engine reference first.
- **Outsiders kept alive.** The lazy coin-day store, once two or more signal sets exist and their coin-day overlap is counted. The BTC closes read back by the producer (−30 % of ticks). The fill index in `plug.rs` for fire columns at seconds. The part selection flag for a 10× superset. The trigger without a level (pseudo-level `lp_e8`), one check. The long side.
- **W stays ahead of wide use.** Minutes-a-level plus seconds-a-feature multiplies the trial count by the number of signal sets; the family-wide null has to count sets too.
