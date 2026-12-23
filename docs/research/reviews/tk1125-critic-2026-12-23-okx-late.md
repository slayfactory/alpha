# TK-1125 critic: H-515, OKX's old price 60 ms after Binance (`okx-late-draft.md` @ 6073226ad), 23.12.2026

**FIX, 9 texts. The page does not die by its own first question: of the gap at the fill OKX closes 80 % within 1 s and Binance gives back -4 % (it goes on); after 5 s it is 52 % to 39 %, near an even split. OKX is beside Binance on the days read, small coins too. What the page does not have: a size (the fills seen are 8 $ at the median, 5 of 130 show 500 $), and OKX's own price band, which our limit passes in 141 of 188 triggers. Both can be counted before any money.**

Scope vs owner words: «не там где не можем доказать» - the distance is shown (section 1), the size and the accepted order are not (sections 3, 4); «нужно учитывать задержки фидов на гео» - 60 ms covers 122 of 128 triggers, the rest needs text 3.
Speed first: four October days (2, 10, 18, 26, fixed before the count), 146 OKX hours, 73 s on one core; distance 12 s and 24 s; feeds and candles under 100 s each. No engine, no lock.
Drop basis: 11 conditions, 5 checked as detectors (the gap: 156 of 188 stand at + 1 ms; no standing difference: 0 of 200; the 5 ms window: keeps 26 of 130 fills; 60 ms: covers 122 of 128; the limit against the band: 141 of 188 beyond), 3 only label or count, 2 reject (his names; no file or size); table in text 9.
False positive: n/a - no money was read. In the counts one coin on one day (BTWUSDT, 26 October) holds 63 of 130 fills.
False negative: n/a - no variants compared by money.

No $ and no R of the trade was counted or printed. 1 November - 18 December was not opened.

## 1. Is OKX beside Binance
A jump on one exchange after 50 quiet ms on both; the first ms at which the other has gone half of it the same way. Hour 14 UTC of the four days.

| answers within 100 ms | jumps | answered | at 0 / 1 / 2 / 3 ms | 25 - 40 ms |
|---|---|---|---|---|
| OKX after Binance, 8 small coins (10 bp) | 7 177 | 2 682 | 210 / 1 334 / 479 / 98 | 78 |
| Binance after OKX, same | 4 640 | 1 052 | 171 / 120 / 89 / 66 | 96 |
| control, Bybit after Binance (then 33 ms away) | 7 377 | 2 293 | 9 / 3 / 7 / 9 | 1 528 |
| control, Binance after Bybit | 4 464 | 801 | 9 / 6 / 6 / 6 | 277 |
| OKX after Binance, ETH SOL DOGE (3 bp) | 170 | 56 | 5 / 4 / 21 / 13 | 0 |
| Binance after OKX, same | 117 | 42 | 5 / 5 / 1 / 2 | 3 |

- **One common mover does not make it.** The same movers stood over Bybit in the same hours and Bybit shows its 33 ms, with next to nothing at 0 - 3. A far OKX would show a second hill at its true distance; there is none. A clock error moves one way up and the other down by the same count; both peaks stand at 0 - 1, so the way is about 1 ms whatever the clocks say.
- The page's own proof is weaker than it reads: `dist.py` looks for the best lag on each side of zero apart, so one hill at + 1 gives «0» for the way back by itself. The table above replaces it. Small coins, the ones traded, had not been looked at.
- Shown for four October days at one hour. The other days rest on the page's nine days of large coins.

**60 ms.** The vendor's recorder at 128 of the trigger prints, later than its own calm (124 ms): median 0.3 ms, 75 % 3.7, 90 % 7.5, 95 % 25, 99 % 229; over 55 ms at 6, over 100 ms at 5. So 60 is hard for nine triggers of ten and still too kind for one of twenty. In 156 of 188 triggers the gap was there with OKX known 1 ms old, so waiting until + 40 to look costs few triggers. How late OKX's own feed runs in the burst was not measured.

## 2. Who goes to whom
Trigger as on the page, OKX known 20 ms before the arrival, order at + 60 ms. 548 crypto contracts of our list, 264 on OKX with a size. 200 bursts, **188 triggers on 26 contracts** (23 / 40 / 13 / 112 by day). **130 fills**: 26 within 5 ms, 104 by the next taker within 1 s; 51 worse than the limit, 7 without a taker. Mean gap at the fill 1.00 %, median 0.73 %; nothing left in 10, under 0.1 % in 20. Between the trigger and the fill Binance had already given back 18 % of the gap.

