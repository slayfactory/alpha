# TK-1125 / H-507: the rule on Bybit's tape - blind stage (PS-1513); no $, no R

## State (in work)
- Branch `t3/tk1125-bybit-tape-blind` (code `src/wickentry/bybit/`, scripts `tools/p42/tk1125/bybit_{run.sh,gate.py}`); CI green at cdd9b0ace; after it 4aee15705 (tradfi test by the mapped contract).
- srv: `/data/tk1125/bybit/` (binary eb15ddbb, universe `u/`, pass `nov/`, run `run-nov/`), store `/dev/shm/tk1125-bybit/store`.
- Next: unit `tk1125-bybit-nov` = `bybit_run.sh nov 2026-11:2026-11-01:2026-11-30 nov` -> push the November table; if its cost x 79/30 < 2 h and `/` stays >= 15 GB: `bybit_run.sh rest 2026-10:2026-10-01:2026-10-31,2026-12:2026-12-01:2026-12-18 nov,rest`.

## Measured so far
- Reader gate, three coin-days against an independent script: PIPPINUSDT 12.11 (4 321 prints), SHIB1000USDT 05.11 (25 952), ETHUSDT 20.11 (1 606 547): prints, first, last, high, low, size EQUAL.
- One print: a Bybit row is the fill of one resting order; consecutive rows of one ms, side and price are joined, as Binance's aggTrades are.
- Contracts: 550 (4aee15705: 551) of the critic's 553; dropped from his table: LYNUSDT (В-356), ONUSDT (Bybit's is the ON Semiconductor stock, 67 $; Binance's is a coin). Price ratio of 453 pairs trading now: one off by more than 5 % (INITUSDT, 0.192 / 0.167).
