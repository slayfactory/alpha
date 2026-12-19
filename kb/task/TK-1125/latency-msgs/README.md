# TK-1125 latency 6 / 4 / 3 / 2 ms on `ctrl-live`: a count of changed fills per coin (executor, 19.12.2026)

Owner words: «титровать до 2 мс»; «ага в целом ускоряйся». Registered: Chronicle PS-1422, `kb/task/TK-1125/latency-msgs-prereg.md` v3 (H1 = the count statement LAT-COUNT, prereg § 7, § 11). Run strictly by the registered rules; every deviation is in § Deviations. A count over stored and re-run rows, to be read by the critic before it is called settled (critic record: `docs/research/reviews/tk1125-critic-2026-12-19-latency-h1.md`, FIX text only, applied).

## Result

**H1 — LAT-COUNT (registered label, a count; no per-coin test and no bar, prereg § 4 [c17]).** Each latency against 4 ms, both months, 8 parts each (2 bases × 4 phases, 4 independent phase groups); money = the net $ of the chains the changed root events head, summed over coins, each coin's value the mean over the 8 parts (the registered unit); the % of capital per coin is in the tables below, $ last.

| month | lat | changed root events (distinct) | LOST / GAINED / EXIT-MOVED | CROSSING | coins with ≥ 1 / ≥ 5 events | money of the changed events, $ (ex CROSSING) | ours, not registered (pooled): % of the coins' summed capital |
|---|---|---|---|---|---|---|---|
| A | 2 ms | 105 (56) | 25 / 2 / 78 | 18 | 15 / 4 of 57 | +43.66 (+42.92) | +0.037 % of 117 000 $ |
| A | 3 ms | 56 (28) | 10 / 2 / 44 | 20 | 11 / 0 of 57 | +26.78 (+26.78) | +0.023 % |
| A | 6 ms | 81 (45) | 1 / 21 / 59 | 26 | 19 / 1 of 57 | −13.66 (−13.66) | −0.012 % |
| B | 2 ms | 82 (42) | 14 / 4 / 64 | 12 | 13 / 3 of 63 | +16.87 (+16.87) | +0.013 % of 130 000 $ |
| B | 3 ms | 33 (17) | 6 / 3 / 24 | 14 | 7 / 1 of 63 | +3.58 (+3.58) | +0.003 % |
| B | 6 ms | 57 (34) | 5 / 23 / 29 | 14 | 10 / 3 of 63 | −16.20 (−16.20) | −0.012 % |

- **Direction (a count, not a closure): the money of the changed events is monotone 6 → 4 → 3 → 2 ms on the SUMS only** — A −13.66 → 0 → +26.78 → +43.66 $; B −16.20 → 0 → +3.58 → +16.87 $ (per-part average money; 4 ms is the reference, 0 by construction). Per phase group (the two bases of a phase averaged, table below) the chain 6 < 3 < 2 holds in **2 of 4 groups in each month** (A: ph500, ph750; B: ph500, ph750); **2 ms is positive in 8 of 8 groups** (A +7.49 … +136.03 $, B +3.62 … +28.28 $). **3 ms rests on one event per month** (A: `UAIUSDT`, 2026-11-03 13:58:36 UTC, +111.75 $ in each ph500 part and −23.42 $ in each ph750 part = 82 % of +26.78 $; B: a `QUSDT` GAINED entry 27.09 04:25:01 in r3-ph750 only, +34.23 $ → +4.28 $, more than the whole +3.58 $); **6 ms on one event (A: `PTBUSDT`, one GAINED entry in one part, −77.41 $ → −9.68 $ = 71 % of −13.66) and one part (B: r3-ph750, −125.67 $ = 97 %)**. The size is small: +0.037 % (A) and +0.013 % (B) of the summed coin capital at 2 ms (**ours, not registered: a pooled number**; the registered total is the $ sum). A ceiling for a constant 2-ms loop without jitter, queue and post-only reject (what the tape does not see) [c5]. «Crossing credit» does not apply: without CROSSING fills the sum is 42.92 of 43.66 $ (A, 2 ms) and unchanged elsewhere.
- **The sum is carried by few coins.** 2 ms, month A: `IDOLUSDT` +17.90 $ (+0.511 % of its capital) and `UAIUSDT` +16.93 $ (+0.564 %) = 80 % of +43.66 $; month B: `QUSDT` +14.53 $ (+0.242 %) = 86 % of +16.87 $, `KOMAUSDT` +3.42 $ (+0.684 %). Coins with |change| ≥ 0.1 % of capital at 2 ms: 7 of 15 (A), 2 of 13 (B); ≥ 0.5 %: 2 (A), 1 (B). Most coins carry 2 – 10 events and move less than 0.1 %.
- **About half of the events are exit-only:** at 2 ms 54 of 105 (A) and 50 of 82 (B) events are an exit that moved with the same entry (`what` = EXIT: the exit order also arrives 2 ms earlier and fills at another print); the other 51 (A) and 32 (B) involve a moved entry (LOST 25 / 14, GAINED 2 / 4, and 24 / 14 EXIT-MOVED with a moved entry). The step-0 ceiling counts the stored 4 ms fills whose print lies 2 – 4 ms after a grid second (25 fills in A, 14 in B over the 8 parts, 10 and 6 coins, **no coin with ≥ 5**), so it bounds neither the exit-only events nor fills that exist only at 2 ms. **The 2 ms money is the exit channel:** exit-only events carry +41.71 $ of +43.66 $ (96 %, A) and +16.00 $ of +16.87 $ (95 %, B); the events with a moved entry carry +1.95 $ (A) and +0.87 $ (B); the registered trigger of a per-coin prereg (≥ 10 coins with ≥ 5 re-assigned prints in both months) is not met.
- **The brief's thesis, first half («per-coin money moves by more than the noise on at least 10 coins»), is not tested** (no per-coin test is registered, § 1 [c17]; the count of § 1 cannot meet it); the table is the answer: at 2 ms 15 of 57 (A) and 13 of 63 (B) coins carry a changed event, 4 and 3 carry five or more, and 7 and 2 move by 0.1 % of capital or more. Where it points: coins that carry events can be named for a per-coin latency assumption (В-331 / В-334); a per-coin reading is a new prereg on days not yet seen.
- Speed (measured, srv, 8 threads, engine lock): the two entry passes with 32 variants each 51.7 s (A) and 42.9 s (B), the lever (one pass, the latencies as a list) used; 48 tape caches 404 s (6.6 – 10.5 s each); the count tables 0.7 s and 0.4 s. **Slow: the 48 walks took 218 s (2.7 – 7.4 s each) against 39 s at the base of 1.23 cell-walks/s (5.6×):** the runner starts one process per walk, and each call reads the part's fills file and tape cache before it walks its one cell, while the base is for many cells over one loaded cache; the lock waits are inside the per-call walls, but each call is only 2.7 – 7.4 s, so waiting is not the main part here (the long waits — about 14 min before the gate — fall between stages and are in no sum). The lever not used: one call over the 8 parts (named as an unmeasured alternative in the prereg § 10).
- Order messages against the Binance limits: counted once and dropped by the owner's order В-342 (§ below); no verdict.

