# TK-1125 critic: H-512, taking Bybit's old price (`bybit-late-draft.md` @ 7415511e6), 23.12.2026

**FIX, 9 texts; PASS once they are in word for word. The trade can be tested, but the page's gap is mostly not Bybit being late: in 140 of 243 filled triggers Binance's price for the one who leaves stood less than 0.1 % beyond Bybit's price for the one who enters: nothing to lock. The fill rule looks 5 ms ahead and drops 61 of 304 fills, the worse ones. The band on six blocks says «above zero» of a trade worth nothing in 7 - 8 % of cases, not 2.5 %.**

Scope vs owner words: «сначала мвп собирай на неделю или 2 или 3 или месяц» - 18 days and one cell are followed; «если сджелки реально охуевше приносят» and «огромный винрейт типа 90%+» have no line on the page (text 9).
Speed first: 6 of the 18 November days (13, 16, 19, 22, 25, 28), 614 vendor hours, 60 - 90 s a pass on 2 cores; no engine, no lock. Lost: 11 min on a build of the whole crate, stopped.
Drop basis: 11 conditions, 3 checked as detectors (the 1 % gap: fails; the 5 ms: drops 61 of 304 fills; the days before 13 November: stands), 6 only label or count, 2 reject (his names; no file); table in text 8.
False positive: n/a - no money was read. In the counts one day (28 November) holds 88 of 243 fills and one coin (PORTALUSDT) 39.
False negative: n/a - no variants compared by money. The page's fill rule hides fills, it does not add them.

No $ and no R of this trade was counted or printed. December was not opened: the share asked for «the 441» was counted on the 122 late blows of 13 - 30 November (LYNUSDT out), because it says which way the trade leans and the word rests on December.

## Counts on six days
| | page as written | gap that can be locked >= 0.5 %, fresh exits, 1:1 stop (texts 1 - 4) |
|---|---|---|
| triggers / contracts | 1 134 / 101 | 737 / 83 |
| filled within 5 ms; 100 $ and more; 500 $ | 243; 162; 99 | 240; 154; 107 |
| the old price stood, page says «no trade» | 61 | 73 |
| time in the trade, ms: half / 90 % / 99 % / longest | 4 / 383 / 6 110 / 736 040 | 20 / 520 / 15 389 / 997 143 |
| over 1 s / 10 s / 1 min; open at the end of the hour | 15 / 3 / 1; 0 | 15 / 6 / 1; 0 |
| Bybit made half of the gap / did not move our way | 129 / 38 | 85 / 116 |
| share of the closing that is Binance coming back | 41 % | 57 % |
| furthest against us | -6.08 % (XAIUSDT, 4 s) | -5.28 % (HMSTRUSDT) |

Hours the vendor does not have: 62 of 614.

## 1. What the trigger knows
- The reference is the live rule's: `blow.rs` `ref_print`, the last print at or before t - 1 000 ms. Two differences: the live rule also asks 60 s of quiet per coin and side (338 of 1 134 triggers here come within 1 s of the one before, 573 within 60 s), and «half» in H-509 is half of the final blow, not 2.5 %.
- Bybit's last print 1 ms late and the standing difference up to the reference are known in time. The last print is 1 - 4 ms old at the median, 55 - 210 ms at 90 %, about 20 s at 99 %.
- **The gap is measured wrong.** In a burst Binance prints both sides far apart in one ms (event 1786 LABUSDT, + 3 ms: +0.82 .. +4.86 %; 1860 PORTALUSDT, + 3 ms: +0.40 .. +3.93 %). «Last print» is then the far side of Binance's own spread. Between Binance's last price for the one who leaves and Bybit's last price for the one who enters, 1 % and more stood at 68 of 1 134 triggers, 0.5 % at 191, 0.1 % at 432; of the 243 filled at 29, 57 and 103.
- Where 0.5 % could be locked, Binance's return is 10 - 26 % of the closing by pair of days; where nothing could, 49 - 52 %.

## 2. The fill, on ten sequences and the counts
- Kind to the page in one way: **no print of others in 5 ms = no trade is a look ahead.** Our order does not need a follower. At 61 triggers the next taker of our side, within 1 s, still got the limit or better: the quote stood, we would have been filled. There Bybit made half of the gap in 19 of 61 (129 of 243 in the kept ones) and Binance's return is 74 % of the closing.
- Hard in another: the prints of the arrival's own ms. With them 291 triggers have a fill, not 243. «From the arrival on» and «behind all prints up to the arrival» contradict each other; strictly after is right.
- In front of a later taker we take the same resting orders, best first, so the price is not flattered, unless a maker put them there in between. The book every 20 ms cannot tell.
- **RPI prints cannot be ours by API** and the vendor does not mark them. On the one held public day with late blows (AKEUSDT 13.11): 58 575 of 168 876 $ between the halves of the 6 late blows, 35 % (27 % of the day). PS-1513 drops them on public files.
- Time matters more than the rule: blows with 500 $ still printed behind at + 4 / 5 / 8 ms are 164 / 135 / 93 (verifier of H-509, all 441, with hindsight).

