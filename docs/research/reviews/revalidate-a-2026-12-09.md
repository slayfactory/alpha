# Re-validation A — the pressure task (remaining work) + the lever / mechanics cards, 09.12.2026

One-time Fable critic `thr_jj973hekzu`. Owner 09.12 (verbatim): «пусть фейбл критик проверит и перевалидирует все задачи поставленные что остались». Earlier the same day: «дай пройтись критику фейблу по задачам и разъебать».

Read before any other critic's file: the handoff (16:45 block + the 13:38 / 14:23 UTC lines), `.claude/preferences.md`, В-263 / 264 / 266 / 267, the pressure-task card and amendments 5–11c on the executor branch (`bb/tk-968-pressure-park-full-windows-v1-thr_hygf2255ba` @ 217d15af4), `prereg.md`, `q12.md`, `q3.md`, `snapwarm.md`, `d9chain.sh`, `p3chain.sh`, `q1.py`, `lib968.py` (Boot, xw), the inputs of `cells.py` / `cells3.py` / `tight_stop.py` / `adv_eq.py`; the four cards of item 2; srv read-only 14:27–14:50 UTC (logs, marks, process list). Opened afterwards: the Fable re-review (third pass + part 2), its adjudications, the amendment-12 critic file, the live critic's handoff. Diff — last section.

Claim labels: **code** = read in the code / git, **measured** = read or computed on srv today, **card** = card or log text only.

## Answer first

1. The pressure task has produced no new verdict since the morning: 12 amendments, 33 accepted FIX, 6 executor handoffs, the chain restarted at 10:48, 13:36 and 14:07 UTC, and its first step (the D9 refit `q1`) has never finished on the D9 data (measured: `full2/` holds only `.done-evaa / merge / annot` at 14:34 UTC).
2. Two ordering defects keep everything the owner was promised behind work he did not ask for: the engine inputs are written after hours of descriptive bootstrap tables (R1), and the stop-coming actions and all of P-3 wait behind the repairs of the eat model (R2). Both sent to the executor and the live critic at 14:45 UTC.
3. Of the remaining steps only two can still give the owner something to trade: the **tighter stop after the stop-coming fire** (P-3) and the **path of the 3 minutes before the signal** (never tested). Everything else can only return «не работает», «мало сделок» or «не читается» by construction — rows below.
4. The four cards of item 2 are all finished or dead; none is running.

## Table — every remaining item

