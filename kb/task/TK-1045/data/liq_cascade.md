# TK-1045 v2 pre-run count: the owner's H-407 object counted directly (BTC long-liquidation cascade, then the first BTC up-minute, while the short is open)

Descriptive count on stored rows (seen data, no lever P&L). Base 615 trades `x_e25_cn`, BTC minute data complete for 615 of 615; liquidation side SELL = long liquidation (checked: 10.10.2025 21:00 UTC BTC SELL $129 M vs BUY $34 M).

Definition: cascade ARMED at the first BTC minute close while open with BTCUSDT long-liquidation notional in the last 10 min >= L; FIRE = the first minute close strictly after the arming minute that closes up (close > previous close) while the position is still open. A: the 10-min window may include liquidations before our entry; B: only liquidations after our entry. Months: 2025 5,0 + 2026 11,0 = 16 (TK-1024 reader).

## Coverage of the liquidation hour files by trade (all hours of [entry - 10 min, exit] present in the union of the three roots)

| period | trades | BTC ok | liquidation-covered | uncovered | uncovered by month |
|---|---|---|---|---|---|
| 2025 | 247 | 247 | 246 | 1 | 2025-11 1 |
| 2026 | 368 | 368 | 365 | 3 | 2026-04 3 |

## Cascade then first up-minute, per threshold L and reading A / B

| L | reading | trades armed (covered) | fires | stops fired / 42 | small minuses / 239 | wins / 334 | fires 2025 · 2026 (covered) | per year raw (x12/16) | per year coverage-scaled (model) | median age at fire s | median W at arming $M |
|---|---|---|---|---|---|---|---|---|---|---|---|
| $1 M | A | 20 | 10 | 2 | 4 | 4 | 3 · 7 | 7.5 | 7.6 | 147 | 2.4 |
| $1 M | B | 11 | 7 | 1 | 3 | 3 | 3 · 4 | 5.2 | 5.3 | 197 | 1.7 |
| $3 M | A | 12 | 4 | 0 | 2 | 2 | 1 · 3 | 3.0 | 3.0 | 177 | 6.2 |
| $3 M | B | 6 | 3 | 0 | 1 | 2 | 1 · 2 | 2.2 | 2.3 | 197 | 3.6 |
| $10 M | A | 4 | 2 | 0 | 1 | 1 | 0 · 2 | 1.5 | 1.5 | 166 | 11.0 |
| $10 M | B | 1 | 0 | 0 | 0 | 0 | 0 · 0 | 0.0 | 0.0 | nan | nan |

Covered share of trades: 2025 100 %, 2026 99 %. Gate written before the count (coordinator): >= 20 fires a year (coverage-scaled, the gaps are lost data not absence) = his object is an H-407 cell; fewer = «his object blind on our trades, n = <fires>».

