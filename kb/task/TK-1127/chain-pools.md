# TK-1127 / H-565: is the index's «Binance Alpha» part the price of the token's pool on the chain

25.12.2026, executor. Committed before any price of a pool was read. Equality check: no forecast, no $. Owner: «оч сильно изучи марк. поверхностные выводы ложно положителные ложноотрицательные не нужны. нужно прям исследование» · «если только пробуешь не упарывайся жестко. сначала мвп собирай».

## Object
The `binance_alpha` part (`price`) of the futures index, in the vendor's stored rows of 1 October, 1 November and 1 December 2026 (every 2nd minute), against the price of the token's pool(s) on the chain.

## Coins
Three of the 72 coins of the chosen coin-hours, largest Alpha weight first, whose token has one plainly dominant pool on BSC. A coin passed over is named with its reason. The choice is made from the pool list and the weights, before any price.

## Ruler
- Rows of the part; price x the part's multiple as in H-558. A row without a pool price is left out and counted.
- **Rough:** minute candles of the pool (close, and the mean (o+h+l+c)/4), the candle of the row's minute less the lag, lag -2 .. +5 minutes; in the quote's own units and turned into USD (BNB by Binance's own BNB price). Goes on only if the median error is under 0.19 % (Alpha's own trades) on at least one coin.
- **Exact:** `Swap` events of the pool, price after the swap, block time as the clock, last swap at the row's stamp less L, L 0 .. 120 s; then means of the 2 and 3 largest pools, and time means of 10 / 30 / 60 s. Equal = relative difference under 1e-6.

## Word
- **«The part is the pool»:** on at least two of three coins the pool's price, at one lag common to all, equals the part (1e-6) in 50 of 100 rows and more.
- **«Near»:** median error at or under 0.05 %.
- **Else «no».**

Beside the word: the median against our futures' own distance, and whether the part moves in steps without any swap in the pool.

## Control of the chain ruler
Some indices name a pool itself as a part (`pancakeswapV3`). One such coin's swaps are laid against that part by the same code: a ruler that cannot reach equality there cannot say «no» about the Alpha part.

## Result (25.12, after the text above)
**The word: «no».** At one lag common to all, the second best coin's share equal is **0.1 of 100** (bar 50) and its median difference **0.0905 %** (bar of «near» 0.05 %). The ruler is good: the index's own pool parts come out equal.

**Under the «no»:** for CLO and ON the part is made around the pool. Against the last price paid there, with the hour's own median taken off, 0.020 / 0.028 % is left; two-minute steps go together (0.88 / 0.96); with the pool silent in the step the part moved in 10 of 150 (CLO; futures 129) and 1 of 33 (ON; futures 19). Post hoc, verifier: `docs/research/reviews/tk1127-verifier-2026-12-25-chain-pools.md`.

| exact check, 3 days, last swap at the coin's own best lag | rows | equal of 100 | within 0.1 % | median % |
|---|---|---|---|---|
| control: Q `pancakeswapV3` part (USDT pool, 1 Oct only), L 2 s | 719 | **95.3** | 99.7 | 0.0000 |
| control: SIREN `pancakeswapV3` part (WBNB pool x BNB index), L 2 s | 2 153 | **75.2** | 99.9 | 0.0000 |
| 哈基米 Alpha part | 2 165 | 0.0 | 27.2 | 0.179 |
| CLO Alpha part | 2 166 | 0.1 | 60.2 | 0.085 |
| ON Alpha part | 2 166 | 0.0 | 53.5 | 0.091 |

L is chosen by the least median; no L of 0 .. 120 s, no time mean and no mean of 2 or 3 pools gets any of the three coins above 0.2 of 100 equal (`pools/exact.txt`). SIREN: L 2 s for the swap, 0 s for BNB (with BNB at 2 s 27.5). No control for Infinity and v2; Infinity's price lies in the event's own tick in 17 919 of 17 919.