## H2 (order messages against the Binance limits): counted once, then dropped by owner order В-342

H2 was counted once (`alpha-wick msgs`, `tools/p42/tk1125/run_latency_msgs.sh`; gate: the traced fills equal the stored fills 16 of 16; files `data/h2/`, committed as they were), then stopped by the owner's order В-342 (`kb/decision/В-342.md`): «не надо считать переставления лимиток и лимиты бинанса» · «кроме разве что ситуации когда это индикатор для чего то». No label and no verdict of the registered H2 reading is built on it, and no further message work is done (batching variants, the layers `d4` / `b1` / `rwb`, peak breakdowns, an account split — the last one was asked and withdrawn the same day, nothing of it was written).

## What was run (H1)

- Binaries (srv, built from branch `t3/ab3231f6`): `alpha-wickentry` md5 `2154d4b136…`, `alpha-wick` md5 `8198a4cb58214e8bb5c385fc36f15b24`; unit `tk1125-lath1` (`/data/tk1125/latency-msgs/h1chain.sh` → `tools/p42/tk1125/run_latency_h1.sh` stages `entriesA`, `entriesB`, `gate`, `walkA`, `walkB`, `latencyA`, `latencyB`); one entry pass per month with `--lat 6,4,3,2` (month B with `--cut-end`), one cell `ctrl-live` (`cells1.tsv` md5 `79026b7ae2c3011c4850ca142e843c89`, the `ctrl-live` row of `cells-g56.tsv`), 8 threads, `MemoryMax 40G`. The fills file records its delay in `#meta lat=`; the walker reads it (default 4) and refuses a mismatch.
- **Gate (nothing read before it passed): the `--lat 4` entries equal the stored fills 16 of 16** (A against `wick-entries/out7`, B against the R7 stored fills, the `cap` column ignored, the meta lines aside), **and the re-walk of `r3-ph0` equals the stored `ctrl-live` rows byte for byte in both months** (A 141 336 bytes, B 115 232 bytes; `data/h1/gate.txt`).
- **Blind check of the engine (a stop, not a result): passed** — every (part, coin) without a changed event has a difference of exactly 0 and the sum of the events' chain money equals the difference of the two latencies' net sums (the command stops otherwise; it ran to the end, empty `latency.err`).
- **Independent hand count (blind check of the counting code, not a result):** `AGTUSDT`, month A, 2 ms against 4 ms, from the fills files alone with `awk` (key = window, side, rung, decision second): the 8 parts have the same 51 / 47 / 50 / 55 / 64 / 56 / 59 / 63 fills at both latencies and exactly two parts (`r3-ph250`, `r2-ph250`) differ, by one fill each — rung 0 of the window of 2026-10-23 19:19 UTC fills at second 9 218 at 4 ms and at second 9 230 at 2 ms. The events table has exactly those two events (LOST, ENTRY, 2026-10-23T19:19:39.252Z) and the money 11.727774 $ = (261.3887 − 26.8332) bps × 500 $ / 10 000 from the two net0 values of the fills rows — equal.
- Data: `data/h1/{A,B}/` (`summary`, `coins`, `events`, `ceiling`, `ceiling-parts`, `monotone`), the tables of this README `data/h1/h1-tables.md` (`tools/p42/tk1125/latency_h1_tables.py`), the gate `data/h1/gate.txt`.

## H1 — latency (count statement)


### Month A (14.10 – 13.11.2026)

