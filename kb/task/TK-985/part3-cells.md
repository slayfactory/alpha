# TK-985 Part 3 — cell list (prepared, NOT submitted; waits for the coordinator: srv free after TK-984)

Prereg: PS-1332 §3 + PS-1333 items 8–10 + PS-1335 items 3–4 + critic round-3 note E.

Bases (TK-960 key strings, binary alpha-tk903.ecd4e417):
- K0N + e: `tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.25 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=s0004 fo=hi fv=0.5 fu=1` (cell `x_e25_cn`, /data/tk960/b2)
- K5N + e: the same with `fa=h3n` (cell `k5n_e25`, /data/tk960/b3)
- Base exit (meta.json): n_tp 8, t_low_m 1000, t_high_m 5000 (NATR ×1000), q_pct 50, be on (be_mode 1), trail a_m 2000 / r_m 2000, s_pm 2500, tx_min 0.

Grid per base:
| axis | values | cells |
|---|---|---|
| hard stop s (%) × take ladder scale m (t_low_m = 1000·m, t_high_m = 5000·m) | s 1,0 / 1,5 / 2,0 / 2,5 / 3,0 / 4,0 × m 0,5 / 0,75 / 1 / 1,5 / 2 | 30 |
| «no hard stop» s 10 % × m | 0,5 / 0,75 / 1 / 1,5 / 2 | 5 |
| time exit tx_min at s 2,5, m 1 | 15 only (affected trades > tx per year: K0N + e 68 / 33, K5N + e 52 / 25); 30 dropped (K0N + e 2026 14, K5N + e 2026 7 < 20), 60 dropped (8 / 3, 6 / 1) | 1 |

36 cells × 2 bases = 72; existing (reused, В-213): base s 2,5 m 1 on both bases (TK-960 b2 / b3), K5N + e s 3,0 m 1 (`k5n_e25_s30`, same TK-960 batch b3 = same binary) and K0N + e s 3,0 m 1 (`x_e25_s30` in /data/tk960/b3/run — check its key string before reuse) → **68–69 new cells** × 23 windows. Cells tried = 72, stated in every table.

Theses (PS-1333 item 9): stop — «a tighter stop turns some small losses and late wins into more, smaller stops; gross per R flat = free exchange»; take — «a farther take buys fewer, bigger wins; gross per trade flat = free exchange»; time — «positions alive beyond X minutes have no drift left; a time exit changes fees and spread of outcomes, not gross»; no hard stop — «where do the stopped trades end without the stop: later exit kinds, loss size, tail».

Gates before reading:
- G4 (binary): master commits touching the tick engine after the ecd4e417 build (06.12, master + TK-893): TK-918 fzs, TK-929 fp / fz* / fpl / fzb, TK-936 lq*, TK-951 xe / xx, TK-953 x2*, TK-954 xk / x2c, TK-968 xbe / xbm (+ pos.rs arm merge «same behaviour»), TK-981 dead-code removal — all new keys default off. Plan: run on ecd4e417 (no rebuild needed for s / t_low_m / t_high_m / tx_min, which predate it); G3 decides.
- G3: base cell re-run byte-equal (`short-trades.csv` sha) to TK-960 in all 23 windows on both bases.
- Guard (В-213): `tools/registry/guard.py plan` extract before submission (batch > 15 min).

Reading (decisive unit, critic A / B / E): stop axis — gross expectancy per R (R = the cell's average stop, risk-unit sizing size × 2,5 ÷ s, cap 2×), take and time axes — gross bps of filled notional; s 10 % — gross bps (R undefined there); «≥ 2 SE above base» with the paired SE on matched setups (coin, signal ± 60 s); net per R and fees beside; owner line: risk-unit month % with all vessels, months < 0, days to a new high, max DD, stops / minuses in a row, per year and month.
s 10 % extra read: per base stop trade its exit kind without the stop, loss in % of deposit (L1 and L3) and in R, tail (worst 5, count below −2,5 % / −5 %), hold time; trades still stopped at 10 %; unmatched setups (knock-on: fewer stops → fewer pauses → extra trades) n and $.