## The coins and pools (turnover and liquidity: public pool list on 25.12)
| coin, Alpha weight | token (BSC) | dominant pool | fee | 24 h turnover / liquidity, $ | next pool |
|---|---|---|---|---|---|
| 哈基米, 0.74 | `0x82ec31d69b3c289e541b50e30681fd1acad24444` | PancakeSwap v2 / WBNB `0xc33bacff…4c5cb` | 0.25 % | 182 k / 1 074 k | v3 1 % USDT, 10 k / 64 k |
| CLO, 0.60 | `0x81d3a238b02827f62b9f390f947d36d4a5bf89d2` | PancakeSwap Infinity / USDT `0x8d23f123…15263` | 0.007 % | 1 056 k / 841 k | v3 1 % USDT, 0.6 k / 22 k |
| ON, 0.56 | `0x0e4f6209ed984b21edea43ace6e09559ed051d48` | PancakeSwap v3 / USDT `0x4620f5c1…c9060` | 0.01 % | 1 567 k / 465 k | none over 0.5 k |

All three are the three largest weights of the 72 and all are on BSC; none passed over. ON has no second money pool (no mean of pools for it). Swaps of the dominant pools on 1 Oct / Nov / Dec: 哈基米 1 965 / 1 763 / 4 549, CLO 5 677 / 2 752 / 9 380, ON 7 110 / 44 124 / 13 990. Weights of 25.12; on the rows 0.70 - 0.74 / 0.60 / 0.50.

## Rough check (minute candles, `pools/rough.txt`)
Median %, USD, best of close / mean and lag: 哈基米 0.132, CLO 0.087, ON 0.103 (all lag 0): under 0.19 %, so the exact check was made for all three.

## Against what else we hold (one row set, all sources present; verifier, median %)
| coin | rows | pool | Alpha's trades | futures | Gate | MEXC | the mark | the mark, this part taken out |
|---|---|---|---|---|---|---|---|---|
| 哈基米 (1 Oct, 1 Nov) | 1 438 | 0.190 | 0.158 | 0.162 | 0.179 | 0.401 | 0.131 | 0.436 |
| CLO | 2 158 | **0.085** | 0.202 | 0.275 | - | 0.165 | 0.256 | 0.638 |
| ON | 2 158 | **0.091** | 0.118 | 0.349 | 0.163 | 0.191 | 0.323 | 0.648 |

The mark is a circle: 0.50 - 0.74 of it is this part; with the part taken out it is 0.44 - 0.65 % away. ON's 0.118 for Alpha's trades hides 0.010 on 1 November. The pool is nearer than everything else for CLO and ON, not for 哈基米. (The first table of this section had its own rows for each source: `pools/exact.txt`.)

