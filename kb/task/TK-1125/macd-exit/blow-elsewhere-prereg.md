# TK-1125: the blow entry on the rest of the market — protocol (draft before the critic)

Written 22.12.2026 before any money of these trades was read. H-486 development 1, the bar of В-369.

Owner: «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «Почему именно 4% за одну секунду?» · «в общем то можно срезать дохуищу бессмысленных сделок поставив от 70 лямов дейли вольюм».

## 1. Question and object
The entry against the blow (X3: a limit at the extreme of a 4 % move in 1 s, sent on a 2 % bounce, stop at a quarter of the blow, size by 1 % risk, exit rule P 12/104/42) was run only in the engine's windows: a coin that had wicks in the last day and stands high in the hour's range. Outside them there are about 2.5 times as many blows (list and counts: `../blow-elsewhere.md`). The same days, but **trades nobody has looked at with this entry**. (The fast order of the bank, 50 ms after the blow, was: not armed coins of rank 1 – 25 about zero, the others +1 853 $ [21..3 735] almost all in October. Another order; it is known and said here.)

**Thesis.** If the money is in the size and speed of the move, it does not need the list: outside, blows of 5 % and more pay as they do inside. If it is in the list (coins whose moves come back), it stays there and outside is zero or below.

## 2. Cells
Context: short windows around every blow of 2.5 % and more of every contract of the crypto list, selector off (`../blow-elsewhere.md`; its gate: inside the old windows the fills of the centre are the old ones, 0 unexplained). Four grids. LYNUSDT out.
- `q-be4-w1000` = X3 — the only cell the two main questions read.
- `a-be4-w1000` (stop 1.5 %, 0.05 s): the same trades with the other stop the shorts have shown.
- `q-be3-w1000-bb2`, `q-be4-w250`, `q-be4-w2000`, `q-be5-w1000-bb2`: does the map have the same shape outside?

**Outside** = the fill is not in an old window with the coin armed and ranked at the blow. Trades inside are printed as the reference, never added.

## 3. Price
Outside the list there are no stored books, and these coins are thinner: the gap of the list (0.17 $ a trade) must not be carried over. The books of the exit hours of the main trades are fetched, walked and thrown away (no room on the disk: a flag of `book walk`), 500 $ or the lot's real size through the book. A trade without a book keeps the model price minus the mean gap of its volume band; the share is printed; above 15 % unknown → the side is «не посчитано».

## 4. Reading
Sum of four grids / 4, one 500 $ deposit, 3-day blocks, 4 000 draws, longs and shorts apart.
- **MAIN 1, shorts: the outside trades of X3 whose largest move in one second was 5 % or more when the order was sent.** Inside: +222 [66..415] on 116 trades, R 0.38.
- **MAIN 2, longs: the same.** Inside: +141 [20..273] on 110 trades, R 0.27.
- The answer for a side: (i) band of R above 0 → «платит и вне списка: деньги в ударе, не в списке»; (ii) across 0 → «не видно», with the R that could have been seen; (iii) below 0 → «вне списка теряет: деньги в выборе монет»; the difference outside − inside with its band beside it, because (ii) and a visible difference are different things.
- **The bar of В-369** beside every (i): win / loss ≥ 1.5 or wins ≥ 90 %; $ a trade; how many trades a day for one deposit.
- 4 – 5 % and 2.5 – 4 % outside as rings, without a label.
- By volume of the day before: under 5, 5 – 20, 20 – 70, 70 – 850 M$ and more: a table, no choice of a threshold; his 70 – 850 M$ is one line of it. By age of the listing: the first day apart.
- The largest day of the market (10 October or what the table shows) apart: with and without it. A result that lives on one day is said so.
- Beside: wins, win / loss, worst loss, МПП / МПУ, drawdown, months, three best coins, without the ten best, trades at the same time (one deposit refuses the rest: how many).

## 5. What follows
(i) on a side → the list is dropped for that side: X3 «5 % and more on any coin» goes to the site as trades to look at, and the next is the real delay. (iii) → the list is the edge; the question becomes what about a coin makes its blows come back. (ii) → the inside stays as it is.

## 6. Trials, speed, drop basis
6 cells × 4 grids, two main questions. Seen days, unseen trades. Engine: about a minute a grid (estimate from the gate run, see `../blow-elsewhere.md`). Drop basis: LYNUSDT; coin-days without a tick file (counted); one deposit.