| # | item (plain words) | still needed for the owner's question? | what it can return by construction | shortest path — waste, order, missing | card status true? | verdict · ONE next step · ETA (оценка, GMT+4) | claim |
|---|---|---|---|---|---|---|---|
| 1 | P-2: the same 366 windows of 2026 replayed from an empty book (as 2025 sees it) vs the snapshot book | yes — decides whether «nothing at the signal» on warm books (all of 2025 + 754 of 1 120 setups of 2026) is a real «no» or a blind check | «data usable» / «data not usable»; never a tradable true+. Stop cells are blind (6 stops in the exact set) — the amendment says so | extraction done 366 / 366 (14:17 UTC), features 88 / 366 at 14:34 (5,5 per min). Missing: the consequence written BEFORE the read — if > 30 % of walls are missed, the at-signal history shrinks to 115 trades / 6 stops = «мало сделок», and the question moves to forward CryptoHFTData days (snapshot books), not to more history runs | true (running) | **keep** · U8 / U9 print fixes, then the critic reads `report.md` · report 19:50, read 20:30 | measured |
| 2 | chain step `q1`: refit on the corrected windows (116 of 1 890 setups changed), signal models, stop-coming fires | only two outputs are needed — the skip scores and the stop-coming fires of sets N, A. The rest reprints tables whose reading a 6 % data change cannot move (at-signal AUC was 0,40–0,55) | at the signal: «не работает» or «не ясно: данные» (item 1 decides); no true+ | **R1**: `q1-fires.pkl` is written at the last line (`q1.py:351`) after 152 bootstrap CIs of 2 000 draws + 304 of 500 over 0,2–0,6 M frames (per-draw loop, `lib968.py:195-209`); the previous run: 2 h 48 min unfinished. The cells read only N, A | «q1 reruns» is true; the hidden part: hours before the first engine input | **fix** · fires pass first (N, A, no CIs) → `.done-q1`; tables beside · fires 40 min after the restart | code + measured |
| 3 | `q2` / `q2b`: does the park predict the eat of the wall better than «price at the level + sells into it» | not asked by the owner in this task (his words: the park of pressure robots, 3 min before / setup / 3 min after). It is our gate for item 6 only | AUC — «yes» by construction (the wall is nearly gone 2 s before it is gone); precision 2026 — unreadable now (score = 1,0 on 96 % of setups, ties broken by calendar) | holds the whole chain (`.go-q2` shim, one PS for FIX 25 / 27 / 31) although items 4, 5, 7–10 do not read it | true (held) | **fix** · run after batch A with U1 (a, b) + U7 only · 1 h after batch A | code + card |
| 4 | engine batch of skip / exit-all / cancel lot 2 at the stop-coming fire (+ price-move twins, lot ×1,5 post-hoc) | yes — В-267 orders the re-read of these verdicts | skip: scores with AUC ≈ 0,5 → the pick is a random selection: «не работает» or a chance pass, no true+. Exit / cancel: before the fix the exit turned stops into small minuses (28 → 22, 20 → 16 stops; small-minus $ −240 → −345, −307 → −500) with Δ ≤ 0 → «не работает» by the sign of Δ; the new information is the stops line vs a random exit at the same delay | **R2**: held behind `.go-cells` (eat repairs) with no eat dependency; an engine batch = 6 min | true (blocked), cause not on the card | **fix** · split `cells.py`: batch A (q1-only) → engine now · 10 min after the fires | code + measured |
| 5 | random-selection runs (400 draws through the engine) and the read by В-267 | yes | the verdict cells of item 4 | engine cost is small (measured on the stopped batch: 65–68 s per window for 2 000 variants → ≈ 6 min for 2025, ≈ 12 min for 2026); the cost is the PS / critic loop. **R5**: no random run for a family whose Δ ≤ 0 in the read year and which does not cut both cost lines; power line from the same draws (p95 − p50 in $ and in net stops), no new run | true | **keep** · U4 slot-wise draw PS (alone, not with the eat FIX) → rows → nulls → read · 22:00 | measured |
| 6 | entry (whole stake) and lot 2 at the eat-model fire, 30 causal cells × 2 engine modes + their random runs | no — our own sub-question. Entry at the eat fire already has 3 engine tests: 0 of 96, 0 of 48 pass, and the first cells of this task lost to base and to one-lot base | 2026: «не читается» (saturation puts the fire share at 96 %, outside the band) whatever else is fixed; after 4 more repairs (U1 a–d, U3, T1 a–d, T7) — any cell, at best «кандидат, без движка» | **R4**: the gate of the first critic (run the engine only if the park beats the simple rule at equal counts in both years) was overridden by a «go»; bring it back | card: «in chain» — true; «не проверено» stays the honest label | **drop from the main path** · equal-count table on the raw margin; engine only on a pass · with item 3 | code + card |
| 7 | P-3: stop to the entry price at the fire | owner asked for it; the answer exists | «мало сделок»: at the fire the short is already 31–136 bps against the entry (smoke: 16 of 16 and 4 of 4 lots past the entry; Fable post-hoc: 0 in-profit fires in 20 of 24 cell-years) | the gate of amendment 11c already skips the grid and the random runs; the 36 engine variants only print the counters | pending on the card; the mechanism is known | **close** · report the mechanism line to the owner now; counters follow with batch A | card (smoke + Fable scripts, pre-fix data) |
| 8 | P-3: half exit at the fire | owner asked for it; NOT in any batch (`x2c` cancels an unfilled lot 2 only) | half of the full exit's effect on the same trades (the trade stays open, no slot change): the full exit was 0 $ / −236 $ → half exit ≤ 0, stops n unchanged | no engine key needed: one post-hoc line from the per-lot money of the existing exit cells (`short-lots.csv`) | «не проверено» — true | **fix** · add the line to the batch-A read · with item 5 | code + card |
| 9 | P-3: add-on lot on trades in profit with no fire | weakly — the «no fire» condition removes 0–6 of 65 rows, so the 12 cells = 2 row sets = «в прибыли на + 60 с / + 180 с», a price rule; the pressure part cannot be tested by it | «= плечо» or «кандидат (правило цены)»; an earlier add-on test ended as equal to base ×1,5 at the same margin | keep it to the two price-rule cells; do not hold the report for it | true | **keep, minimal** · 2 cells + their random run · with item 5 | card |
| 10 | P-3: tighter stop (entry + 100 / 150 bps instead of 250) from the fire on | **yes — the one action with room**: the fire comes at 31–63 bps against the entry in the owner window, 12 of 28 and 8 of 20 stops sit in the 21 fired trades per year | true+ candidate or true−; the price-move twin tells whether pressure adds anything over price | **R3**: the post-hoc table needs only fires + frames; it waits behind q1, q2, q2b, cells, eng2 (`p3chain.sh:34`). Run it now on the pre-fix fires as a labelled screening | pending (critic FIX on the fire price open) | **fix** · run `tight_stop.py` on `/data/tk968/full` now · 20 min after the FIX is in | code |
| 11 | pending amendment for Fable FIX 25–33 | partly | — | one blocking PS mixes three unrelated things. Split: (i) U8 / U9 → P-2 read (first to arrive); (ii) U4–U6 → random runs of batch A and P-3; (iii) U1 / U3 / U7 → eat only, after the gate of item 6. Speed FIX (bootstrap matrix) becomes optional once R1 is in | true | **fix** · three small PS in that order · (i) 19:30, (ii) 21:00 | code + card |
| 12 | MISSING: the path of the 3 min before the signal | **yes — the owner's «за 3 минуты до сетапа»**: the signal models see the value at the signal + max / min of the window (`q1.py:40-41`); mean, trend, time-on share were never tested (amendment 5 item 7 «not checked») | any cell; a real stage-1 test with 20–28 stops per year sees AUC ≥ ≈ 0,62 only (stated as the power) | **R6**: from the frames cache, trade-level fits ≈ 1 s each; after the P-2 read (if walls are missed on warm books → non-wall families / exact windows only) | not on the card | **add** · one stage-1 pass, sets N / A, 3 aggregates per feature · 40 min after P-2 | code |
| 13 | lever matrix (4 bases × 11 levers) | no further work | — | finished 06.12: branch merged, Chronicle L-757, registry updated; its numbers are 2026 only, old rule (two halves + drawdown), superseded by the 2025 check and the random-×1,5 recheck | **false** — «running», nothing runs (thread idle) | **close** · set the card to done · 1 min | code (merge ancestry) + card |
| 14 | premium / funding at the entry, lever P5 | no further work | — | finished 06.12: merged a4196cb08 with the verifier's PASS. Registry row still says «candidate»; measured today (below): the ×1,5 half is not above a random ×1,5 in either year, the ×0,5 half is ≈ 0 $ | **false** — «running» | **close** · card done; registry row P5 → «не ясно: ×1,5 = плечо; ×0,5 ≈ 0 $» · 2 min | code + measured |
| 15 | plausibility of the mechanics / backtester | closed by decisions | — | finished 01.12 (merged, L-581 / L-583: old base honest number +137,8 / +133,2 $ vs engine +477,5 / +91,9). Its open questions were answered by the owner: latency = 4 ms (В-162; 07.12 «наша задержка 4 мс»), tariff = п. 12. Real fills cannot be checked on history; the paper bot is stopped since 13:38 UTC | **false** — «running» | **close** · card done · 1 min | card |
| 16 | entry with a resting order | no | — | on hold since 02.12; the hold condition cannot fire: the premise «4 ms is unreachable» is void after В-162, and the latency loss was 213 of 329 $ exit credit, not entry | **false** — «open»; it is dead | **drop** · card → dropped, keep the section «Заявка Binance» for a live bot · 1 min | card |

