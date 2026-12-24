# TK-1125, F3: the spot venues behind the index — how early and how well the next row is told, who leads

25.12.2026, measured. Index, mark and venue trades only; no futures price after a row was printed. Owner: «только наверно надо выфснить ведущий спот более ликвидный. или агрегат. хз».

## Result
- **A row of the index carries prices about 1 - 2 s older than its stamp.** Every venue alone, Binance's own futures included (the stamp's own clock), tells a moving row best with its price at stamp - 1 000 … - 1 750 ms. So most of a row's data exists at 950 ms before the stamp.
- **The next row is told partly, not exactly.** Weighted sum of the covered venues, the uncovered part standing still, 950 ms before the stamp: 1 - errors / moves = **0.27** on rows that move 0.3 % and more (223 265), way right **75 of 100**; 1 % and more: 0.31, 79. Every tape with our futures: **0.30, 79** (1 %: 0.37, 81).
- **It adds noise on quiet rows.** Over all 5.9 M rows the same forecast is worse than «no change» (-0.21). Of its forecasts of 0.3 % and more only **34 of 100** rows then moved 0.3 % that way (63 moved that way at all).
- **Beats our futures:** same rows (our futures in the index), 950 ms: spot sum 0.24 (way 72), futures alone 0.10 (way 78). The mechanics executor's futures number is 0.15 / 73, on another sample.
- **Who leads: the aggregate.** The sum beats the best single venue (chosen with hindsight) in **163 of 191** coins. The venue of the larger turnover of the day before is the best one in **94 of 189** (chance 65). Binance spot is best in 86 of the 157 coins that have it (55 %), 86 of 191 judged: **no venue is best in over half of the coins.**
- **The index is not rebuilt from trades:** with 0.95+ of today's weight on tape, the best error is 0.075 % at the median and under 0.001 % in 2.5 % of rows. The thesis stands only for moving rows.

## 1. Coin-hours
Blows of 5 % and more, LYNUSDT out: 3 970 of 327 coins. Chosen (two sources on tape with our futures, or half the weight): **316 coins, 2 244 coin-hours, 3 517 blows**. Out: 5 coins without a `constituents` answer, 6 thin. Mean share of today's weight really on tape: **0.49 spot, 0.63 with our futures** (listed: 0.55 / 0.69; Gate has not published December: 645 of 1 769 Gate coin-hours missing). No tape at all: Binance Alpha, MEXC, Coinbase, DEX pools. No draw: all kept. Dropped by the unit check: ACEUSDT on Gate, ARKUSDT on Binance spot. Tapes: `mark-spot/fetch.tsv`.

## 2. The index rebuilt, and its moment
0.95+ of today's weight on tape: **111 coin-hours of 35 coins** (335 k rows): 1000SATS, ARPA, ATOM, BAN, BARD, BIGTIME, BREV, CFG, CVC, EGLD, EPIC, FOGO, G, HMSTR, H, ICNT, INIT, LSK, MAGIC, NAORIS, NIGHT, NOM, OP, PARTI, POWR, PROM, RESOLV, RVN, SAHARA, SAND, TRB, TREE, WOO, ZIL, ZRO. All of L = -200 … 5 000 ms in `mark-spot/rebuild.tsv`. «Step» = 1 - errors / moves of index(s-1) x sum(s - L) / sum(s-1 - L).

| L ms | error % p50 / p90, last trades | step, all rows | step, rows 0.3 % + | step, rows 1 % + | 1-s time mean: step 0.3 % + |
|---|---|---|---|---|---|
| 0 | 0.094 / 0.42 | -0.83 | -0.01 | 0.06 | 0.11 |
| 750 | 0.084 / 0.38 | -0.70 | 0.08 | 0.17 | 0.29 |
| 1 250 | 0.075 / 0.38 | -0.53 | 0.21 | 0.27 | **0.38** |
| 1 750 | 0.075 / 0.38 | **-0.43** | **0.29** | **0.33** | 0.34 |
| 2 500 | 0.075 / 0.38 | -0.56 | 0.21 | 0.25 | 0.16 |

- The rule: plain median is worse (0.094 % at 1 750); the 5 % rule (held or zero weight) equals the weighted sum (0.29 / 0.29 / 0.29 on moving rows) — these hours do not tell them apart.
- Time means fit the step better than the last trade (all rows -0.21 for 2 s at 1 250): the index is smoother than the last trades, or is sampled irregularly. Quotes of the venues were not read.
- By month, error p50 at 1 750: 0.067 / 0.084 / 0.075 % (October / November / December); today's weights are no visibly worse for October.
- **By hand** (`mark-spot/hand.md`, three rows of 1.5 - 3.7 %): NIGHTUSDT, 1000SATSUSDT and BANUSDT match the venues of stamp - 1 000 … - 1 250, closer than of - 1 750. The moment of a single row varies.
- Venue clocks do not make the delay: seven venues of independent clocks and our futures tape all sit at 1 000 - 1 750 (`mark-spot/clock.tsv`; rows 0.3 % +: KuCoin 1 000 - 1 250; Bitget, Bybit, OKX, Gate, futures 1 250; Binance spot 1 750).

## 3. The next row foretold
The moment of the row before = its stamp - 1 750. Trades known by stamp - A - D. All rows of the chosen coin-hours from their 60th second. Way = of 100 rows of that size.

