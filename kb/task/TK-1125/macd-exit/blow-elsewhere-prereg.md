# TK-1125: the blow entry on the rest of the market — protocol

**DRAFT, not registered (no PS number yet): no money of these trades is read before the critic and the registration.** Written 22.12.2026. H-486 development 1, the bar of В-369.

Owner: «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «Почему именно 4% за одну секунду?» · «в общем то можно срезать дохуищу бессмысленных сделок поставив от 70 лямов дейли вольюм».

## 1. Question and object
The entry against the blow (X3: a limit at the extreme of a 4 % move in 1 s, sent on a 2 % bounce, stop at a quarter of the blow, size by 1 % risk, exit rule P 12/104/42) was run only in the engine's windows: a coin that had wicks in the last day and stands high in the hour's range. Outside them there are 2.7 times as many fills (1 078 a grid against 397; counts: `../blow-elsewhere.md`). The same days, but **trades nobody has looked at with this entry**. (The fast order of the bank, 50 ms after the blow, was: not armed coins of rank 1 – 25 about zero, the others +1 853 $ [21..3 735] almost all in October. Another order; it is known and said here.)

**Thesis.** If the money is in the size of the move, it does not need the list: outside, blows of 5 % and more pay as they do inside. If it is in the list (coins whose moves come back), it stays there and outside is zero or below.

## 2. Cells
Context: short windows around every blow of 2.5 % and more of every contract of the crypto list, selector off (`../blow-elsewhere.md`). Gate, passed: inside the old windows 397 fills of 397 are the old ones, entry and exit, time and price. One price step a coin and day, in the short and in the old windows alike (before, each window estimated its own: 247 of 1 588 stored lots change their price a little, the centre by about +10 $ in the model); so the inside group is read from this run, not from the stored one. Four grids. LYNUSDT out.
- `q-be4-w1000` = X3 — the only cell the two main questions read.
- `a-be4-w1000` (stop 1.5 %, 0.05 s): the same trades with the other stop the shorts have shown.
- `q-be3-w1000-bb2`, `q-be4-w250`, `q-be4-w2000`, `q-be5-w1000-bb2`: does the map have the same shape outside?

**The rule read.** A filter on X3's stored orders: the largest move within one second over the prints up to and including the bounce print is 5 % or more. An order under it is not sent and the blow is dropped for its minute. A blow whose order was passed by the price in flight counts with its last bounce print; the number of such blows is printed. `q-be5-w1000-bb2` beside it.

**Groups.** O = outside: every fill the engine's list did not have (no window, or a window not armed at that second). A bot knows this at the moment of the blow, and nobody has looked at these trades with this entry. I = inside, seen, the reference. Two cuts of O, each with its own account: N = coins that were in no old window from 1 Oct to 18 Dec (known only after 18 Dec: a look ahead, so a cut and not the question), H = coins of the list in their other hours. The coin list is that of 19 November: contracts first listed after 13 November are not in O. The old windows are what the engine's live selector would open (wicks of the hours before, rank of the hour); where this is shown is named in `../blow-elsewhere.md`.

## 3. Price, in this order
0. **The model price first.** The book only takes away. When the sum of MAIN 1 in the model minus 0.17 $ a trade is not above 0, the answer is (iii) and no book is fetched for MAIN 1. This stop works on the minus side only.
1. **The entry, before any $** — by volume band, from the same hour's book and the tape: (a) $ resting at our price and better when the order comes to stand; (b) $ traded at our price and beyond in the second after the fill; (c) the share of fills where (b) is under (a) plus our lot: fills nobody can count on; (d) the exit lot over the $ within 0.5 % of the best price; (e) price step over price. MAIN 1 is printed with (c) out too; if the sign turns, answer (i) is not given.
2. **The exit.** Outside the list there are no stored books and the coins are thinner: the gap of the list (0.17 $) is not carried over. The books of the exit hours are fetched, walked and thrown away (about 730 coin-hours, 18 GB, never on the disk together), the lot's real size through the book. A trade without a book: the model minus the worst quarter of the gaps of its volume band; the sum is printed with these trades and without. More than 15 % unknown in a volume band → that band is «не посчитано».