| fills | n | + 1 s: OKX / Binance / left | made half, OKX / Binance | + 5 s: OKX / Binance / left | made half |
|---|---|---|---|---|---|
| all | 130 | 80 / -4 / 25 % | 77 / 35 of 120 | 52 / 39 / 10 % | 63 / 55 |
| without BTWUSDT | 67 | 115 / -28 / 13 | 44 / 19 of 60 | 71 / 26 / 4 | 33 / 27 |
| within 5 ms | 26 | 41 / 9 / 50 | 9 / 8 of 20 | 44 / 38 / 18 | 8 / 11 |
| 100 $ and more printed | 25 | 52 / -11 / 59 | 10 / 5 of 20 | 6 / 67 / 27 | 10 / 9 |
| at a price inside OKX's band (section 3) | 64 | 74 / -4 / 30 | 34 / 15 of 56 | 32 / 58 / 10 | 23 / 30 |
| beyond the band | 66 | 86 / -5 / 19 | 43 / 20 of 64 | 72 / 19 / 9 | 40 / 25 |

- By middle prices instead of last prints the first row is 77 / -1 and 52 / 39: it is not made by the spread.
- By coin-days, one vote each: OKX does more in 20 of 29 at + 1 s, in 15 of 29 at + 5 s.
- The page's exits: OKX reached Binance 83, Binance back at our entry 45, as far against us 2. Time in the trade 289 ms at the median, 1.1 s at 90 %. The trade lives in the first second, where OKX does the closing; the 5 s row says that what is not closed by then goes back.
- **The word of the brief: Binance does not do most of it.** The two rows nearest to a real order (100 $ printed; inside the band) lean to Binance at + 5 s: 67 % and 58 %, on 25 and 64 fills. They were cut after seeing the counts, so they are a reason for a gate over all October (text 7), not for a drop.
- 42 of the 130 trades meet their exit within 60 ms of the fill, before any exit order could land. The exit price is then the one 60 ms later, not the one that called it.

## 3. What is a fact about OKX and what is not
| | status |
|---|---|
| Taker 0.05 %, maker 0.02 % at the first level | fact by OKX's learn page; the live fee table was not readable by contract |
| Contract size, smallest lot | fact by the public list: smallest order 0.28 $ median, 13 $ at most; no obstacle |
| Listed on the days | 264 of 548 today; 7 of 1 056 contract-days fell before OKX's listing; **delisted since October = missing from today's list, not countable from it** |
| Size of these contracts | 231 of 264 trade under 20 M$ a day, median 0.95 M$ |
| Spread, calm, 77 contracts today | 7.5 bp median, 14 at 90 %; 500 $ costs 7.6 bp over the middle, 13 at 90 %. In a burst: not known |
| **Price band** | fact by the help page: a buy above the highest limit is refused, or moved to the limit with `pxAmendType` = 1. Built on the index, the average premium of the last minutes and Y; Y today 2 % on 152 contracts, 1.5 % on 73, 0.5 - 4 % on the rest. «Not completely disclosed», may change without notice; its values in October are not public |
| RPI quotes | all 264 have an RPI level; by API only with `rpiTakerAccess`, for those admitted, with a speed bump. Whether the vendor marks RPI prints: not checked |
| 500 $ on an account | allowed by lot and position tier; **whether the owner has, or may have, an OKX account for swaps by API is not known: one question to him before any code** |

**The band against our limit.** The limit is 2.2 % from the price of 1 s earlier at the median, 3.9 % at 90 %. Taken from that price (a stand-in: the index is not held by the ms), it is beyond today's Y in 141 of 188 triggers, and so is the fill's own price in 67 of 130 (66 in the table above, cut from rounded values). The fills printed all the same, so the true band is wider at times or had moved: the stand-in is an upper bound of the refusals, not their count.
**Is the band the cause of OKX's slowness?** Not supported. OKX's one-minute extreme lay under half of Y from the index extreme in 85 of 113 trigger minutes, near the band (0.8 - 1.05 Y) in 3, over it in 13 (at least 9 of them BTWUSDT in its fall). A minute does not see 60 ms, so this is weak evidence, no proof.

