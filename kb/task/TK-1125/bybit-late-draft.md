# H-512, draft: take Bybit's old price while Binance is already gone

Written 23.12.2026 before any $ of such a trade was counted. Owner: «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «либо где огромный винрейт типа 90%+» · «только если пробуешь не упарывайся жестко. сначала мвп собирай на неделю или 2 или 3 или месяц» (В-370).

**Thesis.** In a burst Bybit is 1 ms away from Binance and still late by 5 - 200 ms, because its makers are slow, not because of the cable. Whoever takes the old price at once and gives it back when Bybit has caught up is paid the gap. Vessel: wins (a new source, not another cut of the wick rule).

**What is known (counts with hindsight, no $ of ours):** after 12 November 08:20 UTC, of 1 070 blows of 5 % on Binance Bybit made its half 5 ms and more later in 441; between the two halves takers on Bybit still got a price 1 % and more behind Binance's last print in 377 of them, 4.30 M$, median 2 966 $ a blow, 133 coins (H-509, `bybit-quotes.md`).

**Three doubts the money has to answer.**
1. Those 441 were chosen knowing that Bybit followed. A trigger does not know it.
2. "Behind" is measured to Binance's last print, in a sweep its far tip. If Binance snaps back by itself the gap closes against us.
3. The volume was taken by others; ours comes 4 ms after we know.

## The trade (no key fitted: every number is one we already use)
- **Trigger**, on Binance's tape, every contract both exchanges list: the print stands 2.5 % or more from the last print at least 1 s earlier (half of the rule's 5 %; same reference). At that moment Bybit's last print, in Binance's units less the standing difference (PS-1517), known 1 ms late, is 1 % or more behind Binance's last. One trigger a coin and side until its trade has ended.
- **Entry:** a taker order with a limit (IOC) on Bybit in the direction of the move, 500 $, arriving 5 ms after the trigger's print (1 ms of way, 4 ms of ours, В-372). Its limit = Binance's last at the trigger less 1 %. What it gets = the first 500 $ that takers of the same side printed on Bybit from the arrival on, within 5 ms, at that limit or better; each at its own price. Less found: a smaller lot. Nothing: no trade, counted.
- **Exit, by state, no timer:** (a) the gap is gone: Bybit's last print has reached Binance's last print of that moment; (b) the reason is gone: Binance's last print is back at our entry price or beyond. Whichever is first; a taker order 4 ms later, at the worse of our side's last print before the arrival and the first after it (PS-1513's price rule). If neither comes within the hour file: counted, closed at its last print.
- Fees 0.035 % in and out (В-269). $ in % of the 500 $ deposit, one deposit, first come first served.

## MVP, in this order
1. **Blind counts, 13 - 30 November** (18 days): triggers, contracts, triggers with 100 $ and more to be had, with 500 $; how often Bybit never came (hindsight's part). Floor: 24 trades of 100 $ and more. Under it: stopped, no money read.
2. **Money of 13 - 30 November, a look and no word:** the row below, and four neighbours beside it: gap 0.5 % / 2 % in place of 1 %; arrival 3 ms / 9 ms in place of 5. One cell goes on, the one of the page, unless it loses while a neighbour earns; then the neighbour is named before step 3 and the page says so.
3. **The word, 1 - 18 December, once:** the mean net % a trade (of its own size), 3-day blocks, 4 000 draws, seed 1, 95 %. Above zero by the band -> «the old price pays on these days»; the band holds zero -> «not told apart»; under -> «it does not».

**Rows, no word:** profit % of the deposit, drawdown, Sharpe, trades, won, plus over minus, worst, МПП, МПУ, long / short, by day; exits (a) and (b) apart; the time in the trade; triggers Bybit followed and did not follow; by the size got; coins, without the largest; the fine step apart; what the same trigger earns on Binance itself (taker there), the check that the gap and not the move pays.
**Not modelled:** who is first among the takers at the same ms (we stand behind all prints up to the arrival, ahead of those after it); Bybit's own lateness in accepting an order in a rush; whether what was printed after the arrival already stood at it (the vendor's book comes every 20 ms: as a row, `usd` at the last state before the arrival); a refused IOC.
**What would make a yes false:** the prints after the arrival are the same burst's own followers, and with our 500 $ in front the rest of them pays more; a median lot under 100 $; one coin; one day.

## Data
Binance: the tick store on srv. Bybit: trades from the vendor for the hours of the triggers only, 1 day at a time, not kept. The unit ratio and the standing difference: `src/wickentry/otherex/`. Speed: 2.2 MB a second from the vendor, 531 trade hours in one 220 s pass (measured).

## Drop basis
LYNUSDT and no crypto (his, В-356, В-175); contracts not on both exchanges or not at the vendor (no data, counted); days before 13 November (Bybit was 33 ms away: another trade); nothing by volume or price step (rows).
