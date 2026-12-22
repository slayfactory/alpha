# TK-1125: blow elsewhere - the list of blows and the short-window context

Executor notes, stage 1 of 2. No money of any lot outside the old windows was printed, summed or read; the run files stay on srv under `/data/tk1125/blow-elsewhere/`.

## Commands

- `alpha-wickentry blow-list` (`src/wickentry/blowlist.rs`): the list and the context. Out: `blows.tsv`, `days.tsv`, `coins.tsv`, `ctx/<block>/{windows,tk,rank,ticks}.tsv`.
- `blow-gate` and `blow-diff` (`src/wickentry/blowgate.rs`): counts only; `blow-diff --money` is for runs over the old windows.
- Selector off: cell keys `topn=0` with arm `2880:0` (0 wicks). `topn` was refused below 1; 0 now means "the rank is not read". Old cells are unchanged.
- Universe: `/data/p42-tk621/universe/symbols-crypto.txt` (539, LYNUSDT out = 538); listing dates `contracts.csv` beside it.
- Volume of the day before (item 6): sum of price x quantity of the coin-day in the tick store (`days.tsv`).

## What depends on the window's start and end

| thing | where | consequence |
|---|---|---|
| tape slice `[D - 2 h, wend + timeout + 60 s]` | `retune/driver.rs:1461`, `WARM` `run.rs:39` | a short window reads the same 2 h of warm-up |
| grid origin from `D - WARM` | `retune/driver.rs:410` | same second grid phase, whole-second `D` or not |
| blows counted in `[D, wend]` only | `retune/driver.rs` (`i0`, `i1`), `blow.rs:291` | the list's window holds the moving print |
| windows with < 1000 prints are skipped | `retune/driver.rs:1470` | counted as `wins_short` |
| quiet 60 s per coin and side | `blow.rs:255`, state in the ledger `engine.rs:65` | carried across windows of a coin and block |
| cap and one price per side | `engine.rs:1876` | carried across windows by the ledger |
| MACD warm-up 40 x max period bars | `macd.rs:377` | about 1040 s, inside the 2 h slice |
| lot open at `wend` | walk goes on to the end of the tape, else `how=3` | old lots lived <= 65 s, orders <= 98 s; windows end 300 s after the last moving print |
| price step | was the gcd of the prints of the window; now `ticks.tsv` | one step a coin and day (below) |

No future knowledge: a window exists iff a print moved >= 2.5 % within <= 5 s. That is a superset of the blows of any cell with `be` >= 2.5 and `bw` <= 5000; the engine decides from prints up to the blow only. Cells with a smaller `be` or a longer `bw` are not covered. The price step is read from the whole day, so also from prints after the blow (it is a property of the contract and sets only the taker slippage of 2 steps).

## Are the old windows and the arming known at the second they are used?

Arming: yes. The old windows' edges: not all of it (65 and 32 windows below).

