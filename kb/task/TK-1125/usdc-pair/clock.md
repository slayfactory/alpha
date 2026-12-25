## The two clocks (SOLUSDC / SOLUSDT, one day)

SOLUSDT: public aggTrades rows 185043, tick store rows 185043, rows with the same transaction ms and price in the same place 185043.

| lag of the USDT price, ms | median of the distance of SOLUSDC from it, bps |
|---|---|
| -1000 | 0.9077 (mean 1.0880) |
| -100 | 0.9030 (mean 0.9496) |
| -20 | 0.9013 (mean 0.8932) |
| -8 | 0.9007 (mean 0.8732) |
| -4 | 0.8998 (mean 0.8561) |
| -1 | 0.8983 (mean 0.8318) |
| +0 | 0.8968 (mean 0.8213) |
| +1 | 0.8966 (mean 0.8140) |
| +4 | 0.8961 (mean 0.8069) |
| +8 | 0.8960 (mean 0.8038) |
| +20 | 0.8960 (mean 0.8046) |
| +100 | 0.8954 (mean 0.8075) |
| +1000 | 0.8991 (mean 0.8900) |

USDT jumps of 3 bps and more inside 10 ms: 76. SOLUSDC prints that moved its price the same way, by their time from the jump:

| ms from the jump | prints | prints per ms |
|---|---|---|
| -50 … -11 | 9 | 0.23 |
| -10 … -1 | 116 | 11.60 |
| 0 … 0 | 21 | 21.00 |
| 1 … 4 | 123 | 30.75 |
| 5 … 10 | 28 | 4.67 |
| 11 … 20 | 35 | 3.50 |
| 21 … 50 | 41 | 1.37 |
| 51 … 200 | 78 | 0.52 |