**The size.** The $ of the print that filled us: 8 $ at the median, 57 at 75 %, 279 at 90 %; 100 $ and more in 25 fills, 500 $ in 5. For the 104 «next taker» fills this is one lot of his, a lower bound of what stood. The page's 500 $ is therefore not shown and not refuted; only OKX's book at the arrival tells.

## 4. What does not carry over from PS-1522
- **The 5 ms window.** At + 60 ms the burst is over: it gives 26 of 130 fills, the 1 s rule gives the rest. Two rules for one thing; one is enough (text 4).
- **A quote read from a print up to 1 s later** was a side case at 5 ms and is four fifths of the fills here. The price may have come to our limit after the arrival. The wait must be a row, the book at the arrival the check.
- **The limit is 60 ms old** when it lands; Binance has given back 18 % by then. That is right for the order (it was sent at the trigger) and must stay so in the code: no look at Binance between + 0 and the arrival.
- **The exits' ways**: 6 ms in PS-1522's count of exits «0.3 % behind again» becomes 60.
- **Amendment 1** (lateness by trigger) was dropped here; it is needed for the tail over 55 ms.

## 5. Look-ahead, and a false yes
No look-ahead in the trigger, the reference, the standing difference (all end before the trigger) or in OKX's price at + 40. Three places can bring one in: the next-taker fill (above), today's contract list, today's Y put on October. A yes would be false by: orders OKX would have refused; prints that were RPI; the book thinner than 500 $; one coin on one day; followers of the same burst paying for the way back.

## The nine texts
**1. «What can kill it, and is not known», the whole paragraph ->** «**What can kill it.** Binance's extreme may be Binance's own hole. Counted without money on four October days (critic, 188 triggers, 130 fills): 1 s after the fill OKX has closed 80 % of the gap and Binance -4 %, after 5 s 52 % and 39 %; by coin-days OKX does more in 20 of 29 and in 15 of 29. One coin, BTWUSDT on 26 October, is 63 of the 130. In the 64 fills inside OKX's price band Binance does 58 % after 5 s. Not dead, not safe: step 1 counts it over all October.»

**2. «Why OKX and no other», the first sentence ->** «Beside Binance, shown both ways by exchange times. Large coins on nine days from 2 October to 18 December; eight small coins on 2, 10, 18, 26 October: OKX answers Binance's jump at 1 - 2 ms in 1 813 of 2 682 answers, Binance answers OKX's at 0 - 1 ms in 291 of 1 052; Bybit, then 33 ms away, shows its 33 ms in the same hours, so a common mover does not make it. Bitget 1 - 2 and 0; Bybit 0 - 1 since 13 November.»

**3. «The trade», point 1, last sentence «Nothing is measured per trigger.» ->** «At 128 October triggers the vendor's recorder was later than its calm by 7.5 ms at 90 % and 25 at 95 %, by more than 55 ms at 6. Where the trigger print's own lateness, measured as in PS-1522's amendment 1, is over 55 ms, the order arrives at 5 ms + that lateness; everywhere else at 60. Between the trigger and the arrival nothing new about Binance is used. OKX's own lateness is taken as 20 ms and was not measured.»

**4. «The trade», new point 5:** «**The fill and the exits at 60 ms.** One rule in place of the 5 ms window: the first taker of our side on OKX strictly after the ms of arrival, within 1 s. At the limit or better = filled at his price; worse or none = no trade, counted. All in the result; a row by the wait (under 5 ms, 5 - 100, over 100). An exit is priced at the first print of those who leave at 60 ms or more after the print that called it; the ones 0.3 % behind again at that moment are counted.»

**5. «The trade», new point 6; and «; OKX's price limit on orders far from its mark» is struck from «Not modelled»:** «**OKX's price band.** An order beyond it is refused. The limit is the nearer of two: Binance's price less 0.5 %, and OKX's last price 1 s before the trigger moved by the contract's `floatPxLmtPct` (today's value; October's is not public; the index by the ms is not held). This is the cell of the page. The same trade without the band is a row and gives no word: we cannot prove OKX would have taken the order.»