## 3. The exits
- (a) fires on Binance's bounce as well as on Bybit's arrival: of 180 such exits 66 are again 0.3 % and more behind 6 ms later, and 52 fire within 1 ms of the entry.
- By last prints of either side the exit looks at a price we cannot sell at. By the leaving side alone a print from before the burst passes for a loss, so the print must be newer than the arrival.
- 4 ms to the exit is less than the way: a Binance print needs 4 + 1 = 5 ms, a Bybit print 1 + 4 + 1 = 6.
- «таймер мне совсем не нравится»: the 5 ms and the 1 s of text 3 only ask whether the quote stood; no exit has a clock.
- Hours in the trade: not seen. One trade in 240 stays over a minute, 12 - 17 min, on a contract that stops printing. There is no stop on the page, though: 18 of 243 stood 1 % and more against us, the furthest 6.08 % = 30 $ of 500. В-368 asks for a named risk no larger than the profit.

## 4. Doubt 2
By last prints Binance's return closes 41 % of the gap on filled triggers, 74 % where the quote stood; on the 122 late blows of November 18 %, on the 81 of them with 1 % at the half 34 %. With hindsight the share is smaller: doubts 1 and 2 are one doubt.

## 5. The three steps
- **The floor of 24 decides nothing:** 162 on a third of the days. To see a true +0.3 % in 80 of 100 cases takes about 87 x sd² trades (sd in %): 87 at 1 %, 196 at 1.5 %, 348 at 2 %. 24 trades at 1.5 % see it in 14 - 28 of 100 (model, independent trades).
- **The band:** 18 days in 3-day blocks are 6 blocks. Percentile, no true edge: «above zero» in 7.3 - 7.9 % of 4 000 draws; by 18 days with Student's 2.11 it is 2.6 - 3.0 %. Chance to see +0.3 % at sd 1.5 % and 180 trades: 73 % (page's band 82 %, bought with false ones).
- One cell out of five by the look and one word on December is honest. Two gaps: nothing is said when all five lose, and December's counts are partly known (317 of the 441 late blows, 93 of the 135 with 500 $ at + 5 ms); no direction of ours was.

## Texts
1. Replace in «Trigger» «At that moment Bybit's last print ... is 1 % or more behind Binance's last.» by:
   «At that moment a gap can be locked: Binance's last price for the one who leaves (a long: the last print where the taker sold) stands 0.5 % or more beyond Bybit's last price for the one who enters (a long: the last print where the taker bought), in Binance's units less the standing difference (PS-1517), Bybit known 1 ms late. 0.5 % was chosen on counts alone (critic, six November days: 191 of 1 134 triggers; 1 % only 68). The gap by last prints, 1 %, is kept as a row: in 140 of its 243 fills nothing could be locked.»
2. Replace in «Trigger» «One trigger a coin and side until its trade has ended.» by:
   «One order a coin and side at a time: the next one after the trade has ended or, unfilled, after the print has stood under 2.5 % from its reference. Triggers within 60 s of the one before are a row.»
3. Replace the «Entry» lines from «Its limit» to «counted.» by:
   «Its limit = Binance's price of the trigger's gap less 0.5 %. It gets the first 500 $ that takers of the same side printed on Bybit strictly after the ms of arrival, within 5 ms, at the limit or better, each at its own price. If none printed in 5 ms, the next taker of the same side within 1 s tells whether the quote stood: at the limit or better = filled at his price, up to his size; worse or none = no trade, counted. These trades are in the result and apart as a row: leaving them out would use the future. Row: the prints of the arrival's own ms. `RPI` prints cannot be taken by API and the vendor does not mark them (35 % of the $ in the late blows of AKEUSDT 13.11): row with every lot cut to 65 %.»
