# H-512: take Bybit's old price while Binance is already gone

Written 23.12.2026 before any $ of such a trade was counted. The critic's nine texts are in (`docs/research/reviews/tk1125-critic-2026-12-23-bybit-late.md`). Owner: «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «либо где огромный винрейт типа 90%+» · «только если пробуешь не упарывайся жестко. сначала мвп собирай на неделю или 2 или 3 или месяц» (В-370).

**Thesis.** In a burst Bybit is 1 ms away from Binance and still late by 5 - 200 ms, because its makers are slow, not because of the cable. Whoever takes the old price at once and gives it back when Bybit has caught up is paid the gap. Vessel: wins (a new source, not another cut of the wick rule).

**What is known (counts with hindsight, no $ of ours):** after 12 November 08:20 UTC, of 1 070 blows of 5 % on Binance Bybit made its half 5 ms and more later in 441; between the two halves takers on Bybit still got a price 1 % and more behind Binance's last print in 377 of them, 4.30 M$, median 2 966 $ a blow, 133 coins (H-509, `bybit-quotes.md`).

**Three doubts the money has to answer.**
1. Those 441 were chosen knowing that Bybit followed. A trigger does not know it.
2. "Behind" is measured to Binance's last print, in a sweep its far tip. If Binance snaps back by itself the gap closes against us.
3. The volume was taken by others; ours comes 4 ms after we know.

## The trade (one number, the 0.5 % gap, was chosen on counts without money; the rest we already use)
- **Trigger**, on Binance's tape, every contract both exchanges list: the print stands 2.5 % or more from the last print at least 1 s earlier (half of the rule's 5 %; same reference). At that moment a gap can be locked: Binance's last price for the one who leaves (a long: the last print where the taker sold) stands 0.5 % or more beyond Bybit's last price for the one who enters (a long: the last print where the taker bought), in Binance's units less the standing difference (PS-1517), Bybit known 1 ms late. 0.5 % was chosen on counts alone (critic, six November days: 191 of 1 134 triggers; 1 % only 68). The gap by last prints, 1 %, is kept as a row: in 140 of its 243 fills nothing could be locked. One order a coin and side at a time: the next one after the trade has ended or, unfilled, after the print has stood under 2.5 % from its reference. Triggers within 60 s of the one before are a row.
- **Entry:** a taker order with a limit (IOC) on Bybit in the direction of the move, 500 $, arriving 5 ms after the trigger's print (1 ms of way, 4 ms of ours, В-372). Its limit = Binance's price of the trigger's gap less 0.5 %. It gets the first 500 $ that takers of the same side printed on Bybit strictly after the ms of arrival, within 5 ms, at the limit or better, each at its own price. If none printed in 5 ms, the next taker of the same side within 1 s tells whether the quote stood: at the limit or better = filled at his price, up to his size; worse or none = no trade, counted. These trades are in the result and apart as a row: leaving them out would use the future. Row: the prints of the arrival's own ms. `RPI` prints cannot be taken by API and the vendor does not mark them (35 % of the $ in the late blows of AKEUSDT 13.11): row with every lot cut to 65 %.
- **Exit, by state, no timer,** read on the prints of takers who leave (a long: takers who sell) made after our arrival, never an older one: (a) Bybit's has reached Binance's last of the same kind; (b) Binance's is back at our entry price or beyond; (c) Bybit's stands as far against us as the gap at the entry was wide: the risk is the profit we came for (В-368). Whichever is first; a taker order 5 ms after a Binance print, 6 ms after a Bybit print, priced by PS-1513's rule. Exits (a) that are 0.3 % behind again 6 ms later are counted. If neither comes within the hour file: counted, closed at its last print.
- Fees 0.035 % in and out (В-269). $ in % of the 500 $ deposit, one deposit, first come first served.

