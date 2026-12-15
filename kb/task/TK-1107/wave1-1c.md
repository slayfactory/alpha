# TK-1107 · wave 1, executor 1C — the five engine batches (seen data: a direction per row, never a verdict)

Branch `worktree-agent-a32b713304e40d660`. Plan: `worktree-agent-a401a148460df86b8:kb/task/TK-1107/plan.md` §3.3 / §3.7. The plan was with the critic during the run: **every number here is «seen, not pre-registered»** (16 monthly buckets 01.08.2025 – 13.11.2026 + the 27 unseen days as a 17th bucket, «seen, used up»); no Chronicle entry, no verdict.

## Card lines (one per batch; the card `kb/task/TK-1107.md` lives on the plan branch only, the coordinator appends these, «Next» untouched)

- **B-ENTRY done** (SM-01, SM-11, R5; 24 variant cells + 6 discarded): the later entry does not carry the +5.04 bound: engine always-fires `ek` 5 / 10 / 20 = −0.95 / −0.72 / −2.50 pp a month (K0N; K5N −1.28 / −1.22 / −3.10) against its own reference; stops 42 → 33 / 21 / 7 but each cell has its own new stops (10 / 9 / 5) and the small minuses stay (239 → 256 / 238 / 156); `mk` −0.99 / −0.76; delay 20 / 50 / 100 ms −0.50 / −0.37 / −1.68; the 59 entries in seconds 0–1 do not lose under delay (+6.28 → +7.13 %).
- **B-RETURN done** (SM-09, SM-08, W-19, W-09 / SM-17; R2 skipped, gate not open): `xc 1` +0.50 [−0.09; +1.21] rests on two months (2026-05, 2026-07; without them −0.06) and is −1.39 on the 17th bucket; `xp` −0.89 / −0.92; `rm 1` (rx 30 / 60 / 100 byte-identical) −0.03 / +0.07 (K0N / K5N); `c` 0 / 1 byte-identical to the base; `reentry` 1 / 2 −0.07 / −0.08.
- **B-LADDER done** (W-01, SM-16, W-12, W-22; 38 variant cells): `t_low` is a gradient, not a spike: 0.5 / 0.7 / 1.25 / 1.5 / 2 / 2.5 = −1.70 / −0.82 / +0.17 / +0.27 / **+0.77** / +0.86 (K0N); (2;5) is 66 % two months (2025-11 +4.42, 2026-05 +3.70), +0.26 without them; the plateau S 6 / 8 / 12 × M 2 / 3 / 4 is +1.66 … +2.08 (K0N), 3 – 5 of 16 months negative, +0.89 … +1.45 without its top 2 months.
- **B-LOT done** (ST-A6, SM-02): the stored rows DO carry a per-lot field (`short-lots.csv`), no extra pass; lot 2 holds 14 % of the stop money (−9.4 of −65.3 %, = 0.59 pp a month, model said +0.68), 67 % of the small-loss money, 35 % of the win money; `w2` 30 / 70 ±0.16 (interval holds 0), `e2` 0.15 / 0.3 +0.40 / +0.39 (rests on 2 months), `e2x` 5 / 10 / 15 −0.82 / −0.95 / −0.94 (interval below 0).
- **B-STOP done** (ST-A2, ST-A3; 24 variant cells, a SECOND selection on a rule TK-999 picked once): the TK-999 numbers reproduce (sk 60: −0.20; 10 % + sk 60: +0.34 against the 2.5 % base); age 30 / 120 s and busy flag off are all lower (−0.89 / −0.70 / −1.45 on the 2.5 % stop); the stuck exit costs money against holding the 10 % stop (−0.72, [−2.35; +1.14]) and is lower on the 17th bucket too; exit-line cells need a Rust key (not run).

## The critic's early findings (forwarded by the coordinator): what the engine rows show

