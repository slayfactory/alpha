# TK-1125 round 2, row P5b — the owner's six exits, each alone and stacked, on two bases at four grid phases (executor, 18.12.2026)

Owner words (brief): «стоп - тейк - трейл стоп - трейл тейк - безубыток - снижение объёма при уходе в минус по отдельности и вместе» · «а нужно чтобы он не денег добавил а идиотизма сократил» · «все нужно в ПРОЦЕНТАХ!»
Record: `docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v3.md` §1.2 (the tail rule and its null), §6 P5. Base fills and the walker: P4 + P5 (`../p4-p5-gate-cross/`; branch `t3/tk1125-wick-p4-p5-gate-cross` was LANDed-by-record but not on master when this task started, it is merged into this branch).
Thesis (brief): of the 6 exits the owner named, P5 tested only the stop and stop + take. Trail stop, trail take, breakeven and size-cut-in-loss, each alone and stacked, may cut the tail at a smaller money cost than the stack stop (16 – 71 % of the money).

**Result (label: измерено — one month 14.10–13.11.2026 by UTC entry date, seen data, nothing registered, no critic record; my reading, a direction, not a verdict). Thesis by this count: partly.** All % are of the coin's ONE capital (the E1 base's); «money» is the ex-UAI money in % of the same base without the exit (and of the same-phase ungated reference), a cost column, never a result.
- **Yes, for the trail take (i).** `stk-tti2` (the stack's take follows the worst print + 2 %) cuts the largest marked drawdown from 20.1 % to 11.3 % (means of the 8 base-phases = 2 bases × 4 grid phases; worst 13.5 %) at 48.4 % of the money (40.8 – 56.3). The stack stop at 2 % cuts it to 15.4 % (worst 17.8 %) at 38.1 % (22.9 – 54.4). `stk-tti2` cuts at least as far AND keeps at least as much money as the stop at **7 of 8** base-phases (W10s10 4 of 4, R0 3 of 4; not on the ten worst episodes: 0 of 8, 29.4 against 25.4 pp).
- **The bad episodes are the idiocy count, and the stop raises it.** Episodes worse than −2 % ex-UAI: base 16.2, stack stop 29.4 (many losses just under the stop), trail take 2 % **7.0**, take 0.5 % 5.5, stop 2 % + trail take 1 % 2.2 (means of 8). The ten worst episodes: base 43.0 pp, stop 25.4, trail take 2 % 29.4, stop + trail take 1 % 16.0.
- **Stacked: stop 2 % + take 1 % keeps the stop's money and cuts further** (MTM 8.7 %, money 41.8 %; 5 of 8 base-phases dominate the stop, strict 5 of 8); **stop 2 % + trail take 1 % has the lowest tail of the cells that keep over 30 % of the money** (MTM 4.7 %, worst 5.3 %; money 34.5 %, 30.8 – 38.7; the tail coin is PTB at phase +0 on both bases).
- **Trail stop 2 % / 0.5 % and breakeven 2 %: 4 of 8** (MTM 13.8 / 13.7 % at 42.0 / 40.6 % of the money; W10s10 3 of 4, R0 1 of 4). **Take 1 %: 4 of 8** (16.2 % at 61.4 %), take 0.5 %: 4 of 8 (14.8 % at 43.0 %). **Size cut: no** — `stk-cut2` cuts the realised drawdown (15.9 → 11.2 %) and not the marked one (20.1 → 19.6 %; 0 of 8 weak domination): half of every open fill leaves, the rest rides the same loss.
- **Caveat that changes the decision: the exit cells shown in table A at R5's yardstick parameters (`stk-stopcap2`, `stk-takepx1`, `stk-takepx0.5`, `stk-ts2-0.5`, `stk-be2`, `stk-tti2`) are not more selective than losing the same money at random (0 of 8 each); 20 other cells of the same grid are below the money-matched null's p5 at 1 – 6 of the 8 base-phases.** Against the §1.2 null (the base's fill share) 650 of the 712 cell-phases are «lower», because the bases already are (the rule does not tell the exits apart). Against my money-matched null (the same base's fills refused at random until the money equals the cell's, 1 000 draws; mine, added after a dry run; it asks whether the exit beats trading less) the cells below its p5, with the count of 8 base-phases and the range over those 8 of the cell's ex-UAI money in % of the same base and phase with no exit (`ctrl-live` = 100; `selective` and `vs_ctrl` of `compact-base-cell.csv`, generated): `stk-rr-px1-1` 6 of 8 at 25.8 – 34.0 %; `stk-cut2` 5 of 8 at 62.1 – 72.5 %; `tog-stopcap2+tti1` 5 of 8 at 30.8 – 38.7 %; `stk-takepx4` 4 of 8 at 91.9 – 107.6 %; `stk-tti0.5` 4 of 8 at 13.9 – 25.5 %; `tog-stopcap5+takepx2+tti1` 4 of 8 at 28.8 – 37.4 %; `tog-stopcap5+tti1` 4 of 8 at 28.4 – 37.4 %; `tog-takepx1+tti1` 4 of 8 at 28.3 – 36.0 %; `stk-cut3` 3 of 8 at 65.2 – 80.5 %; `stk-takepx2` 3 of 8 at 69.6 – 111.6 %; `stk-tti1` 3 of 8 at 27.4 – 35.1 %; `stk-rr-px1-2` 2 of 8 at 21.9 – 31.4 %; `stk-stopcap1` 2 of 8 at 12.4 – 45.1 %; `stk-tti0.25` 2 of 8 at 11.1 – 22.2 %; `tog-stopcap2+takepx0.5` 2 of 8 at 25.9 – 47.5 %; `tog-stopcap2+takepx1` 2 of 8 at 34.7 – 57.3 %; `tog-stopcap2+takepx2` 2 of 8 at 20.2 – 68.2 %; `stk-stopcap3` 1 of 8 at 48.1 – 80.0 %; `tog-be0.5+takepx1` 1 of 8 at 15.3 – 30.3 %; `tog-takepx1+ts1-0.5` 1 of 8 at 22.8 – 43.6 %. The other 69 cells are at 0 of 8.

## Tables (% of the coin's one capital; every cell of every exit: `frontier-8-base-phases.md`; the four phases side by side: `key-cells.md`; per coin, with the columns of the «Result tables» rule: `per-coin-tables.md`)

**A. The six exits alone and three stacks, the means over the 8 base-phases** (the cell of each exit shown is one of R5's grid; the yardstick is P5's stack stop at 2 % of the capital)

| cell (R5's parameter) | largest MTM dd % mean (worst of 8) | largest dd % realised, mean | ten worst episodes ex-UAI, loss pp, mean | episodes < -2 % ex-UAI, mean | money % of the same base without the exit, mean (min - max) | money % of the same-phase reference, mean | dominates the stack stop, weak / strict (of 8) | selective (of 8) | «lower» §1.2 (of 8) |
|---|---|---|---|---|---|---|---|---|---|
| `ctrl-live` no exit (the base) | 20.1 (24.2) | 15.9 | 43.0 | 16.2 | 100.0 (100.0 - 100.0) | 95.1 | 0 / 0 | 0 | 8 |
| `stk-stopcap2` stop: the stack's loss 2 % of the coin's capital (the yardstick) | 15.4 (17.8) | 14.5 | 25.4 | 29.4 | 38.1 (22.9 - 54.4) | 37.2 | 8 / 8 | 0 | 8 |
| `stk-takepx1` take: the stack 1 % in profit | 16.2 (19.2) | 12.8 | 37.8 | 10.0 | 61.4 (49.4 - 72.8) | 57.8 | 4 / 0 | 0 | 8 |
| `stk-takepx0.5` take: 0.5 % in profit | 14.8 (17.1) | 12.2 | 29.2 | 5.5 | 43.0 (33.8 - 51.6) | 40.5 | 4 / 2 | 0 | 8 |
| `stk-ts2-0.5` trail stop: 0.5 % behind the best print once 2 % in profit | 13.8 (15.6) | 12.6 | 38.1 | 13.0 | 42.0 (26.6 - 48.9) | 39.4 | 4 / 0 | 0 | 8 |
| `stk-tti2` trail take (i): the take follows the worst print + 2 % | 11.3 (13.5) | 10.7 | 29.4 | 7.0 | 48.4 (40.8 - 56.3) | 46.6 | 7 / 0 | 0 | 8 |
| `stk-tti1` trail take (i) 1 % | 8.7 (10.0) | 8.6 | 20.3 | 2.0 | 30.7 (27.4 - 35.1) | 29.2 | 2 / 2 | 3 | 8 |
| `stk-be2` breakeven after 2 % in profit | 13.7 (15.6) | 12.5 | 38.1 | 13.0 | 40.6 (28.7 - 45.8) | 37.9 | 4 / 0 | 0 | 8 |
| `stk-cut2` size cut: half of every open fill leaves at the 2nd rung | 19.6 (24.2) | 11.2 | 30.6 | 9.9 | 68.7 (62.1 - 72.5) | 65.4 | 1 / 0 | 5 | 8 |
| `tog-stopcap2+takepx2` together: stop 2 % + take 2 % (P5's cell) | 11.1 (15.2) | 10.5 | 24.8 | 26.5 | 42.2 (20.2 - 68.2) | 40.9 | 3 / 3 | 2 | 8 |
| `tog-stopcap2+takepx1` together: stop 2 % + take 1 % | 8.7 (10.7) | 8.4 | 23.0 | 18.2 | 41.8 (34.7 - 57.3) | 40.0 | 5 / 5 | 2 | 8 |
| `tog-stopcap2+tti1` together: stop 2 % + trail take 1 % | 4.7 (5.3) | 4.6 | 16.0 | 2.2 | 34.5 (30.8 - 38.7) | 32.9 | 3 / 3 | 5 | 8 |

**B. The same cells by phase: largest drawdown at 1-s marks, largest realised drawdown and money, at +0 / +250 / +500 / +750 ms** (the realised drawdown and the marked one are both the worst coin's; a stop crystallises the loss, so the two are close for the stop and apart for the size cut)

| cell | base | largest MTM dd % at +0 / +250 / +500 / +750 ms | largest dd % realised | money % of the same base without the exit | money % of the same-phase reference |
|---|---|---|---|---|---|
| `ctrl-live` | W10s10 | 20.3 / 20.4 / 24.2 / 20.5 | 18.2 / 17.8 / 15.9 / 17.0 | 100.0 / 100.0 / 100.0 / 100.0 | 104.3 / 90.1 / 108.7 / 80.2 |
| `ctrl-live` | R0 gate cell | 19.9 / 17.0 / 20.4 / 18.2 | 13.7 / 15.7 / 14.5 / 14.0 | 100.0 / 100.0 / 100.0 / 100.0 | 90.9 / 79.8 / 119.6 / 87.4 |
| `stk-stopcap2` | W10s10 | 17.2 / 17.8 / 16.9 / 15.5 | 16.9 / 16.9 / 15.6 / 15.0 | 36.4 / 22.9 / 48.3 / 29.9 | 38.0 / 20.6 / 52.5 / 23.9 |
| `stk-stopcap2` | R0 gate cell | 11.6 / 16.3 / 14.6 / 13.8 | 10.4 / 15.0 / 13.3 / 12.6 | 43.7 / 31.8 / 54.4 / 37.1 | 39.7 / 25.4 / 65.0 / 32.4 |
| `stk-takepx1` | W10s10 | 16.9 / 17.0 / 15.2 / 19.2 | 14.2 / 12.3 / 11.5 / 14.3 | 72.8 / 61.8 / 50.6 / 69.2 | 76.0 / 55.7 / 55.0 / 55.5 |
| `stk-takepx1` | R0 gate cell | 17.0 / 13.1 / 14.3 / 16.7 | 14.4 / 11.6 / 10.2 / 14.0 | 67.7 / 60.9 / 49.4 / 58.6 | 61.6 / 48.6 / 59.1 / 51.3 |
| `stk-takepx0.5` | W10s10 | 17.1 / 13.9 / 14.6 / 16.0 | 14.8 / 12.5 / 12.4 / 11.3 | 51.6 / 42.7 / 35.5 / 47.6 | 53.8 / 38.5 / 38.6 / 38.1 |
| `stk-takepx0.5` | R0 gate cell | 17.1 / 13.4 / 13.0 / 13.6 | 13.4 / 12.0 / 10.5 / 10.8 | 48.9 / 42.2 / 33.8 / 41.6 | 44.4 / 33.7 / 40.4 / 36.4 |
| `stk-ts2-0.5` | W10s10 | 14.1 / 11.4 / 15.6 / 14.0 | 12.2 / 10.6 / 14.8 / 13.4 | 48.9 / 46.6 / 38.3 / 46.0 | 51.0 / 42.0 / 41.7 / 36.9 |
| `stk-ts2-0.5` | R0 gate cell | 15.4 / 10.9 / 15.6 / 13.9 | 13.5 / 10.1 / 13.1 / 13.3 | 45.9 / 41.1 / 26.6 / 42.7 | 41.7 / 32.8 / 31.9 / 37.3 |
| `stk-tti2` | W10s10 | 11.0 / 13.5 / 10.5 / 10.5 | 10.0 / 12.7 / 10.1 / 10.3 | 54.7 / 44.6 / 56.3 / 47.4 | 57.1 / 40.2 / 61.2 / 38.0 |
| `stk-tti2` | R0 gate cell | 11.6 / 13.0 / 10.1 / 10.4 | 10.5 / 12.2 / 9.7 / 10.4 | 49.4 / 43.4 / 50.8 / 40.8 | 44.9 / 34.6 / 60.8 / 35.6 |
| `stk-tti1` | W10s10 | 10.0 / 8.2 / 8.6 / 8.8 | 10.1 / 8.1 / 8.6 / 8.8 | 35.1 / 27.5 / 31.4 / 34.4 | 36.7 / 24.8 / 34.1 / 27.6 |
| `stk-tti1` | R0 gate cell | 9.8 / 8.1 / 8.2 / 8.2 | 9.6 / 7.6 / 8.1 / 8.2 | 33.7 / 27.4 / 27.5 / 28.4 | 30.7 / 21.8 / 32.9 / 24.9 |
| `stk-be2` | W10s10 | 13.7 / 11.3 / 15.6 / 13.8 | 11.8 / 10.4 / 14.8 / 13.5 | 43.1 / 45.8 / 30.8 / 41.9 | 45.0 / 41.3 / 33.5 / 33.6 |
| `stk-be2` | R0 gate cell | 15.2 / 10.8 / 15.6 / 13.9 | 13.4 / 9.9 / 13.1 / 13.3 | 45.2 / 44.0 / 28.7 / 45.3 | 41.0 / 35.1 / 34.4 / 39.6 |
| `stk-cut2` | W10s10 | 19.9 / 19.4 / 24.2 / 20.5 | 13.2 / 13.6 / 12.8 / 13.0 | 68.6 / 71.1 / 67.4 / 62.1 | 71.5 / 64.1 / 73.3 / 49.8 |
| `stk-cut2` | R0 gate cell | 19.9 / 15.6 / 20.4 / 16.7 | 8.9 / 10.8 / 8.4 / 9.1 | 72.5 / 70.5 / 69.9 / 67.1 | 65.9 / 56.3 / 83.7 / 58.6 |
| `tog-stopcap2+takepx2` | W10s10 | 9.2 / 15.2 / 13.5 / 9.4 | 9.1 / 14.9 / 11.9 / 8.6 | 68.2 / 22.8 / 43.2 / 40.7 | 71.2 / 20.5 / 47.0 / 32.6 |
| `tog-stopcap2+takepx2` | R0 gate cell | 8.5 / 13.8 / 11.0 / 8.2 | 7.9 / 13.9 / 9.7 / 8.1 | 65.8 / 20.2 / 40.0 / 36.5 | 59.8 / 16.2 / 47.9 / 31.9 |
| `tog-stopcap2+takepx1` | W10s10 | 9.1 / 10.7 / 8.2 / 9.2 | 8.9 / 10.7 / 7.8 / 9.2 | 57.3 / 36.8 / 37.8 / 38.5 | 59.8 / 33.2 / 41.0 / 30.9 |
| `tog-stopcap2+takepx1` | R0 gate cell | 8.5 / 9.3 / 6.8 / 8.3 | 7.7 / 8.8 / 6.3 / 8.1 | 55.4 / 35.6 / 38.2 / 34.7 | 50.3 / 28.4 / 45.7 / 30.3 |
| `tog-stopcap2+tti1` | W10s10 | 5.2 / 4.4 / 4.7 / 5.3 | 5.3 / 4.0 / 4.6 / 5.3 | 38.7 / 30.8 / 36.4 / 37.6 | 40.4 / 27.7 / 39.6 / 30.1 |
| `tog-stopcap2+tti1` | R0 gate cell | 5.0 / 4.4 / 4.3 / 4.7 | 4.8 / 4.1 / 4.1 / 4.7 | 37.9 / 31.1 / 32.1 / 31.4 | 34.4 / 24.8 / 38.4 / 27.4 |

## Checks (blind, before the cells were read)

| check | result |
|---|---|
| `ctrl-live` (every parameter 0) equals the engine's own t_out and net, fill by fill, per base and phase | **8 of 8** (W10s10 1 524 / 1 593 / 1 610 / 1 575 fills; R0 1 357 / 1 438 / 1 448 / 1 428); `reconcile-ctrl-live.csv` |
| the three cells P5 stored (`ctrl-live`, `stk-stopcap2`, `tog-stopcap2+takepx2`) on the same two bases and four phases: largest drawdown, MTM drawdown, ex-UAI money, ten worst, episodes < −2 %, fills | **24 of 24 equal** to `../p4-p5-gate-cross/p5/summary-phase-base-stack.csv` (the 89-cell pass changes nothing in them) |
| stop events of the stacked stop + trail take 1 %: 24 fill rows per phase on both bases | the same 6 stack events on both bases (6 of 6 common at +0): not a copy error |
| inert cells: the run gives the walker no NATR and no centre memory | 13 of 89 cells equal `ctrl-live` at all 8 base-phases (`stk-stopnat2/4/8`, `stk-takenat0.5/1/2`, `stk-rr-nat2-1/2-2/4-1/4-2`, `stk-mem5/20/80`): not run, none is among the owner's six; counted among the 89 cells looked at |
| tests | `test_wick_p5b_agg.py` on srv: 2 passed (the families cover R5's 89 stack cells: stop 13, take 8, trail stop 9, trail take 4, breakeven 4, size cut 4, together, rest) |

## What was run (algorithm)

- **Fills:** the P4 + P5 fills of two bases — W10s10 (W10 / p15 floor / approach share ≥ 0.33 on 10 / 60 s as a per-second mask, R2 engine) and R0's gate cell (the gate on the fill, R3 engine) — month 14.10–13.11.2026, 1 835 armed windows, the h6c ladder, the 1-s grid clock shifted by +0 / +250 / +500 / +750 ms, one order per price across windows, no re-entry, maker 0.014 % / taker 0.035 % / 4 ms, 500 $ a position, one capital per coin. An exit does not move an entry: every cell walks the same fills.
- **Exits:** all 89 stack cells of R5 (`wick_r5.build_cells`, R5's parameters, no new grid) through `wick_p5.py` / `wick_r5_kernel.stack_walk`: the stack = every open same-side fill of a coin in a window; the stop (2 % of the capital / % beyond the average price) is a taker order that arrives 4 ms later and closes every open fill of the side; the take is a maker level at the average price + x %; the trail stop sits b % behind the best print once a % in profit (taker); the trail take (i) follows the worst print + k % and the first bounce is the exit (maker); the breakeven is a taker at the average price + both fees after a % in profit; the size cut closes half of every open fill at the k-th rung. The 1-s marks (P3) only measure: they are written after the walker's decisions.
- **Tables:** `wick_p5b_agg.py` (summary per cell and phase; the §1.2 tail rule with its null at the base's own fill share; the money-matched null; episodes, book, per-coin tables), `wick_p5b_frontier.py` (the two reading tables); picks in `picks.csv` (the money-first and tail-first picks were fixed before the numbers; the selective-first pick and the money-matched null were added after a dry run on 7 of 8 runs).
- **Commands:** `tools/p42/tk1125/run_wick_p5b.sh` (header: the eight `systemd-run` lines), `wick_p5b_agg.py <runs> <wick-only> <out> <capitals.csv> 8`. Runs: `runs/run-r2-ph*.npz` (W10s10), `runs/run-r3-ph*.npz` (R0), 1.6 MB each, every cell's fills; logs in `logs/`; the srv copies in `/data/tk1125/wick-p5b`.
- **Wall (measured, srv):** 8 processes of one worker: 1 540 – 1 615 s for 7 runs; the 8th (W10s10 +750) was OOM-killed at the 7 GB cap of its unit and re-run alone at 14 GB: 1 228 s (about 2 330 s from the first launch to the last file); aggregation 361 s on 8 workers. 712 cell-runs in about 2 330 s = 3.3 s a cell-run against the base 50 s (P4 + P5); one pass is 2.5× P5's pass (645 s) because it carries 89 cells and 1-s marks for each instead of 3.

## Weak points
- **One month, four phases of ONE month are not four samples** (P1: the phase moves the reference's drawdown by 5 pp and money by 36 pp); 8 base-phases share the same coins and events. 89 cells × 8 base-phases were looked at; 10 of the other 87 cells dominate the stack stop at ≥ 4 of 8; «7 of 8» for one cell among 87 is a description of a grid, not a finding.
- **«Dominates» depends on the yardstick's money, which moves with the phase** (22.9 – 54.4 % of the base): at the phases where the stop keeps little (+250) the bar is low. The ten worst episodes (strict) say the stop stays the best at that statistic among the cells that keep 35 – 50 % of the money, except stop + take 1 % and stop + trail take 1 %.
- **The largest drawdown is the worst coin's**: the tail coin changes with the cell (UAI for the base at +0 on W10s10, QUSDT for the stop, LYN for the trail take 2 %, PTB for stop + trail take 1 %); the ten worst, the bad-episode count and the book are the many-coin readings.
- **The money-matched null thins the base's fills and keeps no exit** — a random refusal lowers any coin's drawdown, so its median realised drawdown (6 – 12 % at 36 – 55 % of the money) is below the stop's (10 – 17 %) at 8 of 8 and about the trail take 2 %'s (10 – 13 %); the ten worst and the bad-episode count are the fair columns. It is mine, not the critic's rule.
- **The trail take (i) is R5's reading** of «трейл тейк» (the take follows the worst print up by k %); the other reading (a take that trails the best print after it was reached) is not run (`ref-ttakeII` per-fill cells of R5 are a per-fill version). The trailing stop and breakeven are taker orders at the print + 4 ms; no NATR, no centre memory (13 inert cells).
- **The ladder is not switched off after an exit:** fills entered after a taker stack close of the same coin, side and window: stop 2 % 9 – 28 a base-phase, stop + trail take 1 % 2 – 4 (`fills_after_a_stop` in the summary); one order per price holds across windows.
- No registration, no critic record, no second month: the thesis is read on seen data.

## Next (development paths, a direction, not a closure)
- **What works:** the trail take (i) and the take at a small profit cut the bad-episode count and the marked drawdown at about half the money; stop + trail take 1 % cuts the tail to ≈ 5 % at about a third of the money and is below the money-matched null at 5 of 8. **Why:** a take that follows the worst print leaves at the first recovery, so a stack is closed at the bounce, not at the centre; the stop closes at the bottom and adds a many-small-losses tail.
- **What to try:** (1) the money side: the same exits on a base that keeps more of the money (R3's cap / re-entry or A3 arm, P7 of the plan) so that «48 % of the money» becomes the exit cost on a base that earned more; (2) the other reading of the trail take and a trail take with a floor (the take cannot go below the entry + fees), a one-line change of the walker; (3) the exit read per coin of the tail (PTB, LYN, QUSDT carry the tail in the cells above); (4) R7, a second month, frozen before the run: none of the above is registered.