Counts: keep 3 (1, 5, 9) · fix 7 (2, 3, 4, 8, 10, 11, 12) · drop 2 (6, 16) · close 4 (7, 13, 14, 15).

## The shortest path to something the owner can trade

In order, with what each step unblocks:

1. Tighter-stop screening on the pre-fix fires (item 10) — today, no engine, no chain.
2. Fires pass of `q1` (R1) → batch A in the engine (R2) → the P-3 batch (stop-to-entry counters, 2 add-on cells, tighter-stop table on the corrected data).
3. P-2 read → decides whether step 5 runs on all windows or on snapshot windows only.
4. U4 PS → random runs → the В-267 read of skip / exit / cancel + the half-exit line. Report to the owner: best working first — the stop-coming enrichment and whatever the tighter stop shows.
5. The path of the 3 min before the signal (item 12) — the only untested part of the owner's literal question.
6. Eat entry — only if its gate passes (item 6).

Rule for the rest of the task (process): a FIX that changes no decision input (a print, a wording, a descriptive column, a beside-run) is applied at the read, not by a restart; the first complete pass of batch A comes before the next review round.

## Measured today — the two halves of the premium lever P5 by year

Source: the existing trade dumps `/data/tk917/out/rows-{2025,2026}.csv` (flag `p5`, base rows `cell = none`), one process, nice 15, script in thread storage `p5half.py`. Money as in the dump ($, margin 500, lev 5). Affected = the resized trades; Δ = (factor − 1) × their Σ $. Random = 400 same-count month-stratified draws. Check: the two halves sum to −113 $ (K5N) and −160 $ (K0) on 2025 = the numbers of the coin-management review. Thresholds were picked on the first half of 2026 — 2025 is the out-of-sample year. 12 looks (2 halves × 2 bases × 3 periods).

