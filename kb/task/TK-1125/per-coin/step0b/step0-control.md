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

## Same-price pairs over exactly joined keys

The pair check of the tables above joins an S row to its fill by occurrence inside a key; a key whose row count differs from its fill count is joined by occurrence anyway (not exactly). Here the keys that are not exactly joinable are left out (critic H9).

| month | part | pairs, stack end X1 | pairs, engine `t_out0` |
|---|---|---|---|
| A | r3-ph0 | 0 | n/a |
| A | r3-ph250 | 0 | n/a |
| A | r3-ph500 | 0 | n/a |
| A | r3-ph750 | 0 | n/a |
| A | r2-ph0 | 0 | n/a |
| A | r2-ph250 | 0 | n/a |
| A | r2-ph500 | 0 | n/a |
| A | r2-ph750 | 0 | n/a |
| B | r3-ph0 | 0 | 0 |
| B | r3-ph250 | 0 | 0 |
| B | r3-ph500 | 0 | 0 |
| B | r3-ph750 | 0 | 0 |
| B | r2-ph0 | 0 | 0 |
| B | r2-ph250 | 0 | 0 |
| B | r2-ph500 | 0 | 0 |
| B | r2-ph750 | 0 | 0 |
