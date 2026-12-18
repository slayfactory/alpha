# R1 tape-shift and anchor tests — cell tau5s-H8s

base phase band (P1a, the four grid phases) on the fixed capital: median 2.53 pp over 56 coins; ≥ 30 trades: median 6.42 pp.

## tape shift (every print time + shift)

| setting (shift ms, anchor ms) | fills | identical to the unshifted cell (every fill, every column) | coins |
|---|---|---|---|
| (0, 0) | 8532 | True | 66 |
| (123, 0) | 8532 | True | 66 |
| (250, 0) | 8532 | True | 66 |
| (500, 0) | 8532 | True | 66 |
| (750, 0) | 8532 | True | 66 |

band over the settings (max − min of the coin's net over the settings / the coin's fixed capital): median **0.000 pp** over 66 coins, max 0.000 pp; coins with ≥ 30 trades in the base: median 0.000 pp (n = 17), max 0.000; coins with a non-zero band: 0.

## anchor (first decision of a window >= D + anchor)

| setting (shift ms, anchor ms) | fills | identical to the unshifted cell (every fill, every column) | coins |
|---|---|---|---|
| (0, 0) | 8532 | True | 66 |
| (0, 250) | 8532 | False | 66 |
| (0, 500) | 8533 | False | 66 |
| (0, 750) | 8527 | False | 66 |

band over the settings (max − min of the coin's net over the settings / the coin's fixed capital): median **0.000 pp** over 66 coins, max 1.958 pp; coins with ≥ 30 trades in the base: median 0.008 pp (n = 17), max 1.664; coins with a non-zero band: 16.