| base · period | half | trades | stops n · $ (of all) | small minuses n · $ | wins n · $ | Δ $ | random p50 / p95 | months Δ > 0 |
|---|---|---|---|---|---|---|---|---|
| K5N · 2025 from 28.06 | ×0,5 neutral premium | 40 of 270 | 7 of 31 · −255 | 11 of 92 · −24 | 22 of 147 · +271 | +3,8 | −8,7 / +93,5 | 3 of 5 |
| K5N · 2026 | ×0,5 neutral premium | 73 of 334 | 5 of 20 · −251 | 30 of 113 · −61 | 38 of 201 · +292 | +9,9 | −92,7 / +5,4 | 7 of 11 |
| K5N · 2025 all (dump made before the deletion) | ×0,5 neutral premium | 103 of 450 | 10 of 44 · −351 | 36 of 167 · −101 | 57 of 239 · +632 | −90,0 | −39,3 / +90,7 | 6 of 11 |
| K5N · 2025 from 28.06 | ×1,5 crowded short | 32 of 270 | 4 of 31 · −162 | 12 of 92 · −28 | 16 of 147 · +122 | −33,6 | +16,6 / +89,8 | 2 of 6 |
| K5N · 2026 | ×1,5 crowded short | 66 of 334 | 3 of 20 · −98 | 16 of 113 · −62 | 47 of 201 · +455 | +147,7 | +95,1 / +193,4 | 9 of 12 |
| K0 · 2025 from 28.06 | ×0,5 neutral premium | 56 of 346 | 9 of 40 · −345 | 16 of 121 · −41 | 31 of 185 · +405 | −9,7 | −1,4 / +104,4 | 3 of 6 |
| K0 · 2026 | ×0,5 neutral premium | 99 of 443 | 8 of 36 · −381 | 42 of 161 · −101 | 49 of 246 · +346 | +67,9 | −69,6 / +40,2 | 7 of 12 |
| K0 · 2025 from 28.06 | ×1,5 crowded short | 37 of 346 | 4 of 40 · −162 | 15 of 121 · −35 | 18 of 185 · +129 | −34,1 | +22,4 / +108,8 | 3 of 7 |
| K0 · 2026 | ×1,5 crowded short | 86 of 443 | 7 of 36 · −231 | 22 of 161 · −80 | 57 of 246 · +505 | +97,3 | +60,6 / +165,6 | 6 of 12 |

Reading (В-267, 4 cells):

- ×1,5 on the crowded-short premium: Δ < 0 in the second half of 2025 on both bases; in 2026 between the random p50 and p95 → «не работает»: in its found year it is leverage, not selection (true−; false− attack: both bases, three periods, both cost lines shown).
- ×0,5 on the neutral premium: the band holds 23–25 % of the stops in 15–22 % of the trades (2025 from 28.06 and 2026) and its trades sum to ≈ 0 $ there, so halving costs nothing and halves −255 / −251 $ of stop money; in the first half of 2025 the same band earned (+188 $), halving it lost 94 $. → «не ясно» (2 of 3 periods flat, 1 against).
- The registry line «P5 candidate, passes on all 4 bases» is a 2026-only statement.

## Statuses checked (item 2)

