# TK-1125 H-564: the pierced order

## The critic's episodes again (open half, 38 contracts, 4 ms)

| D % | episodes | with a print within 1 s | without | print fills (deep not silent) | coins / coin-days of those without | the critic's |
|---|---|---|---|---|---|---|
| 1 | 269 | 61 | 208 | 232 | 30 / 116 | 269 / 61 / 208, 232 fills |
| 0.5 | 1604 | 583 | 1021 | 1970 | 36 / 353 | 1 604 / 583 / 1 021, 1 970 fills |

- Good fills at D 1 % (500 $+, not gone half of D): 114 (the critic's 114); gone half of D and more: 25 (his 25).
- Books asked: 208 episodes at D 1 %, 300 drawn at D 0.5 % (seed 1); mean depth past our price at the first cross: -0.154 % and -0.134 %.
- At D 1 %: an earlier move was already on its way (arrives in under 4 ms) in 140; the fair passed our price before it was 0.1 % through in 29.
- Books: 360 coin-hour files of 35 contracts, 0 absent at the vendor, 1093 MB held in `/dev/shm/tk1125-usdc-books`.

## The books, blind (no quote is compared with our price)

- Coin-hours asked 359, held 359, absent at the vendor 0.
- First snapshot, ms after the hour's start: median -220, worst -123; hours without one: 0.
- Between two book messages, ms: 1st percentile 3, 10th 15, median 38, 90th 149, 99th 593; chain breaks: 0.
- D 1 %: 208 episodes; no book in the 1 s before: 15 (0 of them with no hour at the vendor); age of the book at the pass, ms: median 26, 90th 129.
- D 0.5 %: 300 episodes; no book in the 1 s before: 14 (0 of them with no hour at the vendor); age of the book at the pass, ms: median 28, 90th 137.

## The pierced order

Hit = the best opposite quote stands at our price or through it between the ms the fair passed our price and our move's arrival.

| D % | episodes | no book in 1 s | hit in 4 ms | share of all % (band over coin-days) | share of those with a book % | 8 ms | 20 ms | 100 ms | $ at our price or better when hit: median / 10th / 90th | gone again by 4 ms | hit only by a state after the pass | hit before the move already on its way |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 208 | 15 | 5 | 2.4 (0.5 … 4.5) | 2.6 | 2.4 | 4.3 | 14.9 | 92103 / 1144 / 179867 | 2 | 0 | 5 |
| 0.5 | 300 | 14 | 21 | 7.0 (3.6 … 10.4) | 7.3 | 8.3 | 12.7 | 30.3 | 10437 / 279 / 107652 | 4 | 1 | 21 |

### What the quote test cannot see

A taker who would sell into our bid because it is there leaves no trace in a tape without it. It bears on the episodes where our price would have been first on its side.

| D % | with a book | our price first on its side at the pass | of them a taker of that side printed within 4 ms | within 100 ms | a print at our very price within 1 s |
|---|---|---|---|---|---|
| 1 | 193 | 26 | 3 | 9 | 0 |
| 0.5 | 286 | 41 | 11 | 20 | 0 |

**The word: The stale order is not hit (not more than half).** D 1 %, 4 ms: 5 of 208 = 2.4 % (band 0.5 … 4.5); with every no-book episode counted as a hit it would be 9.6 %.

## The USDC book in the hours of the D 1 % episodes (a look a second)

| what | median | worst tenth |
|---|---|---|
| spread, bps | 4.3 | 13.5 |
| $ within 0.1 % of the best price, a side | 5213 | 920 |
| $ within 0.3 % of the best price, a side | 28135 | 6589 |
| age of the best quote, ms | 776 | 6959 |

Looks: 493200.

## The good fills of D 1 %, 4 ms: the book after the sweep

Book states only. Quotes are told from the fair at the fill, our way positive (bps); the side we leave to: the bids for a buy. A state older than 1 s is no book; «stamped after the sweep» counts the states stamped after the ms of the print that filled, the rest are the book from before it or inside it.

| ms after | fills with a book | stamped after the sweep | quote we leave to: median / worst tenth | other quote: median / worst tenth | $ at it: median / 10th | $ within 0.1 %: median / 10th | $ within 0.3 %: median / 10th |
|---|---|---|---|---|---|---|---|
| 4 | 111 of 114 | 16 | -11.7 / -120.3 | 5.3 / 40.7 | 367 / 19 | 2437 / 162 | 12970 / 716 |
| 8 | 111 of 114 | 24 | -12.1 / -120.3 | 5.3 / 40.7 | 367 / 18 | 2256 / 229 | 9961 / 716 |
| 20 | 111 of 114 | 69 | -31.8 / -150.1 | 0.0 / 34.1 | 436 / 30 | 2091 / 229 | 7942 / 846 |
| 100 | 111 of 114 | 110 | -41.2 / -138.6 | -17.4 / 26.3 | 300 / 19 | 1226 / 43 | 4841 / 463 |
| the first state after | 111 of 114 | 111 | -49.7 / -156.7 | -12.0 / 33.2 | 390 / 30 | 1190 / 159 | 5004 / 515 |

## The book against the prints (hours of the D 1 % episodes)

- Crossed states (best bid at or over best ask): 0 of 6492435.

The first print of each taker's millisecond against the best quote of the book standing at T - 1 + lag:

| lag, ms | prints | at the best quote % | inside the spread % | past the best % |
|---|---|---|---|---|
| -200 | 697771 | 36.1 | 26.1 | 37.7 |
| -100 | 697779 | 43.5 | 22.3 | 34.2 |
| -20 | 697779 | 56.6 | 16.4 | 26.9 |
| -4 | 697779 | 61.7 | 14.4 | 23.8 |
| +0 | 697779 | 64.1 | 13.6 | 22.3 |
| +4 | 697779 | 56.8 | 24.4 | 18.8 |
| +20 | 697779 | 29.6 | 63.0 | 7.5 |
| +100 | 697779 | 14.5 | 76.7 | 8.8 |
| +200 | 697779 | 13.5 | 74.4 | 12.1 |