- **1 · 17th bucket.** Printed beside the 16 buckets for every cell, K0N and K5N, labelled «seen, used up» (column `17th` of `data/wave1-1c/summary.md`, block «Δ against the reference by month» of each batch table); no cut or cell was chosen on those days. K0N 17th = 21 trades / −2.26 (plan 24 / −5.36, see Algorithm); K5N 17 trades / −1.03 (= plan).
- **4 · B-ENTRY / SM-01.** Stops, small minuses and wins are printed as three lines with counts per cell (table «The four vessels» of `entry.md`); the new stops are named per cell (block «SM-01 · the later entry»): `ek` 5 / 10 / 20 keep 23 / 12 / 2 of the base's 42 stops and add 10 / 9 / 5 new ones. The surviving small minuses open lower, as the critic read it: 238 of 239 remain at `ek` 10, S −0.12 → −0.17, their money −29.5 → −39.9 % (измерено). `xb` cells stand against the no-lot-2 reference `n_fu0n2` (+3.55), not against the base.
- **7 · B-STOP.** The age 30 / 120 s, flag-off and 10 %-stop cells are read as a second selection: 24 variant cells counted into the 126-cell trial counter, each read on the 17 buckets, none chosen (block «ST-A2 / ST-A3» of `stop.md`).
- **8 · B-LADDER.** For every ladder cell Δ by month, the two months that carry its sign, Δ without them and months Δ < 0 are printed (`ladder.md`, summary). The far-take cell (2;5): +0.77, two months (2025-11 +4.42, 2026-05 +3.70) = 66 %, +0.26 without them, 7 of 16 months negative, 17th −1.70; the plan's +10.02 far-take delta is not re-measured here (outside the cell list).

## Algorithm

Algorithm: variants — one campaign of the TK-1054 part 2 driver (`GROUP=win`: per window ONE `breakout tick --jobs` call that runs the five batches back to back, window loaded once, phase 1 shared, plain build `alpha-p2b-plain` md5 5521a17b, pool 2 × 4 threads) over 16 windows (14 windows y08 … wc = 16 monthly buckets + n1 and fwd = the 17th bucket) vs five separate runs; measurement — wall of the campaign, byte gates of the stored base and ladder cells against the stored TK-1024 run (G-off PASS in 14 windows; n1 byte-equal, fwd prefix-equal after the stub trees below), reader check of the stored numbers; chosen — the single campaign (the fastest existing path, В-305). Cells: `tools/p42/tk1107/cells1107.py` builds every cell from the stored base key lines (`x_e25_cn`, `k5n_e25`) of `tools/p42/tk985/cells3.txt`; 145 cell lines in five files, K0N and K5N side by side, plus the reference cells (`fu0` = `fu=0`, `fu0n2` = `fu=0 e2=0`) because the engine forbids `fu=1` with `mk` / `ek` / `xb` / `reentry` and `xb` with `e2`. Reader: `tools/p42/tk1107/read1107.py` (rows of `short-trades.csv` + `short-lots.csv`, first-come flag as `ev_tape.load_cell`, money = engine net × 5 → % of the deposit = pnl / 25, pooled pp a month = Σ of 16 buckets ÷ 16, 2025 ÷ 5, 2026 ÷ 11, 90 % 7-day-block interval of the daily difference, 4 000 draws, seed 1107).

Metrics (RULEBOOK §5; 500 $ whole deposit, no leverage, one place, VIP 3 fee, delay 4 ms headline, engine fills E): per cell перехай (exit-day axis), DD %, WR, R:R, Sharpe, max stops / minuses in a row, months < 0, worst month, months ≥ 3, stops n × L, small minuses n × S, wins n × W, NET, by year and by month with counts — in `data/wave1-1c/<batch>.md`; both lines side by side with the interval, months Δ < 0, Δ without the two carrying months and the 17th bucket in `data/wave1-1c/summary.md`.

Reader check (измерено): K0N base 615 trades +50.47, K5N 528 / +61.60 (= plan §1.1); stored cells reproduce through the reader: `cn_s6p0_m2` +2.08, `cn_s8p0_m2` +1.88, (2;5) `n_tl2` +0.77 (K5N +0.68), TK-999 `sk 60` −0.20, 10 % + `sk 60` +0.34 against the base. K5N 17th bucket 17 trades −1.03 (= plan); **K0N 17th bucket 21 trades −2.26 against the plan's 24 / −5.36**: the plan's number adds the TK-1002 derived stops of 10.12 (RIVER, IOTX …); no aggTrades tree has 10.12 (the bot tree ends 09.12, entries to 06.12), so the engine cannot reproduce them. The 17th bucket here = 14.11 – 09.12.

## What was found on the way (for the coordinator)