4. Replace «Exit» up to «PS-1513's price rule).» by:
   «**Exit, by state, no timer,** read on the prints of takers who leave (a long: takers who sell) made after our arrival, never an older one: (a) Bybit's has reached Binance's last of the same kind; (b) Binance's is back at our entry price or beyond; (c) Bybit's stands as far against us as the gap at the entry was wide: the risk is the profit we came for (В-368). Whichever is first; a taker order 5 ms after a Binance print, 6 ms after a Bybit print, priced by PS-1513's rule. Exits (a) that are 0.3 % behind again 6 ms later are counted.»
5. Replace in step 2 «gap 0.5 % / 2 % in place of 1 %» by «gap 0.1 % / 1 % in place of 0.5 %», and after «the page says so.» add:
   «If the page's cell and all four neighbours lose, December is not opened.»
6. Replace in step 1 «Floor: 24 trades of 100 $ and more. Under it: stopped, no money read.» by:
   «Also blind: the spread (sd) of the net % a trade with its mean hidden. Floor for the word: 87 x sd² trades of 100 $ and more (sd in %; 196 at 1.5 %), the number that sees a true +0.3 % in 80 of 100 cases; under it step 2 is still read and the word is «too few to tell».»
7. Replace in step 3 «3-day blocks, 4 000 draws, seed 1, 95 %.» by:
   «by day (18 days: the sum of the days' results over the sum of their trades, its error from the spread between days, x 2.11 = 95 %). Six 3-day blocks would call a trade worth nothing «above zero» in 7 - 8 of 100 cases instead of 2 - 3. December is not wholly unseen: its counts of late blows are in H-509, no result of this trade.»
8. Replace the section «Drop basis» by:

   | condition | whose | formula | checked as a detector | removes |
   |---|---|---|---|---|
   | LYNUSDT, no crypto | his (В-356, В-175) | by name | not needed | rejects, counted |
   | not on both exchanges, or the hour is not at the vendor | data | no file | - | rejects; 62 of 614 hours on six days |
   | before 13 November | ours | Bybit 33 ms away | H-509: old quotes leave at + 40 - 70 ms | rejects: another trade |
   | the move | ours | 2.5 % from the last print at least 1 s earlier | not checked | defines the trigger; rows by size of the move |
   | the gap | ours | text 1, 0.5 % | critic: by last prints it fails (140 of 243) | defines the trigger; neighbours 0.1 and 1 % |
   | no standing difference | data | under 300 of 600 seconds with prints | not checked | counted (1 of 956 bursts) |
   | the limit | ours | gap price less 0.5 % | not checked | unfilled, counted with what followed |
   | 5 ms, then 1 s for the quote | ours | text 3 | critic: 5 ms alone drops 61 of 304 fills | row |
   | one order a coin and side; one deposit | ours / his (В-364) | first come | - | missed ones counted |
   | under 100 $ got | ours | size of the lot | not checked | label only: in the result, a row apart |
   | days, coins, size got | ours | rows | - | nothing |
9. Add as the first row of «Rows, no word»:
   «For the owner, on one 500 $ deposit: $ and % of the deposit for the 18 days; the deepest fall in $; the worst trade in $ and % (a 6 % move against us = 30 $); trades a day; won % beside his 90 %; mean won over mean lost beside his 1 to 1; the longest time in a trade and how many stayed over 1 s, 10 s, 1 min, with their share of the result («пересидка»).»
   And add to «Not modelled»:
   «how late Binance's own print reaches us in the burst: we count 0 ms, and it was never measured by us; from + 5 to + 8 ms the blows with 500 $ left fall from 135 to 93 of 441.»

## Development
1. Read the lockable gap from both books' best quotes, not prints, on the days the vendor has both; it needs no last print at all.
2. Our own receive time of Binance's trades in bursts: one recorder beside each exchange for a week; it decides whether 5 ms is real.
3. The standing order of H-509: at the send + 5 ms Bybit was still short of the extreme in 426 of 441 late blows; whether such an order fills was never counted, and it pays the maker's fee instead of the taker's.
4. Where nothing can be locked the wide ms belongs to Binance itself: the same count is a map of when its spread opens to 2 - 5 %, a place for the wick rule.

## Not checked
Six days of 18. The new rule's triggers are read at prints, so a gap that opens between two prints is missed. RPI: one coin, one day. The model for the band has independent trades; 40 % of the fills on one day will widen it. Not compared with the book.

Files: srv `/data/tk1125/critic-late/`: `crl/src/main.rs` (the probe; the readers are copies of the repository's), `r?/` = the page's rule, `v?/` = texts 1 - 4 (`out.txt`, `triggers.tsv`), `show.txt` = ten sequences, `band.rs`, `rpi.rs`. A probe, not trunk code: step 1 counts it again.