**6. «The trade», points 3 and 4 ->** «3. **Fees: 0.05 % in and out**, the first level by OKX's learn page, not checked by contract. 4. **Contracts:** USDT swaps on both exchanges on that day, size and smallest lot by OKX's list of today (264 of our 548; smallest order 13 $ at most); those OKX has delisted since October are missing and are counted from the vendor's list of names. The price scale and the standing difference as in H-513; no size known = out, counted. Before any code one question to the owner: does he have an OKX account that may trade swaps by API.»

**7. «In this order», step 1 ->** «1. **October, blind:** triggers, contracts, fills, the wait, the sd of the net % with its mean hidden, the floor 87 x sd². **The size:** OKX's book at the last state before the arrival, $ at our limit or better, first on the fills of 2, 10, 18, 26 October. The deposit of the trade is 500 $ only if the median is 500 $ or more; else it is the median, written before step 2; under 100 $ (ours) the page stops: «no size». **Who went to whom,** in the cell of the page: the shares of OKX and Binance at + 1 s and + 5 s, by the sum and by coin-days. If at + 1 s Binance's share is the larger one by either, the page stops: «Binance came back». The + 5 s share is written beside it.»

**8. «In this order», added to steps 2 and 3:** «Step 2 is also read without the largest coin-day (on the critic's four days one was 63 of 130 fills): under zero without it = stopped, «one coin's day». Step 3 says «the old price pays» only if the sum without the largest coin-day is above zero too; else «not told apart».»

**9. «Not modelled» gets the line below, and «Drop basis» becomes the table:** «**What would make a yes false:** orders OKX would have refused; RPI prints, which an API order cannot take without being admitted (if the vendor does not mark them: a row with every lot cut to 65 %, Bybit's share); a book thinner than the size; one coin on one day; the followers of the same burst.»

| condition | whose | formula | checked as a detector | removes |
|---|---|---|---|---|
| LYNUSDT, no crypto | his (В-356, В-175) | by name | not needed | rejects, counted |
| not on OKX that day, no file, no size | data | OKX's list, the vendor's files | - | rejects; 284 of 548 contracts, 7 of 1 056 contract-days |
| before 1 October | ours | days | - | not read |
| the move | ours | 2.5 % from the last print at least 1 s earlier | not checked | defines the trigger |
| the gap | ours | 0.5 % as in PS-1522, OKX known at + 40 ms | critic: 156 of 188 stand already at + 1 ms | defines the trigger |
| no standing difference | data | as in PS-1522 | critic: 0 of 200 bursts | counted |
| 60 ms | ours | text 3 | critic: covers 122 of 128 triggers | rows 5 / 20 / 40 / 100 / 150 |
| the limit and the band | ours / OKX's | text 5 | critic: 141 of 188 beyond by the stand-in | unfilled, counted with what followed; the row without the band |
| the fill within 1 s | ours | text 4 | critic: 5 ms alone keeps 26 of 130 | row by the wait |
| one order a coin and side; one deposit | ours / his (В-364) | first come | - | missed ones counted |
| under 100 $ printed | ours | size of the lot | critic: 105 of 130 fills | label only: in the result, a row apart |

## Not checked
The index by the ms and the band of October; OKX's book at the arrival; RPI marks in the vendor's file (the sample on srv is empty); OKX's feed lateness; hours other than 14 UTC for the distance; coins on Binance and OKX but not on Bybit (the universe was taken from Bybit's list); 27 October days. The candle check is a glue script on public data and carries no word.

## Development
- The cheapest next step is the book at 130 arrivals: it answers size and quote at once and costs no money count.
- If October passes the gate, the split to look at next is by size of the gap left at the arrival: 10 fills had none, and a fill rule by gap costs nothing to an IOC limit.
- If the band turns out to refuse the best ones, the other side of the same fact is a trade: a price that may not go further at once is a price that goes there later. Needs OKX's index by the ms.

Material: srv `/data/tk1125/critic-okx/` (`tk1125-crokx-days.txt`, `-dist.txt`, `-dist2.txt`, `-feed.txt`, `triggers.tsv`, code in `crl/`, `idx.py`). OKX's pages read 23.12.2026: price limits https://www.okx.com/en-gb/help/iii-price-limit-rules , fees https://www.okx.com/en-us/learn/what-is-okx-perpetual-futures , RPI https://www.okx.com/help/okx-retail-price-improvement-program-rpi .