1. **Dead data links since TK-1055.** The wa / wb link trees of `/data/tk1055/r/tk897` point into `/data/p42-past`, moved to the Storage Box on 14.12 12:01 (`/root/tk1035-move-log.csv`): 19 460 (wa) and 17 155 (wb) coin-days dead; the first wa unit failed its gate (19 of 62 trades, `missing_days 119`). n1 (7 162 dead) and the bot tree of fwd (13 167 dead, links into the pruned `/data/aggtrades/binance`) the same. Fix, own directories only: `tools/p42/tk1107/stubs1107.py` builds a new link tree whose dead targets are stubs (sparse file, size and mtime from the tick-store `.tk` header, the key of the store; every coin-day had a store file, 0 left out); the engine reads those days from the store. G-off then PASS on wa / wb, n1 byte-equal to the stored TK-1024 n1, fwd prefix-equal. Trees: `/data/tk1107c/r/`; windows file `/data/tk1107c/code/windows1107.sh`. Anyone else reading wa / wb / n1 / fwd from `/data/tk1055/r/tk897` or `/data/tk855/bot/tree` (wave 1D passes P-PATH / P-SIG) meets the same gap.
2. `lat` alone is not a delay curve: `ew` (the tape price may not be older than ew ms) must follow it. First run `lat` 20 / 50 / 100 with `ew` 5: 129 / 80 / 46 of 615 trades (every entry stale) — discarded (6 cells counted); rerun with `ew = lat + 1` (base: ew 5, lat 4).
3. `latx` (delay of our exit order) exists in `keys.tsv`; the plan's SM-10 says «no exit-delay key exists». Not run (outside the plan's cell list); worth one cell pair before a Rust key is written.
4. `e2 = 0.3` (above `e = 0.25`) is accepted by the engine and gives exactly the no-lot-2 cell (`e2 = 0`).
5. `/data/tk1107` holds executor 1A's files; mine are in `/data/tk1107c` (campaign `run/`, reader output `out/`).

## B-ENTRY (SM-01, SM-11, R5) — pooled pp a month, K0N [K5N]; Δ against the cell's reference (`fu0` for ek / mk, `fu0n2` = no lot 2 for xb); [90 % interval]

| cell | Δ | months Δ < 0 | Δ without the 2 carrying months | 17th bucket Δ (% of deposit) | the vessels (stops · small minuses · wins, n) |
|---|---|---|---|---|---|
| `ek` 5 bps | −0.95 [−2.01; +0.15] (K5N −1.28) | 9 | −0.11 | +2.79 | 42 → 33 · 239 → 256 · 334 → 277 |
| `ek` 10 | −0.72 [−1.88; +0.35] (−1.22) | 8 | +0.03 | +3.67 | 42 → 21 · 239 → 238 · 334 → 240 |
| `ek` 20 | −2.50 [−4.02; −1.03] (−3.10) | 11 | −1.18 | +3.45 | 42 → 7 · 239 → 156 · 334 → 107 |
| `xb` 0.1 NATR (vs no-lot-2 base) | −1.52 [−4.39; +1.68] (−3.09) | 8 | +0.07 | −2.52 | 42 → 1 · 200 → 434 · 373 → 230 |
| `xb` 0.2 | −2.41 [−5.35; +0.83] (−3.89) | 9 | −0.57 | −2.98 | 42 → 2 · 200 → 425 · 373 → 229 |
| `e` 0.15 (opposite) | −0.75 [−1.73; +0.10] (−0.75) | 10 | −0.19 | 0.00 | |
| `e` 0.35 (opposite) | −2.12 [−3.32; −1.07] (−1.82) | 12 | −0.62 | +0.42 | |
| `mk` 1 (limit entry) | −0.99 [−1.92; −0.21] (−1.05) | 12 | −0.41 | +3.10 | 42 → 55 stops |
| `mk` 2 (retest) | −0.76 [−2.45; +1.14] (−1.79) | 10 | −0.02 | −1.35 | |
| `lat` 20 ms | −0.50 [−1.60; +0.67] (−1.48) | 10 | +0.12 | −0.22 | 524 of 615 trades |
| `lat` 50 | −0.37 [−1.25; +0.50] (−1.01) | 7 | +0.20 | −0.30 | |
| `lat` 100 | −1.68 [−2.69; −0.68] (−2.14) | 13 | −0.80 | −0.06 | 501 trades |

