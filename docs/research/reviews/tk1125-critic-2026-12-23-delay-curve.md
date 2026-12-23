# TK-1125 critic: the delay curve of the live rule (`delay-curve-draft.md` @ a0c80fe21, H-497), 23.12.2026

**FIX, 8 texts; PASS once they are in word for word. No new engine cell is needed. The strongest objection: the page never says between which two moments its delay runs, so a server's ping would be held against it. And its second decision number, «where the lower edge touches zero», measures the length of our sample, not the server.**

Scope vs owner words: «можно подумать над снижением до 2 мс если это чето даст» - answered by the ratio with its band; «рассчет на то что после тестов я встану в колокацию» - the page must name what is measured there, text 1.
Speed first: one script on three stored cells, under a minute; no lock, no pass. Row 4 (a) needs no draws at all.
Drop basis: 2 conditions, 0 checked as detectors, 2 only label: LYNUSDT (the owner's name, `В-356`, already out of the stored run) and the fine step (a frozen class, every contract stands beside it). The page itself drops nothing.
False positive: 2 ms looks like 1.52 times the money of 4 ms [1.11..2.11] on the fine step; our time stamps are whole ms, and earlier two coins gave 205 of the 260 $ of that step on the first line.
False negative: the tape joins fills of up to 100 ms into one print with the time of the first; fills after our arrival can be missing at every delay. Not counted.

Object: stored cells of the first run on every contract, 2 / 4 / 8 ms everywhere (1522 / 1504 / 1528), own side's price, one 500 $ deposit, four grids / 4, 27 blocks of 3 days, 4 000 draws. The corrected base differs a little (993 $ here, 1 001 $ there on the fine step).

## 1. Does a constant delay in a replay answer the question
| $ on the deposit | 2 ms | 4 ms | 8 ms | 8 over 4 ms | 2 over 4 ms |
|---|---|---|---|---|---|
| fine step | 1 512 [947..2 181] | 993 [629..1 416] | 569 [258..923] | **0.57 [0.33..0.83]** | 1.52 [1.11..2.11] |
| every contract | 2 573 [1 911..3 271] | 1 354 [789..1 946] | 877 [402..1 368] | 0.65 [0.41..0.89] | 1.90 [1.46..2.74] |

It answers «how fast does the money fall», not «which server». What bends it:

| what | the curve against life |
|---|---|
| the delay runs from the TRADE time of the print to our order's arrival at the exchange; it holds the feed, the program and the way in; a ping shows only a part | better, if a ping is compared with it |
| in a rush the feed itself is late: +3.5 ms at the median in 19 blows with 1 000 prints and more in the last 24 ms, over 2 ms in 13 of 19, 0.0 in small blows (our record of 22.12, a reader 125 ms away) | better: 4 ms on a quiet minute are about 8 there |
| whole milliseconds: at 1 - 3 ms a step of the curve is as wide as the stamp | either way |
| a print of the tape is up to 100 ms of fills under the first one's stamp (`event-data-fitness`: the last fill in the same ms for 58 - 88 %) | either way, not counted |
| a longer delay is also a filter «the extreme has stood for N ms» | the far end is not only slowness |
| the queue, a refusal in a rush, other fast orders at the same price | better |

## 2. The delay that jumps
- **The join is right.** All three cells hold the same 3 628 blows a grid, keyed by coin, side and the ms of the blow. It must be done on all lots BEFORE the deposit, also those a cell's own deposit refused.
- **(a) says nothing new.** A tenth of the blows at 8 ms, drawn at random: 944 $; the plain mix 0.9 / 0.1 of the two sums: 951 $ (every contract 1 311 and 1 306). The 200 draws only show their own spread, 41 $.
- **(b) hangs on which tenth.** The tenth with the largest blow at 8 ms changes +2 $, an average tenth -44 $; ten blows of 443 make 189 of the 436 $ lost between 4 and 8 ms. The crowd picks which of these is read.
- **10 % and 20 / 40 ms are invented.** I found no measured order delay under load in our records. The feed has one figure, the 3.5 ms above. Beside it, another exchange: in Bybit's hour of 1.56 M prints the vendor received 1 % of them 14 ms and 0.1 % 43 ms later than the median. So 8 ms is the measured size, 20 the hard case, 40 a tail of one print in a thousand.
- «The most prints of the coin» picks the busiest coins, not the rushes. The measured figure belongs to an absolute count.

## 3. The two numbers
- Half of the money by a straight line from 4 to 8 ms: **8.7 ms, band 7.0 - 15.8** (every contract 9.7, 7.4 - 21.7). Printed alone «8.7» misleads; with its band it says «under about 7 ms more than half is left».
- The ms at which the lower edge touches zero moves with the number of days: twice the days, the same rule, another ms. It is no property of a server.
- The paired ratio to 4 ms has the common noise taken out and is what he pays for.

## Texts, word for word
1. **Why now**, the end: «The delay d of this page = the exchange's own time at which our order arrives less the trade time of the print that sends it: the feed, the program and the way in together. It is not the ping nor half of it. A server shows it only by orders: their time at the exchange less the trade time of the bounce print. Listening alone shows the feed's part.»
2. **Rows 1 - 2**, added: «Our stamps are whole milliseconds: neighbours at 1, 2 and 3 ms are not told apart by this tape. These rows are never quoted as what the rule earns; the headline stays 4 ms.»
3. **Row 3**, added: «Said beside it: whether the stop waits for our way or rests at the exchange. If it rests there, its delay is not ours and only the exit by MACD moves with d; if one key of the engine moves both, that is written in the row's name.»
4. **Row 4 (a)**, whole: «(a) A tenth of the blows at d, any tenth: 0.9 of the sum at 4 ms and 0.1 of the sum at d, with the band of that mix; no draws (critic: 944 $ drawn, 951 $ mixed).»
5. **Row 4 (b)**, whole: «(b) The blows with 1 000 prints and more of the coin in the last 24 ms before the send, as many as there are, their number, lots and $ at 4 ms printed: at 8 ms (the feed was 3.5 ms late at the median in 19 such blows), at 20 ms (a hard case, invented), and with no lot at all (the order never got in). Beside it the tenth with the most prints in 100 ms, at 20 ms, called invented. All lots are joined by grid, coin, side and ms of the blow before the deposit is shared out.»
6. **Two numbers for the decision**, whole: «For every d: its $ over those at 4 ms, with the paired band, and the $ lost a millisecond between neighbours. The delay of half the $ is printed only as a range from the draws (stored cells: 7.0 - 15.8 ms on the fine step). The ms at which the lower edge of a band touches zero is not printed: it moves with the number of days.»
7. **No word**, added: «Which delay is good enough for a paid server is a border on money: it is the owner's to set, from the table, and the page proposes none. No delay is picked for the rule from these rows, no pair of an entry and an exit delay either.»
8. **Not modelled**, added: «The feed's lateness in a rush, but for row 4 (b). One print of the tape joins fills of up to 100 ms under the time of the first, so a fill after our arrival may be missing at any d. A longer delay also filters blows whose extreme does not stand; the curve does not part the two.»

Development: 100 smallest orders on blows give the one number this page needs, the share that arrives within 4 ms, to about 10 points (record of 22.12); it is money and the owner's word. Without orders: log received less trade time on blows of 1 000 prints and more; if the median lateness is over 2 ms, read the table at 8 ms.

## Not checked
- The curve beyond 8 ms and entry / exit apart: the pass will show.
- How many of the fine blows have 1 000 prints in 24 ms.
- What the joined prints do to the curve; the raw single trades would tell, they are not in the store.
- Whether the rule's stop is meant to rest at the exchange.

## Reproduce
srv `/data/tk1125/critic-recheck/y1.py`, output `y1.txt` (reads `lots.pkl`, `orders.pkl` = `/data/tk1125/all-coins`); the feed's figures: `docs/research/reviews/tk1125-critic-2026-12-22-entry-delay.md` § 5, `bybit-probe/o_IRYSUSDT_2026-10-23_19.txt`.
