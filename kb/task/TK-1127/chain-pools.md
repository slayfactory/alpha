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

| exact check, 3 days, last swap at the coin's own best lag | rows | equal of 100 | within 0.1 % | median % |
|---|---|---|---|---|
| control: Q `pancakeswapV3` part (USDT pool, 1 Oct only), L 2 s | 719 | **95.3** | 99.7 | 0.0000 |
| control: SIREN `pancakeswapV3` part (WBNB pool x BNB index), L 2 s | 2 153 | **75.2** | 99.9 | 0.0000 |
| 哈基米 Alpha part | 2 165 | 0.0 | 27.2 | 0.179 |
| CLO Alpha part | 2 166 | 0.1 | 60.2 | 0.085 |
| ON Alpha part | 2 166 | 0.0 | 53.5 | 0.091 |

L is chosen by the least median; no L of 0 .. 120 s, no time mean and no mean of 2 or 3 pools gets any of the three coins above 0.2 of 100 equal (`pools/exact.txt`).

## The coins and pools (turnover and liquidity: public pool list on 25.12)
| coin, Alpha weight | token (BSC) | dominant pool | fee | 24 h turnover / liquidity, $ | next pool |
|---|---|---|---|---|---|
| 哈基米, 0.74 | `0x82ec31d69b3c289e541b50e30681fd1acad24444` | PancakeSwap v2 / WBNB `0xc33bacff…4c5cb` | 0.25 % | 182 k / 1 074 k | v3 1 % USDT, 10 k / 64 k |
| CLO, 0.60 | `0x81d3a238b02827f62b9f390f947d36d4a5bf89d2` | PancakeSwap Infinity / USDT `0x8d23f123…15263` | 0.007 % | 1 056 k / 841 k | v3 1 % USDT, 0.6 k / 22 k |
| ON, 0.56 | `0x0e4f6209ed984b21edea43ace6e09559ed051d48` | PancakeSwap v3 / USDT `0x4620f5c1…c9060` | 0.01 % | 1 567 k / 465 k | none over 0.5 k |

All three are the three largest weights of the 72 and all are on BSC; none passed over. ON has no second money pool (no mean of pools for it). Swaps of the dominant pools on 1 Oct / Nov / Dec: 哈基米 1 965 / 1 763 / 4 549, CLO 5 677 / 2 752 / 9 380, ON 7 110 / 44 124 / 13 990.

## Rough check (minute candles, `pools/rough.txt`)
Median %, USD, best of close / mean and lag: 哈基米 0.132, CLO 0.087, ON 0.103 (all lag 0): under 0.19 %, so the exact check was made for all three.

## Against what else we hold (same rows, median %)
| | 哈基米 | CLO | ON |
|---|---|---|---|
| the pool (exact, above) | 0.179 | **0.085** | **0.091** |
| Alpha's own trades, stamp less 1 s | 0.159 | 0.202 | 0.119 |
| our futures' part of the row | 0.191 | 0.275 | 0.350 |
| Gate's part | 0.202 | none | 0.162 |
| MEXC's part | 0.399 | 0.166 | 0.191 |
| the mark | **0.152** | 0.257 | 0.325 |

The part follows best, among futures, Gate, MEXC and the mark: 哈基米 the mark 0.15, CLO MEXC 0.17, ON Gate 0.16. The pool is nearer than all of them for CLO and ON, not for 哈基米.

## Beside the word (not pre-registered as a word)
- **Day by day the median moves** (1 Oct / Nov / Dec): CLO 0.052 / 0.123 / 0.078, ON 0.052 / 0.161 / 0.107, 哈基米 0.157 / 0.219 / 0.165. One day alone (1 October) gave 0.050 at a common lag: it would have read «almost near».
- **Level:** the part is under the pool, median - 0.09 / - 0.08 / - 0.04 %. Not one factor common to the coins: the same minute's differences correlate - 0.15 .. + 0.17.
- **A silent pool** (no swap in the 2-minute step nor 2 minutes before): the CLO part moved in **1 of 40** steps, our futures' part in 32 of them; 哈基米 27 of 100 (468 steps; futures 85), though the BNB price of its pool moves all the while; ON 0 of 4. Alpha's trades were silent with the part moving in 72 of 100. A lead (the part is fed from the pool), not proven: CLO has 40 steps, ON 4.
- **SIREN, a fourth coin, from the index's own rows:** Binance names the pool and Alpha as two parts of one index, and they differ by 0.45 % at the median (equal 0.0 of 100). With its pool silent the Alpha part moved in 69 of 100 steps (1 804): there Alpha is not that pool at all.
- **Post hoc, the price each swap executed at** (paid over got; last swap, volume means 10 / 60 / 300 s; CLO and ON): 0.1 of 100 equal, median 0.090 % at best: nothing.

## Attack
- **Wrong pool, token, decimals:** the level is within 0.1 % on all three; the pools are those the public list shows as dominant. A wrapped CLO (`wCLO / CLO` pool) exists and is not a money pair.
- **A thin day:** November is the worst day of CLO and ON while ON had its most swaps that day: thinness does not explain it.
- **A false no of the ruler:** ruled out for one pool by one code (controls 95 and 75 of 100). The controls' misses are small (SIREN within 0.01 % in 98.6; a guess: the BNB index at 1 s steps and the second a block is stamped to).
- **What may be claimed:** for 哈基米, CLO and ON the Alpha part is not the price of the dominant pool, nor its time mean, nor the mean of its 2 - 3 largest pools. Not claimed for the other 69 coins, nor for Base, Solana and Sui tokens.
- **Not tried:** a routed aggregator quote over many pools and quote tokens; BNB turned into USD at the swap's own moment (哈基米); order books off the chain; the formula behind `alpha/token/list`, recorded live.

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
