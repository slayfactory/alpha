# TK-1125 critic: the live rule traded on Bybit's own book (`bybit-venue-draft.md` @ dcfffe062, H-511), 23.12.2026, before any R

**PASS with 10 texts; no R of a Bybit lot is read before texts 1 - 4 are in.** The question is worth its run. Three things decide: the November lots are not unseen (Binance made +0.00 R on the 31.75 of 68.5 that it also traded), a door at +0.25 stands in the middle of what can be expected, and Bybit's fills are thinner than Binance's at our price.

Scope vs owner words: «искать взлом рынка в другом месте» - this is the same rule at a second counter, not another hack; his «опять взлом системы за счет риска» is tested by row 2 alone, so row 2 is told first (text 5).
Speed first: every count under 10 s, parts side by side, at most 4 niced processes; no engine, no lock. The page's own cost: 46 coin-hours of books before the door, about 1.8 h of downloads for the other 49 days (66 min for November's 30).
Drop basis: 7 conditions, 1 checked as detector (holed minutes, 40 of 40 cut holes, earlier critic), 1 only label (the coarse step, a row), 5 reject (LYNUSDT, no crypto, 3 contracts missing at the vendor, the fill cap, the door). The draft has no such table: text 10.
False positive: n/a - no result yet; 47 % of November's fine lots lie in two 3-day blocks, 37 % on two coins.
False negative: the door stops the test in 50 % of the draws if Bybit truly pays +0.25 R, in 9 % if it pays Binance's +0.51 (model).

How counted: stored tables by small scripts; the prints around the lots by a standalone Rust counter (`/data/tk1125/critic-bybit/rs`, no part of `src/`, no result rests on it but this review). No R, $ result or exit price of a Bybit lot was computed or printed. "A grid" = sum of four grids / 4.

## 1. The question
**Sound as a venue question, and it claims no independence.** A yes says: on these seen days the same numbers also earned on Bybit's prints. It says nothing of new days.

| fine lots of November | a grid | Binance's R |
|---|---|---|
| Bybit's lots with a Binance lot, same coin, side and grid, within 60 s | 31.75 | **+0.005** [-0.39 .. +0.39] |
| the same within 1 s / 5 s / 5 min | 23.25 / 31.25 / 38.25 | +0.03 / +0.02 / +0.18 |
| Bybit's lots without a Binance lot | 36.75 | none |
| Binance's fine lots beside a fine Bybit lot | 22.25 | -0.01 |
| beside a Bybit lot of the coarse step | 10.0 | +1.10 |
| beside no Bybit lot | 52.5 | +0.84 |

- Binance's +0.645 R of November came from blows that Bybit's order did not fill. Likely reason (guess): filled on both = the blow went on; filled on one = a hole in one book. So the thesis lives in the 36.75 lots, not in the common ones.
- **Two exchanges on one deposit is the real test for the owner, but one 500 $ balance over two exchanges does not exist.** Margin on Binance cannot open a trade on Bybit. The forms that exist: 500 $ on each, or 250 $ on each.
- **The same bad minute:** 18.25 of Bybit's 68.5 fine lots are open together with a Binance fine lot, all 18.25 on the same coin and side; never more than two lots at once. The median order is 330 $, so two do not fit into 500 $.
- Binance's lots within 60 s of a Bybit fine lot: 24.5 a grid, +0.12 R, 56 % lost; the others +0.88 R. What Bybit's side of those pairs did: not counted, it needs R.

## 2. The door and the power
- 2.8 SE at 200 lots a grid, Binance's fine lots thinned by whole coins, 3-day blocks: **0.31 R** (0.23 .. 0.36). The draft's 0.3 is right. At 300 lots 0.25.
- Lots to expect: 217 by the pair hours of 5 % (59 244 / 18 718), 334 by Binance's lots (413 / 84.75).
- SE of a November of 65 lots: 0.19 (0.12 .. 0.29); Binance's own November 0.23.

| true R | door +0.25 passes | word yes: no door / door +0.25 / door 0 | mean of all days after a pass at +0.25 / at 0 |
|---|---|---|---|
| 0 | 10 % | 2.5 / 1.3 / 2.4 % | 0.11 / 0.05 |
| 0.25 | 50 % | 63 / 41 / 61 % | 0.30 / 0.26 |
| 0.35 | 70 % | 90 / 67 / 88 % | 0.38 / 0.36 |
| 0.51 | 91 % | 99.7 / 91 / 99 % | 0.52 / 0.51 |

(normal draws, SE 0.19 for November and 0.11 for all days.) The door makes no false yes. It bends the SIZE upward and throws away a third of the true yeses at +0.25. «A stop for want of money costs the word nothing» is true for a false yes, false for a missed one.
- **The door stands on the expectation itself.** Two forecasts from seen money: common lots at 0.00 and the rest at +0.51 give +0.27; Binance's R by the delay of the fill, put to Bybit's shares, gives +0.36 (+0.28 on November alone). +0.25 is a coin toss that saves 1.8 h of downloads.

