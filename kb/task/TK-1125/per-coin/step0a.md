# TK-1125 per-coin step 0a: counts of the stored S rows (no dd, no money)

## Month A (S cell `stk-rgk0.25-offw`, 8 parts)

| part | S fills | S cell rows | how-3 closes | same-price pairs, S rows (stack end X1) | same-price pairs, S rows (engine `t_out0`) | same-price pairs, all fills of the file (`t_out0`) | keys not joinable (rows removed by the ladder-off) | sample (units check) |
|---|---|---|---|---|---|---|---|---|
| r3-ph0 | 1335 | 1335 | 0 | 0 | n/a | n/a | 24 | t_in 1791933538286, exit time X1 1791933643916 |
| r3-ph250 | 1420 | 1420 | 0 | 0 | n/a | n/a | 20 | t_in 1791933538286, exit time X1 1791933643916 |
| r3-ph500 | 1432 | 1432 | 0 | 0 | n/a | n/a | 18 | t_in 1791933538286, exit time X1 1791933538294 |
| r3-ph750 | 1411 | 1411 | 0 | 0 | n/a | n/a | 18 | t_in 1791933538288, exit time X1 1791933643916 |
| r2-ph0 | 1497 | 1497 | 0 | 0 | n/a | n/a | 29 | t_in 1791933538286, exit time X1 1791933643916 |
| r2-ph250 | 1573 | 1573 | 0 | 0 | n/a | n/a | 22 | t_in 1791933538286, exit time X1 1791933643916 |
| r2-ph500 | 1584 | 1584 | 0 | 0 | n/a | n/a | 28 | t_in 1791933538286, exit time X1 1791933538294 |
| r2-ph750 | 1553 | 1553 | 0 | 0 | n/a | n/a | 23 | t_in 1791933538288, exit time X1 1791933643916 |
| **total** | **11805** | | **0** | **0** | | | | |

Coins with ≥ 1 S fill in some part: **57**. Per-coin median over the 8 parts of S fills: mean 26.0, median 11.0, max 310.0. Coins with median ≥ 15: **24**, ≥ 12: 27, ≥ 10: 30, ≥ 8: 32, ≥ 5: **38**, ≥ 1: 54.
Distribution of the median (coins): < 5: 19; 5 – 14.5: 14; 15 – 24.5: 7; 25 – 49.5: 11; ≥ 50: 6; 

How-3 (end-of-tape taker) closes of S: **0** of 11805 S fills over the parts; coins with ≥ 1: **0**; coins with how-3 ≥ 10 % of their own S fills: **0**.

## Month B (S cell `stk-rgk0.25-offw`, 8 parts)

| part | S fills | S cell rows | how-3 closes | same-price pairs, S rows (stack end X1) | same-price pairs, S rows (engine `t_out0`) | same-price pairs, all fills of the file (`t_out0`) | keys not joinable (rows removed by the ladder-off) | sample (units check) |
|---|---|---|---|---|---|---|---|---|
| r3-ph0 | 1102 | 1102 | 0 | 0 | 0 | 0 | 6 | t_in 1790943228046, exit time X1 1790943477032 |
| r3-ph250 | 1173 | 1173 | 0 | 0 | 0 | 0 | 15 | t_in 1790864820072, exit time X1 1790864858435 |
| r3-ph500 | 1120 | 1120 | 0 | 0 | 0 | 0 | 13 | t_in 1790864820072, exit time X1 1790864858435 |
| r3-ph750 | 1171 | 1171 | 0 | 0 | 0 | 0 | 7 | t_in 1790864785573, exit time X1 1790864858435 |
| r2-ph0 | 1230 | 1230 | 0 | 0 | 0 | 0 | 12 | t_in 1790865241127, exit time X1 1790865429682 |
| r2-ph250 | 1277 | 1277 | 0 | 0 | 0 | 0 | 27 | t_in 1790864820072, exit time X1 1790864858435 |
| r2-ph500 | 1246 | 1246 | 0 | 0 | 0 | 0 | 18 | t_in 1790864820072, exit time X1 1790864858435 |
| r2-ph750 | 1294 | 1294 | 0 | 0 | 0 | 0 | 13 | t_in 1790864785573, exit time X1 1790864858435 |
| **total** | **9613** | | **0** | **0** | | | | |

