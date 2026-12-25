# TK-1125 verifier: two contracts of one coin (H-564), `t3/tk1125-usdc-pair` @ ec4b86ce5, 25.12.2026

**RETURN, texts and one table. The count is right to the row, and the word «not hit» stands. But the 4 ms window is almost always a blank, the ceiling is 87 of 208 and not 46, and the exit side of the good fills starts at - 50, not at - 12: the first two columns are the book from before the sweep.**

Scope vs owner words: «поверхностные выводы ложно положителные ложноотрицательные не нужны» - both errors are named with a count below: «5 of 208» read as a measurement (false calm), - 11.7 read as the exit after a fill (false plus). «брат у нас конвенция скорости. все долэно быть на раст …» - the count and the word are Rust; the one Python file only downloads.
Speed first: my order machine 200 s on 2 threads (the box was shared), the books of 384 coin-hours 45 s, the gaps of 3 066 coin-days beside them; all sums from the rows in seconds. No engine run.

Own code, nothing of the project's crates: srv `/data/tk1125/vq-up/` (`src/machine.rs`, `books.rs`, `gaps.rs`, `*.awk`, rows `x.tsv`, `f.tsv`, `b.tsv`, `g.tsv`). 24 hours of books were fetched for the control, read and removed. "bps" = hundredths of a percent, our way positive.

## 1. The hit, by my own reader

- The episodes come back exactly: D 1 %: 269 / 61 / 208, 232 fills, 114 good, 25 gone; D 0.5 %: 1 604 / 583 / 1 021, 1 970 fills. Pass ms, side, our price and the arrival of the next move are equal in all 1 873 rows.
- **5 of 208, the same five.** 20 seeded episodes and the 5 hits were replayed once more from the raw rows by another decoder (pyarrow): age, bid and ask equal in all; for 2 of the 20 both of us have no book.
- No side is turned round, no price is of another contract: our price lies 96 bps from the middle of the book at the middle, 175 at most. The clock is ms.
- **The five are not hits of a standing order.** In all 5 our order was set 0 - 5 ms before the pass, and the book that «hits» it is 14 - 129 ms old. The quote stood through our price before the order came: a post-only order is refused there. The machine refuses by the last print, not by the book.

**Positive control, the 232 fills of D 1 %** (222 have a book in the 1 s before):

| what the same reader shows | within 4 ms | by the first state after |
|---|---|---|
| the sweep or the quote at our price, all fills | 27 of 232 | 112 of 222 (17 ms at the middle) |
| the quote test alone (the note's), all fills | 33 of 232 | 51 of 232 |
| the quote test alone, the 25 bad fills | **2 of 25** | 10 of 25 |

So the test that says «5 of 208» finds 2 of 25 fills that are known to have happened. (33 is over 27 because the quote test also counts the book from before the ms.)

## 2. A blank, not a measurement

- **A state inside the 4 ms: 20 of 208.** 173 have a book but no state in the window, 15 have no book.
- Silence is not «nothing changed»: every print changes the book, yet the next message comes within 4 ms of a print in 27 of 100, within 20 in 80, within 38 in 96. The vendor's messages are bundles of up to about 30 ms.
- 35 of the 360 files hold a second snapshot (80 restarts inside an hour); some holes last a minute (ENAUSDC, WIFUSDC). «No chain break» is true and does not say this.

| reading, of 208 | hit | share, band over 116 coin-days |
|---|---|---|
| standing at the pass or in 4 ms | 5 | 2.4 % |
| or in the first state after the pass (17 ms at the middle, 29 at the 90th) | 17 | 8.2 % (3.9 … 13.2) |
| within 38 / 100 / 1 000 ms | 18 / 31 / 53 | 8.7 / 14.9 / 25.5 % |
| estimate: 17 divided by the test's 10 of 25 on known bad fills (model) | 42 | 20 % |
| every blank as a hit (173 + 15, and the 2 hits seen inside) | 190 | 91.3 %: says nothing |

The bracket is what can be said: before the pass not hit, in the first state after it not hit in 176 of the 193. What came and went between the two states is not in any of our data.

## 3. The ceiling is not 46

46 is a sum with 3 episodes counted twice (43), and it looks at the book from before the pass. Up to the first state after it:

| counted as hit | of 208 |
|---|---|
| the quote at our price, or our price first on its side, or no book | 68 |
| and takers of our side in the 4 ms whose $ could have eaten every better quote | 70 (33.7 %, band 26 … 41) |
| and episodes where the better quotes held under 500 $ | **87 (41.8 %, band 33 … 49)** |

- A taker of our side printed within 4 ms in 135 of the 208 (the note tells 3, of the 26). They stopped 25 bps before us at the middle and left better quotes standing, so they add 2 and not 118.
- **Under half in every reading: the word stands.** The nearest to the line: of the 85 episodes whose fair price was still beyond us 38 ms later, 43 are in the ceiling. At + 4 ms the fair price was on our side again in 88 of the 208.
- The 61 episodes with a print are no closed account either: 25 were filled at this very price in the 4 ms, in 10 more the quote stood through it.

## 4. The count

- My own walk over all 3 066 coin-days, not 3: 5 064 gaps of 0.5 %, **all 5 064 equal** in rows, $, «stood», way back and who came. 978 / 38 coins / PNUTUSDC 252 = 25.8 %; without its two days 734, WLFIUSDC 20.3 %; back in 5 ms at the middle, never in 0.7 of 100; 604 and 495 as told.
- Tapes: 241 060 289 rows; 4 rows are missing in one place (BTCUSDC, 15 December). Against the exchange's daily candles 3 009 of 3 066 coin-days hold the same volume. **All 38 contracts of 27 October lack 00:02:46 - 00:30:06 UTC** (2.2 % of that day's volume): the archive's hole, not the download's. No gap of the count lies there, and the day is not in the open half. The USDT archive has the same hole (seen on ETHFIUSDT). Of the other 19, 18 are prints on the edge of midnight (under 0.01 %, day against day), and PNUTUSDC on 16 December holds more than its candle: 25 million coins of settlement prints at 11:30:00 - 11:30:02, inside the two days the note takes out.

