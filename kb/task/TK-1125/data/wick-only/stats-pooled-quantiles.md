# TK-1125 wick-only ladder: the pooled quantiles that fix the live grid (stage `stats`, no fill and no money seen)

srv, 17.12.2026, `python wick_only.py stats` (decoded-tape cache, 8 niced processes, wall 101 s, 0 decoder fallbacks). 2 980 bursts of 151 coins (the bursts of `coin_fit` attrs), seen data 12.12.2025 - 13.11.2026.

| quantity (pooled over all coins) | p10 | p15 | p25 | p30 | p50 | p70 | p75 | p85 | p90 |
|---|---|---|---|---|---|---|---|---|---|
| depth of the earlier wick, sigma (2 858 bursts) | | 15.26 | | 26.43 | 38.52 | 54.03 | | 80.06 | |
| 1-s range / live sigma at the burst extreme (2 980) | 0.00 | | 0.21 | | 1.61 | | 5.23 | | 13.16 |
| 10-s range / live sigma at the burst extreme (2 980) | 0.96 | | 2.32 | | 7.70 | | 20.11 | | 39.67 |

Live grid written from it BEFORE the first fill (the same numbers for every coin, rounded): ladder A = 40 / 55 / 80 sigma (p50 / p70 / p85 of the depth), ladder B = 55 / 80; 1-s gate k = 1.5 / 5 (p50 / p75), 10-s gate k = 8 / 20 (p50 / p75).
The p25 of the 1-s range (0.21 sigma) is no gate, so the gates start at the p50. The reference row uses the COIN's own p50 of its earlier bursts' 1-s range instead of the pooled one.