## Beside the word (not pre-registered as a word)
- **Day by day the median moves** (1 Oct / Nov / Dec): CLO 0.052 / 0.123 / 0.078, ON 0.052 / 0.161 / 0.107, 哈基米 0.157 / 0.219 / 0.165. One day alone (1 October) gave 0.050 at a common lag: it would have read «almost near». 1 November, ON: Alpha itself made $84 M against this pool's $8.3 M; the part stood 0.15 % above the pool and 0.010 % from Alpha's last trade. The pool is dominant by the list of 25.12, not by that day.
- **Level:** the part is under the pool, median - 0.09 / - 0.08 / - 0.04 %. Not one factor common to the coins: the same minute's differences correlate - 0.15 .. + 0.17.
- **A silent pool stops the part of CLO and ON** (no swap in the two-minute step itself; verifier): CLO moved in 10 of 150 steps (110 separate silences, 95 of 100: 4 - 16), our futures' part in 129; ON in 1 of 33 (30 silences, 0 - 17), futures 19. 哈基米 31 of 100 (840 steps), SIREN 69 (1 918). Strong for CLO, thin for ON, not so for the other two. Alpha's trades were silent with the part moving in 72 of 100.
- **SIREN, a fourth coin, from the index's own rows:** Binance names the pool and Alpha as two parts of one index, and they differ by 0.45 % at the median (equal 0.0 of 100). With its pool silent the Alpha part moved in 69 of 100 steps (1 804): there Alpha is not that pool at all.
- **Post hoc, the price each swap executed at** (paid over got; last swap, volume means 10 / 60 / 300 s; CLO and ON): 0.1 of 100 equal, median 0.090 % at best: nothing. 哈基米 (from the pair's reserves, fee 0.25 %): median 0.181 -> 0.124, with BNB as of the swap 0.115; the part is + 0.08 % after a buy, - 0.20 % after a sale.
- **On Alpha's busiest days the part sits by its own trades:** CT 1 Nov 0.006 % (nearest other venue 0.048), ON 0.010, PIEVERSE 1 Oct 0.018, CT 1 Dec 0.018; not on all (CT 1 Oct 0.062). It moves without trades too: a quote of Alpha's own is the first candidate (guess).

## Attack
- **Wrong pool, token, decimals:** the level is within 0.1 % on all three; the pools are those the public list shows as dominant. A wrapped CLO (`wCLO / CLO` pool) exists and is not a money pair.
- **A thin day:** 1 November, ON: Alpha itself made $84 M against this pool's $8.3 M; the part stood 0.15 % above the pool and 0.010 % from Alpha's last trade. The pool is dominant by the list of 25.12, not by that day.
- **A false no of the ruler:** ruled out for one pool by one code (controls 95 and 75 of 100). The controls' misses are small (SIREN within 0.01 % in 98.6; a guess: the BNB index at 1 s steps and the second a block is stamped to).
- **What may be claimed:** for 哈基米, CLO and ON the Alpha part is not the price of the dominant pool, nor its time mean, nor the mean of its 2 - 3 largest pools. Not claimed for the other 69 coins, nor for Base, Solana and Sui tokens.
- **A blend** (pool, its 2-minute mean and its price 2 minutes ago, Alpha's trades, futures, the other parts; fitted on one day, read on the others; verifier): 哈基米 0.113 - 0.162, CLO 0.039 - 0.060, ON 0.120 - 0.203 %, equal at most 0.1 of 100. A factor free for every minute and the USDT rate: the rest does not fall.
- **Not tried:** a routed aggregator quote over many pools and quote tokens; order books off the chain; the formula behind `alpha/token/list`, recorded live.

## What it gives beside the question
- **The index's `pancakeswapV3` / `uniswap` parts can be rebuilt from public chain data** (95 of 100 equal on a USDT pool, L 2 s; 75 on a WBNB pool). Today 35 coins' indices name such a part.
- **The pools' swaps are free data with a past:** 167 120 events of 9 pools x 3 days in 315 requests; for CLO and ON they stand nearer to the Alpha part than anything else we hold.

## Sources, requests, deviations
- Pool list and minute candles: GeckoTerminal, no key, 1 request in 3 s. Swap events: SQD's public portal (`portal.sqd.dev`, BNB Smart Chain), no key, 315 requests, many answers «overloaded» (529) waited out. BNB index: Binance's 1-minute index candles (rough) and the vendor's free 1 s ticker (exact).
- Nodes dropped: `bsc-rpc.publicnode.com` refused old logs (403, a token needed); `bsc-mainnet.gateway.tatum.io` answered about 6 requests a minute, the first script slept on each 429 for about 5 minutes before it was stopped (one 429 more than the rule allows, more than once); `bsc.drpc.org` served no old logs. Left after one probe: `1rpc.io` (50 blocks a request), `blockrazor` (25), `meowrpc` (no `eth_getLogs`), `fastnode` (history pruned), `onfinality` (429), two names that do not resolve.
- SQD's 529 («overloaded, try again later») was waited out 30 - 120 s, at most 10 times a request: a busy service, not a block of us.
- Added to the plan: the two controls (written above before any price), the post-hoc executed price, the steps with a silent pool. «Our futures' distance» is the futures part of the same row, not our trade tape.
- Code: `looks/src/markspot/pools/`, `tools/p42/tk1127/pools_{get,swaps}.py`. Raw files `/dev/shm/tk1127-pools` (138 MB, lost on a restart), tables `/data/tk1127/pools`.
- Reproduce: `pools_get.py candles /dev/shm/tk1127-pools`; `pools_swaps.py /dev/shm/tk1127-pools <the 9 pool ids of pools/exact.txt, comma-separated>`; `alpha-look mark-spot --work /data/tk1127/alpha/work --stage pool-rough | pool-exact`.

## A look at the live prices (coordinator, 25.12, 12 minutes of 5-s requests to public addresses, no result rests on it)
13 rows of the index part a coin against what Alpha showed around the same moment: never equal to any quote or trade held for 90 s. Median distance, %, at the best shift of each: the middle of Alpha's own book 0.081 / 0.644 / 0.090 (CLO / SIREN / 哈基米), the last trade 0.083 / 0.554 / 0.265, the token's price in the public token list 0.012 / 0.839 / 0.061. Nearest on CLO and 哈基米 is the token list, not the book. Shifts were chosen after the look (- 10 … + 88 s) and the list was asked rarely: a direction, not a finding. Files: srv `/data/tk1127/alpha-live/`.