- Lever matrix and premium lever: `git merge-base --is-ancestor <branch> master` true for both executor branches; threads idle; card «Next» items done except «verifier; merge» which the git history shows as done (a4196cb08 for the premium lever).
- Mechanics card: its own «Result (coordinator, 01.12)» says merged; status left at running.
- Resting-order card: «Состояние» says on hold since 02.12; status left at open.

## Effect of the stopped collector and paper bot (13:38 UTC)

- Pressure task: none — it reads CryptoHFTData books and archived trades; the bot's forward window is frozen at the stop.
- Forward days for a future «кандидат»: books from CryptoHFTData and trades from the daily archive, not from the collector — possible while the collector is off (card only, not tested).
- Pages fed by the bot (base page refresh timer) are stale from 13:38 UTC.

## What was not checked

- The claims of rows 7 and 9 rest on the smoke and on Fable's post-hoc scripts over the pre-fix fires; not recomputed.
- Item 10's sign: not computed here (the table is the executor's `tight_stop.py`; a second script would be a duplicate).
- Whether LightGBM frame-level fits on 4 threads repeat bit-for-bit between two processes (R1 asserts equality and falls back to «the fires pass decides»).
- The engine null timing after the slot-wise draw (U4) — taken from the old batch.
- The current base's exit-delay credit (old-base audit: 213 of 329 $ of the latency loss was exit credit) — closed by В-162, not re-opened.
- Scope B items (walls model, bot-dependent tasks) — the other critic.

## Diff vs the other critics (opened after the table was drafted)

| point | earlier critics | this review |
|---|---|---|
| descriptive tables hold the engine | Fable FIX 24 row 1 «main sets first → fires», accepted «if bit-equal» | **not applied**: the 14:07 UTC restart of `q1` runs the old order and the old bootstrap loop (srv copy = tree); raised to blocking (R1) |
| P-3 behind the eat repairs | not raised; the amendment-12 critic even ties `.go-cells` to the part-2 PS | R2: only U4 touches batch A and it blocks `rows`, not cells / engine; P-3 needs no `eng2` |
| tighter stop | Fable T2: «the open variant»; table added to the chain | R3: run it now on the pre-fix pair instead of at the end of the chain |
| eat entry | 8 FIX to make it readable (T1, T7, U1–U3, U7) | R4: none of them asks whether the family is needed; gate it |
| random runs | U4–U6 correctness | R5: skip the run where Δ ≤ 0; power line from the same draws (the open «R2 power line») |
| 3 min before the signal | listed as «not checked» (amendment 5 item 7) | R6: it is the owner's literal question → the next stage-1 pass |
| my own error before the diff | — | I read «park @ N 0 % vs simple rule 24 % in 2026» in `q2b.md` as a real result; it is the saturation / calendar tie-break artifact (Fable U1). Row 3 and row 6 use U1, not that table |

Agreed without change: U1–U9, T2 (stop to entry is not applicable at the fire), T3 (add-on = 2 row sets), the two-pass null, the 5(a)–(c) reading rule of P-2 with phantom walls.

## Sent

14:45 UTC — FIX R1–R6 to the executor `thr_hygf2255ba`, copy to the live critic `thr_54iehchbse` (text: thread storage `fix-968.txt`). Cards not edited (coordinator).

## Ruling of the live critic (received after the FIX was sent)

`docs/research/reviews/tk968-revalidate-a-adjudication-2026-12-09.md` @ b9675a5f1 (branch bb/tk-965-pump-snowflake-v1-thr_54iehchbse): R1–R6 all accepted, with three changes.

- R3: the screening reads the pre-merge `full/frames.npz` (the per-setup files in `full/f` were overwritten for the 116 corrected setups).
- R5: the random runs are NOT skipped for the stop-class families (exit, cancel lot 2, stop to entry) — their stops line needs the draws. Row 5 of the table is read with this change: the skip applies to the non-stop families only.
- R6: a separate amendment, after the P-2 read.

## Handoff

Done: table, measurement, FIX sent, file committed. Open for the coordinator: card statuses of rows 13–16 and the registry row P5; the owner line for row 7 (stop to entry: not applicable, the short is already 31–136 bps in the minus at the fire); watch that the executor applies R1 before the running `q1` burns more hours. Nothing of mine runs on srv (no `tk-reval-*` unit was started).
