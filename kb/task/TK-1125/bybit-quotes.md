# TK-1125 / H-509, first step — do Bybit's quotes wait when Binance has its blow (counts, no money)

Owner: «в общем мой адвайс такой - искать взлом рынка в другом месте» · «и 4мс даже длинная задержка для колокации».
Rules: `bybit-quotes-draft.md` with Amendment 1 (branch `t3/tk1125-records-4` @ 43b063bf8).

## Result

**No word.** Bybit's book in the vendor's file is renewed every 20 ms (median; 90 % 23 ms), which cannot tell 5 ms: the read at A5 is 11 ms old at the median, older than the 5 ms asked about. The page's control fails as well: C5 (Bybit's half less than 5 ms after Binance's, or before it: 17 of the 100) shows `left` >= 1 % at A5 in 65 of 100 against 280 of 441 for L5.

The counts, given with that age (bar 24):

| word | L5 blows | coins | largest coin | without it |
|---|---|---|---|---|
| taking the old price: `usd` >= 500 at A5 | 267 of 441 | 108 | EVAAUSDT 15 | 252 |
| the standing order: `ahead` >= 0.1 % at B5 | 426 of 441 | 142 | EVAAUSDT 29 | 397 |

**The row of prints: the old price is taken.** Between Binance's half and Bybit's half, takers on the blow's side got a price 1 % and more behind Binance's last print in **377 of 441** L5 blows: 33 945 prints (of 58 125; a print is one resting order filled, not one taker), **4.30 M$** of others' turnover, median 2 966 $ a blow, 288 blows with 500 $ and more; 133 coins, the largest EVAAUSDT 24 (353 without it).

**L5 is chosen with hindsight.** That Bybit's half comes 5 ms and more after Binance's is known only when it has come, and that the move becomes a blow only later still; at Binance's half nobody can tell these 441 from the other 629 blows after the move, nor from the moves that stop. Between the two halves Bybit is behind by the choice of the set, so this row says how much was traded at the old price, not that a robot could have known to take it.

The row counts from Binance's half on. By the verifier's check 32 % of it (1.39 M$, 135 of 441 blows with 500 $ and more) was printed 5 ms and more after the half, 22 % (0.96 M$, 93 blows) 8 ms and more after.

## Rows beside (no word)

- L5 `usd` >= 500 by moment: half + 3 ms 285, + 5 267, + 10 238, + 20 138. `ahead` at send + 3 / 5 / 10 ms: 426 / 426 / 422.
- The first page's late blows (Bybit's half 44 ms and more after), split at 12 November 08:20 UTC:

| | blows | `usd` >= 500 at half + 36 / 40 / 44 / 50 / 70 ms | `ahead` >= 0.1 % at send + 44 / 70 | prints behind: blows, prints, $ |
|---|---|---|---|---|
| before the move (33 ms apart) | 235 | 158 / 151 / 146 / 116 / 72 | 219 / 220 | 200, 62 302, 8.14 M$ |
| after it (1 ms apart) | 154 | 36 / 39 / 36 / 35 / 32 | 143 / 145 | 122, 5 919, 0.88 M$ |

  Before the move the old quotes go away between + 40 and + 70 ms, about one flight; after it their count is flat.

| month | L5: blows, at A5, ahead at B5 | C5: blows, at A5, ahead at B5 |
|---|---|---|
| November from the 12th | 124, 68, 119 | 37, 20, 35 |
| December 1 - 18 | 317, 199, 307 | 63, 44, 63 |

| coin | L5 blows | `usd` >= 500 at A5 | `ahead` >= 0.1 % at B5 |
|---|---|---|---|
| EVAAUSDT | 29 | 15 | 29 |
| AKEUSDT | 23 | 12 | 23 |
| POWERUSDT | 23 | 15 | 23 |
| FIGHTUSDT | 13 | 6 | 13 |
| PORTALUSDT | 13 | 10 | 13 |
| BTWUSDT | 11 | 8 | 11 |
| HEIUSDT | 9 | 7 | 9 |
| VELVETUSDT | 9 | 8 | 9 |

Every row by month and the eight largest coins, with `left`, `usd`, age (median, 90 %): `bybit-quotes/summary.tsv`.

## Gate and reader

- Time field: Bybit `transaction_time` (matching engine), `event_time` on a snapshot; 3 ms apart. Gap between updates within 500 ms of Binance's half: median 20 ms, 90 % 23 ms (23 204 gaps). Update ids consecutive: no broken book at any read.
- Age of the book: at A5 median 11 ms, 90 % 72 ms; at B5 11 and 28 ms.
- Before the blow (at `ref`) `left` >= 1 % in 1 of 441 (L5), 1 of 100 (C5), 11 of 235 and 0 of 154: the units and the standing difference are right.
- 600 book hour files and 531 trade hour files, none missing; books too short to say: a few (column `book_too_short`), at A5 one of C5 and none of L5.
- Set sizes as the coordinator's: 1 888 blows, after the move 1 070, L5 441, first page 389.

## How it was counted

- Side of the blow: the asks for a rise, the bids for a fall; Bybit's price times the unit ratio and (1 + the standing difference of PS-1517, 40 ms).
- `left` = Binance's last print over the **average** price of 500 $ taken; `usd` = the $ of the levels that each stand 1 % and more short of it; `ahead` = that side's best quote short of the blow's extreme.
- C5 = 100 of the other blows after the move, drawn with seed 1. Clocks raw.
- Seen before the run: only a probe of 2 files (columns, update gap). No count of quotes was seen before it; the `ref` check was added after the first run and the second gave the same counts.

## Not checked, and what to keep in mind

- `ahead` says Bybit has not reached the extreme **yet**; whether it ever does was not counted, so it is no fill of a standing order.
- "Behind" is measured against Binance's last print, in a sweep its far tip. A print says someone got that price, not that a second taker would have; the number of takers is not known.
- Independent check (`tools/p42/tk1125/bybit_quotes_check.py`, its own book replay): events 1199, 1391, 1449, 1451 at A5 and B5 and their prints behind — no difference.

## Commands

srv `/data/tk1125/other-exchange/`: `BIN=$PWD/alpha-wickentry-q bash other_exchange.sh quotes` (220 s, 5.6 GB read from the vendor and not kept, peak 2.9 GB); output `quotes/` (`blows.tsv`, `prints.tsv` stay there).