References (level, K0N): base 615 trades +3.15 (2025 +3.05, 2026 +3.20), months < 0: 4, worst 2025-08 −2.14, перехай 49 d, DD 8.0 %; `fu0` identical to the base; `fu0n2` (no lot 2) +3.55, DD 16.4 %, перехай 108 d, worst month −7.71, stops 42 × −2.66 (−111.9 %).

- **SM-01.** Plain always-fires number beside the bound: bound +5.04 (zero shift cost, mod) → engine −0.72 at `ek` 10 (D = 10 bps; −0.95 at 5, −2.50 at 20). «42 stops → 0» does not hold: each cell keeps stops and adds its own (`ek` 10: 12 old + 9 new, Σ −13.3 %, e.g. GUAUSDT 20.06.2026 −2.76, PIPPINUSDT 06.09.2025 −1.42; list per cell in `entry.md`). **Part that works:** the stop money falls (−65.3 → −34.5 % at `ek` 10, = +1.9 pp a month), the stop line halves and the surviving wins are slightly larger (W +0.43 → +0.47); the part that does not: the small minuses stay (238 of 239, their money grows −29.5 → −39.9 %, S −0.12 → −0.17) while 94 wins go (334 → 240; win money 145.3 → 113.2 %, −32.1 pp) — the late entry removes half the stops, 28 % of the wins and none of the small minuses, so the false breaks are not the part it cancels. The 17th bucket is positive for `ek` (+2.8 … +3.7) — seen, used up, not read further. `xb` removes the stop line (42 → 1) and doubles the small minuses (200 → 434); against its no-lot-2 reference it is −1.52 / −2.41, K5N interval below 0. **Direction:** the cancel arm by price timing alone is not supported at D = 5 … 20 bps; next: the count-and-conversion rows (SM-14 / SM-15) and a forward gauge; on the level, `ek` 10 (K0N +2.43; 2 of 16 months < 0, DD 6.5 % against 8.0 %, 499 trades) is a lower-risk, lower-money cell, not a gain (`lat` 50 also shows 2 of 16 months < 0 and DD 3.8 % at +2.79).
- **SM-11.** Bound +1.19 (maker all-fill) → engine `mk` 1 −0.99 [−1.92; −0.21], `mk` 2 −0.76 (K5N −1.79): the resting limit fills but takes more stops (42 → 55) and a WR of 63 % at R:R 0.81; `mk` 2 cuts the trade count to 527 and WR to 30 %. **Direction:** the entry-leg price by a resting limit loses on engine fills; engine fills are the optimistic side for a taker entry (E+Δ), so this is a floor on what a real limit would show, not a proof; next R1 (through-print count, wave 2).
- **R5.** The delay curve (ew = lat + 1): K0N −0.50 / −0.37 / −1.68 at 20 / 50 / 100 ms (K5N −1.48 / −1.01 / −2.14); not monotone for K0N (the first two intervals hold 0). The entries in seconds 0 – 1 of a minute (59 of 615 K0N, plan 62; 50 of 528 K5N) net +6.28 % at 4 ms, +6.31 / +6.45 / +7.13 at 20 / 50 / 100 ms (K5N +7.48 → +6.87 / +6.99 / +7.56): the group does not lose under the engine's delay; the loss sits in the other trades (K0N +44.19 → +36.11 / +38.13 / +16.47). Second 0 alone does fall (K0N +3.17 → +3.20 / +1.26 / +0.73; K5N +4.03 → +3.51 / +1.61 / +1.02), and the group membership shifts with delay (59 / 54 / 58 / 61 entries): not explained. **Direction:** the opening-second group is not what a 20 – 100 ms delay removes in the engine's model; the model charges the late fill only; real legs (wave 1B) decide.

## B-RETURN (SM-09, SM-08, W-19, W-09 / SM-17)

| cell | Δ K0N [K5N] | months Δ < 0 | Δ without the 2 carrying months | 17th Δ | note |
|---|---|---|---|---|---|
| `xc 1` | +0.50 [−0.09; +1.21] (+0.50) | 8 | −0.06 (−0.05) | −1.39 | wins 334 → 319, W +0.43 → +0.51; carried by 2026-05 +5.50 and 2026-07 +3.40 (111 %) |
| `xc 1 xp 1` | −0.89 [−1.50; −0.17] (−0.73) | 13 | −0.44 | −1.58 | interval below 0 |
| `xc 1 xp 2` | −0.92 [−1.54; −0.20] (−0.76) | 13 | −0.48 | −1.59 | |
| `rm 1` rx 30 = 60 = 100 | −0.03 [−0.50; +0.38] (+0.07) | 3 | +0.43 (−0.07) | +0.54 | stops 42 → 47 (−65.3 → −75.3 %), small minuses −29.5 → −21.2 % |
| `c` 0, `c` 1 | 0.00 | 0 | | 0.00 | byte-identical to the base in every month |
| `reentry` 1 (vs `fu0`) | −0.07 [−0.31; +0.12] | 2 | +0.08 | 0.00 | 619 trades |
| `reentry` 2 | −0.08 [−0.34; +0.15] | 6 | +0.09 | −0.03 | 635 trades |

