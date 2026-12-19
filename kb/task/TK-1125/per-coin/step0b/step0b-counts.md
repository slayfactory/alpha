# TK-1125 per-coin step 0b: the blind check by entry fills (counts only: no walk, no dd, no money)

Per part the entry fills of a coin are the rows of the part's fills file (the `ctrl-live` entry rows of the entry engine); they bound the S fills from above (the ladder-off drops a few). Fit months of a test month = the k months right before it, pooled: per part the sum over the fit months, the median over the 8 parts. «mixed» = the S counts of the stored walks where a month has them, the entry counts elsewhere.

## Months

| month (UTC days) | basis | coins with ≥ 1 fill | fills over the parts | per-coin median: mean / median | coins median ≥ 15 | ≥ 10 | ≥ 5 |
|---|---|---|---|---|---|---|---|
| 2026-06-14_2026-07-13 | entries | 56 | 4152 | 9.3 / 3.0 | 9 | 13 | 19 |
| 2026-07-14_2026-08-13 | entries | 57 | 7767 | 17.0 / 6.0 | 15 | 22 | 33 |
| 2026-08-14_2026-09-13 | entries | 58 | 9033 | 19.4 / 7.2 | 18 | 22 | 33 |
| 2026-09-14_2026-10-13 | entries | 63 | 9724 | 19.3 / 8.0 | 17 | 27 | 40 |
| 2026-09-14_2026-10-13 | S (stored walk) | 63 | 9613 | 19.1 / 8.0 | 17 | 27 | 40 |
| 2026-09-14_2026-10-13 | S / entries | | 0.9886 | | coins with entry median ≥ 15 and S median below it: 0 | | |
| 2026-10-14_2026-11-13 | entries | 57 | 11987 | 26.4 / 11.0 | 24 | 31 | 38 |
| 2026-10-14_2026-11-13 | S (stored walk) | 57 | 11805 | 26.0 / 11.0 | 24 | 30 | 38 |
| 2026-10-14_2026-11-13 | S / entries | | 0.9848 | | coins with entry median ≥ 15 and S median below it: 0 | | |

### Test month 2026-09-14_2026-10-13 — entries everywhere (an upper bound of the S counts)

| k | fit months (UTC days) | fitted by rule (i) (pooled median ≥ 15) | readable (fitted, test median ≥ 5) | readable and pickable (informative parts ≥ 5 n_m(x)) = the bound of \|R\| | the same at a pooled median ≥ 15.5 | coins of the test month with test median ≥ 5 (fitted or not) | bar 20 fitted and 10 pickable readable | bound of \|R\| added by this month |
|---|---|---|---|---|---|---|---|---|
| 1 | 2026-08-14_2026-09-13 … 2026-08-14_2026-09-13 | 18 | 11 | 11 | 18 fitted, 11 pickable readable | 40 | not reached | +11 |
| 2 | 2026-07-14_2026-08-13 … 2026-08-14_2026-09-13 | 33 | 14 | 14 | 33 fitted, 14 pickable readable | 40 | **reached** | +3 |
| 3 | 2026-06-14_2026-07-13 … 2026-08-14_2026-09-13 | 44 | 15 | 15 | 44 fitted, 15 pickable readable | 40 | **reached** | +1 |

First k that reaches the bar: **2**.

Coverage of the readable coins at k = 2 (fit months with ≥ 1 fill): 0 of 2: 0; 1 of 2: 6; 2 of 2: 8.

### Test month 2026-09-14_2026-10-13 — mixed (S where stored, entries elsewhere)