| A ms | spot sum, rest stands: 0.3 % + / way | 1 % + / way | every tape + futures: 0.3 % + / way | futures alone: 0.3 % + / way |
|---|---|---|---|---|
| 2 250 | 0.08 / 46 | 0.09 / 52 | | 0.05 / 59 |
| 1 750 | 0.18 / 63 | 0.21 / 68 | 0.21 / 70 | 0.11 / 70 |
| 950 | 0.27 / 75 | 0.31 / 79 | 0.30 / 79 | 0.10 / 78 |
| 500 | 0.29 / 77 | 0.34 / 81 | 0.31 / 80 | 0.04 / 80 |
| 250 | 0.28 / 78 | 0.34 / 82 | 0.29 / 80 | -0.01 / 79 |
| 0 | 0.27 / 78 | 0.33 / 81 | 0.27 / 80 | -0.05 / 78 |

- **Each venue alone**, 950 ms, 0.3 % + (its own rows): Binance spot 0.16 / 72, OKX 0.09 / 70, Bybit 0.07 / 65, Gate 0.07 / 74, KuCoin -0.01 / 64, Bitget -0.02 / 64.
- **Forms of the sum**, 950: renormed to the covered weight 0.11, median 0.10, 5 % rule renormed 0.11 — all far worse than «the rest stands still» 0.27.
- **By covered spot share** (under 0.3 / 0.3 - 0.6 / over 0.6), 950: 0.14 / 0.30 / 0.33, way 62 / 78 / 79.
- **Control, the last index move repeated:** -0.01, way 37. After a quiet row the sum still gives 0.27 / 74: not the row's own momentum.
- **Against the cap's catch-up** (`told.rs`): it speaks on 1 622 rows of 229 664 moving ones (0.7 %). On them the mark goes its way 95 of 100, the spot sum at 950 gets 70 (1 089 of 1 559); the index goes 0.3 % + that way in 35 % of them for both.
- The row before arrives about 95 ms after its stamp, so A above 900 reads a row not yet received; the skill is of the step from it.
- With the moment of a row taken as 1 250 instead, every cell is lower (`mark-spot/foretell-at-1250.tsv`).

## 4. Who leads
191 coins with two and more spot venues and 30+ rows of 0.3 %. Each venue's own move since the last row's moment, on rows where all of the coin's venues are heard. `mark-spot/leaders.txt`, `leaders-coins.tsv`.

| venue | coins it is on | best of (trades to the row's moment) | the larger turnover of | best of, moment taken as 1 250 (of 161 …) |
|---|---|---|---|---|
| Binance spot | 157 | **86** | 108 | 60 |
| Gate | 108 | 23 | 27 | 17 |
| Bybit | 85 | 23 | 29 | 33 |
| OKX | 61 | 23 | 9 | 34 |
| Bitget | 112 | 19 | 13 | 29 |
| KuCoin | 98 | 17 | 3 | 21 |

- Mean skill over coins: **sum 0.22**, best single 0.19, the larger-turnover venue 0.12.
- With trades 250 / 500 ms earlier than the row's moment (who moves first): the larger-turnover venue is best in 102 / 88 of 189, Binance spot in 91 / 89 of 157, the sum beats the best single in 164 / 146 of 191.
- So: a more liquid venue is best more often than chance, under half of the time; take the aggregate.

## 5. The way of the news (not measured; public pages, one search)
| venue | where it is said to run |
|---|---|
| Binance (spot, futures), KuCoin, Bitget, MEXC | AWS Tokyo ([Zenlayer](https://cloud.zenlayer.com/blog/crypto-trading-latency-tokyo)) |
| OKX | Hong Kong, Alibaba; Bybit: Singapore, AWS ([Avelacom slide, 2021](https://stacresearch.com/system/files/resource/files/GSL-Spring2021-Avelacom.pdf)) |
| Gate | Asia by API latency ([CCXT](https://docs.ccxt.com/blog/how-far-is-your-exchange)); place not confirmed |
| Kraken | not found (no chosen coin has it on tape) |

The vendor's recorder got trades 118 - 129 ms after the venue's time (median; its place unknown), the mark rows 206 ms.

**Trades known late** (D), spot sum, rows 0.3 % +: at A = 950: 0.271 / 0.268 / 0.266 for 5 / 50 / 100 ms; at 500: 0.286 / 0.285 / 0.285. The delay costs nothing that matters, because the row is old.

## What contradicts it
- The rebuild is poor even with nearly all weight on tape: something of the index is not in the last trades (quotes, irregular sampling, other weights then). 0.27 - 0.42 is what trades give, not a ceiling of the row.
- On all rows every forecast loses to «no change»; a robot must act only on a large forecast, and 2 of 3 forecasts of 0.3 % do not come in that size.
- On all rows (not moving ones) the «best venue» turns into KuCoin (67 of 189): a venue that trades rarely says «no change» and so errs least. The table above is of moving rows.
- Binance spot's lead depends on the moment taken for a row: 86 of 157 at 1 750, 60 of 161 at 1 250. The sum's and the turnover's numbers hardly move (158 of 194; 86 of 192).
- Time means fit better than last trades, but the forecasts use last trades.

## What was not checked
- Quotes of the venues (mid price) instead of trades; polling moments of the index.
- Weights of the days counted (only today's exist); Binance Alpha and MEXC (no tape); Gate in December.
- Bands by day blocks and coin-days: counts are large, none drawn.
- What the futures' price does after a foretold row, and any money: another executor's, on the open half.
- The 5 % rule on rows where a source is really 5 % off was not cut out.
- The venue places are one search, not measured.

## Reproduce
`alpha-look mark-spot --stage plan|fetch|read [--lag 1250]` (`looks/src/markspot/`); order and downloads `tools/p42/tk1125/mark_spot_run.sh`, `mark_spot_fetch.sh`. srv `/data/tk1125/mark-spot/`, tapes `/dev/shm/tk1125-spot-tape` (1.6 GB, lost on a restart). Fetch 763 s, read 96 s. Turnover: the venues' public day candles. Gate and KuCoin: their public archives.