- **SM-09.** Bound +0.33 … +1.24 (mod, sign mixed) → engine `xc 1` +0.50, but the Δ is two months: without 2026-05 and 2026-07 it is −0.06 and the 17th bucket is −1.39 (used up). **Part that works:** the opposite-side print filter makes the wins larger (W +0.51) and fewer; the price at arrival (`xp`) costs −0.9 (interval below 0). **Direction:** a spike filter with a gain in 8 of 16 months and a loss on the unseen days; next the same cell as a forward cell and a split by the 200 ms tape read (wave 2).
- **SM-08 / W-19.** Bound +0.31 never-errs (+0.58 on all 441 exits, W-19 +0.27) → engine `rm 1` on the plain base −0.03 (K5N +0.07): the fee saving shows in the small minuses (−29.5 → −21.2 %, +8.3) and is paid back in stops (+10.0): the plan's measured A8m − A8 −0.09 has the same sign. The three `rx` values give one result: the give-up line does not bind at 0.03 – 0.1 %. **Direction:** ≈ 0 on engine fills; the passive variant (C_ii) waits for the gate.
- **W-09 / SM-17.** Bound +0.14 as is / +0.55 cooldown off → `c` 0 / 1 (`port.cool_min`, the coin pause after a trade; base 5) give exactly the base in every month: with `reentry` 0 (one trade per level) the pause removes nothing the engine would trade (hypothesis, not tested: the `reentry` key, not `c`, is what releases a second trade); `reentry` 1 / 2 add +4 / +20 trades (the 20 equals the plan's «20 re-entries») at −0.07 / −0.08. **Direction:** the re-entry rows are small levers with a sign at 0.

## B-LADDER (W-01, SM-16, W-12, W-22)

| cell | Δ K0N [interval] (K5N) | months Δ < 0 | Δ without the 2 carrying months | 17th Δ | note |
|---|---|---|---|---|---|
| `t_low` 0.5 | −1.70 [−2.41; −1.03] (−1.83) | 15 | −1.11 | +0.45 | wins 334 → 401, W +0.43 → +0.27 |
| 0.7 | −0.82 [−1.33; −0.36] (−0.89) | 11 | −0.40 | +0.31 | |
| 1.25 | +0.17 [−0.05; +0.47] (+0.18) | 8 | +0.02 | −0.18 | |
| 1.5 | +0.27 [−0.08; +0.70] (+0.20) | 6 | +0.04 | −0.66 | |
| **2** (the stored (2;5)) | **+0.77 [+0.18; +1.47]** (+0.68) | 7 | **+0.26** | −1.70 | carried by 2025-11 +4.42 and 2026-05 +3.70 (66 %); wins 334 → 254, W +0.67 |
| 2.5 | +0.86 [+0.23; +1.65] (+0.71) | 7 | +0.26 | −1.84 | |
| `q` 30 / 70 | −0.09 / +0.09 | 12 / 4 | | −0.13 / +0.13 | intervals hold 0 |
| W-12: `t_low` 0.6, `n_tp` 9 / 10 | −1.20 [−1.85; −0.62] (−1.25) both | 14 | −0.65 | +0.24 | approximation of «a rung at 0.3 %» (no key for one extra rung) |
| W-22 S 6 × M 2 (stored `cn_s6p0_m2`) | **+2.08 [+0.83; +3.41]** (+1.44) | 4 | **+1.45** | +0.98 | 14 stops × −3.27 · 608 trades; net 2025 +6.47, 2026 +4.68, pooled +5.24; months < 0: 1 of 16 (worst −0.14), months ≥ 3: 10 of 16, DD 7.5 %, перехай 60 d, Sharpe 3.58, R:R 2.53 |
| S 6 × M 3 / M 4 | +2.05 / +1.99 | 4 / 4 | +1.40 / +1.33 | +0.83 / +0.81 | |
| S 8 × M 2 / 3 / 4 | +1.88 / +1.85 / +1.79 | 3 | +1.12 / +1.15 / +1.11 | +0.98 / +0.83 / +0.81 | stored `cn_s8p0_m2` = +1.88; level +5.04, 1 of 16 months < 0 (worst −0.77), DD 8.5 % |
| S 12 × M 2 / 3 / 4 | +1.75 / +1.72 / +1.66 [−0.29 … −0.45; +3.7] | 5 | +0.96 … +0.89 | +0.98 … +0.81 | intervals hold 0; DD 12.5 % |

- **W-01.** The near-end axis is a gradient, not a spike: Δ grows with `t_low` from 1.25 to 2.5 (+0.17 → +0.86); the (2;5) cell is the first with an interval above 0 and **two months carry 66 % of it** (without them +0.26; 7 of 16 months below the base; −1.70 on the 17th bucket, used up). **Part that works:** fewer, larger wins (254 × +0.67) and stops unchanged. **Next:** `t_low` 3 and the by-month split of what makes 2025-11 and 2026-05 (far-take months?) before any ladder switch.
- **SM-16.** The nearer first take loses: 0.5 / 0.7 = −1.70 / −0.82 with intervals below 0 and 15 / 11 of 16 months negative: more wins (401 / 371) but the average win falls (+0.27 / +0.34) more than the small minuses (172 / 202) are saved. `q` is flat. **Direction:** the opposite end of the W-01 axis is negative; the 115 small minuses with MFE ≥ 0.3 % are not converted at a price the wins can pay.
- **W-12.** The pool bound +0.72 (hindsight) → engine −1.20 with the nearest param-only shape; a true extra rung needs a code key (B-KEYS).
- **W-22.** The strongest line of the wave and a replication of two stored cells: every one of 9 cells is +1.66 … +2.08 (K0N), K5N +1.21 … +1.44; M changes it by ≤ 0.1 (a plateau in M), S moves it 2.08 → 1.88 → 1.75; S 6 has intervals above 0 in both lines, S 8 in K0N (K5N: M 2 above 0, M 3 / 4 hold 0 by 0.06 – 0.10), S 12 holds 0 in both. Without the two carrying months +1.45 (S 6 × M 2). On the 17th bucket K0N +0.98, K5N −0.30. **Part that works:** the 10 % → 6 % stop with the far ladder (stops 42 → 14, wins fewer and larger), negative months 1 of 16. It is a stored TK-1024 family: this batch adds the plateau in M and S 12, not a new lever.

## B-LOT (ST-A6, SM-02)

Per-lot field present (`short-lots.csv`: lot2, kind1, kind2, net1, net2; net1 + net2 = net checked on every row). Base K0N, % of the deposit over 16 buckets: stops 42 · −65.3 of which lot 2 −9.4 (14 %; 7 two-lot stops, Σ −18.6, mean −2.66; the plan counted 8 · 21.70), small minuses 239 · −29.5 of which lot 2 −19.9 (67 %), wins 334 · +145.3 of which lot 2 +51.3 (35 %); K5N 11 % / 69 % / 35 %; lot 2 net over all classes +22.0 % (+1.38 pp a month).

| cell | Δ K0N [interval] (K5N) | months Δ < 0 | Δ without the 2 carrying months | 17th Δ | note |
|---|---|---|---|---|---|
| `w2` 30 | +0.16 [−0.23; +0.56] (+0.27) | 6 | −0.01 | −0.25 | |
| `w2` 70 | −0.16 [−0.56; +0.23] (−0.27) | 10 | +0.01 | +0.25 | |
| `e2` 0.15 | +0.40 [−0.38; +1.11] (+0.62) | 6 | +0.01 | −0.07 | 98 % in 2 months |
| `e2` 0.3 (= no lot 2) | +0.39 [−0.58; +1.39] (+0.68) | 6 | −0.03 | −0.62 | DD 16.4 % against 8.0 %, перехай 108 d against 49 |
| `e2x` 5 / 10 / 15 bps | −0.82 / −0.95 / −0.94 [intervals below 0] (−0.71 / −0.84 / −0.87) | 11 / 12 / 13 | −0.41 … −0.57 | −1.29 … −1.49 | stops 42 → 43; small minuses 239 → 326 … 333 |

- **ST-A6.** The ceiling the plan modelled (+0.68 K0N / +0.43 K5N, «lot 2 loses nothing on those 8 stops») is measured as lot 2's whole stop money: −9.4 % = **+0.59 pp a month** (K5N −5.5 % = +0.34) — the model was 15 – 25 % high, and it is an upper bound (the same lot 2 earns +51.3 on wins). **Part that works:** a rule on WHEN lot 2 is added is where the money is (7 trades, −18.6 %); the cells `e2x` (lot 2 behind the level) take lot 2 out of the stops (`e2x` 10: 1 of 43 stops carries lot 2, −0.7 %) but the small minuses balloon (239 → 332, lot 2's share of their money 105 %) and the cell loses −0.95; a lot-2 share `w2` moves the small-loss share 40 % / 67 % / 84 % at 30 / 50 / 70 and the net by ±0.16. **Next:** a count of the 7 – 8 two-lot stops by an entry-time feature (the rule «lot 2 only if …») on stored rows; `l2s` (a thinner common stop after lot 2) as a cell — it was not in the plan's cell list and was not run.
- **SM-02.** Lot 2 = 67 % of the small-loss money on the current base (old base 76 – 83 %). A different share (`w2`) is flat (±0.16, intervals hold 0); `e2` 0.15 / no lot 2 +0.4 rests on two months and doubles the DD; `e2x` loses (interval below 0, 11 – 13 of 16 months). **Direction:** the opposite directions the plan left untried are measured: smaller / larger lot 2 ≈ 0, behind the level < 0.