## MVP, in this order
1. **Blind counts, 13 - 30 November** (18 days): triggers, contracts, triggers with 100 $ and more to be had, with 500 $; how often Bybit never came (hindsight's part). Also blind: the spread (sd) of the net % a trade with its mean hidden. Floor for the word: 87 x sd² trades of 100 $ and more (sd in %; 196 at 1.5 %), the number that sees a true +0.3 % in 80 of 100 cases; under it step 2 is still read and the word is «too few to tell».
2. **Money of 13 - 30 November, a look and no word:** the row below, and four neighbours beside it: gap 0.1 % / 1 % in place of 0.5 %; arrival 3 ms / 9 ms in place of 5. One cell goes on, the one of the page, unless it loses while a neighbour earns; then the neighbour is named before step 3 and the page says so. If the page's cell and all four neighbours lose, December is not opened.
3. **The word, 1 - 18 December, once:** the mean net % a trade (of its own size), by day (18 days: the sum of the days' results over the sum of their trades, its error from the spread between days, x 2.11 = 95 %). Six 3-day blocks would call a trade worth nothing «above zero» in 7 - 8 of 100 cases instead of 2 - 3. December is not wholly unseen: its counts of late blows are in H-509, no result of this trade. Above zero by the band -> «the old price pays on these days»; the band holds zero -> «not told apart»; under -> «it does not».

**Rows, no word.** For the owner, on one 500 $ deposit: $ and % of the deposit for the 18 days; the deepest fall in $; the worst trade in $ and % (a 6 % move against us = 30 $); trades a day; won % beside his 90 %; mean won over mean lost beside his 1 to 1; the longest time in a trade and how many stayed over 1 s, 10 s, 1 min, with their share of the result («пересидка»). Then: profit % of the deposit, drawdown, Sharpe, trades, won, plus over minus, worst, МПП, МПУ, long / short, by day; exits (a) and (b) apart; the time in the trade; triggers Bybit followed and did not follow; by the size got; coins, without the largest; the fine step apart; what the same trigger earns on Binance itself (taker there), the check that the gap and not the move pays.
**Not modelled:** who is first among the takers at the same ms (we stand behind all prints up to the arrival, ahead of those after it); Bybit's own lateness in accepting an order in a rush; whether what was printed after the arrival already stood at it (the vendor's book comes every 20 ms: as a row, `usd` at the last state before the arrival); a refused IOC; how late Binance's own print reaches us in the burst: we count 0 ms, and it was never measured by us; from + 5 to + 8 ms the blows with 500 $ left fall from 135 to 93 of 441.
**What would make a yes false:** the prints after the arrival are the same burst's own followers, and with our 500 $ in front the rest of them pays more; a median lot under 100 $; one coin; one day.

## Data
Binance: the tick store on srv. Bybit: trades from the vendor for the hours of the triggers only, 1 day at a time, not kept. The unit ratio and the standing difference: `src/wickentry/otherex/`. Speed: 2.2 MB a second from the vendor, 531 trade hours in one 220 s pass (measured).

## Drop basis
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


## Amendment 1 (before any money)

Owner: «для того чтобы считать межбирж нужно учитывать задержки фидов на гео».

**What was counted (coordinator, `/data/tk1125/geo/feed.py`, 97 blows after 12 November, 59 of them late ones; the vendor's files carry its receive time beside the exchange's).** The vendor's recorder stands far away: 126 ms from Binance and 121 ms from Bybit in calm minutes. In the blow the feeds come later than in calm by: Binance 0.6 ms at the median, 7.6 at 90 %; with 1 000 prints and more in 24 ms 3.8 and 39.5 (22 blows); Bybit 0.9 and 14.5. Received at one place Binance's half comes 5 ms and more before Bybit's in 48 of 59 late blows. So the page's «Binance's print reaches us in 0 ms more» is wrong in one blow of ten by more than 7 ms.

**The way in parts.** Exchanges are 1 ms apart since 12 November, so a server beside either one has news + order = 1 ms in sum. 5 ms = 1 ms between the exchanges + 4 ms for the feed, our program and the way in (В-372). Each part is its own constant in the code.

**The feed's lateness, measured at each trigger.** For the trigger's print: its receive time less its trade time in the vendor's Binance file, less the median of the same over the calm five minutes before (from 300 to 5 s before the trigger); under 0 = 0. The arrival is 5 ms + this lateness. Bybit's print is known 1 ms + the same count of Bybit's file late. The exits' ways are longer by the lateness of the print that calls them. No file or fewer than 5 calm prints: the median lateness of the triggers with the same class of prints in 24 ms (under 100, 100 - 1 000, over), counted.

**This is the cell that goes on.** The word on December is asked of the trade with the measured lateness, not of the one with 5 ms flat; the page's flat cell and its neighbours (gap 0.1 / 1 %, arrival 3 / 9 ms) become rows. If the cell with the measured lateness loses in the look, December is not opened, whatever the flat one shows.

**Rows, no word:** arrival at 3 / 5 / 7 / 9 / 12 / 20 / 35 ms flat (35 = a robot one Singapore - Tokyo flight away); by the class of lateness (under 1 ms, 1 - 5, over 5).

**Not modelled:** the vendor's recorder is 120 ms away, so its lateness holds its own line and program too: a server in Tokyo may see less of it or, where the exchange itself sends late, the same. Only a recorder of ours in Tokyo tells (a week beside both exchanges).