| k | fit months (UTC days) | fitted by rule (i) (pooled median ≥ 15) | readable (fitted, test median ≥ 5) | readable and pickable (informative parts ≥ 5 n_m(x)) = the bound of \|R\| | the same at a pooled median ≥ 15.5 | coins of the test month with test median ≥ 5 (fitted or not) | bar 20 fitted and 10 pickable readable | bound of \|R\| added by this month |
|---|---|---|---|---|---|---|---|---|
| 1 | 2026-08-14_2026-09-13 … 2026-08-14_2026-09-13 | 18 | 11 | 11 | 18 fitted, 11 pickable readable | 40 | not reached | +11 |
| 2 | 2026-07-14_2026-08-13 … 2026-08-14_2026-09-13 | 33 | 14 | 14 | 33 fitted, 14 pickable readable | 40 | **reached** | +3 |
| 3 | 2026-06-14_2026-07-13 … 2026-08-14_2026-09-13 | 44 | 15 | 15 | 44 fitted, 15 pickable readable | 40 | **reached** | +1 |

First k that reaches the bar: **2**.

Coverage of the readable coins at k = 2 (fit months with ≥ 1 fill): 0 of 2: 0; 1 of 2: 6; 2 of 2: 8.

### Test month 2026-10-14_2026-11-13 — entries everywhere (an upper bound of the S counts)

| k | fit months (UTC days) | fitted by rule (i) (pooled median ≥ 15) | readable (fitted, test median ≥ 5) | readable and pickable (informative parts ≥ 5 n_m(x)) = the bound of \|R\| | the same at a pooled median ≥ 15.5 | coins of the test month with test median ≥ 5 (fitted or not) | bar 20 fitted and 10 pickable readable | bound of \|R\| added by this month |
|---|---|---|---|---|---|---|---|---|
| 1 | 2026-09-14_2026-10-13 … 2026-09-14_2026-10-13 | 17 | 7 | 7 | 17 fitted, 7 pickable readable | 38 | not reached | +7 |
| 2 | 2026-08-14_2026-09-13 … 2026-09-14_2026-10-13 | 32 | 11 | 11 | 31 fitted, 10 pickable readable | 38 | **reached** | +4 |
| 3 | 2026-07-14_2026-08-13 … 2026-09-14_2026-10-13 | 45 | 17 | 17 | 44 fitted, 16 pickable readable | 38 | **reached** | +6 |
| 4 | 2026-06-14_2026-07-13 … 2026-09-14_2026-10-13 | 58 | 22 | 22 | 57 fitted, 21 pickable readable | 38 | **reached** | +5 |

First k that reaches the bar: **2**.

Coverage of the readable coins at k = 2 (fit months with ≥ 1 fill): 0 of 2: 0; 1 of 2: 4; 2 of 2: 7.

### Test month 2026-10-14_2026-11-13 — mixed (S where stored, entries elsewhere)

| k | fit months (UTC days) | fitted by rule (i) (pooled median ≥ 15) | readable (fitted, test median ≥ 5) | readable and pickable (informative parts ≥ 5 n_m(x)) = the bound of \|R\| | the same at a pooled median ≥ 15.5 | coins of the test month with test median ≥ 5 (fitted or not) | bar 20 fitted and 10 pickable readable | bound of \|R\| added by this month |
|---|---|---|---|---|---|---|---|---|
| 1 | 2026-09-14_2026-10-13 … 2026-09-14_2026-10-13 | 17 | 7 | 7 | 17 fitted, 7 pickable readable | 38 | not reached | +7 |
| 2 | 2026-08-14_2026-09-13 … 2026-09-14_2026-10-13 | 32 | 11 | 11 | 30 fitted, 9 pickable readable | 38 | **reached** (not at the shaved median) | +4 |
| 3 | 2026-07-14_2026-08-13 … 2026-09-14_2026-10-13 | 45 | 17 | 17 | 44 fitted, 16 pickable readable | 38 | **reached** | +6 |
| 4 | 2026-06-14_2026-07-13 … 2026-09-14_2026-10-13 | 58 | 22 | 22 | 57 fitted, 21 pickable readable | 38 | **reached** | +5 |

First k that reaches the bar: **2**.

Coverage of the readable coins at k = 2 (fit months with ≥ 1 fill): 0 of 2: 0; 1 of 2: 4; 2 of 2: 7.

