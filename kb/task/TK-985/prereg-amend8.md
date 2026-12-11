# TK-985 amendment 8 — the 15-min time exit with a break depth (replaces the inert `tt 15` cell of Part 3) — written 10.12.2026 BEFORE the run

## 0. Why

Part 3 ran the time exit as `tt=15` with the default `tb=0`. In the engine (`src/breakout/tick/pos.rs`, `on_trade`) the timer starts at the touch of the level and is cancelled once the price goes beyond the level by `tb`; with `tb = 0` the cancel fires on the same trade as the touch, so the time exit never acts: the cell is byte-identical to the base in all 4 line-periods (Δ gross +0,0 bps, n 257 / 380 / 226 / 319). This is a cell-definition error of the Part 3 grid (PS-1333 item 9 thesis «positions alive beyond X minutes have no drift left»), not a result. The time axis has not been measured.

## 1. The cell (one value per key, none tuned here)

| key | value | source |
|---|---|---|
| `tt` | 15 min from the first touch | Part 3 cell list (PS-1335): the only time value with ≥ 20 affected trades a period on both lines |
| `tb` | 0,1 % of the level | the project's earlier accepted short (TK-591 `comb_short`: `tt=20 tb=0.1`); not chosen on these data |

Everything else = the bases (`x_e25_cn`, `k5n_e25`, s 2,5, m 1). 2 cells (`cn_tt15b`, `k5_tt15b`) × 16 windows (`y08 … fwd`, amendment 6), binary `/data/tk985/bin/alpha-tk985` (md5 e65815ed, the Part 3 binary; G3 / G3b already PASS on it), same unit limits as Part 3 (≤ 3 threads, `CPUQuota=300%`, `MemoryMax=12G`, engine lock). Cells tried on the time axis: 1 (stated in every table).

**Gate G8:** the cell must differ from the base (≥ 1 exit of kind `tx` per line-period); otherwise the cell is again inert → report, no reading.

## 2. Thesis and reading (as PS-1333 item 9, unchanged)

Thesis: a trade that crossed the level but did not go 0,1 % beyond it within 15 min has no drift left; cutting it changes fees and the spread of outcomes, not gross. Reading: Δ gross per matched setup (coin, entry ± 60 s) in bps of filled notional, paired SE; «real» only at ≥ 2 SE above the base in all 4 line-periods (PS-1333 item 8); below by ≥ 2 SE everywhere = harmful. Owner line beside (description): month % (compounded), stops n · %, small n · %, wins n · %, WR, R:R, months < 0, days to a new high, max DD, max stops / minuses in a row, Sharpe; by month; class changes on matched setups (base → cell: n, Δ $); count of `tx` exits and their avg % of the deposit.
