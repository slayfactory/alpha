# TK-1125 P0 + P3: the tail rule against its null, the book in %, and the mark-to-market drawdown (executor, 18.12.2026)

Owner: «а нужно чтобы он не денег добавил а идиотизма сократил»; «все нужно в ПРОЦЕНТАХ!». Rows P0 and P3 of the round-2 plan of `docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v3.md` §6 (spec v3: `kb/task/TK-1125/spec-v3.md`). Month = entries 14.10 – 14.11.2026 UTC. Three bases: **E1** (ungated reference: W10 s, own p15 floor, no gate), **R2** (W60 / floor 2 % / share ≥ 0.33 on 5 / 30 s), **R0G** (R0's gate cell: E1 ladder with the share ≥ 0.33 on 10 / 60 s, the gate inside the engine). Every % is of the coin's ONE capital (the E1 base's: most positions open at one instant × 500 $) unless it says «own capital» (the run's own most-open × 500 $) or «book capital».

## 1. Result (измерено; one month, one grid phase, 1-s marks)

**P3, mark-to-market drawdown (every open position marked at each 1-s close).** The largest coin drawdown of the R2 base reads **21.8 % (PTB)** against 17.6 % realised; AGT is second at 21.6 %, IRYS third at 20.4 %. The thesis «≥ 19.3 %» holds (21.8 ≥ 19.3, inside the critic's bounds 19.3 – 23.3). The tail coin stays PTB (AGT 0.2 pp behind: a tie). In R0's gate cell the tail coin moves from LYN (13.7 % realised) to **AGT (19.9 %)**; the E1 reference goes 53.6 → 57.5 % (UAI), without UAI 22.6 → 26.3 % (Q). So the realised-to-MTM cut E1 → R2 is 53.6 → 17.6 (3.0×) realised and 57.5 → 21.8 (2.6×) marked; without UAI 22.6 → 17.6 realised and 26.3 → 21.8 marked (1.2×).

| base | fills | coins | largest realised dd % (coin) | largest MTM dd % (coin) | 2nd MTM dd % (coin) | 3rd MTM dd % (coin) | coins with MTM dd >= 10 % | coins with MTM dd >= 20 % | coins with realised dd >= 10 % | coins with realised dd >= 20 % | coins with MTM dd above realised by > 2 pp | largest MTM dd without UAI % (coin) | largest realised dd without UAI % (coin) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| E1 | 1998 | 56 | 53.6 (UAI) | 57.5 (UAI) | 26.3 (Q) | 24.7 (LIGHT) | 9 | 4 | 6 | 2 | 23 | 26.3 (Q) | 22.6 (Q) |
| R2 | 1472 | 51 | 17.6 (PTB) | 21.8 (PTB) | 21.6 (AGT) | 20.4 (IRYS) | 6 | 3 | 3 | 0 | 18 | 21.8 (PTB) | 17.6 (PTB) |
| R0G | 1357 | 54 | 13.7 (LYN) | 19.9 (AGT) | 17.3 (PTB) | 15.9 (Q) | 5 | 0 | 3 | 0 | 17 | 19.9 (AGT) | 13.7 (LYN) |

The largest drawdown under six readings (the critic's §1.3 table, now with the exact marks):

| base | realised, one capital (the spec) | realised, own capital | floating lower bound (single worst fill), one capital | floating upper bound (stack at one print), one capital | MTM at 1-s marks, one capital | MTM at 1-s marks, own capital | MTM at 1-s marks, without UAI, one capital |
|---|---|---|---|---|---|---|---|
| E1 | 53.6 (UAI) | 53.6 (UAI) | 54.3 (UAI) | 57.6 (UAI) | 57.5 (UAI) | 57.5 (UAI) | 26.3 (Q) |
| R2 | 17.6 (PTB) | 24.2 (UAI) | 19.3 (PTB) | 23.3 (AGT) | 21.8 (PTB) | 26.1 (UAI) | 21.8 (PTB) |
| R0G | 13.7 (LYN) | 13.7 (LYN) | 14.3 (Q) | 21.6 (AGT) | 19.9 (AGT) | 23.8 (AGT) | 19.9 (AGT) |

Per coin, every coin, standard columns, % of one capital, $ last: `per-coin-E1.md`, `per-coin-R2.md`, `per-coin-R0G.md` (MTM dd on one and on own capital next to the realised dd, the floating bounds, trades, net, gross profit / loss, Sharpe, best / worst trade, losses in a row, win rate, MFE / MAE). The ten largest MTM drawdowns per base with peak and trough time: `mtm-tables.md`.

What the tail coins are at the trough (`mtm-tables.md`): PTB (R2) 5 longs open at 22.10 08:35 UTC after the 01:40 peak; AGT (R2 and R0G) 5 shorts open on 16.10 at 23:16:50 UTC, 39 s after the peak, single marks down to −26.5 % of the entry price; UAI (E1) 10 longs at 08.11 01:32 UTC.

**P0, no engine** (same fills). The critic's tail rule against the random refusal of the E1 reference's fills at the cell's refused share (R2 q = 0.263, R0G q = 0.321; 1 000 draws, seed 7; by episode and by fill), without UAI (the reference's worst coin):

| base | (i) episodes < -2 % w/o UAI | (i) better than 95 % of draws | (ii) ten worst w/o UAI | (ii) better than 95 % of draws | the rule | cost: ex-UAI money | money vs the null |
|---|---|---|---|---|---|---|---|
| R2 | 29 (null p5 / p50 / p95 17 / 21 / 25) | no | -69.6 pp | no | not shown lower | 106.7 % of E1; draws at least as good 5.7 % | inside the null |
| R0G | 16 (null p5 / p50 / p95 16 / 20 / 24) | no | -44.6 pp | yes | lower | 90.9 % of E1; draws at least as good 13.8 % | inside the null |

- **R2 base: the rule does not show a lower tail.** 29 episodes worse than −2 % of the coin's capital without UAI against a null of 17 / 21 / 25 (p5 / p50 / p95; 100 % of the draws at least as good); the ten worst without UAI −69.6 pp, 61 % of the draws at least as good. The money is beyond the by-fill null (0.2 % of the draws at least as good) and at its edge by episode (5.7 %).
- **R0G: lower by rule (ii), not by (i).** Ten worst episodes without UAI −44.6 pp, 3.2 % of the episode draws at least as good; episodes worse than −2 % without UAI 16 against p5 16 (9.6 %); the book's realised drawdown 9.0 % of the book capital against the null's p5 10.6 % (1.9 % of the draws). Cost: ex-UAI money 90.9 % of E1, inside the null (13.8 % of the episode draws at least as good).
- The money of the R2 base is the one property beyond a random refusal on both sides in the critic's §1.1; here the same counts reproduce (the critic's table: 29 / 29, −69.6, 107 %).

The five worst episodes of every base:

| base | coin | episode net, % of the coin's one capital | fills | first fill (UTC) |
|---|---|---|---|---|
| E1 | UAI | -31.4 | 10 | 08.11 01:20 |
| E1 | Q | -16.8 | 6 | 27.10 06:28 |
| E1 | UAI | -12.0 | 8 | 05.11 02:40 |
| E1 | LIGHT | -12.0 | 4 | 25.10 08:44 |
| E1 | SIREN | -11.6 | 10 | 16.10 08:10 |
| R2 | IRYS | -16.0 | 3 | 24.10 01:25 |
| R2 | PTB | -13.4 | 5 | 22.10 08:35 |
| R2 | TAG | -8.6 | 4 | 25.10 08:42 |
| R2 | UAI | -7.1 | 3 | 05.11 02:40 |
| R2 | AIN | -5.7 | 4 | 31.10 13:03 |
| R0G | PTB | -8.1 | 5 | 22.10 08:35 |
| R0G | UAI | -6.6 | 4 | 05.11 02:40 |
| R0G | Q | -6.4 | 5 | 18.10 10:37 |
| R0G | LYN | -5.3 | 5 | 10.11 10:15 |
| R0G | LYN | -4.4 | 4 | 12.11 19:55 |

**The book in % of its own capital** (the book never holds more than 15 / 10 / 12 positions at once):

| base | fills | most open at once | book capital $ | sum of coin capitals $ | net, % of book capital | max drawdown, % of book capital | worst day, % of book capital | days below zero | net, % of the sum of coin capitals | max dd, % of the sum of coin capitals | ex-UAI net, % of ex-UAI book capital | ex-UAI max dd, % of ex-UAI book capital | net $ | max dd $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| E1 | 1998 | 15 | 7500 | 119500 | 3.7 | 33.0 | -16.7 | 10 of 31 | 0.2 | 2.1 | 37.8 | 10.6 | 276 | 2474 |
| R2 | 1472 | 10 | 5000 | 117000 | 56.3 | 11.1 | -8.7 | 7 of 31 | 2.4 | 0.5 | 60.5 | 8.1 | 2815 | 556 |
| R0G | 1357 | 12 | 6000 | 116000 | 42.0 | 9.0 | -5.9 | 6 of 31 | 2.2 | 0.5 | 43.0 | 9.0 | 2518 | 541 |

**The two halves of the month** (entries before / after 29.10 12:00 UTC; ex-UAI money in % of E1's of the same half; book numbers in % of the capital of the half):

| entries (UTC) | base | fills | largest dd, % of one capital | coin | largest dd without UAI, % | episodes < -2 % | episodes < -2 % w/o UAI | ex-UAI money, % of E1 of the same half | book dd, % of the book's capital of the half | book net, % of the book's capital of the half | coins dd lower / higher than E1 (all) | of the 17 big | ex-UAI net $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 14.10 - 29.10 12:00 | E1 | 840 | 22.6 | Q | 22.6 | 18 | 18 | 100.0 | 10.6 | 16.9 |  |  | 1270 |
| 14.10 - 29.10 12:00 | R2 | 850 | 17.6 | PTB | 17.6 | 23 | 23 | 160.4 | 8.1 | 40.7 | 11 / 17 | 5 / 6 | 2036 |
| 14.10 - 29.10 12:00 | R0G | 573 | 13.6 | PTB | 13.6 | 11 | 11 | 139.5 | 9.0 | 29.5 | 12 / 1 | 7 / 1 | 1771 |
| 29.10 12:00 - 14.11 | E1 | 1158 | 53.6 | UAI | 16.9 | 15 | 11 | 100.0 | 45.0 | -18.1 |  |  | 1567 |
| 29.10 12:00 - 14.11 | R2 | 622 | 9.7 | UAI | 6.6 | 7 | 6 | 63.1 | 15.9 | 22.3 | 21 / 8 | 11 / 3 | 989 |
| 29.10 12:00 - 14.11 | R0G | 784 | 13.7 | LYN | 13.7 | 6 | 5 | 51.5 | 9.2 | 14.9 | 15 / 3 | 10 / 2 | 807 |

Both gated bases earn more than E1 in the first half (160 % and 140 % of its ex-UAI money) and keep 63 % and 52 % of it in the second; the largest drawdown is lower than E1's in both halves for R2 (17.6 / 9.7 against 22.6 / 53.6) and for R0G (13.6 / 13.7).

## 2. What was run

1. `wick_p3_kernel.py`: the MTM column. A position open at the close of second s is worth side × (close − entry) / entry × 500 $ − the maker fee of the entry (1.4 bps); from the close of its exit second it is worth its realised net $. The coin's MTM equity = realised net of the exited fills + the marks of the open fills, at every 1-s close of the month; drawdown = the largest fall from the running maximum, start 0. The close of second s = the last print with t < the end of s (the rule of `coin_fit.grid_filter`). It READS the rows the engine returned; nothing of the engine's decision changes (`wick_r2.MTM_HOOK`, `wick_r3.MTM_HOOK`, three lines each; the R3 runner's job list is now `build_jobs`).
2. `wick_p3.py`: the runner. `P3_ENGINE=r2` runs the cells `10:p15:none` (E1) and `60:2:a0.33@0` (R2 base) of `wick_r2.grid_job`; `P3_ENGINE=r3` runs `0:0:1:0` (the E1 control) and `0.33:0:1:0` (R0's gate cell) of `wick_r3.coin_job`. One order per price, no re-entry, the cap across windows (the ledger), maker 0.014 % / taker 0.035 %, 4 ms, the same 1 835 armed windows, one capital per coin: all the engine's.
3. `p3_mtm_tail/p0_tail.py`: the tail rule and its null, the book, the halves, the per-coin tables; `p3_tables.py`: the reconciliation, the MTM tables, the six readings; `p3_check.py`: the blind check.

## 3. Checks

- **Reconciliation** (`reconcile.md`): every base reproduces the stored run per coin: E1 1 998 fills on 56 coins, R2 1 472 on 51, R0G 1 357 on 54; 0 coins with a different trade count, net $ (> 0.02) or max dd % (> 0.02) on all three. The E1 control of the R3 engine and the E1 cell of the R2 engine are the same 1 998 fills (coin, entry time, side, rung, net bps), 0 differences. Two fills of 1000RATS with an entry at 13.10 23:18:58 UTC are dropped from the tables (the stored runs count the month's entries); they stay inside 1000RATS's MTM series (a coin of 2 000 $ and a realised drawdown under 0.4 %).
- **Blind check** (`blind-check.txt`): the MTM drawdown of PTB, AGT, IRYS (R2), UAI, Q (E1), AGT, LYN (R0G) recomputed without the kernel, from the raw tape cut per fill and a plain `searchsorted` of each second's end: difference 0.0000 $ on all seven. It shares the mark convention, so it checks the code, not the convention.
- **Tests** (`pytest.log`): `test_wick_p3.py` (the closes against a plain loop, the boundary print, marks and steps of overlapping fills against a plain equity, a same-second entry and exit, the drawdown) and `test_wick_r3.py` (the touched module): 10 passed on srv.
- The realised drawdown on the 1-s grid is never above the stored one by fill order (`reconcile.md`, last block: exits of one second are added before the drawdown is read; 0 coins above, 10 coins per base below by more than 0.01 $; the largest differences PTB 13.62 → 13.43 % in R0G and, for the two pre-month fills, 1000RATS 0.31 → 0.0 % in R2).

## 4. Weak points and what was not checked

- **A mark is the last trade price at a second's close, not an executable price.** In a thin coin a print can sit far from the book: AGT's 5 shorts on 16.10 at 23:16:50 UTC are marked at their worst −26.5 … −25.3 % of the entry price (R2; −24.7 … −23.0 % in R0G) 39 s after the peak, and the same fills closed 260 s later at −4.7 … −2.3 % net (−472 … −231 bps; R0G: −326 … −117 bps): a mark 5 – 11 times worse than the realised result, a wick on a wick. The MTM number is an equity path through such prints, not a stop-out level. No spread, no depth (that is P2's).
- **Marks only at 1-s closes:** an excursion inside a second is not marked, so the true floating maximum can be higher; the critic's upper bound (every same-side fill of an episode at its worst print) is 23.3 % for R2 and 21.6 % for R0G, and the MTM values (21.8 / 19.9) sit between the bounds.
- **One month, one grid phase.** PTB's realised drawdown moves 13.3 – 15.8 % over the four phases (critic §1.3); the MTM numbers were run at the one phase of the stored bases. P1 (other executor) re-runs the phases; the MTM column is not in that run.
- **The largest coin drawdown is a maximum over 51 – 56 coins** and changes its owner with the cell (PTB, AGT, IRYS, LYN, Q here); 21.8 vs 21.6 % (PTB vs AGT) is not a ranking. Episode counts and the book are steadier (§1).
- **The null** is the E1 reference with fills (or whole episodes) refused at random at the cell's share: it knows nothing of the gate's mechanism, it is heavy-tailed, and p5 of a tail statistic over 1 000 draws is a rough edge. «Without the worst coin» = without UAI, fixed from the reference for both cells (R0G's own worst coin, LYN, is not removed).
- **R0G's cell is run in the R3 engine** (the gate refuses at the fill, a gated fill leaves no one-price blocker). The R2 engine's mask gate (`10:p15:a0.33@1`, 1 526 fills; arming seconds masked) is another object, not R0's cell (1 357 fills); that cell sits in `run-grid-p3.npz` as cfg 2 and is not used in any table.
- No MTM by half of the month, no book-level MTM (the coin series are not stored: 3 M seconds a coin and cell), no MTM for the R5 stop cells.
- A «lower» label of the rule is the rule's label, not a verdict; the reading is the critic's.

## 5. Looks counted (same month)

5 engine cells (3 bases used + the R2-engine mask gate, unused + the E1 control); the tail rule: 10 statistics × 2 bases × 2 nulls of 1 000 draws; 7 blind-check coin cells. About 70 new looks on the month; no cell was chosen by them.

## 6. Development paths

- The cut of the tail shrinks when the open positions are marked: 3.0× → 2.6× E1 → R2, and without UAI 1.3× → 1.2×. What holds at both readings: the tail moves from UAI's week to PTB / AGT / IRYS, 20 – 22 % marked. What to try next: the MTM column on R5's stop and take cells (`stk-stopcap2` 11.5 % and `tog-stopcap2+takepx2` 9.0 % realised) to see whether the stop cuts the marked tail as well, and on the four grid phases of P1 (the critic's R7 freezes the rule: the ten worst episodes without the worst coin and the book drawdown against the episode-level null, with the MTM column as a third reading).
- AGT is both the best coin (+29.7 % net on the R2 base) and the second tail (21.6 % marked): its 5-short stack of 16.10 23:16:50 (all five fills open 260 s, net −4.7 … −2.3 % each) is the object for P4's autopsy of the new episodes.

## 7. Files and how to run

- Engine (srv, `systemd-run`, no pkill): `bash tools/p42/tk1125/run_wick_p3.sh` with `R2_CELLS="10:p15:none,60:2:a0.33@0,10:p15:a0.33@1" R2_TAG=p3` (R2 engine; 3 workers) and `P3_ENGINE=r3 R3_CELLS="0:0:1:0,0.33:0:1:0" R3_TAG=p3r3` (R3 engine; 2 workers because P1 held 6 of the 8 cores).
- Tables (numpy only, 13 + 1 s): `python -I tools/p42/tk1125/p3_mtm_tail/p0_tail.py kb/task/TK-1125/data/wick-only <run-grid-p3.npz> <run-grid-p3r3.npz> <this dir>`, then `p3_tables.py` with the same arguments.
- Here: `run-grid-p3.npz` (R2 engine: F fills, W windows, M per coin and cell, FM per fill lowest mark), `run-grid-p3r3.npz` (R3 engine), `engine-run.log`, `engine-run-r3.log`, `reconcile.md`, `p0-tables.md`, `p0-tail-rule.csv`, `p0-book.csv`, `p0-halves.csv`, `mtm-tables.md`, `mtm-summary.csv`, `mtm-denominators.csv`, `mtm-top10-per-base.csv`, `per-coin-{E1,R2,R0G}.{md,csv}`, `blind-check.txt`, `pytest.log`, `p0.log`, `p3.log`.

## 8. Wall and deviations

- Wall: R2-engine pass 273 s (3 cells, 3 workers; base 205 s one exit-grid run, 1.3×); R3-engine pass 285 s (2 cells, 2 workers, P1 running; 1.4×); tables 13 + 1 s; the blind check about 4 min on srv. Slow: R0's gate sits in the R3 engine, so two passes, not one; the R2-engine mask gate (cfg 2 of the first pass) was a wrong object for R0's cell and cost one cell of that pass.
- `wick_r2.py` and `wick_r3.py` carry a hook line each (off by default); `wick_r3.py`'s job list became `build_jobs` (the same code). The task card was not edited; no layer was published.
