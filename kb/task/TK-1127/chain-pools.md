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