## 4. Reading
Sum of four grids / 4, one 500 $ deposit, 3-day blocks, 4 000 draws.
- **Account.** One deposit = the first order sent takes the 500 $ until it is cancelled or its lot is closed (about 480 trades a grid). Beside it: the first fill takes it (512), and the number of orders that stand together (up to 40).
- **MAIN 1, one number: mean $ a trade at the real price of the rule on O, both sides together, band by 3-day blocks; R beside it.** Inside: +363 $ [125..646] on 226 trades, 1.61 $ a trade, R 0.33; two thirds of it in October.
- **Three answers:** (i) the band above 0, **and** the sum above 0 without 4 December, without the best month, and on coins of 5 M$ a day and more → «перенеслось на другие монеты в те же недели»; if one of the three fails → «плюс держится на <что>», no more. (ii) across 0 → «не видно»; «слабее, чем на списке» only when the band of outside minus inside lies below 0. (iii) the band below 0, or the sum not above 0 → «не перенеслось», and the 5 % line goes back to a direction.
- **Power, known before** (grid 0, gate with one step a coin and day, no money read; counted by verifier and critic). Fills outside 1 078 (N 371 on 134 coins, H 707 on 115). With 5 % and more 623 (219 / 404): 512 by the first fill, about 480 by the first order; at the bounce print 1 – 2 % fewer. Months 33 / 27 / 40 %, sides equal. 7.85 $ a trade between blows, 2.8 SE 0.95 – 1.15 $: the inside effect is seen in 94 – 99 % of cases, half of it in about half. So «не видно» is the likely answer to a real but weaker edge.
- **One event:** 4 December 22:46 – 23:10 GMT, 75 coins in one minute, 233 fills of the day's 253. In the first table with and without that day.
- **The days are the same.** Months apart; the trades within a minute of a blow on a listed coin apart (one fall of the whole market is one event). A result that lives on one day or one month is said so.
- **Controls in the same table:** under 4 % and 4 – 5 %. The row answers «does it pay elsewhere», not «is 5 better than 4» (that would need 2.1 – 2.5 $ a trade).
- **Costs before money:** the spread at the exit and the gap to the model of these coins are printed first, by volume band.
- **The bar of В-369** beside (i): win / loss ≥ 1.5 or wins ≥ 90 %, $ a trade, trades a day for one deposit.
- **Cuts, in this order:** 70 M$ a day and more with its band (the owner's line, 168 trades, 2.8 SE 1.75 $), then under 5 / 5 – 20 / 20 – 70 M$, then N and H, the sides, the months; the first day of a listing apart. H against I is the paired test of the list: the same 115 coins in other hours.
- Beside: wins, win / loss, worst loss, МПП / МПУ, drawdown, months, three best coins, without the ten best, trades at the same time (one deposit refuses the rest: how many).

## 4b. Second question: the stop that sells 0.25 s after the touch
On seen trades the critic found (`touch-reading.md` § 3, best of eight moments): the sale 0.25 s after the touch of −1 % instead of 0.1 s gives +141 / +194 $ (ladder) and +71 / +98 $ (blow entry, long / short), a smaller mean loss at the stop and every month up. The trades of group O are the first ones where nobody has looked. The trigger does not move and nothing is waited for: the stop always sells, 0.15 s later; it is not sitting through a loss (В-363) as long as the mean loss and its worst twentieth do not grow, and that is printed first.
- **MAIN 2:** all stop exits (`how` 4) of X3 on O, any size of the blow, no deposit (about 550 a grid), both sides. Difference: the lot through the book 150 ms after the engine's stop exit minus the book at that exit. Pairs that read the same book row are zero by construction: counted, and the band is given without them too. Expected from X3's own seen stops: +0.42 $ a stop, +82 $ a grid [44..123]; 2.8 SE outside about 0.18 $. Answers: above 0 → «позже на 0,15 с лучше и на новых монетах», a key for the engine (delay of the stop alone, the signal keeps its own; built: `sl`, `t3/tk1125-stop-level`), but no key when the mean loss at the stop grows; across 0 → «не видно»; below 0 → the finding was the choice of the moment.
- Printed without a label: 150, 350, 500, 1 000, 2 000 ms; the sides; `a-be4-w1000`; the same on group I (seen, a replicate); touches within 30 ms of the fill apart; the share where the price fell on in the 0.15 s, the mean, the worst twentieth and the worst of those; the lots whose signal or target would have left inside the 0.15 s (counted, kept at the stop's price).

## 5. What follows
(i) → the list is dropped for this entry: «5 % and more on any coin» goes to the site as trades to look at, and the next is the real delay and the queue in front of the limit. (iii) → the list is the edge; the question becomes what about a coin makes its blows come back. (ii) → the inside stays as it is.

## 6. Trials, speed, drop basis
6 cells × 4 grids, two main questions ($ a trade of «5 % and more» on O; the later sale of the stop on O), each read once. Seen days, unseen trades. Engine: one cell on one grid 63 – 92 s (measured). Critic: `docs/research/reviews/tk1125-critic-2026-12-22-blow-elsewhere-prereg.md`, FIX, its 10 edits are in. Drop basis: LYNUSDT; coin-days without a tick file (counted); one deposit.
