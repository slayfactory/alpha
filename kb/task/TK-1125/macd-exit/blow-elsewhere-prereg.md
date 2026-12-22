# TK-1125: the blow entry on the rest of the market — protocol

**DRAFT, not registered (no PS number yet): no money of these trades is read before the critic and the registration.** Written 22.12.2026. H-486 development 1, the bar of В-369.

Owner: «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «Почему именно 4% за одну секунду?» · «в общем то можно срезать дохуищу бессмысленных сделок поставив от 70 лямов дейли вольюм».

## 1. Question and object
The entry against the blow (X3: a limit at the extreme of a 4 % move in 1 s, sent on a 2 % bounce, stop at a quarter of the blow, size by 1 % risk, exit rule P 12/104/42) was run only in the engine's windows: a coin that had wicks in the last day and stands high in the hour's range. Outside them there are 2.7 times as many fills (1 078 a grid against 397; counts: `../blow-elsewhere.md`). The same days, but **trades nobody has looked at with this entry**. (The fast order of the bank, 50 ms after the blow, was: not armed coins of rank 1 – 25 about zero, the others +1 853 $ [21..3 735] almost all in October. Another order; it is known and said here.)

**Thesis.** If the money is in the size of the move, it does not need the list: outside, blows of 5 % and more pay as they do inside. If it is in the list (coins whose moves come back), it stays there and outside is zero or below.

## 2. Cells
Context: short windows around every blow of 2.5 % and more of every contract of the crypto list, selector off (`../blow-elsewhere.md`). Gate, passed: inside the old windows 397 fills of 397 are the old ones, entry and exit, time and price. One price step a coin and day (first tried a block), in the short and in the old windows alike (before, each window estimated its own: 353 of 1 588 stored lots change their price a little, the centre by about +19 $ in the model); so the inside group is read from this run, not from the stored one. Four grids. LYNUSDT out.
- `q-be4-w1000` = X3 — the only cell the two main questions read.
- `a-be4-w1000` (stop 1.5 %, 0.05 s): the same trades with the other stop the shorts have shown.
- `q-be3-w1000-bb2`, `q-be4-w250`, `q-be4-w2000`, `q-be5-w1000-bb2`: does the map have the same shape outside?

**The rule read:** one order a blow; when the largest move within one second is under 5 % at the bounce print, the blow is dropped for its minute. On stored orders this is a filter on X3 (window ended at the bounce print, not at the time the order stands). `q-be5-w1000-bb2` beside it.

**Groups.** O = outside: every fill the engine's list did not have (no window, or a window not armed at that second). A bot knows this at the moment of the blow, and nobody has looked at these trades with this entry. I = inside, seen, the reference. Two cuts of O, each with its own account: N = coins that were in no old window from 1 Oct to 18 Dec (known only after 18 Dec: a look ahead, so a cut and not the question), H = coins of the list in their other hours.

## 3. Price
Outside the list there are no stored books, and these coins are thinner: the gap of the list (0.17 $ a trade) must not be carried over. The books of the exit hours of the main trades are fetched, walked and thrown away (no room on the disk: a flag of `book walk`), 500 $ or the lot's real size through the book. A trade without a book keeps the model price minus the mean gap of its volume band; the share is printed; above 15 % unknown → the side is «не посчитано».

