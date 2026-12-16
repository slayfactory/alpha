# TK-1116 · what it costs to re-run everything the breakout project (П-42) tried, on today's fast paths (16.12.2026)

Owner words: «а то есть уже сейчас можно чето замерить? ну вот сколько будет по времени заново перебрать все что у нас вообще было и есть» · «у нас же какие то гипотезы на старой неактуальной базе были так что это даже полезно обновить».

Type: an estimate, nothing was run. Labels: «измерено» = read from a log, a card or a DB count named here; «модель» = counted from measured inputs; «догадка» = a number with no measured input; «не посчитано» = not counted. Metrics: n/a — a tool-time estimate, no trading result, no P&L, Sharpe, drawdown or win rate is produced or read.

## Answer

- **Rows 1–9, every tried item re-run on today's base: about 20.1 hours of machine time («модель»; range 9.0–63.1 h).** 133 items, 632 857 609 variants read from the records. The measured part is the per-row clocks of the scope table; the sum is a model.
- **Row 10 (not a re-run, days each): 39 items**; 67 more items are methods, gates, forward observations and descriptive tables with nothing to re-run.
- **Only the items on an outdated base (distance ≥ 1 below): 103 items, 13.1 h** (10.6 h of items + 2.5 h of shared builds); on a base that differs in two or more dimensions (distance ≥ 2): 76 items, 9.3 h of items.
- Biggest bucket by hours: row 8, a level key is a new signal set (5.5 min a value); by count: row 1 (58 items, 2.12 million cells, 6.5 minutes of sweep).

## 1. The inventory (измерено, srv export 16.12.2026)

One batched export of the Chronicle DB over ssh (the `list --project П-42 -n 100000` call for the headings, then one read-only SQL script on srv for entries with texts, the hypothesis bank and the cell counts; 5 calls: the `list` heading call, one read-only SQL script for entries with texts and the bank, one for the cell counts, `cells-count`, `hyp stats`; no per-row query). Counts:

| source | count |
|---|---|
| Chronicle entries of П-42 (807) + П-TK420 (1) | 808: result 210, verdict 204, correction 102, amend 83, prereg 81, measure 34, experiment 31, step 22, freeze 21, note 20 |
| entries of a tried kind (result, verdict, measure, experiment) | 479 |
| **distinct tried items** (one per task `TK-NNN`; 20 entries have no task and stand alone) | **239** (219 tasks + 20 untasked entries) |
| tasks with only prereg / step / freeze / amend / note (planned or paperwork, nothing tried) | 19 of 238 tasks, not counted |
| backtest cells stored in the DB (`metric_cur` with a cell key) | **2 115 338**, all in 7 tasks: TK-674 2 049 236, TK-699 59 727 (a recount of cells already in TK-674), TK-680 4 088, TK-676 1 468, TK-697 671, TK-971 100, TK-701 48 |
| hypothesis bank rows | 453 (the brief says 454; `hyp stats` and the export say 453): P-42 248, pre-P-42 Bybit densities 167, pumps 23, DEX→CEX 14, one without an era |
| bank rows with a tried status (работает 7, кандидат 22, не ясно 117, не работает 159) | 305: P-42 era 164 (129 point to an item above, 35 do not), other eras 140 |
| bank rows never run: new 46, postponed 39 | 85 — a queue, not a re-run |
| bank rows dropped 58, superseded 5 | the status does not say whether the idea was run: «не посчитано» |

**Variants.** The unit is a cell or variant as the entry names it. Sizes: stored cells (DB, измерено) for 5 items of rows 1–9 (and 1 of row 10); the grid size read from the entry text for 113 items (модель: the biggest numbers were read by hand, the small ones come from a pattern match on «клеток / cells / вариантов / variants / прогонов / runs / испытаний / trials» in the title and the body; the headline sums are stable to it, the small items are not); **«не посчитано»** — 15 items of rows 1–9 and 3 of row 10 have no grid size in the record (listed in section 5); they are charged one call each.