- **Window.** `alpha-wickwin build` (`src/wickwin/windows.rs:135` `build_windows`): a minute is covered when a wick is known in the last 24 h, or in the last 72 h while the coin is in the hour's top 20; stretches less than 10 min apart merge and are cut to 2 h at most. `D` = start, `wend` = end (ms). `src` 0 = frozen set, 1 + why = stood aside or not decided: a label the engine does not trade on. `dfl` = 15 % quantile of the depths of bursts known before `D`. The build of the context is the strict one (6 bursts known at `D`), so the whole-run coin filter removes nothing more (`/data/tk1125/retune-v3/ctx_v3.sh`, rule `one`).
- **Wick time** (`tk.tsv`): the END of the wick's minute (`tools/p42/tk1125/wickwin_inputs.py:48`), and the wick is judged from that candle and earlier ones (`src/wickfit/events/bars.rs:110`).
- **Rank** (`rank.tsv`, one value an hour): NATR over candles before the hour (`src/wickfit/bars.rs:191`) and the $ volume of the 24 h before it (`bars.rs:247`). `natr/`: the same series a minute, read only by cells with NATR bounds; the new context has none.
- **Arming** is decided again every second (wick times `<=` the second, the hour's rank), so a merged gap gives no order: `wend` is used only as the bound of the blows counted.
- **Later than `D` (old windows):** (a) `wend` itself (merge and cut); no order reads it. (b) a window is DROPPED when a day file of its span is missing or it holds < 1 000 prints over `[D - 2 h, wend + timeout + 60 s]`, which reaches past `D`: status 1 / 2 in `win/out-c18-v2/windows.tsv`, 30 + 35 = 65 windows with `D` in 1 Oct - 18 Dec (some of them never armed), beside 4 086 in the context. The driver has the same skip (`driver.rs:1470`): 0 in the old context's runs.
- **New windows** are cut around a print that already moved (`D` = that print - 10 s), so every one is opened on something later than `D`. That is the same as watching the coin all the time: an order comes only from a blow, decided print by print, and no blow of a cell with `be >= 2.5`, `bw <= 5000` lies outside a window but 4 of 11 850 in November (end of data). The 1 000-print skip costs the new run 32 of 18 429 windows (1 in November, 31 in December): their blows are not taken, decided on prints after the blow.

## The gate, and three causes of difference it found

Gate (old = old windows with the same step file, new = short windows; cell `q-be4-w1000`, grid 0): old lots 397 (without LYNUSDT), matched 397, other price or exit 0, only old 0, only new inside the old windows while armed 0; new inside an old window while not armed 52, new outside the old windows 1 026.

1. **A window the range gate leaves empty lost its blows** (engine, fixed): no armed second -> no `share` -> status 6, the order never looked for. Old 2 h windows: X3 on four grids, 1 588 lots, none changed, +0 $.
2. **The price step came from the window's own prints**: it differs between a short and a long window. Now `ticks.tsv`, one step a coin and day.
3. **A gcd over a day is not the step either**: 1000000BOBUSDT 5 Oct has 1 285 settlement prints off its grid (of 425 079), IRYSUSDT 23 Oct 4 (of 14 million), AGTUSDT up to a few per cent all day. The step is the coarsest of 1 / 2 / 5 x 10^k that 80 % of the day's prints are on. **This is the step the run must use.** Days of AGT, AKE, IRYS, BOB split into < 10 % off or >= 80 % off the coarse grid, one day between. That the off-grid prints are price-improvement fills is a guess, not checked.

## The price step: who was wrong, and the money in the old windows

X3 on four grids, stored runs (step from each 2 h window) against one step a coin and day, old windows only: 236 of 1 588 lots change their exit price, net 1 904.83 -> 1 883.06 $ (-21.77 $). One lot a grid changes its entry (verifier, 22.12): BULLAUSDT 27.10, long, 0.058 -> 0.058003, a price off the exchange's grid; two of 1 475 fills stand off the step. The day step itself is wrong on two days: AGTUSDT 22.10 (the exchange changes it inside the day) and GUAUSDT 17.12 (23 % settlement prints); 2 fills, none of X3 on grid 0.

On grid 0, the 19 lots where the stored run and the first short-window run disagreed: the day step equals the stored run on 12 (BOB 11, IRYS 1), the short run on 6, neither on 1 (AGT). So both had the wrong step: the stored run on 7 of the 19, the short run on 13.

## Counts of the gate (no money)

New fills outside the old windows 1 026, inside an old window while not armed 52. By month and side (outside / inside not armed): Oct short 152 / 8, long 182 / 10; Nov 107 / 5, 117 / 4; Dec 225 / 14, 243 / 11.

| group | fills | coins | of them 5 % or more in 1 s |
|---|---|---|---|
| N: coins in no old window from 1 Oct to 18 Dec | 371 | 134 | 219 |
| H: listed coins in other hours | 707 | 115 | 404 |

| month, side | N (5 % or more) | H (5 % or more) |
|---|---|---|
| Oct short | 66 (38) | 94 (50) |
| Oct long | 79 (42) | 113 (65) |
| Nov short | 22 (17) | 90 (55) |
| Nov long | 29 (16) | 92 (51) |
| Dec short | 82 (51) | 157 (97) |
| Dec long | 93 (55) | 161 (86) |

Ten busiest minutes of 4 December (UTC, coins / fills): 22:47 75 / 104, 22:48 34 / 41, 23:09 27 / 33, 23:10 10 / 14, 22:46 10 / 13, 23:07 9 / 9, 23:08 7 / 8, 22:49 4 / 4, 22:50 2 / 2, 22:51 2 / 2.

## Tape quality of the new fills

Under 5 / 20 / 70 M$ traded the day before: 40.4 / 60.9 / 72.4 % (no file for the day before: 2 fills). Coins 249. Largest day 4 December, 23.5 %. Within 1 h of a listing's first print: 2 fills (0.2 %).

## List

538 coins, 41 233 coin-days read. Coin-days without a file (before the first file / after the last / between): Oct 334 / 108 / 0, Nov 300 / 210 / 0, Dec 180 / 137 / 0. Blows of 2.5 % and more: Oct 14 395, Nov 11 850, Dec 11 169. Windows: Oct 7 234 (456 coins), Nov 5 919 (335), Dec 5 276 (441).

## Cost

List 147 s wall, memory peak 13.6 GB. One cell, one grid: 63 - 117 s wall (srv shared), driver rss 6.7 GB. Twelve copies of the cell, one grid: 155 s, 7.0 GB, 29 MB, so 12 cells x 4 grids is about 10 - 11 min, about 120 MB.

## The run

- Binary `/data/tk1125/blow-elsewhere/bin/alpha-wickentry.5ac93245`, md5 `5ac93245abcd96c27749a4ee87b97ed1`, commit 65cdcb525 (GC and Quality success).
- md5: `blows.tsv` ce37bea5b4a253e61f5d28676bdc2108; `windows.tsv` Oct feaba25381752f7b3715d058314cff2d, Nov 00272914219a540363fe22ae9238d73c, Dec 4445231b478b543cf0a6b30ab5dab7a9; `ticks.tsv` Oct 3b454032c05a39783aea7f1472102308, Nov 0e005e008a7aa5739563d8369837d2af, Dec 696b03dddf5d2cdee5317242ade3c956.

## Tests and mutation

`src/wickentry/blowlist/tests.rs` (list, merge, clipping, gate classes, selector, step, minutes) and `retune/tests.rs::a_blow_is_taken_in_a_window_the_range_gate_leaves_empty`. Mutation: in `windows()` `d <= w.1` -> `d < w.1` breaks `windows_merge_when_they_touch_and_stay_apart_otherwise`.