Coins with ≥ 1 S fill in some part: **63**. Per-coin median over the 8 parts of S fills: mean 19.1, median 8.0, max 156.0. Coins with median ≥ 15: **17**, ≥ 12: 23, ≥ 10: 27, ≥ 8: 32, ≥ 5: **40**, ≥ 1: 61.
Distribution of the median (coins): < 5: 23; 5 – 14.5: 23; 15 – 24.5: 4; 25 – 49.5: 7; ≥ 50: 6; 

How-3 (end-of-tape taker) closes of S: **0** of 9613 S fills over the parts; coins with ≥ 1: **0**; coins with how-3 ≥ 10 % of their own S fills: **0**.

## Directions: upper bounds from rule (i) alone (no dd, no money, no n_aff)

| direction | rule (i) minimum M | fit month | test month | fitted by rule (i): median ≥ M in the fit month | of them with ≥ 1 S fill in the test month | of them with test median ≥ 5 (the readable bound of R) |
|---|---|---|---|---|---|---|
| B → A | 15 (as frozen) | B | A | 17 | 9 | 7 |
| A → B | 15 (as frozen) | A | B | 24 | 15 | 11 |
| B → A | 10 (sensitivity only) | B | A | 27 | 12 | 10 |
| A → B | 10 (sensitivity only) | A | B | 30 | 16 | 11 |

Coins with ≥ 1 S fill in both months: **29**.

## Provenance and caveats (added by the executor, 19.12.2026)

- Tool (moved to `docs/archive/per_coin_step0a-2026-12-19.rs` on 19.12.2026, critic H10 / В-339; the crate's `alpha-wick percoin step0` reproduced this report byte for byte, `step0b/step0-control.md`, `step0b.md` § 4): `per_coin_step0a.rs` (standalone Rust, std only, `rustc --edition 2021 -O` on srv; source md5 `5291877dbd83c00a97c967d7df6efff9`, binary md5 `270e641b4ca4fc6223b53ed0e07c963b`), wall 220 ms, unit-free counts only: no dd, no money, no net was read or printed.
- Inputs: A = the S cell `stk-rgk0.25-offw` of `/data/tk1125/wickwalk/coin/out/coin-<tag>/rows.f64` with the fills `/data/tk1125/wickwalk/in/fills-<tag>.tsv`; B = the same cell of R7's `/data/tk1125/r7-month-b/run/walk/<tag>/rows.f64` with `/data/tk1125/r7-month-b/run/entries/fills-<tag>.tsv`; tags `r3-ph{0,250,500,750}`, `r2-ph{0,250,500,750}`. The walker removes a fill the ladder-off drops (no `-1` row), so «S fills» = the rows of the S cell; A's total 11 805 equals the coin-lever README's S fill count.
- S fills per coin = rows of the S cell by the fills file's `sym` (the coin id of a row). The per-coin median is the mean of the 4th and 5th of the 8 per-part counts.
- how-3 = the walker's `X3 == 3` (every leg still open at the end of the tape leaves at the last print as a taker, `kernel.rs` «end of the tape»), the walker's image of the entry engine's how 3.
- Same-price pairs: rungs of one stack fill at one print and share the key (coin, D, src, ie), so rows are joined to fills by occurrence (file order = row order inside a cell); a key whose row count differs from its fills count (a rung removed by the ladder-off) cannot be attributed and is excluded from the S-row check (the column «keys not joinable»: 18 – 29 per part in A, 6 – 27 in B). The all-fills column (the entry engine's own ledger clock `t_out0`, every fill of the file, B only; A's stored fills carry no `t_out0`) is 0 in all 8 parts of B. A first version joined by the non-unique key and printed 4 and 12 «pairs»: an artefact of that join (different rungs read as one price), fixed before this report.