The variant total of rows 1–9 is 632 857 609, of which 619 666 448 are the sweeps of TK-1110 (row 3, exit × portfolio grid, already run by the grid engine) and 11 059 200 the nominal entry grid of TK-790 / TK-792 (row 8). Without these two the figure is 2.13 million, 99 % of it row 1 (the TK-674 map of axes, 2 049 236 cells; TK-699 recounts 59 727 of the same cells, so the distinct count is lower by up to that).

## 2. Items by plane and the clock of each (rows 1–9)

Throughput: the rehearsal file `kb/task/TK-1116/rehearsal-2026-12-16.md` does not exist yet on any branch (checked 16.12), so the scope table's clocks (`docs/research/reviews/tk1116-turbo-critic-scope-2026-12-16.md` §1) and the batch numbers of the cards TK-1108 / TK-1112 are used, each labelled. A batch is charged by the batch rate, one 10 s call per item (7.7–11.9 s, измерено, row 1), never single latency × N.

| plane | items | variants tried | не посчитано (items) | throughput used | label | hours |
|---|---|---|---|---|---|---|
| 1 filter (column / list / mask) | 58 | 2 122 011 | 6 | 5.4e3 variants/s | модель (upper bound taken from the measured 5.4e3–1.0e4 exit configs/s of rung 10) | 0.27 |
| 2 portfolio keys | 7 | 143 | 1 | 1.1e4 variants/s | измерено (72 576 variants in 6.2–6.6 s) | 0.02 |
| 3 exit grid, native rules | 26 | 619 667 630 | 4 | 5.4e3 exit configs/s; the TK-1110 sweeps 2.3e6 variants/s | измерено (rung 10, spec ER; R1 104.6 M variants in a 45 s sweep) | 0.15 |
| 4 stake | 5 | 506 | 0 | 0.35 s a weight value | модель (+5.45 % a weight value измерено × 6.5 s) | 0.06 |
| 5 pre-signal feature, 1 min | 4 | 83 | 1 | 10 s a feature | модель (8–12 s) | 0.24 |
| 6 pre-signal feature, < 1 min | 2 | 6 | 0 | 10 s a feature | модель (8–12 s once `pre1s` is wired; 158–371 s native lane before) | 0.02 |
| 7 new exit rule, new code | 9 | 227 | 1 | 97 s a family pass + 3 s a value | модель (89–105 s + 1–5 s) | 0.46 |
| 8 level key of phase 1 | 14 | 11 059 274 | 2 | 338.8 s a key value; TK-790 / 792 by `breakout grid`: 521 s and 840 s × 4.2 windows | измерено (328.8 s, row 8); grid path измерено on its own 2 windows, × 4.2 (166 d → 16 months) модель | 8.77 |
| 8* mixed first-generation grids (row 8 or 1–3, split not recorded) | 3 | 398 | 0 | one build 338.8 s + sweep | модель | 0.28 |
| 9 level / trigger list | 5 | 7 331 | 0 | 8.5 min a list | модель (5–12 min; two tables измерено) | 7.24 |
| shared: 2 base sets K0N / K5N (328.8 s each) + 2 cube passes (106.2 s each) | — | — | — | measured set build, modelled cube pass | измерено + модель | 0.24 |
| shared: the old filter-axis columns not native to the set (85 axes of the largest set t697 × 97 s) | — | — | — | the axes of the TK-674 map are not counted | **догадка** (upper; lower 85 × 10 s = 0.24 h) | 2.29 |
| **total rows 1–9** | **133** | **632 857 609** | **15** | | | **20.1** |

Range: **63.1 h** if every row-8 and 8* variant is one build and every row-7 value its own pass (upper, unbatched; the level-key variants of the first-generation grids L-129 / L-130 / TK-493 alone are 37 h of it) — **9.0 h** if each row-8 item is one build, the lists are 5 min, the old columns are 10 s each (lower). The 20 h central case charges row 8 per recorded variant and the three mixed grids by one build each.

