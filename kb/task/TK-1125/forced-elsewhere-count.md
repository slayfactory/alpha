# TK-1125, H-566: forced closing on the other exchanges beside the stick, the count

Law: `forced-elsewhere.md` (not edited). Reader: `looks/src/forced/` (`alpha-look forced --stage fetch | blind | read`). Server tables: `/data/tk1125/forced-elsewhere`.

## Counted first (blind: committed before the label was joined)

Full table: `forced-elsewhere-count/blind.txt` (measured).

- Blows of 5 %: 3 970, under the ban 176, left 3 794: open half 1 826, shut half 1 968. 16 open blows have no print 5 % away on the tick store.
- Shut half, rows counted only: Binance 30 467, OKX 7 196, Bybit 48 478, Bitget 4 703.
- Side: on all four venues the file's `side` is the side of the **forced order** (rise BUY, fall SELL). No flip. Six rows checked against the venue's own public 1-minute candle: all six agree.
- Vendor's Binance files per coin equal `/data/liq-vendor/all` (400 of 400 coin-hours, 25 895 rows).

| venue | open blows, coin trades that day | vendor has the hours | row of the stick's side in (t-5 s, t-60 ms] | none | same window 60 s earlier |
|---|---|---|---|---|---|
| Binance | 1 826 | 1 810 | 421 | 1 389 | 179 |
| OKX | 1 746 | **429** | 124 | 305 | 35 |
| Bybit | 1 801 | 1 285 | 266 | 1 019 | 93 |
| Bitget | 1 819 | 1 194 | 156 | 1 038 | 45 |

- **The gate of 100 / 100 holds, barely:** OKX 124 with a row, 305 without.
- **Holes:** the vendor does not carry most OKX contracts: 939 of 1 252 OKX coin-hours asked have no trades file and none of them a liquidation file (Bybit 330 of 1 266, Bitget 420 of 1 280). A missing liquidation file alone cannot mean "no liquidation": the vendor writes none for an empty hour. A blow counts on a venue only where the venue's trades file of the coin exists. Doubled rows: 3 (Bybit).
- **Clock. The page says the delay from the closing to the news cannot be seen in these files. It can:** each row has the vendor's receipt time.

| venue | receipt − own time, median | p90 | p99 | received within 2 s |
|---|---|---|---|---|
| Binance | 1.12 s | 1.14 s | 2.55 s | 98 % |
| OKX | 1.65 s | 400 s | 3 247 s | 54 % |
| Bybit | 0.35 s | 0.55 s | 0.61 s | 100 % |
| Bitget | 1.32 s | 6.8 s | 61 s | 76 % |

So a count by the exchange's own time (the page's rule) reads rows that a machine could not have known, on OKX often by minutes. The row "received 60 ms before t" is in the attack.

- Rows of 100 000 $ and more with their price inside the venue's own prints of ±30 s: Binance 37 of 46, OKX 2 of 2, Bybit 16 of 17, Bitget none that large.