## 4. Reading
Sum of four grids / 4, one 500 $ deposit, 3-day blocks, 4 000 draws.
- **MAIN 1, one number: the trades of the rule on group O, longs and shorts together, one deposit of 500 $, $ and R a trade.** Inside: +363 $ [125..646] on 226 trades, 1.61 $ a trade, R 0.33; two thirds of it in October. The sides, N and H are second numbers with their bands.
- **Three answers:** (i) the band above 0 → «перенеслось: деньги в ударе, не в списке»; (ii) across 0 → «не видно»; when its upper end is under 1.61 $ a trade: «слабее, чем на списке»; (iii) the band below 0, or the sum not above 0 → «не перенеслось», and the 5 % line goes back to a direction.
- **Power, known before** (counts of grid 0, no money read). Fills outside 1 078: N 371 on 134 coins, H 707 on 115; one deposit takes 823. With 5 % and more when the order stands 754, one deposit 620; at the bounce print about 0.71 of that (inside 226 of 316): **about 440 trades**, months about 36 / 29 / 35 %, sides equal. 8.8 $ a trade of spread between trades (critic's estimate from the inside): 2.8 SE about 1.2 $ a trade. An effect as large as inside is seen in 97 % of cases, half of it in 48 %. N alone about 150 trades: 2.8 SE about 2 $, the inside effect in 60 %: a cut, not a verdict.
- **One event:** 4 December 22:46 – 23:10 GMT, 75 coins in one minute, 253 fills (23.5 %); one deposit takes 50 of them. With and without that day in the first table.
- **The days are the same.** Months apart; the trades within a minute of a blow on a listed coin apart (one fall of the whole market is one event); the largest day apart, with and without it. A result that lives on one day or one month is said so.
- **Controls in the same table:** under 4 % and 4 – 5 %. The row answers «does it pay elsewhere», not «is 5 better than 4» (that would need 2.1 – 2.5 $ a trade).
- **Costs before money:** the spread at the exit and the gap to the model of these coins are printed first, by volume band.
- **The bar of В-369** beside (i): win / loss ≥ 1.5 or wins ≥ 90 %, $ a trade, trades a day for one deposit.
- By volume of the day before: under 5, 5 – 20, 20 – 70, 70 – 850 M$ and more: a table, no choice of a threshold; his 70 – 850 M$ is one line of it. By age of the listing: the first day apart.
- The largest day of the market (10 October or what the table shows) apart: with and without it. A result that lives on one day is said so.
- Beside: wins, win / loss, worst loss, МПП / МПУ, drawdown, months, three best coins, without the ten best, trades at the same time (one deposit refuses the rest: how many).

## 4b. Second question: the stop that sells 0.25 s after the touch
On seen trades the critic found (`touch-reading.md` § 3, best of eight moments): the sale 0.25 s after the touch of −1 % instead of 0.1 s gives +141 / +194 $ (ladder) and +71 / +98 $ (blow entry, long / short), a smaller mean loss at the stop and every month up. The trades of group O are the first ones where nobody has looked. The trigger does not move and nothing is waited for: the stop always sells, 0.15 s later; it is not sitting through a loss (В-363) as long as the mean loss and its worst twentieth do not grow, and that is printed first.
- **MAIN 2:** all stop exits (`how` 4) of X3 on group O, any size of the blow, both sides: $ at touch + 250 ms minus $ at touch + 100 ms, the lot walked through the real book at both moments, band by 3-day blocks. Answers: above 0 → «позже на 0,15 с лучше и на новых монетах», a key for the engine (delay of the stop alone, the signal keeps its own); across 0 → «не видно»; below 0 → the finding was the choice of the moment.
- Printed without a label: 150, 350, 500, 1 000, 2 000 ms; the sides; `a-be4-w1000`; the same on group I (seen, a replicate); touches within 30 ms of the fill apart; the share where the price fell on in the 0.15 s, the mean and the worst of those; the lots whose signal or target would have left inside the 0.15 s (counted, kept at the stop's price).

## 5. What follows
(i) → the list is dropped for this entry: «5 % and more on any coin» goes to the site as trades to look at, and the next is the real delay and the queue in front of the limit. (iii) → the list is the edge; the question becomes what about a coin makes its blows come back. (ii) → the inside stays as it is.

## 6. Trials, speed, drop basis
6 cells × 4 grids, two main questions (the money of «5 % and more» on O; the later sale of the stop on O), each read once. Seen days, unseen trades. Engine: one cell on one grid 92 s (measured). Drop basis: LYNUSDT; coin-days without a tick file (counted); one deposit.