## 3. The price and the fill
- **The side is right.** 3 686 516 joined prints of three held public days (AKE 13.11, ARIA 12.11, ESPORTS 01.11): the same side in Bybit's own file in every one, 0 the other way. Up moves are taker buys in 90 %, down moves taker sales in 90 % (92 / 91 % in the second before our order).
- **The draft's price is not PS-1513's.** It says "first print"; the page and `price.rs` take the WORSE of the last print before and the first after. On Binance's fine lots all agree: 0.519 worse of two, 0.517 first after, 0.546 through the book. On every contract the rule is generous: 0.285 against 0.254 through the book and 0.222 of our side's price.
- **The exit's first print is no price for our size:** it holds it in 7 % of the fine lots, its millisecond in 27 %, 10 ms 53 %, 100 ms 75 %, 1 s 98 %. Binance: 7 / 36 / 56 / 81 / 98 %. So the tape hides the depth on both, and on Binance the book happened to agree. For Bybit's book: not counted.
- **The entry.** The engine's cap (`fc=100`, the $ traded at our price or beyond within 1 s) is in the key string and works on Bybit's tape: it cuts 4.4 % of the fine lots and 3.6 % of the size. But within 4 ms of the fill less than our order traded beyond our price in **24 %** of the lots (Binance 6 %); capped there 16 % of the size goes (Binance 2 %).
- **RPI.** For a FILL a fair witness: such a maker stands behind ordinary orders at the same price (my knowledge, the search did not confirm it), and a print beyond our price would have met us first. For an EXIT not fair: Bybit matches those orders with non-algorithmic takers only ([RPI order](https://www.bybit.com/en/help-center/article/Retail-Price-Improvement-RPI-Order)), so our market order cannot have that price. AKE 13.11, 32 lots of four grids: no lot filled by RPI prints alone, 17 % of the $ beyond our price; 9 of 32 exits have an RPI print in their millisecond, none has only RPI.
- **The row «the lots without the rows of RPI orders» cannot be made:** the vendor's file has no such column (its 9 columns read). Of the public days we hold only AKE 13.11 has both lots and RPI rows.
- **Walk the book before the word, and before the door.** The fine lots of November need 46 coin-hours of books, all lots 179. The one hour we hold (IRYS, 1.5 M prints) is 35 MB, so at most about 1.6 GB. A walk after a yes would be a second price chosen after the first is known.

## 4. Bybit's own facts
- **Post-only:** cancelled if it would fill at once ([create order](https://bybit-exchange.github.io/docs/v5/order/create-order)). The engine has it (`bx=2`, judged by the last print, not by the book). «Not modelled: a refusal in the rush» is half wrong.
- **Price limits do not touch our entry.** The bound is a highest price for buys and a lowest for sells ([formula](https://bybit-exchange.github.io/docs/v5/account/set-price-limit)): max buy = min(Mark x (1+Y), max(Index, Mark x (1+X) + premium)), the sale mirrored. We buy below the market and sell above it. An extreme of a 5 % blow stands outside no bound.
- **They touch the EXIT.** After a fall our sale is on the bounded side. The stop's level lies over 5 % from the price before the blow in every fine lot, over 7.5 % in 42 %, over 10 % in 12 %, over 15 % in 5 %; the mark lags in a blow. X and Y by contract: not counted, `instruments-info` decides (the documents' example shows 0.15 / 0.3 for an "innovation" contract). A market order there is an IOC limit whose rest is cancelled; orders of the TP/SL kind are outside the bound ([futures rules](https://www.bybit.com/en/help-center/article/Derivatives-Trading-Rules)). On the tape every exit has a print of our side, by the engine's construction, so others could trade at that price.
- **Minimum order** 5 $ (the documents' example), closing orders free of it; ours are 138 - 385 $ planned. Four of 274 fine lots fall under 5 $ after the cap.
- **Size step:** 15.1 $ on BTWUSDT (5 % of an order), under 2 $ on the other fine contracts (common divisor of the traded sizes).

## 5. What is not blind
1. Binance's R of the common lots, § 1: 46 % of the lots, +0.00.
2. The delay of the fill: 16 % of Bybit's fine lots fill within 4 ms of the arrival, 45 % of Binance's. There those pay +0.82 R, the later ones +0.27.
3. The blind note prints the exits by kind: stops are 54 % of Bybit's November lots of every contract, 46 % of Binance's. This leans to less money. I did not open the kinds of the fine lots.
4. The rule's numbers were chosen on these days.
- **The row that invites a choice: «before and after 12 November».** 52 of the 68.5 fine lots lie after it, it is the only period that goes on, and it will be the tempting headline if the word fails. Next to it the kinds. Together rows 3 - 5 are over ten cuts.
- **The count is 68.5, not 65.5.** The stage's step rule takes the ENTRY price: `both` 52.5, `near` 14, `own` 2. 65.5 is the verifier's count, on the price before the blow; four contracts differ by one lot a grid each.

## 6. The texts
1. **Known, count.** Replace «fine step 65.5 (`both` 50.5, `near` 13, `own` 2)» -> "fine step 68.5 (`both` 52.5, `near` 14, `own` 2), the step of the day before over the ENTRY price as in the blind stage".
2. **Known, add:** "Not unseen: 31.75 of the 68.5 have a Binance lot of the same coin, side and grid within 60 s, and Binance made +0.00 R on them [-0.39 .. +0.39]. 16 % of Bybit's lots fill within 4 ms of the arrival, 45 % on Binance; there those carry 71 % of the R. Stops are 54 % of all lots against 46 %. Expected from this: +0.27 to +0.36 R (model), not +0.51."
3. **Price.** Replace «our own side's first print, as «Price» of PS-1513 (`bybit price`, tested on made-up prints, not run on a stored lot)» -> "the whole size through Bybit's book at the exit's arrival, our side, from the vendor's order-book files. The books of November's fine lots (46 coin-hours) are fetched and walked before any R is read. The walk is first shown right on a book replayed by hand, no money printed. A lot without a book takes PS-1513's print price less the mean gap of the worst quarter, counted; over 5 % such lots: stop. Row: PS-1513's rule as coded (the worse of our side's last print within 1 s before the arrival and the first after it)."
4. **Stage 1.** Replace the paragraph -> "The mean R a lot of the fine step, by the book. At zero and more October and 1 - 18 December are fetched, walked and run. Under zero: stopped, written «November on Bybit under zero, N lots, no word»; that is no «no». The door makes no false yes; it loses 2 of 100 true yeses at +0.25 R (a door at +0.25 would lose 22) and lifts the mean of all days by 0.01 - 0.05 R. So the mean of the 49 other days alone stands beside the word."
5. **Row 2.** Replace -> "2. **What Bybit adds to Binance, told to the owner first.** Money does not cross between exchanges inside a blow, so: (a) 500 $ on each, in % of 1 000 $; (b) 250 $ on each, 2.5 $ at the stop, in % of 500 $; beside Binance alone. $, %, drawdown, Sharpe, worst day, and all at Binance's drawdown (his «опять взлом системы за счет риска»). Bybit's lots apart: with a Binance lot of the same coin and side within 60 s, and without one. For the pairs: how often both lose."
6. **Row 3.** Replace «The lots without the rows of RPI orders.» -> "RPI rows cannot be told apart in the vendor's file; AKEUSDT 13 November alone, from the held public file." Add: "None of these cuts becomes the headline. If the word is not a yes and the days after 12 November look better, that is a question for days after 18 December with a page of its own."
7. **Row 4, add:** "and the size cut to the $ traded beyond our price within 4 ms of the fill (24 % of the lots, 16 % of the size; Binance 6 and 2 %)."
8. **Not modelled.** Replace the section -> "The queue; the refusal is judged by the last print, not by the book; Bybit's own lateness in a rush. Bybit's price limit on the exit: a market order after a blow may be cut at the lowest sale (highest purchase) allowed around the mark; X and Y by contract are not known here. The stop is assumed to be of the TP/SL kind, which the limit does not bind; the MACD exit is a market order and is bound. The entry is on the free side of the limit. The size step (15 $ on BTWUSDT). Up to 12 November a server 4 ms from Bybit stood in Singapore, after it in Tokyo."
9. **Stage 2.** Replace «Expected about 200 lots a grid, 2.8 SE about 0.3 R (model: SD 1.6 R, no blocks)» -> "Expected 220 - 330 lots a grid; 2.8 SE 0.31 R at 200 lots, 0.25 at 300 (model: Binance's fine lots, whole coins, 3-day blocks). A true +0.25 R is seen in 61 %, a true +0.35 in 88 %." Replace «the rule earns on Bybit's book too» -> "the rule earned on Bybit's book too, on the same seen days".
10. **Add «Drop basis»:** LYNUSDT and no crypto (his, В-356, В-175; the names; checked by eye); coarse step (his idea, border ours: step of the day before under 0.01 % of the entry price; a row, 176.25 lots a grid); FUNUSDT, PUMPUSDT, ZKJUSDT (not at the vendor); fill cap (ours, `fc=100`: 4.4 % of the fine lots cut, 3.6 % of the size); holed minutes (label, lots stay); the door (ours; removes the test, not a lot).

## Development
- What part may work: the 36.75 fine lots a month that only Bybit fills. They are the only new trades; the row in text 5 shows them.
- The other way round on Binance: lots beside no Bybit lot +0.84 R, beside a fine Bybit lot -0.01. Known only after both fill, found by this look: a question for a page of its own (does Bybit going through its own extreme mean «get out» on Binance?).
- Contracts fine on Binance and coarse on Bybit: 10 lots a grid, Binance +1.10 R. Print the step class of Binance beside Bybit's; the coarse step stays alive as a row.
- If row 2 adds nothing: one order a blow, on the exchange with the deeper book before it, instead of two.

## Not checked
Bybit's order books (the one stored hour was read by its column names only); whether the Binance book walker reads Bybit's update numbers; X, Y and minimum sizes by contract; October and December on Bybit; the queue. The word "no R opened" covers this review; the engine's `fills.tsv` holds a money column that I did not read.