Step 0, the ceiling: stored 4 ms fills whose entry print lies [2, 4) / [3, 4) / [4, 6) ms after a grid second (the prints a 4 → 2 / 3 / 6 ms move can re-assign), per part; unit: fills.

| part | fills | u in [2,4) | u in [3,4) | u in [4,6) | coins [2,4) | coins [3,4) | coins [4,6) |
|---|---|---|---|---|---|---|---|
| r2-ph0 | 1526 | 6 | 2 | 4 | 4 | 2 | 4 |
| r2-ph250 | 1595 | 4 | 2 | 4 | 4 | 2 | 4 |
| r2-ph500 | 1612 | 1 | 0 | 2 | 1 | 0 | 2 |
| r2-ph750 | 1576 | 3 | 1 | 8 | 3 | 1 | 5 |
| r3-ph0 | 1359 | 3 | 2 | 4 | 3 | 2 | 4 |
| r3-ph250 | 1440 | 4 | 2 | 4 | 4 | 2 | 4 |
| r3-ph500 | 1450 | 1 | 0 | 2 | 1 | 0 | 2 |
| r3-ph750 | 1429 | 3 | 1 | 7 | 3 | 1 | 4 |

The count statement (LAT-COUNT), each latency against 4 ms, changed root events over the 8 parts (distinct = counted once over the parts), the number of coins that carry events, and the money of the changed events summed over coins (each coin's mean over the 8 parts). Unit: events; money in $ last.

| lat (ms) | events (all parts) | distinct | LOST | GAINED | EXIT-MOVED | CROSSING | coins with ≥ 1 | coins with ≥ 5 | coins in table | money of the events, $ | ex CROSSING, $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 6 | 81 | 45 | 1 | 21 | 59 | 26 | 19 | 1 | 57 | -13.66 | -13.66 |
| 3 | 56 | 28 | 10 | 2 | 44 | 20 | 11 | 0 | 57 | 26.78 | 26.78 |
| 2 | 105 | 56 | 25 | 2 | 78 | 18 | 15 | 4 | 57 | 43.66 | 42.92 |

Per coin that carries at least one changed event (month A): unit % of the coin's capital (mean over the 8 parts), $ last. «ex X» = without CROSSING events.

| lat | coin | capital $ | events (distinct) | LOST / GAINED / EXIT-MOVED | CROSSING | parts with an event | ceiling [2,4) / [3,4) / [4,6) | % of capital | % ex X | $ | $ ex X |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 6 | 4USDT | 1000 | 2 (1) | 0 / 2 / 0 | 0 | 2 | 0 / 0 / 0 | 0.025 | 0.025 | 0.25 | 0.25 |
| 6 | AGTUSDT | 3000 | 4 (2) | 0 / 4 / 0 | 0 | 2 | 2 / 0 / 0 | 0.007 | 0.007 | 0.20 | 0.20 |
| 6 | AINUSDT | 3000 | 2 (1) | 0 / 0 / 2 | 2 | 2 | 4 / 4 / 2 | 0.000 | 0.000 | 0.00 | 0.00 |
| 6 | AKEUSDT | 3000 | 8 (4) | 0 / 0 / 8 | 2 | 4 | 0 / 0 / 2 | 0.002 | 0.002 | 0.07 | 0.07 |
| 6 | ARCUSDT | 2000 | 10 (5) | 0 / 2 / 8 | 0 | 4 | 0 / 0 / 0 | 0.153 | 0.153 | 3.06 | 3.06 |
| 6 | ARIAUSDT | 4500 | 2 (1) | 0 / 0 / 2 | 2 | 2 | 0 / 0 / 2 | 0.000 | 0.000 | 0.00 | 0.00 |
| 6 | BTRUSDT | 2000 | 6 (3) | 0 / 4 / 2 | 2 | 4 | 0 / 0 / 2 | -0.002 | -0.002 | -0.05 | -0.05 |
| 6 | BULLAUSDT | 3500 | 6 (4) | 0 / 0 / 6 | 4 | 4 | 0 / 0 / 4 | 0.001 | 0.001 | 0.03 | 0.03 |
| 6 | CYBERUSDT | 3500 | 2 (2) | 1 / 0 / 1 | 0 | 2 | 2 / 2 / 2 | -0.005 | -0.005 | -0.17 | -0.17 |
| 6 | DODOXUSDT | 3000 | 2 (1) | 0 / 0 / 2 | 0 | 2 | 2 / 2 / 2 | 0.000 | 0.000 | 0.00 | 0.00 |
| 6 | EPICUSDT | 2000 | 1 (1) | 0 / 0 / 1 | 0 | 1 | 0 / 0 / 1 | 0.000 | 0.000 | 0.00 | 0.00 |
| 6 | GTCUSDT | 2000 | 2 (1) | 0 / 2 / 0 | 0 | 2 | 0 / 0 / 0 | 0.055 | 0.055 | 1.10 | 1.10 |
| 6 | IDOLUSDT | 3500 | 6 (3) | 0 / 2 / 4 | 2 | 4 | 2 / 0 / 2 | 0.012 | 0.012 | 0.43 | 0.43 |
| 6 | LYNUSDT | 3000 | 5 (4) | 0 / 2 / 3 | 0 | 3 | 0 / 0 / 0 | -0.096 | -0.096 | -2.88 | -2.88 |
| 6 | PTBUSDT | 2500 | 1 (1) | 0 / 1 / 0 | 0 | 1 | 0 / 0 / 0 | -0.387 | -0.387 | -9.68 | -9.68 |
| 6 | QUSDT | 4000 | 4 (2) | 0 / 0 / 4 | 2 | 4 | 4 / 2 / 4 | 0.000 | 0.000 | 0.00 | 0.00 |
| 6 | SIRENUSDT | 2000 | 6 (3) | 0 / 0 / 6 | 6 | 2 | 0 / 0 / 6 | 0.000 | 0.000 | 0.00 | 0.00 |
| 6 | TAUSDT | 3500 | 4 (2) | 0 / 0 / 4 | 4 | 2 | 2 / 0 / 4 | 0.000 | 0.000 | 0.00 | 0.00 |
| 6 | UAIUSDT | 3000 | 8 (4) | 0 / 2 / 6 | 0 | 8 | 3 / 0 / 2 | -0.201 | -0.201 | -6.02 | -6.02 |
| 3 | AINUSDT | 3000 | 8 (4) | 4 / 0 / 4 | 2 | 6 | 4 / 4 / 2 | 0.086 | 0.086 | 2.59 | 2.59 |
| 3 | BULLAUSDT | 3500 | 6 (3) | 0 / 0 / 6 | 2 | 2 | 0 / 0 / 4 | -0.000 | -0.000 | -0.00 | -0.00 |
| 3 | CYBERUSDT | 3500 | 2 (1) | 2 / 0 / 0 | 0 | 2 | 2 / 2 / 2 | 0.020 | 0.020 | 0.68 | 0.68 |
| 3 | DODOXUSDT | 3000 | 6 (3) | 2 / 0 / 4 | 2 | 6 | 2 / 2 / 2 | -0.026 | -0.026 | -0.79 | -0.79 |
| 3 | EPICUSDT | 2000 | 2 (1) | 0 / 0 / 2 | 0 | 2 | 0 / 0 / 1 | 0.000 | 0.000 | 0.00 | 0.00 |
| 3 | IDOLUSDT | 3500 | 2 (1) | 0 / 0 / 2 | 2 | 2 | 2 / 0 / 2 | 0.000 | 0.000 | 0.00 | 0.00 |
| 3 | QUSDT | 4000 | 4 (2) | 2 / 0 / 2 | 2 | 4 | 4 / 2 / 4 | 0.005 | 0.005 | 0.22 | 0.22 |
| 3 | SIRENUSDT | 2000 | 8 (4) | 0 / 2 / 6 | 6 | 2 | 0 / 0 / 6 | 0.171 | 0.171 | 3.42 | 3.42 |
| 3 | TAUSDT | 3500 | 4 (2) | 0 / 0 / 4 | 4 | 2 | 2 / 0 / 4 | 0.000 | 0.000 | 0.00 | 0.00 |
| 3 | THEUSDT | 2000 | 8 (4) | 0 / 0 / 8 | 0 | 4 | 0 / 0 / 0 | 0.216 | 0.216 | 4.33 | 4.33 |
| 3 | UAIUSDT | 3000 | 6 (3) | 0 / 0 / 6 | 0 | 6 | 3 / 0 / 2 | 0.545 | 0.545 | 16.34 | 16.34 |
| 2 | AGTUSDT | 3000 | 2 (1) | 2 / 0 / 0 | 0 | 2 | 2 / 0 / 0 | 0.098 | 0.098 | 2.93 | 2.93 |
| 2 | AINUSDT | 3000 | 18 (9) | 4 / 0 / 14 | 2 | 8 | 4 / 4 / 2 | 0.135 | 0.135 | 4.06 | 4.06 |
| 2 | ARIAUSDT | 4500 | 4 (3) | 0 / 0 / 4 | 0 | 2 | 0 / 0 / 2 | -0.002 | -0.002 | -0.07 | -0.07 |
| 2 | BULLAUSDT | 3500 | 6 (3) | 0 / 0 / 6 | 2 | 2 | 0 / 0 / 4 | -0.000 | -0.000 | -0.00 | -0.00 |
| 2 | CYBERUSDT | 3500 | 2 (1) | 2 / 0 / 0 | 0 | 2 | 2 / 2 / 2 | 0.020 | 0.020 | 0.68 | 0.68 |
| 2 | DODOXUSDT | 3000 | 6 (3) | 2 / 0 / 4 | 4 | 6 | 2 / 2 / 2 | -0.026 | -0.026 | -0.79 | -0.79 |
| 2 | EPICUSDT | 2000 | 2 (1) | 0 / 0 / 2 | 0 | 2 | 0 / 0 / 1 | 0.000 | 0.000 | 0.00 | 0.00 |
| 2 | IDOLUSDT | 3500 | 22 (11) | 2 / 0 / 20 | 2 | 8 | 2 / 0 / 2 | 0.511 | 0.511 | 17.90 | 17.90 |
| 2 | QUSDT | 4000 | 6 (3) | 4 / 0 / 2 | 2 | 6 | 4 / 2 / 4 | -0.057 | -0.057 | -2.27 | -2.27 |
| 2 | SIRENUSDT | 2000 | 8 (4) | 0 / 2 / 6 | 2 | 2 | 0 / 0 / 6 | 0.171 | 0.134 | 3.42 | 2.68 |
| 2 | TAUSDT | 3500 | 6 (3) | 2 / 0 / 4 | 4 | 2 | 2 / 0 / 4 | 0.002 | 0.002 | 0.08 | 0.08 |
| 2 | THEUSDT | 2000 | 10 (6) | 0 / 0 / 10 | 0 | 5 | 0 / 0 / 0 | 0.290 | 0.290 | 5.80 | 5.80 |
| 2 | TRUTHUSDT | 2500 | 2 (1) | 2 / 0 / 0 | 0 | 2 | 2 / 0 / 0 | -0.104 | -0.104 | -2.59 | -2.59 |
| 2 | UAIUSDT | 3000 | 9 (6) | 3 / 0 / 6 | 0 | 7 | 3 / 0 / 2 | 0.564 | 0.564 | 16.93 | 16.93 |
| 2 | XNYUSDT | 1500 | 2 (1) | 2 / 0 / 0 | 0 | 2 | 2 / 0 / 0 | -0.162 | -0.162 | -2.43 | -2.43 |

The monotone view (month A): the coins that carry an event at any latency, the latencies side by side, the money of the changed events in the file's unit (see the header).

| month | coin | events_L2 | d_pct_L2 | d_pct_ex_crossing_L2 | events_L3 | d_pct_L3 | d_pct_ex_crossing_L3 | events_L6 | d_pct_L6 | d_pct_ex_crossing_L6 |
|---|---|---|---|---|---|---|---|---|---|---|
| A | 4USDT | 0 | 0.000000 | 0.000000 | 0 | 0.000000 | 0.000000 | 2 | 0.024648 | 0.024648 |
| A | AGTUSDT | 2 | 0.097731 | 0.097731 | 0 | 0.000000 | 0.000000 | 4 | 0.006723 | 0.006723 |
| A | AINUSDT | 18 | 0.135450 | 0.135450 | 8 | 0.086239 | 0.086239 | 2 | 0.000000 | 0.000000 |
| A | AKEUSDT | 0 | 0.000000 | 0.000000 | 0 | 0.000000 | 0.000000 | 8 | 0.002221 | 0.002221 |
| A | ARCUSDT | 0 | 0.000000 | 0.000000 | 0 | 0.000000 | 0.000000 | 10 | 0.152913 | 0.152913 |
| A | ARIAUSDT | 4 | -0.001587 | -0.001587 | 0 | 0.000000 | 0.000000 | 2 | 0.000000 | 0.000000 |
| A | BTRUSDT | 0 | 0.000000 | 0.000000 | 0 | 0.000000 | 0.000000 | 6 | -0.002467 | -0.002467 |
| A | BULLAUSDT | 6 | -0.000092 | -0.000092 | 6 | -0.000092 | -0.000092 | 6 | 0.000763 | 0.000763 |
| A | CYBERUSDT | 2 | 0.019527 | 0.019527 | 2 | 0.019527 | 0.019527 | 2 | -0.004830 | -0.004830 |
| A | DODOXUSDT | 6 | -0.026344 | -0.026344 | 6 | -0.026344 | -0.026344 | 2 | 0.000000 | 0.000000 |
| A | EPICUSDT | 2 | 0.000000 | 0.000000 | 2 | 0.000000 | 0.000000 | 1 | 0.000000 | 0.000000 |
| A | GTCUSDT | 0 | 0.000000 | 0.000000 | 0 | 0.000000 | 0.000000 | 2 | 0.054978 | 0.054978 |
| A | IDOLUSDT | 22 | 0.511462 | 0.511462 | 2 | 0.000000 | 0.000000 | 6 | 0.012251 | 0.012251 |
| A | LYNUSDT | 0 | 0.000000 | 0.000000 | 0 | 0.000000 | 0.000000 | 5 | -0.095837 | -0.095837 |
| A | PTBUSDT | 0 | 0.000000 | 0.000000 | 0 | 0.000000 | 0.000000 | 1 | -0.387047 | -0.387047 |
| A | QUSDT | 6 | -0.056696 | -0.056696 | 4 | 0.005460 | 0.005460 | 4 | 0.000000 | 0.000000 |
| A | SIRENUSDT | 8 | 0.170891 | 0.134132 | 8 | 0.170891 | 0.170891 | 6 | 0.000000 | 0.000000 |
| A | TAUSDT | 6 | 0.002400 | 0.002400 | 4 | 0.000000 | 0.000000 | 4 | 0.000000 | 0.000000 |
| A | THEUSDT | 10 | 0.290086 | 0.290086 | 8 | 0.216401 | 0.216401 | 0 | 0.000000 | 0.000000 |
| A | TRUTHUSDT | 2 | -0.103769 | -0.103769 | 0 | 0.000000 | 0.000000 | 0 | 0.000000 | 0.000000 |
| A | UAIUSDT | 9 | 0.564227 | 0.564227 | 6 | 0.544691 | 0.544691 | 8 | -0.200560 | -0.200560 |
| A | XNYUSDT | 2 | -0.161745 | -0.161745 | 0 | 0.000000 | 0.000000 | 0 | 0.000000 | 0.000000 |

### Month B (14.09 – 13.10.2026)

Step 0, the ceiling: stored 4 ms fills whose entry print lies [2, 4) / [3, 4) / [4, 6) ms after a grid second (the prints a 4 → 2 / 3 / 6 ms move can re-assign), per part; unit: fills.

| part | fills | u in [2,4) | u in [3,4) | u in [4,6) | coins [2,4) | coins [3,4) | coins [4,6) |
|---|---|---|---|---|---|---|---|
| r2-ph0 | 1242 | 2 | 2 | 2 | 2 | 2 | 2 |
| r2-ph250 | 1304 | 1 | 1 | 0 | 1 | 1 | 0 |
| r2-ph500 | 1264 | 0 | 0 | 7 | 0 | 0 | 3 |
| r2-ph750 | 1307 | 4 | 0 | 5 | 3 | 0 | 2 |
| r3-ph0 | 1108 | 2 | 2 | 2 | 2 | 2 | 2 |
| r3-ph250 | 1188 | 1 | 1 | 0 | 1 | 1 | 0 |
| r3-ph500 | 1133 | 0 | 0 | 7 | 0 | 0 | 3 |
| r3-ph750 | 1178 | 4 | 0 | 3 | 3 | 0 | 2 |

The count statement (LAT-COUNT), each latency against 4 ms, changed root events over the 8 parts (distinct = counted once over the parts), the number of coins that carry events, and the money of the changed events summed over coins (each coin's mean over the 8 parts). Unit: events; money in $ last.

| lat (ms) | events (all parts) | distinct | LOST | GAINED | EXIT-MOVED | CROSSING | coins with ≥ 1 | coins with ≥ 5 | coins in table | money of the events, $ | ex CROSSING, $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 6 | 57 | 34 | 5 | 23 | 29 | 14 | 10 | 3 | 63 | -16.20 | -16.20 |
| 3 | 33 | 17 | 6 | 3 | 24 | 14 | 7 | 1 | 63 | 3.58 | 3.58 |
| 2 | 82 | 42 | 14 | 4 | 64 | 12 | 13 | 3 | 63 | 16.87 | 16.87 |

Per coin that carries at least one changed event (month B): unit % of the coin's capital (mean over the 8 parts), $ last. «ex X» = without CROSSING events.

| lat | coin | capital $ | events (distinct) | LOST / GAINED / EXIT-MOVED | CROSSING | parts with an event | ceiling [2,4) / [3,4) / [4,6) | % of capital | % ex X | $ | $ ex X |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 6 | AINUSDT | 4500 | 8 (4) | 0 / 4 / 4 | 4 | 4 | 4 / 0 / 4 | 0.009 | 0.009 | 0.41 | 0.41 |
| 6 | AKEUSDT | 3500 | 8 (4) | 0 / 4 / 4 | 0 | 6 | 2 / 0 / 0 | 0.130 | 0.130 | 4.56 | 4.56 |
| 6 | ARPAUSDT | 2500 | 2 (1) | 0 / 0 / 2 | 0 | 2 | 0 / 0 / 2 | 0.000 | 0.000 | 0.00 | 0.00 |
| 6 | BLESSUSDT | 2500 | 10 (5) | 0 / 0 / 10 | 8 | 2 | 0 / 0 / 10 | 0.000 | 0.000 | 0.00 | 0.00 |
| 6 | CUSDT | 2500 | 2 (1) | 2 / 0 / 0 | 0 | 2 | 0 / 0 / 2 | -0.028 | -0.028 | -0.70 | -0.70 |
| 6 | FLOCKUSDT | 2000 | 3 (2) | 0 / 3 / 0 | 0 | 3 | 2 / 2 / 0 | -0.129 | -0.129 | -2.59 | -2.59 |
| 6 | MOVRUSDT | 3000 | 9 (5) | 0 / 7 / 2 | 2 | 5 | 2 / 2 / 2 | 0.017 | 0.017 | 0.51 | 0.51 |
| 6 | QUSDT | 6000 | 6 (6) | 3 / 0 / 3 | 0 | 2 | 0 / 0 / 4 | -0.267 | -0.267 | -16.00 | -16.00 |
| 6 | UAIUSDT | 3000 | 3 (3) | 0 / 1 / 2 | 0 | 2 | 0 / 0 / 0 | -0.074 | -0.074 | -2.23 | -2.23 |
| 6 | VTHOUSDT | 2000 | 6 (3) | 0 / 4 / 2 | 0 | 4 | 0 / 0 / 2 | -0.008 | -0.008 | -0.16 | -0.16 |
| 3 | AINUSDT | 4500 | 4 (2) | 0 / 0 / 4 | 4 | 2 | 4 / 0 / 4 | 0.000 | 0.000 | 0.00 | 0.00 |
| 3 | BLESSUSDT | 2500 | 8 (4) | 0 / 0 / 8 | 8 | 2 | 0 / 0 / 10 | 0.000 | 0.000 | 0.00 | 0.00 |
| 3 | FLOCKUSDT | 2000 | 2 (1) | 2 / 0 / 0 | 0 | 2 | 2 / 2 / 0 | -0.045 | -0.045 | -0.91 | -0.91 |
| 3 | MOVRUSDT | 3000 | 10 (5) | 2 / 2 / 6 | 2 | 6 | 2 / 2 / 2 | 0.005 | 0.005 | 0.16 | 0.16 |
| 3 | QUSDT | 6000 | 1 (1) | 0 / 1 / 0 | 0 | 1 | 0 / 0 / 4 | 0.071 | 0.071 | 4.28 | 4.28 |
| 3 | SAGAUSDT | 4000 | 2 (1) | 2 / 0 / 0 | 0 | 2 | 2 / 2 / 0 | 0.006 | 0.006 | 0.22 | 0.22 |
| 3 | VTHOUSDT | 2000 | 6 (3) | 0 / 0 / 6 | 0 | 6 | 0 / 0 / 2 | -0.009 | -0.009 | -0.18 | -0.18 |
| 2 | AINUSDT | 4500 | 8 (4) | 4 / 0 / 4 | 2 | 2 | 4 / 0 / 4 | 0.028 | 0.028 | 1.28 | 1.28 |
| 2 | AKEUSDT | 3500 | 4 (2) | 2 / 0 / 2 | 0 | 4 | 2 / 0 / 0 | -0.017 | -0.017 | -0.59 | -0.59 |
| 2 | ARPAUSDT | 2500 | 6 (3) | 0 / 0 / 6 | 0 | 2 | 0 / 0 / 2 | -0.001 | -0.001 | -0.03 | -0.03 |
| 2 | BLESSUSDT | 2500 | 8 (4) | 0 / 0 / 8 | 8 | 2 | 0 / 0 / 10 | -0.000 | 0.000 | -0.00 | 0.00 |
| 2 | BULLAUSDT | 4000 | 4 (2) | 2 / 0 / 2 | 0 | 4 | 2 / 0 / 0 | -0.047 | -0.047 | -1.89 | -1.89 |
| 2 | FLOCKUSDT | 2000 | 2 (1) | 2 / 0 / 0 | 0 | 2 | 2 / 2 / 0 | -0.045 | -0.045 | -0.91 | -0.91 |
| 2 | GTCUSDT | 3500 | 1 (1) | 0 / 1 / 0 | 0 | 1 | 0 / 0 / 0 | 0.007 | 0.007 | 0.24 | 0.24 |
| 2 | HEMIUSDT | 2500 | 2 (1) | 0 / 0 / 2 | 0 | 2 | 0 / 0 / 0 | 0.024 | 0.024 | 0.60 | 0.60 |
| 2 | KOMAUSDT | 500 | 4 (2) | 0 / 0 / 4 | 0 | 4 | 0 / 0 / 0 | 0.684 | 0.684 | 3.42 | 3.42 |
| 2 | MOVRUSDT | 3000 | 10 (5) | 2 / 2 / 6 | 2 | 6 | 2 / 2 / 2 | -0.012 | -0.012 | -0.37 | -0.37 |
| 2 | QUSDT | 6000 | 9 (5) | 0 / 1 / 8 | 0 | 8 | 0 / 0 / 4 | 0.242 | 0.242 | 14.53 | 14.53 |
| 2 | SAGAUSDT | 4000 | 2 (1) | 2 / 0 / 0 | 0 | 2 | 2 / 2 / 0 | 0.006 | 0.006 | 0.22 | 0.22 |
| 2 | VTHOUSDT | 2000 | 22 (11) | 0 / 0 / 22 | 0 | 8 | 0 / 0 / 2 | 0.019 | 0.019 | 0.38 | 0.38 |

The monotone view (month B): the coins that carry an event at any latency, the latencies side by side, the money of the changed events in the file's unit (see the header).

| month | coin | events_L2 | d_pct_L2 | d_pct_ex_crossing_L2 | events_L3 | d_pct_L3 | d_pct_ex_crossing_L3 | events_L6 | d_pct_L6 | d_pct_ex_crossing_L6 |
|---|---|---|---|---|---|---|---|---|---|---|
| B | AINUSDT | 8 | 0.028362 | 0.028362 | 4 | 0.000000 | 0.000000 | 8 | 0.009187 | 0.009187 |
| B | AKEUSDT | 4 | -0.016902 | -0.016902 | 0 | 0.000000 | 0.000000 | 8 | 0.130148 | 0.130148 |
| B | ARPAUSDT | 6 | -0.001233 | -0.001233 | 0 | 0.000000 | 0.000000 | 2 | 0.000000 | 0.000000 |
| B | BLESSUSDT | 8 | -0.000000 | 0.000000 | 8 | 0.000000 | 0.000000 | 10 | 0.000000 | 0.000000 |
| B | BULLAUSDT | 4 | -0.047367 | -0.047367 | 0 | 0.000000 | 0.000000 | 0 | 0.000000 | 0.000000 |
| B | CUSDT | 0 | 0.000000 | 0.000000 | 0 | 0.000000 | 0.000000 | 2 | -0.028025 | -0.028025 |
| B | FLOCKUSDT | 2 | -0.045255 | -0.045255 | 2 | -0.045255 | -0.045255 | 3 | -0.129307 | -0.129307 |
| B | GTCUSDT | 1 | 0.006936 | 0.006936 | 0 | 0.000000 | 0.000000 | 0 | 0.000000 | 0.000000 |
| B | HEMIUSDT | 2 | 0.023927 | 0.023927 | 0 | 0.000000 | 0.000000 | 0 | 0.000000 | 0.000000 |
| B | KOMAUSDT | 4 | 0.684148 | 0.684148 | 0 | 0.000000 | 0.000000 | 0 | 0.000000 | 0.000000 |
| B | MOVRUSDT | 10 | -0.012408 | -0.012408 | 10 | 0.005422 | 0.005422 | 9 | 0.016943 | 0.016943 |
| B | QUSDT | 9 | 0.242091 | 0.242091 | 1 | 0.071307 | 0.071307 | 6 | -0.266672 | -0.266672 |
| B | SAGAUSDT | 2 | 0.005603 | 0.005603 | 2 | 0.005603 | 0.005603 | 0 | 0.000000 | 0.000000 |
| B | UAIUSDT | 0 | 0.000000 | 0.000000 | 0 | 0.000000 | 0.000000 | 3 | -0.074285 | -0.074285 |
| B | VTHOUSDT | 22 | 0.018871 | 0.018871 | 6 | -0.009053 | -0.009053 | 6 | -0.008166 | -0.008166 |

### Per part and per phase group (changed events and their money, per part: sum over coins of the part's own chains, $)


Month A: unit = events (n) and $ per part; the last four columns are the phase-group sums = the two bases of a phase averaged, $.

| lat | r3-ph0 | r2-ph0 | r3-ph250 | r2-ph250 | r3-ph500 | r2-ph500 | r3-ph750 | r2-ph750 | ph0 | ph250 | ph500 | ph750 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 6 ms | 7 / +15.97 | 10 / +16.59 | 12 / -12.71 | 12 / -12.71 | 5 / +8.78 | 6 / -68.63 | 13 / -20.12 | 16 / -36.45 | +16.28 | -12.71 | -29.92 | -28.28 |
| 3 ms | 6 / +11.54 | 6 / +11.54 | 4 / -15.82 | 4 / -15.82 | 3 / +111.75 | 3 / +111.75 | 15 / -0.34 | 15 / -0.34 | +11.54 | -15.82 | +111.75 | -0.34 |
| 2 ms | 13 / +20.62 | 18 / +20.33 | 9 / +9.67 | 11 / +11.61 | 7 / +136.03 | 7 / +136.03 | 20 / +7.49 | 20 / +7.49 | +20.48 | +10.64 | +136.03 | +7.49 |

Month B: unit = events (n) and $ per part; the last four columns are the phase-group sums = the two bases of a phase averaged, $.

| lat | r3-ph0 | r2-ph0 | r3-ph250 | r2-ph250 | r3-ph500 | r2-ph500 | r3-ph750 | r2-ph750 | ph0 | ph250 | ph500 | ph750 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 6 ms | 7 / +1.20 | 9 / +2.01 | 1 / +6.70 | 1 / +6.70 | 9 / +0.07 | 10 / -4.02 | 9 / -125.67 | 11 / -16.59 | +1.60 | +6.70 | -1.98 | -71.13 |
| 3 ms | 4 / -2.31 | 4 / -10.34 | 2 / +0.66 | 2 / +0.66 | 7 / +1.44 | 7 / +1.44 | 4 / +35.66 | 3 / +1.44 | -6.33 | +0.66 | +1.44 | +18.55 |
| 2 ms | 8 / +7.64 | 8 / -0.40 | 5 / +16.71 | 5 / +16.71 | 15 / +18.88 | 15 / +18.88 | 14 / +46.36 | 12 / +10.19 | +3.62 | +16.71 | +18.88 | +28.28 |

## Deviations

- The stored A reference of the equality gate is `wick-entries/out7` (the prereg named `wickwalk/in`, an older format); the gate compares the common columns, byte for byte.
- Tests of the previous executor's `wickentry` delay test: it had one failure (the lat 3 expectation), reworked in 3c8aa6c92; this run: `wickentry` 43 passed, `wickwalk` 77 passed, clippy `-D warnings` rc 0 (srv, release).
- The events table books a rung whose fill moves to another second as ONE root event with the chain's money (the AGTUSDT case above is LOST with the money of the replacement fill included), not as a LOST + GAINED pair as the prereg § 7 words it; GAINED are fills that exist only at the other latency with no L4 chain of the same rung. The money is the same either way.
- The step-0 ceiling counts the stored 4 ms fills only (prereg § 1); exit-only events and fills that exist only at the lower latency are not bounded by it (see Result).
- The 6 ms mirror is in the run (registered L6); the owner's words name 2 – 4 ms.
- **§ 1 model overrun:** the model of § 1 gave ≲ 75 / ≲ 55 root events (A / B); counted 105 / 82 at 2 ms (+40 % / +49 %) because it counts entry prints only and the exits move too; the per-coin conclusion it served still holds (4 / 3 coins with ≥ 5 distinct events; no coin with ≥ 5 re-assigned entry prints).
- Critic record: `docs/research/reviews/tk1125-critic-2026-12-19-latency-h1.md` (FIX, text only; applied in this version). The four cells TP / FP / TN / FN of prereg § 11 are placed there, not here.

## Next

1. The money is the exit channel: an exit (taker trigger or maker exit) sent `lat` after the decision (`kernel.rs` 749, 1023–1091) meets an earlier print in a fast wick. The next test is **exit-only latency (entries at 4 ms, exits at 2 ms)**; its model limit: a taker exit at the first print after `tk + lat`, no depth, inside wick moments such as UAIUSDT 03.11.2026.
2. `QUSDT` (B) and `UAIUSDT` (A) as per-coin cases for a new prereg on days not yet seen (В-331 / В-334); `IDOLUSDT` and `KOMAUSDT` carry money too.
3. Queue / post-only modelling on the entries ranks lower (the entry head / tail swaps nearly cancel).
