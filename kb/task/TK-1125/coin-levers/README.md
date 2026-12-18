# TK-1125 coin levers: stop trading, stop list, shortlist on the best stop (month 14.10 – 13.11.2026, 8 parts)

Protocol: Chronicle PS-1420 (`kb/task/TK-1125/coin-levers-prereg.md`, text not edited). Owner: «ты тестил стоп торговлю, шортлист, стоп лист, снижение объёма, смена весов в сетках трейлов, зависимость объёма от натра, цель по достижению прибыли рискревард» · «всё в раст». Branch `t3/tk1125-coin-stop-shortlist-levers-2` (landing branch `t3/tk1125-coin-levers-land`); critic records `docs/research/reviews/tk1125-critic-2026-12-18-coin-levers-result.md` (this reading, FIX applied below as F1 – F7) and `…-coin-levers.md` (the pre-registration); the binary `alpha-wick-coin5` md5 cd686946b835f32be52652f8f517b008 (the walks ran on `alpha-wick-coin4` md5 f6efc2358ff4da65da1aff214fe50f91, the same walker; coin5 only quotes one status string of `labels.csv`).

## Result (a label per cell, no closure; the verdict field of the Chronicle entry is empty for the critic)

**The thesis counts are not met by any of the 12 cells run.** No cell is «carried and selective» or «cuts, within luck». Labels: one coin 1 (D4), cuts by cost 3 (L2, D2, B1), worse 1 (D1), does not reach 1 (Q1), not shown 6 (L1, L3, L4, D3, B2, Q2). V1 (prior NATR floor) is **not run: needs month B fills**, charged 0.05 in the family sum.

