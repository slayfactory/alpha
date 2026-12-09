# TK-965 sanity

Stream `stream`: 118 hourly files.

| kind | rows | price min | price max | price = 0 | price < 0 | qty min (> 0) | qty max | qty = 0 | T order breaks (raw) |
|---|---|---|---|---|---|---|---|---|---|
| snap | 1,182,441 | 1e-06 | 200 | 0 | 0 | 1 | 1.2e+08 | 0 | 0 |
| diff | 793,261,857 | 1e-06 | 200 | 0 | 0 | 1 | 1.7491e+08 | 74,678,279 | 0 |
| trade | 55,907,156 | 0.002884 | 0.029888 | 15,249 | 0 | 1 | 1.12405e+07 | 15,249 | 0 |
| liq | 13,135 | 0.002825 | 0.033945 | 0 | 0 | 1 | 7.79238e+06 | 0 | 0 |
| oi | 1,414 | inf | -inf | 1,414 | 0 | 9.96058e+08 | 2.42703e+09 | 0 | 0 |
| mark | 424,794 | 0.002888 | 0.0292831 | 0 | 0 | inf | -inf | 424,794 | 0 |

Trade receive − exchange lag, ms: hourly median of medians 126, max hourly p99 242.

Note: qty = 0 is normal for depth diffs (level removed) and mark rows (no qty); price = 0 is valid only for OI rows (value in aux). Trade rows with price or qty ≤ 0 are dropped by the engine and counted in the build log.

| build | `fight` | `fight-void/fight` |
|---|---|---|
| decisions | 90781 | 93774 |
| t_sorted | True | True |
| feat_nan | 542 | 166002 |
| feat_inf | 0 | 89220 |
| long labels | 6445451 | 6657954 |
| long mean label (R) | 0.0481 | 0.153 |
| long share > 0 | 0.462 | 0.669 |
| long share at +3 R clip | 0.0111 | 0.0006 |
| long share at −3 R clip | 0.0 | 0.0 |
| short labels | 6445451 | 6657954 |
| short mean label (R) | -0.1074 | 0.5116 |
| short share > 0 | 0.3739 | 0.6797 |
| short share at +3 R clip | 0.0042 | 0.0145 |
| short share at −3 R clip | 0.0 | 0.0 |
| build log | pass: 55891907 trades, 12773270 book msgs, 12085854 ladders (554551484 entries), 90781 decisions, breaks 1, crossed 0, late 107, top equal/better/deeper [489650 / fill bias skipped 88098, dropped trade rows (price or qty ≤ 0) 15249 / labels: 90 templates × 2 × 90781 decisions, 262.3 s | pass: 55907156 trades, 12773270 book msgs, 12085854 ladders (554551484 entries), 93774 decisions, breaks 1, crossed 0, late 107, top equal/better/deeper [489636 / fill bias skipped 88098 / labels: 90 templates × 2 × 93774 decisions, 199.0 s |
