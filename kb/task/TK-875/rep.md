## Candidate stream (source: TK-867 signals-only dump `/data/tk867/cells/dump/<w>/c0/short-sigsx.csv`, owned days of TK-856, entry rejections from `/data/tk861/b25/hist/<w>/b25/short-entryrej.csv`)

| half | signals | taken (= base entries) | not taken: coin in position | rejected zone / beyond / stale | same level traded earlier | other | 3 positions open |
|---|---|---|---|---|---|---|---|
| A1 | 598 | 257 | 225 | 67 / 9 / 0 | 40 | 0 | 0 |
| A2 | 385 | 165 | 126 | 54 / 23 / 2 | 12 | 3 | 0 |
| F | 46 | 14 | 23 | 0 / 0 / 0 | 4 | 5 | 0 |
| ALL | 1029 | 436 | 374 | 121 / 32 / 2 | 56 | 8 | 0 |

Episodes (signals of one coin-level with gaps ≤ 60 min): 543, taken 436, not taken 107 (rejected: zone 65; rejected: beyond 29; same level traded earlier 4; other 4; rejected: beyond|rejected: zone 3; rejected: stale|rejected: zone 1; rejected: stale 1).

## After a winning trade (246 wins; windows past 05.12 dropped): episodes on the same coin vs the mean of the other coins of the universe in the same absolute window

| half | W | wins | same coin: episodes (taken + not) per win | other coins: per coin | ratio | same coin taken / win | other taken / coin | same coin NOT taken / win | other NOT taken / coin | same-level re-signals not taken / win |
|---|---|---|---|---|---|---|---|---|---|---|
| A1 | 1h | 147 | 0.000 | 0.000 | 0.00 | 0.000 | 0.000 | 0.000 | 0.000 | 0.007 |
| A1 | 24h | 147 | 0.048 | 0.011 | 4.48 | 0.041 | 0.009 | 0.007 | 0.002 | 0.020 |
| A1 | 72h | 147 | 0.122 | 0.033 | 3.68 | 0.116 | 0.028 | 0.007 | 0.005 | 0.034 |
| A2 | 1h | 96 | 0.000 | 0.000 | 0.00 | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 |
| A2 | 24h | 96 | 0.031 | 0.010 | 2.98 | 0.021 | 0.008 | 0.010 | 0.003 | 0.000 |
| A2 | 72h | 96 | 0.083 | 0.033 | 2.53 | 0.073 | 0.024 | 0.010 | 0.009 | 0.000 |
| F | 1h | 3 | 0.000 | 0.000 | nan | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 |
| F | 24h | 1 | 0.000 | 0.007 | 0.00 | 0.000 | 0.007 | 0.000 | 0.000 | 0.000 |
| F | 72h | 1 | 0.000 | 0.007 | 0.00 | 0.000 | 0.007 | 0.000 | 0.000 | 0.000 |
| ALL | 1h | 246 | 0.000 | 0.000 | 0.00 | 0.000 | 0.000 | 0.000 | 0.000 | 0.004 |
| ALL | 24h | 244 | 0.041 | 0.011 | 3.88 | 0.033 | 0.009 | 0.008 | 0.002 | 0.012 |
| ALL | 72h | 244 | 0.107 | 0.033 | 3.22 | 0.098 | 0.027 | 0.008 | 0.006 | 0.020 |

## Same table after a STOP (35) and after a non-stop loss (155), A1 + A2 + F pooled

| after | W | events | same coin episodes / event | other coins per coin | ratio | same coin not taken / event |
|---|---|---|---|---|---|---|
| stop | 1h | 35 | 0.057 | 0.001 | 78.00 | 0.057 |
| stop | 24h | 34 | 0.118 | 0.010 | 11.86 | 0.118 |
| stop | 72h | 33 | 0.273 | 0.026 | 10.64 | 0.121 |
| loss (non-stop) | 1h | 155 | 0.000 | 0.000 | 0.00 | 0.000 |
| loss (non-stop) | 24h | 153 | 0.092 | 0.010 | 8.72 | 0.013 |
| loss (non-stop) | 72h | 151 | 0.166 | 0.031 | 5.28 | 0.033 |
| win | 1h | 246 | 0.000 | 0.000 | 0.00 | 0.000 |
| win | 24h | 244 | 0.041 | 0.011 | 3.88 | 0.008 |
| win | 72h | 244 | 0.107 | 0.033 | 3.22 | 0.008 |

## Not-taken candidates after a win on the same coin within 72 h (the pool H11 would act on)

| why not taken | signals | episodes | coins | A1 / A2 / F signals | within 1 h / 24 h / 72 h (signals) |
|---|---|---|---|---|---|
| rejected: beyond | 1 | 1 | 1 | 0 / 1 / 0 | 0 / 1 / 1 |
| rejected: zone | 7 | 7 | 7 | 5 / 2 / 0 | 0 / 3 / 7 |
| same level traded earlier | 7 | 4 | 3 | 7 / 0 / 0 | 1 / 3 / 7 |