Where the hours sit (central): row 8 **8.8 h** (44 %): L-70 «fresh level», 36 variants a universe, 4.1 h; TK-790 / TK-792 by the grid engine 1.6 h; the rest are single entry-key values at 5.8 min each. Row 9 **7.2 h** (36 %): TK-1037 and TK-1042 retest families, TK-975 approach leg, TK-979, TK-850 — each list 8.5 min. Row 7 0.5 h. Rows 1–6 together **0.8 h**, the shared builds **2.5 h**. The whole of row 1 — 2.12 million cells of the TK-674 map of axes — is 6.5 min of sweep + 58 calls; its cost is the columns.

Not in these hours: the executor time of writing new feature code (the clock is save → answer, not idea → answer; writing is minutes to hours an item), the lock wait of 28.8 s measured in L when another executor holds the engine, and a cold page cache (the tables are 2.4 GB). Row 6 uses the `pre1s` arrays: the K card lists `pre1s_*` in the cube layout; whether they ship in the landed binary is «не проверено» here.

## 3. Base at the time, and the update subtotal

**Today's base** (the target of every re-run): universe c539 with the TK-947 survivorship fix (539 crypto coins); entry lines K0N / K5N (night skip 00:00–03:59 GMT+4 frozen 05.12, L-736); 16 seen months 2025–2026; taker entry at the signal + 4 ms (В-168); Bybit tariff taker 3.5 / maker 1.4 bps minus 10 % (`src/breakout/costs.rs` `TAKER_FEE_BPS`, `MAKER_FEE_BPS`, `FEE_REBATE_SHARE`; the owner's tariff named in L-236); engine = master, rung 10, byte-equal gates to the earlier binaries (TK-683, TK-706). Short side only in the tables of row 1–9 (the long side is row 10).

**How the base of an item was assigned** (модель): by the date of its first tried entry, through the epochs the Chronicle itself marks — the minute-bar → tick switch 15.11 (L-62), the 775-contract universe 19.11 (L-113, TK-621), the crypto-only c539 22.11 (L-333, В-175), the R2 base and the engine fixes 30.11–01.12 (L-567, TK-800), K0N / K5N 05.12 (L-736), the honest universe 07.12 (TK-947). Spot-checked against the entry text on six items (TK-493 566 coins 01.07–13.11; TK-643 h775; TK-674 c539; TK-800 R2 fixes; TK-886 K0N; TK-947); not read item by item. **Fee:** the tariff is first named on 20.11 (L-236); for items before it the fee is «не проверено». Per-item base text is in the CSV (`rerun-everything-2026-12-16-items.csv`, column `base_at_the_time`).

| distance | base at the time | differs from today in | items (all) | items rows 1–9 | variants | не посчитано | hours rows 1–9 | row 10 | nothing to re-run |
|---|---|---|---|---|---|---|---|---|---|
| 0 | c539 (TK-947) · K0N / K5N · 2025 + 2026 · 4 ms taker · tariff 3.5 / 1.4 bps | — | 66 | 30 | 619 675 016 | 1 | 6.91 | 20 | 16 |
| 1 | c539 before the TK-947 fix · K0N / K5N · 2025 + 2026 | universe (+4 / +5 trades in 2026 m01–m06 after the fix) — small | 34 | 27 | 1 489 | 4 | 1.26 | 1 | 6 |
| 2 | c539 · R2 (L050) + nc24 · 01.01–24.09 and 25.09–24.11 · engine before the TK-800 fixes | base config, windows (2026 only), engine fixes — three dimensions | 45 | 21 | 11 059 590 | 3 | 3.49 | 9 | 15 |
| 3 | c539 / h775 · L_base / S_base (stop 3 % / 4 %) · 01.07–13.11 (136 d) · f12 columns before the TK-699 fix | universe, window, base config, columns — four | 32 | 15 | 2 116 011 | 0 | 0.24 | 3 | 14 |
| 4 | h775 (775 contracts, TradFi) · 01.07–13.11 · tick engine, 4 ms, no slippage and queues | universe, window, base config, fill details — four | 35 | 24 | 1 396 | 4 | 0.69 | 5 | 6 |
| 5 | tick engine v13–v21 · 566 / 544 coins · 60 d or 136 d windows · funding not modelled | universe, window, funding, engine, fee unverified — five | 22 | 14 | 3 955 | 3 | 4.73 | 0 | 8 |
| 6 | minute bars v1–v11 · 227 → 566 coins · 60 d · latency 200 ms | data type (minutes), latency, universe, window, fee unverified — all | 4 | 2 | 152 | 0 | 0.19 | 0 | 2 |
| 7 | another project (G-016 DEX → CEX) | data and engine — not comparable | 1 | 0 | 0 | 0 | 0.00 | 1 | 0 |

