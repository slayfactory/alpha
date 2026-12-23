# Leaving in plus by a resting order (TK-1125, H-470; draft, not registered, not run)

**Put aside, 23.12.** The critic's count on the stored books (`docs/research/reviews/tk1125-critic-2026-12-23-exit-limit.md`, FIX with nine texts, not yet put in below): 87 $ of 1 001 with every order filled; our side falls a spread first in 51 % of the exits and then costs 2.3 spreads, so about 66 % of the $ must fill to pay even and 74 % for a word, the books show 49 - 60 %. No fill was counted on prints. Taken up again only with his texts in and his blind gate first; what he would try instead: an order that already stands in plus when the bar ends.

**Owner words.** «пока продолжай покать перекапывать» · «таймер мне совсем не нравится. лучше макди покрути» · «запрещено пользоваться пересидкой как взломом системы» · «высокое соотношение риск прибыль удобнее держать при сбалансированном стопе» · «меня че напрягает что ноябрь декабрь мелкий процент».

**Thesis.** At the MACD signal the price has come back and trades both ways: a buyer comes as often as a seller. A post-only order one step inside the spread is first in the queue, pays 0.014 instead of 0.035 % and sells a spread higher. It loses when the price runs away before a buyer comes. The entry, the stop, the risk and the number of trades do not change.

**What is known (seen days 1 Oct - 18 Dec 2026, cell 1504, fine step, one 500 $ deposit, 216 MACD exits a grid, 1 001 $).** Fee 13 $; last print less our price 27 $; the far side of the book 37 $ on the 105 exits with a book then stored, about 75 - 100 $ for all with the fee (model). The first print after the exit is 28 $ worse than the last before it: the price is on its way against us. The stop gate (PS-1512) has the first book 100 ms later for MACD exits at +22 $ of four grids / 4 on every contract: no drift against us by then. On the old ladder +611 [39..1 139], another entry. No fill model has been run.

**Object.** All MACD exits (`how` 30) of the corrected base (`/data/tk1125/thin-window/walk-run-db.tsv`), every contract; MAIN = fine step (day before), deposit lots (`first_come` 1). Books and prints as stored for the stop gate. Stops are not touched.

**The order.** At the signal print the robot reads the last book stamped at or before it. It sends a post-only order of the whole lot, in the market 4 ms later:
- **`inside` (MAIN):** one price step better than the best far price; if the spread is one step, at the far price.
- `join` (row): at the best far price, behind what stands there.
If by the first book at the arrival our price would cross, the exchange refuses it: market order, 4 ms more, first own-side price then.

**Fill, by the careful side.** Prints strictly beyond our price fill us by their size, summed. Prints AT our price fill us only after the $ standing at that price in the first book after the arrival have printed (`inside`: what others put there first; nothing if the level is empty). Somebody steps in front of us at a better price: we wait, prints at his price do not count. Partly filled: the rest goes on by the same rule.

**Giving up, no clock.** Market order for the rest when our own side's best price has gone against us by the spread read at the signal (what the order tries to earn is what it may lose), or at the trade's stop. Known 4 ms late, 4 ms in flight: the first own-side price after both. A tape's end counts as market at the last own-side price.

**The word, one, 95 % (3-day blocks, 4 000 draws, percentile band, seed 1):** the $ of the deposit with `inside` less the $ without, fine step, above zero. The deposit is busy until the last part is out; blows missed by that are taken off. 2.8 SE printed first.
**By `В-363`:** exits in plus and in minus are printed apart; if the gain on exits in minus is over a third of the whole, the word is not given.

**Rows.** `join`; every contract and the coarse step; give-up at 0.5 and 2 spreads; 3 s in place of the give-up (the bank's first form); 2 ms; share filled, at which ms (median, 90 %), $ on the filled and on the given up; months; long / short; МПП, МПУ, drawdown, worst trade; the public fee 0.02 / 0.05 %; fill only strictly beyond our price.

**Self-deception.** 1. The robot's own order changes the tape: a taker who would have paid the far price pays ours, one who watches the spread may step in front; the first is in the fill rule, the second is a risk no print shows. 2. A book 10 - 100 ms old may show a far price that is gone: the refused share is printed. 3. Seen days: a yes is a candidate for the engine and a row of the honest look, not a change of the frozen book. 4. The fill at the far side is conditional on a buyer: the $ of the given up are printed beside the $ earned.

**What each answer leads to.** Yes: the exit order goes to the engine as its own key, and to Test 0 (does the queue behave so). Not told apart with a point over 30 $: the smallest live orders decide, not another cut. No: the market order stays, H-470 is closed with the reason (who runs away and how fast).

## Drop basis
| what goes | whose notion | formula | checked as a detector | count removed |
|---|---|---|---|---|
| LYNUSDT | the owner's (`В-356`) | the name | - | printed |
| exits without a book within 1 s of the signal | ours | no book, frozen book | share by month and step | printed; over 15 % = not read |
