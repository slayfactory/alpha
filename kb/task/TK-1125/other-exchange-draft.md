# TK-1125 / H-493: PS-1500 and PS-1502 on the live rule - did the other exchange move too (draft, before the count)

**Owner words.** «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом» · «либо где огромный винрейт типа 90%+» · «тебе стоит поизучать механику рынка» · «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже» · «только если пробуешь не упарывайся жестко. сначала мвп собирай на неделю или 2 или 3 или месяц»

**Thesis.** A blow on Binance alone is a hole in Binance's book: the price of the other exchange is the price it goes back to. A blow made on both is a move of the coin and runs over our stop. PS-1500 said so and was never counted: its events were those of an older cell, its files those of `public.bybit.com`, which now refuses us.

**What this page changes in PS-1500 / PS-1502.**
1. **Events.** All orders of the live cell 1504 (`new-days-freeze.md` § 2) on every contract, 1 October - 18 December 2026, four grids: about 3 311 orders and 1 321 lots a grid, 880 and 413 of them on the fine step. A lot has its $ and R at our own side's price as in the frozen book; an order without a fill is a zero.
2. **Source.** Bybit's prints from the vendor's recording, under the rules of PS-1516: next hour's file, the one-minute candle as the witness, `holed` events a row. Only the hours of the events are read: at most about 3 000 files.
3. **It is read before any $ of PS-1513**, whose rows `own` and `both` would give it away.

**Marks, all from PS-1500 as corrected by PS-1502:** `both` (up to the send), `both_known` (Bybit 40 ms old, 70 beside), `gap` and `gap_known` (less their median of the 10 minutes before), `first`, the clocks by day, «silent» and «not knowable» as rows of their own.

**The one test (PS-1502 item 9).** Does it matter at all: the fine step, lots, both sides together, R less the mean of side and month, `both` under against above one half; 95 % band by 3-day blocks, 4 000 draws, seed 1; 2.8 SE printed before the difference. A look with perfect knowledge, not a rule.

**The rule it would lead to, a row with its price, no word.** Our order rests at the extreme and about half of the lots are filled more than 20 ms after the blow. So: the order still resting when Bybit's own move is known (40 ms) and is at least half of the blow is taken back. Its row: lots removed, their R, the change of the $ on one 500 $ deposit, by month and side; the lots filled before that moment stay as they are.

**The owner's 90 %, a row, no word.** By thirds of `gap_known` and for `own` (Bybit moved under 2.5 %): win rate, R, plus over minus, МПП, МПУ, how often the price came back to Bybit's price before our stop, and within how many seconds. This says whether Bybit's price is an exit target; no target is run here.

**Blind first, before any $ or R:** events by kind and month, `holed`, silent, not knowable; how many lots are filled later than 40 ms; under 60 lots in the smaller of the two groups on the fine step the test is not read and every contract is only shown.

**Where next.** The test says yes and the row of the rule has a plus: the rule goes to the engine as its own section. The test says no: the other exchange is not the next step for this entry, and `own` / `both` of PS-1513 are expected to look alike. A win rate near 90 % at a third of `gap_known`: a page on the exit at Bybit's price, with the way the price went against us beside it.

## Drop basis
| what goes | whose notion | formula | checked as a detector | count removed |
|---|---|---|---|---|
| events on contracts Bybit does not list, or not in the vendor's list | ours: there is no second price | the name (PS-1513's table) | - | their own row with R, printed |
| LYNUSDT | the owner's (`В-356`) | the name | - | already out of the stored run |
| events that touch a `holed` minute, out of the test only | ours (PS-1516) | size, high or low differ from the one-minute candle | the critic's holes, 40 of 40 seen | their own row |