**Subtotal, only the items on an outdated base** (the owner: re-running them is useful, the hypotheses stood on an old base). Ranked by distance, farthest first (items of rows 1–9 · variants · hours of the items; the shared builds of 2.5 h are added once at the end):

| rank | distance | items | variants | hours |
|---|---|---|---|---|
| 1 | 7 (other project) | 0 | 0 | 0.00 |
| 2 | 6 (minute bars) | 2 | 152 | 0.19 |
| 3 | 5 (early ticks) | 14 | 3 955 | 4.73 |
| 4 | 4 (h775) | 24 | 1 396 | 0.69 |
| 5 | 3 (c539 / h775, 01.07–13.11) | 15 | 2 116 011 | 0.24 |
| 6 | 2 (R2 era) | 21 | 11 059 590 | 3.49 |
| 7 | 1 (K0N / K5N before the TK-947 fix) | 27 | 1 489 | 1.26 |
| | **≥ 1 (all outdated)** | **103** | **13 182 593** | **10.61 + 2.5 shared = 13.1** |
| | ≥ 2 (two or more dimensions differ) | 76 | 13 181 104 | 9.35 + 2.5 shared = 11.9 |

Row 10 items on an outdated base: 19 of 39 (distance 1: 1; 2: 9; 3: 3; 4: 5; 7: 1); these stay «days each» whatever the base.

Reading it: the outdated bucket is three quarters of the items (103 of 133) and two thirds of the hours (13.1 of 20.1 h). The two farthest bases (early ticks, minute bars) are 16 items and 4.9 h, and 4.1 h of that is one item, L-70 «fresh level» (44 level-key variants, 36 a universe, on the early tick engine); the R2 era (distance 2) is 3.5 h: the two entry grids TK-790 / TK-792 (1.6 h), the e-grid TK-851 (0.7 h) and the slope-line family TK-850 (0.85 h). The December items on today's base (distance 0) hold 6.9 h of the 20.1, 6.4 h of it the row-9 list families (TK-1037, TK-1042, TK-975, TK-979) — new work, not an update.

## 4. Row 10 — not a re-run, days each (39 items)

| shape | items | variants in the records | keys |
|---|---|---|---|
| order book | 17 | 786 (+3 unsized) | TK-648, TK-654, TK-930, TK-935, TK-938, TK-940, TK-943, TK-950, TK-951, TK-954, TK-968, TK-977, TK-984, TK-988, TK-978, TK-991, TK-996 |
| limit/maker | 5 | 27 | TK-616, TK-641, TK-652, TK-829, TK-870 |
| ladder | 4 | 80 | TK-808, TK-812, TK-813, TK-936 |
| trail | 2 | 6 | TK-799, TK-801 |
| other (liquidations) | 2 | 62 | TK-931, TK-934 |
| second leg | 2 | 83 | TK-953, TK-1053 |
| other project (G-016, DEX to CEX) | 1 | 104 | L-145 |
| NATR stop (+long) | 1 | 1 468 | TK-676 |
| long | 1 | 361 509 | TK-692 |
| NATR stop | 1 | 9 | TK-736 |
| other (entry latency = fill model) | 1 | 25 | TK-831 |
| other (exit latency = fill model) | 1 | 3 | TK-833 |
| third lot | 1 | 3 | TK-852 |

Beside them in the bank: 140 tried rows of the older eras — Bybit order-book densities 109, pumps 22, DEX → CEX 9 — on other data and another engine: also «days each», not counted in the hours; 35 tried bank rows of the P-42 era have no matching Chronicle item (mostly the wave-0 rows of TK-1107, `H-421…H-430`) and are «не посчитано». 13 items of rows 1–9 also have a long half (the long side is row 10); their long halves are not in the hours.