## B-STOP (ST-A2, ST-A3) — the cells of this batch are a second selection

| cell | Δ K0N [interval] (K5N) | months Δ < 0 | Δ without the 2 carrying months | 17th Δ | note |
|---|---|---|---|---|---|
| ST-A3: `sk` 30 s on the 2.5 % stop | −0.89 [−2.11; +0.25] (−1.27) | 9 | −0.39 | −0.71 | stops 42 → 7, small minuses 239 → 354 |
| `sk` 60 s (= TK-999) | −0.20 [−1.19; +0.76] (−0.41) | 9 | +0.20 | −0.50 | stops 8 · −10.3 %; replicates the plan's −0.20 |
| `sk` 120 s | −0.70 [−1.52; +0.04] (−1.04) | 10 | −0.34 | −0.24 | stops 17 |
| `sk` 60 s, busy flag off | −1.45 [−2.59; −0.30] (−1.63) | 13 | −0.93 | −0.82 | interval below 0 |
| ST-A2 reference: the stored 10 % stop (not a variant of this batch) | +1.06 [−0.68; +2.60] against the base; with the far take +1.72 [−0.04; +3.46] | не посчитано (reference rows carry no Δ-by-month table) | не посчитано | не посчитано | stops 9 × −5.58 (−50.2 %); level +4.21 / +4.87, DD 10.3 / 10.5 % |
| 10 % + `sk` 30 / 60 / 120 / 60-flag-off, base take (against the 10 % stop) | −1.59 / −0.72 / −1.09 / −2.34 [−0.72: −2.35; +1.14] | 10 / 10 / 11 / 12 | −0.55 / +0.06 / −0.29 / −1.42 | −3.46 / −3.26 / −3.25 / −3.58 | stops 9 → 0 |
| 10 % + far take + `sk` 30 / 60 / 120 / 60-flag-off | −1.43 / −0.68 / −1.15 / −2.24 | 10 / 10 / 11 / 12 | −0.35 / +0.16 / −0.29 / −1.29 | −3.17 / −3.10 / −3.13 / −3.28 | |