## 5. The 114 good fills: the coordinator's suspicion holds

Right side (the bids for a buy) and right sign; my columns give the note's four medians. But:

| ms after the sweep | the state used is stamped after it | the note's median | median of those stamped at the sweep's ms or later | of those before it |
|---|---|---|---|---|
| 4 | **16 of 114** | - 11.7 | - 93.7 (21) | - 2.0 (90) |
| 8 | 24 | - 12.1 | - 62.5 (29) | - 2.0 (82) |
| 20 | 69 | - 31.8 | - 58.4 (73) | - 1.9 (38) |
| 38 (mine) | 109 | - 45.9 | - 47.5 (109) | - |
| 100 | 110 | - 41.2 | - 41.3 (110) | - |

- **The first state after the sweep** (111 fills; 17 ms later at the middle, 26 at the 90th): **median - 49.7 (band - 69 … - 39)**, better quarter - 26, worse quarter - 120, worst tenth - 157.
- It is at our own price or beyond it (no gain at all) in 41 of 111; at 100 ms still in 30 of 110. The prints say «back in 5 ms», the quotes we would sell into do not.
- The $ columns at 4 and 8 ms bear the same fault: to be taken from the 100 ms row or from the first state after.
- 8 of the 114 orders were set after a book that already stood through their price: refused, no fill (24 of all 232).

## 6. Gates

- GC and Quality are success on the head. The key is in no line of the patch and in no output file (searched by its value, counts only); the project's client sends it to the vendor's own host alone.
- Fees: secondary sources, named as such. One more [says the same](https://feerevo.com/en/articles/binance-futures-trading-fee-usdm-usdc/) (0.0000 / 0.0400 % for USDC contracts, a promotion without an end date, the ordinary rate being 0.02 / 0.05 %). The page of $ should carry the ordinary rate as a row.
- No $ of a lot in the code or the tables. The five stages after the count (`pierce`, `episodes`, `books`, `word`, `wordtables`) have no test; `tests.rs` covers the gaps alone.
- The branch does not merge with master 6540472ee: conflict in `looks/src/main.rs`. The card has no item and the ledger no row for H-564.

## Texts

1. **«The pierced order: the word», in place of «All 5 hits … none came with a later state; 2 were gone again by 4 ms»:** "All 5 were in the book standing at the pass, and in all 5 our order was set (0 - 5 ms before) after that book (14 - 129 ms old): a post-only order would have been refused. The 4 ms are mostly a blank: 20 of 208 have a state inside them, 173 have none, 15 have no book. By the first state after the pass (17 ms at the middle) the quote stood at our price in 17 of 208 (8.2 %, band 3.9 … 13.2; verifier)."
2. **«What the quote test cannot see», in place of «Even all 26 … under half»:** "The ceiling, up to the first state after the pass: 70 of 208 (33.7 %, band 26 … 41) with the quote at our price, our price first on its side, takers who could have eaten every better quote, and no book; 87 (41.8 %, band 33 … 49) if better quotes of under 500 $ are taken as none. Under half in every reading. On the 25 bad fills that did happen the same test finds 2 within 4 ms and 10 by the first state, so about 42 of 208 is the estimate (model; verifier)."
3. **«The vendor's book is coarser than the tape», added:** "The next message comes within 4 ms of a print in 27 of 100, within 38 in 96: bundles, so silence is a blank. 35 of 360 files hold a second snapshot (80 restarts)."
4. **«After the 114 good fills», in place of the medians and the $:** "The state used is stamped after the sweep in 16 / 24 / 69 / 110 of 114 at 4 / 8 / 20 / 100 ms: the first two columns are the book before it. The first state after the sweep (111 fills, 17 ms at the middle): - 49.7 (band - 69 … - 39), worst tenth - 157, at our own price or beyond it in 41 of 111; at 100 ms - 41.2, in 30 of 110. $ within 0.3 % at 100 ms: 5 044."
5. **«What to try next», the whole paragraph:** "The $ page for D 1 % with: an order refused when the last known book stands through its price (5 of the 208, 24 of the 232 fills, 8 of the 114 good ones); the pierced orders in two rows, 42 and 87 of 208 hit (by the critic's 350 $ for all 208 about 71 $ and 146 $ of the plan's 317 $, model); the way out from the first book stamped after the fill and our delay, so from - 50 and not from - 12."
6. **`pierce_word.md`, the table of the good fills (`Point::After` in `word.rs`):** a column «stamped after the sweep» and a row «the first state after»; a state older than 1 s is no book there either (3 of 114).
7. **«Object» or the attack:** "The public archive lacks 27 October 00:02:46 - 00:30:06 UTC in all 38 contracts of that day; no gap lies there. The other coin-days equal the exchange's daily candles but for the prints of midnight and PNUTUSDC's settlement (verifier)."
8. **Card item, ledger row, merge with master** (`looks/src/main.rs`).

False positive: - 12 would have sold the $ page an exit about 38 bps too good a lot, over a third of D. False negative: «5 of 208» as a finding hides that the kind could be a third; it is still under half.

## Not checked

- What came and went between two states; a second recording of these books does not exist with us.
- The shut half; the queue at a price only reached; how long a fill at our price would have held the sweep.
- The fee page of the exchange itself.
- The hole of 27 October in the USDT tapes of the other coins (seen on one).