## 5. Items with no grid size («не посчитано»)

Rows 1–9 (15, one call each is in the hours): L-69 (row 8), TK-588 (row 5), TK-596 (row 1), TK-622 (row 1), TK-650 (row 3), TK-655 (row 8), TK-668 (row 3), TK-847 (row 1), TK-857 (row 3), TK-860 (row 2), TK-894 (row 1), TK-905 (row 1), L-767 (row 1), TK-914 (row 3), TK-1045 (row 7).

Row 10 (3): TK-930, TK-940, TK-968.

## Algorithm

Read the Chronicle once (headings, then texts, the bank and the cell counts by three srv calls); group the 479 tried-kind entries into 239 items by task; assign each item a plane 1–10 or «nothing to re-run» from its title (by hand, 239 titles read once); take its variants from the DB cells, else from the grid size in the record; assign the base epoch by the date of its first tried entry; hours = calls × 10 s + builds × 328.8 s + lists × 8.5 min + variants ÷ the plane's batch rate, summed; the range moves the build and pass counts. The 239-row table with every assignment is `rerun-everything-2026-12-16-items.csv`.

## Weak points

- **The plane of an item is my reading of its title** (239 titles, bodies read for about 15): the mixed first-generation grids (L-129, L-130, TK-493; 398 variants) could be mostly row 8 (37 h more, the upper bound) or mostly rows 1–3 (minutes). Neighbouring items with several mechanisms (TK-617, TK-815, TK-1044) got their main one.
- **Row 1 is the model with the least input.** 5.4e3 variants/s is the measured rate of an exit config, used as an upper bound of a mask with one exit config; the mask run measured so far is 32 masks × 10 368 variants in 0.72–4.15 s (TK-1112). A mask-heavy item (TK-674, 2.05 million cells) is 6.3 min on this rate; if every mask had to rebuild its lot index it would be hours. Whether the TK-674 axes exist as columns of the u16 set is «не проверено»; the 2.3 h of columns is a **догадка**.
- **Row 8 per variant** assumes every recorded variant is its own phase-1 key value; some are post-phase-1 keys and cost less (the lower bound). The grid-engine path (`breakout grid`) gave 1 s a level set a window on its own base (TK-790); whether it is byte-equal to the engine of today is «не проверено», so the 328.8 s path is the charged one.
- **Variants are counted as the records name them**: 99 % is TK-674 (cells of one family), TK-1110 and TK-790 / 792. The distinct number of hypotheses is the 239 items, not the millions.
- **Base distance by date**, not by reading each item: an item written late may rest on an early frozen set; the fee before 20.11 is not verified.
- **Not measured**: the rehearsal clocks (the file does not exist yet); the long side; any wait for the engine lock; the cost of writing the feature code.
- This is an estimate of machine time. It says nothing about whether a re-run will find anything: the labels of the old results («не работает» etc.) stay as they were until the item is run.

## Development

- **What works and why.** Everything above the entry is a column, a mask or a spec axis, so the 2.1 million cells of row 1, the 619 million sweep variants and the portfolio / exit rows cost minutes in all; the hours are in the rows that change the signal stream (8, 9) or need new tick code (7).
- **Next, by hours saved.** (1) Run the level-key families (L-70, TK-790 / 792 and the first-generation grids) through one entry-grid pass (`breakout grid` equal to the engine, TK-790) instead of builds: row 8 from 8.8 h to about 2 h (**догадка**, not measured on today's engine). (2) Make the list lane (X) take a family of triggers in one call: row 9's 7.2 h is 51 lists. (3) Read the TK-674 axis list and check which are native columns of u16: the 2.3 h of the guess. (4) The rehearsal of rows 1, 4, 5, 8, 9 replaces every «модель» row above.
- **Outsiders kept alive.** The 85 hypotheses never run (46 new, 39 postponed) join the same planes without extra cost; the 140 tried rows of the older eras and the 39 row-10 items are the days-each queue, to be named by the owner by shape (order book is 17 of 39).