* Best cell by the thesis counts: **D4** (the day's loss -4 R, pause 24 h): the worst-coin MTM drawdown is below S's in 5 of 8 parts and the money rule holds in all 5 (A = 5), but the only carrier is PTBUSDT (1 carrier of the 3 needed); with PTBUSDT out A' = 4. **It is inside its own null:** random blocks of its shape pass A ≥ 5 in 17.1 % of draws (`block-null.csv`, `null_q_a5`; a lower bound, 2 of 8 parts are size-unmatched, exactly its two QUSDT passing parts). Three of the «one coin» conditions hold: < 3 carriers, A' < 5, and the top coin QUSDT carries 58.6 % of its refusals (the refusals sit on QUSDT, the cut is carried by PTBUSDT).
* **Q2** (A2 floor 10 M$): over the 8 parts 8 coins' mean MTM drawdown falls ≥ 1 pp and 0 rise (exact two-sided sign p 0.0078); money 93.4 – 99.3 % of S; the worst-coin metric is below S's in 4 of 8 parts (A = 4, PTB-out A' = 0): it falls only in the 4 PTBUSDT parts, the floor never reaches LYNUSDT / QUSDT, which set the other 4. **The 8 / 0 is a count, not a direction (false-positive caveats):** (1) the sign test's null «fall and rise equally likely» is biased for a refusal lever: a coin that loses fills has less exposure, and a coin that loses all its fills goes to drawdown 0, a mechanical fall; 6 – 8 coins lose all their fills in each part (`precount.jsonl`), and 7 of the 8 falling coins (4, CROSS, HANA, TAG, THE, TOWNS, XPIN) are small names; whether they are the fully-removed coins is **не посчитано: per coin, the share of its S fills Q2 refuses beside its fall** (one pass over the `gate.f64` of the 8 parts); if ≥ 6 of the 8 are fully removed, the 8 / 0 is bookkeeping. (2) The block null cannot be read: **size-unmatched in 8 of 8 parts** (the cell refuses 676 fills = 5.7 % of S's 11 805, the null's p50 sum is 116; its worst-coin p5 = p50 = S, `null_q_a5` 0.000), so its 0.000 is not evidence for Q2, `q_c` is «not read» and charged 0.05. (3) «1 of 12 looks, 12 x 0.0078 = 0.094» treats a printed column that is not a label condition as a family test; it is not «the only coin-level direction».
* **Family sum 0.271 (provisional)** (0.221 of the 12 run cells, of which Q2's charge 0.05, plus V1's 0.05) against the bar 0.20: V1's 0.05 is a placeholder (G7 covers Q2 and D4, not V1), its real `q_c` replaces it when V1 runs. The sum guards only the first two labels («carried and selective», «cuts, within luck»); no cell reaches their counts, so it changes no label.
* **Q1 (3 M$) refuses 0 fills** (pre-count, § controls): its 8 parts equal S's byte for byte, 0 blocks. The base's own universe holds no fill below 3 M$ of trailing volume; Q1 is S, not a lever.
* **F8 (when the gate fires)**, on the part's worst coin, firings before / after S's MTM trough over the 8 parts (`block-null/<cell>/block-null-parts.csv`): L1 20 / 6, L2 15 / 1, L3 6 / 3, L4 5 / 3, D1 16 / 8, D2 11 / 2, D3 8 / 2, D4 8 / 2, B1 6 / 0, B2 4 / 2; Q cells 0 / 0. Most firings come before the trough (late share 0 – 38 %), so the cuts that exist can be causal: firing before the trough is necessary, not sufficient (D4 r0 +0: 1 firing before the trough, the worst-coin drawdown still rose 13.13 → 13.74).
* Money is paid for the cut: L2 (N=2, 24 h) cuts the drawdown in 7 of 8 parts and keeps 61 – 81 % of S's money; D2 (-2 R, 24 h) 7 of 8 parts and 77 – 104 %; B1 (bar -3 R) 6 of 8 parts, 88 – 110 %, `q_c` 0.045.
* **B1 is luck-sized:** its re-placed bars (remaining-month length) cover most of a coin's active time, so a random bar of the same shape gives the cut: in the two +0 parts the null p50 is at or below the cell's drawdown (r0 +0: null p50 11.26 vs cell 11.93; W10s10 +0: null p5 = p50 = cell = 11.26). B1 sits one part from A = 5 (on ex-UAI money 5 of its 6 below-parts pass; r0 +500 fails at 88.5 %), and its A = 4 hinges on the all-coins money of one part (which one: not counted, the per-part all-coins money is not in the committed files); even at A = 5 its carriers are 2 (LYNUSDT + PTBUSDT), so the best label it could reach is «one coin».
* **False-negative note (fixed fills, PS-1420 § 7.1):** a refused fill does not free a slot for another fill, so if the exposure cap binds, a lever cell's money is understated. This touches the «cuts by cost» cells, B1 (one part from A = 5) and D2 (77.4 – 103.8 %). It cannot lift any of them past «one coin» (carriers 1 – 2), so no label moves to the top two rows; the exact test is the entry engine with the gate inside. The worst-coin metric also sees PTBUSDT in 4 of 8 parts (QUSDT 3, LYNUSDT 1): a lever that cuts QUSDT / LYNUSDT can pass at most 4 parts; the coin fall / rise column shows few coins moving for the pause and bar cells (0 – 3), so no hidden broad cut there.

## Cells (12 run; the per-cell numbers, `tables.md`, `block-null/labels.csv`, every cell x part in `block-null/<cell>/block-null-parts.csv`)

| cell | lever | label | A / A' (PTB-out) | below / above S (parts) | carriers | coins fall / rise (sign p) | money ex-UAI % of S (min-max) | refused: cell / null p50 | q_c |
|---|---|---|---|---|---|---|---|---|---|
| L1 | N=2, H=4 h | not shown | 2 / 3 | 3 / 4 | 0 | 1 / 0 (1.0000) | 80.4-94.5 | 1013 / 1049 | 0.0000 (read) |
| L2 | N=2, H=24 h | cuts by cost | 0 / 0 | 7 / 1 | 0 | 3 / 0 (0.2500) | 61.1-81.3 | 3311 / 2854 | 0.0020 (read) |
| L3 | N=3, H=4 h | not shown | 2 / 1 | 2 / 3 | 0 | 0 / 0 (1.0000) | 93.5-102.1 | 261 / 286 | 0.0000 (read) |
| L4 | N=3, H=24 h | not shown | 1 / 1 | 3 / 2 | 0 | 0 / 0 (1.0000) | 85.5-98.9 | 1106 / 934 | 0.0000 (read) |
| D1 | day -2 R, H=4 h | worse | 3 / 2 | 3 / 5 | 0 | 1 / 0 (1.0000) | 89.2-103.0 | 190 / 225 | 0.0000 (read) |
| D2 | day -2 R, H=24 h | cuts by cost | 3 / 2 | 7 / 1 | 1 PTBUSDT | 1 / 0 (1.0000) | 77.4-103.8 | 871 / 761 | 0.1190 (read) |
| D3 | day -4 R, H=4 h | not shown | 4 / 2 | 4 / 4 | 1 PTBUSDT | 1 / 0 (1.0000) | 94.8-104.8 | 88 / 77 | 0.0000 (read) |
| D4 | day -4 R, H=24 h | one coin | 5 / 4 | 5 / 2 | 1 PTBUSDT | 1 / 0 (1.0000) | 87.6-104.4 | 449 / 362 | 0.0050 (read; lower bound) |
| B1 | bar at -3 R | cuts by cost | 4 / 3 | 6 / 0 | 2 LYNUSDT+PTBUSDT | 2 / 0 (0.5000) | 88.5-110.4 | 695 / 804 | 0.0450 (read) |
| B2 | bar at -6 R | not shown | 2 / 0 | 4 / 0 | 0 | 1 / 0 (1.0000) | 85.1-109.6 | 299 / 413 | 0.0000 (read) |
| Q1 | A2 floor 3 M$ | does not reach | 0 / 0 | 0 / 0 | 0 | 0 / 0 (1.0000) | 100.0-100.0 | 0 / 0 | 0.0000 (read) |
| Q2 | A2 floor 10 M$ | not shown | 4 / 0 | 4 / 0 | 8 4USDT+CROSSUSDT+HANAUSDT+PTBUSDT+TAGUSDT+THEUSDT+TOWNSUSDT+XPINUSDT | 8 / 0 (0.0078) | 93.4-99.3 | 676 / 116 | 0.0000 (not read (charged 0.05)) |

A = parts that pass (worst-coin drawdown < S's AND money ≥ 90 % of S on ex-UAI and on all coins); A' = the same with PTBUSDT removed; `q_c` = the share of the 1 000 block-null draws that pass the thesis counts (it is the null's pass rate, so it is small for a cell that itself fails the counts: read it only next to A). Refused = the cell's fills refused over the 8 parts / the null's p50 of fills refused (sum over parts); S has 11 805 fills over the 8 parts.

## Controls (all before the tables were read)

* `S+off` = the whole G56 cells file walked with an all-zero coin-cells line equals the STORED G56 walk: `rows.f64`, `m.f64`, `cells.txt` identical on 8 parts, **24 of 24 files, eq_max_diff 0** (`logs/equality-s-off.txt`). The block null re-walks the base and its `eq_max_diff_usd` is 0.0 in all 8 parts of all 12 cells.
* `S+never` (N = 1000, H = 1 h): rows and `m.f64` of S byte for byte on 8 of 8 parts; 0 pauses, 0 bars, 0 refusals, `blocks.f64` empty (`logs/controls.jsonl`, `CTL PASS`).
* `S+A2-1M` refuses **0** fills on 8 of 8 parts and its rows equal S's: the `q24` table and the hour convention agree with the selector's.
* The Rust `watch` table (`/data/tk1125/watch`) matches the stored `watch.npz` rank: 592 coins x 8 088 hours equal (`logs/rank-check.json`; the prereg asked for 57 coins).
* Pre-count of the floors (F7, before money was read; `logs/precount.jsonl`): Q1 refuses 0 of S's 11 805 fills, Q2 676 (5.7 %; per part 18 – 21 coins lose at least one fill and 6 – 8 coins lose all of them, `precount.jsonl`); Q2 is far below the 50 % line, so «money < 90 % near-certain» is not written for Q2.

## Scope vs the owner's words

| owner word | where | status |
|---|---|---|
| «стоп торговлю» | L1 – L4, D1 – D4 | run |
| «стоп лист» | B1 – B2 | run |
| «шортлист» | Q1 – Q2 (24-h quote volume floor), V1 (NATR floor) | Q run (Q1 is S, 0 fills refused); V1 not run (no month B fills) |
| «снижение объёма», «смена весов в сетках трейлов» | size-levers card | not this family |
| «зависимость объёма от натра» | size-levers card (position size from NATR, PS-1420 § Scope) | not this family; **not** V1, Q1 or Q2 |
| «цель по достижению прибыли рискревард» | E2 risk-reward exits on the E1 base, not on S | not in this family; a re-run on S is the coordinator's call |

## Caveats that change the reading

1. The 8 parts are the same month on about 2 independent bases (2 bases x 4 phases); the counts are a screen for R7's second month, not a result.
2. `q_c` of a cell that fails the counts is a null pass rate, not a p-value of the cell; D2's 0.119 alone is 60 % of the 0.20 family bar, and the sum would not change any label (no cell reaches the counts that the sum guards).
3. D4's and Q2's null are not comparable in size (2 and 8 size-unmatched parts); read the sizes beside their `q_c`.
4. V1 (a causal NATR floor on fills, a shortlist rule) is not run: month B fills do not exist. Q1 / Q2 floor the coin's 24-h traded volume, not NATR. «зависимость объёма от натра» is **position size from NATR**: it belongs to the size levers (PS-1420 § Scope), not to V1, Q1 or Q2, and is not tested here.
5. «снижение объёма», «смена весов в сетках трейлов» and «зависимость объёма от натра» are the size-levers card (`t3/tk1125-size-levers`), not this family. «цель по достижению прибыли рискревард» is in neither card: it was run as the E2 risk-reward exits (families RR, NAT `nrr_*`, RR+CU; `kb/task/TK-1125/data/wick-only/e2-exit-grid/`) on the E1 composed base, **not on S**; a re-run on S is the coordinator's call.
6. Pre-registered prints not made in this pass (PS-1420 § 1 / § 4 / § 5 / § 8; none changes a label, critic F3; text-only edit, nothing rerun): every count also against `ctrl-live`; the money-matched `alpha-wicknull` thinning column (1 000 draws); the largest realised drawdown; the ten worst episodes; the part that goes the other way and the coin that carries it; `tables.csv`. Output paths differ from § 8: this README is under `kb/task/TK-1125/coin-levers/`, the raw walks under `/data/tk1125/wickwalk/coin/`.

## Development paths (none closes the idea)

* Best working lever first: **D4 / B1 as a pre-registered cell on R7's second month** (the day's loss with a long pause and the bar at -3 R cut the drawdown in 5 – 6 of 8 parts; a second month tells chance from rule; PTBUSDT carries D4, LYNUSDT + PTBUSDT carry B1).
* One caveat that changes the decision: the cut sits on PTBUSDT (D2, D3, D4, B1) and on the worst-coin metric, and both D4 (17.1 % of random blocks reach A ≥ 5) and B1 (null p50 at or below the cell in the +0 parts) are inside their own null; Q2's 8 coins falling with none rising is a count under a biased sign null (6 – 8 coins fully removed per part), and its block null is not size-matched.
* What works: the cuts by cost (L2, D2, B1) cut the worst coin in 6 – 7 of 8 parts at money 61 – 110 % of S; why: a pause or a bar releases the coin after the loss streak that sets its drawdown.
* To try next: for Q2 first, per coin, its fall against refusing the same number of that coin's own fills at random (the size-matched null), with the fully-removed coins reported separately and the 8 / 0 split with them out (critic F2); a size-matched null for the floor cells (random coin-hours of the coin's own tape, not the whole coin periods); Q2 and a 5 M$ floor on R7's second month; V1 with F from month B; the same 12 cells on the second month.

## Speed and cost

* Walk (`alpha-wick walk --coin-cells --watch`): 8 parts x 16 cells (S, 3 controls, 12 levers) = 128 cell-walks in **104.3 s** of wall over 8 calls (13 s a call) = 1.23 cell-walks/s; base ≈ 40 s a call for the 47-cell G56 file (PS-1420 § 6) = 1.18 cell-walks/s; 3 threads, 8 cores shared with neighbours (load 6 – 7 of 8), unit CPU 3 min 34 s (`P42_MODE=shared`: a correctness run, not a clean timing).
* Block null (one `blocknull` call): 12 cells x 8 parts x 1 000 draws = 96 000 part-draws in **46.8 s** wall = 2 050 part-draws/s, 3 threads, unit CPU 1 min 6 s; base (PS-1420 timing) 118 s for 13 cells (881 part-draws/s, measured on synthetic blocks).
* `S+off` equality: 8 whole-file walks, 209.5 s. Watch table 33.5 s.

## Files

`tables.md`, `block-null/` (labels.csv, `<cell>/block-null*.csv`), `logs/` (checks, builds, walls, controls, pre-count, rank check, cells and coin-cells files, `blocknull.out`); the glue `tools/p42/tk1125/run_wick_coin_levers.sh` + `coin_levers_glue.py`. The walks are on srv: `/data/tk1125/wickwalk/coin/out/coin-<part>`. Chronicle entry: `chron.py add --kind result --task TK-1125`, verdict empty.

## Next

The critic read this (`docs/research/reviews/tk1125-critic-2026-12-18-coin-levers-result.md`: FIX, text and printed columns, no label changes); F1 – F7 are applied above, nothing rerun. Open: the per-coin refused share beside the fall for Q2 (F2) and the prints listed in caveat 6. Before the LAND: `python tools/chron.py check` on srv (it fails on the PC, STATE.md). PS-1420's file (`coin-levers-prereg.md`, 195c86ec6) was not on master and lands with this branch. Then the coordinator decides D4 / B1 as cells for R7's month.
