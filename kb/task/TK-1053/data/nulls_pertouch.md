# TK-1053 nulls and per-touch contrasts (seen only)

## N3t-S, H1 = s10k6 (engine draws: 400; the label of the null: complete 400)

| statistic | 2025 p5 / p50 / p95 | 2026 p5 / p50 / p95 | H1 cell 2025 / 2026 |
|---|---|---|---|
| Δ pp a month, reading A | -1.91 / -0.42 / +1.17 | -1.42 / -0.92 / -0.39 | +0.76 / -0.27 |
| Δ pp a month, reading B (leverage row) | -3.47 / -2.06 / -0.91 | -0.15 / +0.39 / +0.92 | -0.18 / +2.35 |
| per-touch mean net (cell − base), bps of far notional | +331 / +506 / +637 | +423 / +505 / +581 | +662 (n 45) / +821 (n 75) |

Per-touch pooled: H1 +761 bps (n 120); null pooled p5 / p50 / p95 +423 / +503 / +574; share of draws >= H1: 0.000.

## Affected-Δ null (400 same-count month-stratified draws of base first-come setups; Δ over setups whose outcome differs from the H0 control of the same structure; pp a month)

| cell (control) | affected n 2025 · 2026 | Δ_aff 2025 / 2026 | null 2025 p5 / p50 / p95 | null 2026 p5 / p50 / p95 |
|---|---|---|---|---|
| s10k6 (h0_10) | 33 · 66 | +0.53 / +1.23 | -1.26 / +0.19 / +1.16 | -0.18 / +0.22 / +0.66 |
| k10n30 (h0_10) | 32 · 59 | +0.41 / +1.59 | -1.14 / +0.06 / +0.86 | -0.08 / +0.23 / +0.66 |
| p10k6 (p10h0) | 16 · 36 | -0.50 / +0.21 | -1.25 / +0.00 / +0.28 | -0.13 / +0.04 / +0.22 |
| c1 (h0_10) | 10 · 31 | -0.38 / +0.26 | -0.24 / +0.00 / +0.14 | -0.12 / +0.02 / +0.14 |
| c2 (h0_10) | 30 · 61 | +0.19 / +1.28 | -1.18 / +0.10 / +1.04 | -0.08 / +0.25 / +0.62 |

## Exit-type contrast K − T per touch (same NATR level, same share 10): paired difference of the trade net on the same key, bps of far notional; touches = base first-come setups with a market-twin row at the level and a row in both cells

| N | touches n (2025 · 2026) | mean K − T bps | 90 % interval (7-day blocks) | 2025 mean | 2026 mean | K per-touch vs base | T per-touch vs base |
|---|---|---|---|---|---|---|---|
| 20 | 168 (63 · 105) | +18.7 | [+11.3; +26.8] | +9.1 | +24.4 | +831.5 | +812.8 |
| 25 | 117 (39 · 78) | +10.8 | [-3.6; +24.2] | +19.1 | +6.7 | +991.8 | +981.5 |
| 30 | 81 (28 · 53) | +22.3 | [+11.8; +35.3] | +26.1 | +20.3 | +1233.4 | +1211.1 |
| 40 | 32 (11 · 21) | -2.5 | [-95.5; +87.2] | +114.3 | -63.7 | +1507.9 | +1510.5 |