- **ST-A3 / ST-A2.** Against the 2.5 % base the 10 % stop + `sk` 60 is +0.34 (K0N; the plan's number, reproduced). The stuck exit takes the 9 stops of the 10 % line (−50.2 %) and turns them into small minuses (−31.2 → −69.8 %) and cut wins (148.8 → 125.7 %): **−0.72 [−2.35; +1.14] against holding the 10 % stop**, and −3.26 on the 17th bucket (used up; the 10 % stop's own 17th bucket is не посчитано). Age 30 s and 120 s and the busy-flag-off twin are lower in every pair (the flag twin has an interval below 0 in K0N and K5N): the 60 s / busy cell TK-999 picked is the best of its own neighbours, which is what a second selection on the same data gives back. **Part that works:** the rule cuts the tail — 10 % + `sk` 60 (K0N, far take): DD 5.3 % against 10.5 %, worst month −1.09 against −1.74, 0 stops, worst trade −2.12 %, 1 of 16 months < 0 — while the level falls +4.87 → +4.20; **Direction:** insurance with a premium of about 0.7 pp a month against holding, not a source of money; the exit-line cells (5 … 10 bps) need a Rust key and were not run.

## Weak points

1. Everything is seen data; the 27 unseen days are used up (the 17th bucket is printed, never used to choose); K0N 17th = 21 trades to 06.12 entries (the plan's 24 / −5.36 holds derived rows).
2. K5N is nested in K0N (527 of 528 trades are the same): the two columns are not two observations; intervals are 7-day-block bootstrap of one realization.
3. Trial counter: 126 cells run (120 variant cells + 6 discarded `lat` cells, K0N and K5N counted separately), 4 of them replications of stored cells; no cell is chosen, none dropped from the tables; B-STOP is a second selection.
4. Engine fills (E, delay 4 ms): E+Δ is 0.7 – 0.9 pp below E on the base (plan §1.1); the rows on entry / exit order types (`mk`, `rm`, `xp`, `lat`) sit exactly where E is optimistic: «the engine says no» is a floor, «the engine says yes» would not be proof.
5. The reference of an `ek` / `mk` / `reentry` cell is `fu0`, of an `xb` cell `fu0n2` (the engine refuses the base keys): the Δ is against the matching reference, not against the 3.15 base (K0N `fu0` = base to the byte, K5N `fu0` +0.01).
6. `ew = lat + 1` for the delay cells is my choice (the base pair is ew 5 / lat 4); a wider tape-age window would keep more entries (524 of 615 at lat 20).
7. W-12's «rung at 0.3 %» is approximated by `t_low` 0.6 × `n_tp` 9 / 10 (not an extra rung); the exit-line cells and B-KEYS were not run (no Rust key in this wave).
8. Not checked: the cause of `c` having no effect (hypothesis above); whether `rx` binds below 0.03 %; `l2s`; `latx`; the same cells on 2025-01 – 07 (post-hoc months of the plan); the three engine-only claims above on real legs.
9. Stub trees: the engine reads wa / wb / n1 / fwd coin-days from the tick store, not from zips; the byte gates (G-off 14 windows, n1 byte-equal, fwd prefix-equal) are the proof that the store gives the stored rows.

## Development paths (what works, why, what next — none closed)

- **Stop line by the stop distance, not by timing:** W-22 (S 6 – 8 × the far ladder) is the one family with an interval above 0 (S 6 in both lines, S 8 in K0N) and 3 – 5 of 16 months below the base (the level has 1 of 16 months below 0); next: its 17th bucket in K5N (−0.30), a forward cell, and the overlap with the two-lot stops (ST-A6: lot 2 holds 14 % of the stop money).
- **Near end of the ladder:** the gradient W-01 says the first take belongs far (≥ 2 NATR) and the nearer end (SM-16) loses; its money is two months — find what those months share (far-take months, coin class) before a switch (W-03 key).
- **Cancel arm:** timing (`ek`, `xb`) and the entry price (`mk`) are measured and lose; what stays is the count rows (SM-14 / SM-15, SM-05 on price-only labels) and ST-A6's «when lot 2 is added».
- **Order types:** `rm` ≈ 0 and `xp` < 0 on engine fills; the question moves to real legs (wave 1B) and the book gate; `latx` is one cheap cell pair for SM-10 before any Rust key.
- **Re-entry / cooldown:** ≈ 0 in the engine; the `c` cells equal the base because `reentry` 0 already blocks the second trade (hypothesis); `reentry` 1 / 2 add the 20 re-entries of TK-992 at −0.07 / −0.08, so the sign is ≈ 0 either way.

Files: `tools/p42/tk1107/{cells1107.py, run1107.sh, stubs1107.py, read1107.py}`, tables `kb/task/TK-1107/data/wave1-1c/{entry,return,ladder,lot,stop,summary,reader-check}.md`, `cells.csv`, `campaign.log`, `cells/` (the five cell files, campaign, manifest). srv: `/data/tk1107c/` (run, out, r = stub trees, code).
