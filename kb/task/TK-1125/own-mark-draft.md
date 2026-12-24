# TK-1125 / H-543: our own mark price, known before Binance prints it (before the read)

Owner, 24.12.2026: «можно ли собирать свой марк?» · «возможно ускорение марк прайса это и есть наш взлом?» · «только наверно надо выфснить ведущий спот более ликвидный. или агрегат. хз». Earlier: «давай развивать тему в сторону спотов если речь про марк прайс значит механика на спотах».

**The mechanics.** Mark = the median of three: index x (1 + funding x the time left), index + the mean gap «middle of the futures' best prices less index» of the last 30 s (one point a second), the futures' own last price. Checked live on 24.12 (70 s, 517 coins, a calm market): rebuilt from the public index and quotes it is 0.009 / 0.042 / 0.084 % off the printed one at 50 / 90 / 99 of 100; the index rebuilt from its public parts 0.009 / 0.093 % at 50 / 90 (70 readings, 16 coins). The parts and their weights are public for today only (`/fapi/v1/constituents`): POWERUSDT Binance Alpha 0.45, our own futures 0.27, Gate and Bitget 0.14 each; EVAAUSDT own futures 0.50.

**What follows, a guess until counted.** In a stick the futures' price is far, the first number stands at the index, so the median is the second: index + the mean gap, and that mean walks by a thirtieth of the gap every second even when no spot moves. Two parts of the next row can then be known before it is printed: the walk of the mean (from our own quotes) and the own futures' share in the index. The third, the spot of other venues, comes with their distance.

**Row.** Vessels «wins» (the wall of H-537 followed in time) and «small-minuses». **Thesis.** See: every part of the next mark row before Binance prints it. Do: move the order before the wall ahead of the row. Why: the wall is drawn by a printed row once a second and reaches a robot later still; H-537 held by one account makes 445 / 554 / 654 $ with the row 500 / 250 / 95 ms late. If it is false, the row cannot be foretold in a stick better than by the last one, or a row known sooner brings no money.

## Step 1. The ceiling (money, seen days; a look into the future on purpose, never a rule)
The held cell of H-537 (`wall-stand.md`: 1.5 % before the wall, armed within 8 %, 2 500 $, 4 ms, size cut, exits at the book) with the row known at its stamp + 250 ms and + 95 ms (gate: 554 and 654 $), + 0, and **500 and 1 000 ms before its stamp**. Read: $, drawdown, $ at the drawdown of the + 250 cell, R a lot, fills kept, every contract and the fine step; beside live on one deposit.
**Word:** the ceiling «is worth building for» if the row 1 000 ms before its stamp gives at least 100 $ (20 % of the deposit) more than + 95 ms at an equal drawdown on one of the two sets. Otherwise the money of a faster mark is only what lies between 250 and 95 ms, and steps 3 and 4 are not done.

## Step 2. What can be foretold (blind: no order, no $)
Rows of the vendor's mark stream from 10 s before to 60 s after the first print 1 % away, on blows of 5 % and more, 1 October - 18 December, LYNUSDT out. For every row the error of its value foretold 4 ms, 100 ms, 500 ms and 950 ms before the stamp:
- a. the last printed row (what H-537 does now);
- b. the formula, index held, the mean gap from our own quotes (stored books);
- c. b with the own futures' share in the index moved (today's weights);
- d. c with the spot of the venues we hold (step 3), each as late as its distance.
Printed: error in % at 50 / 90 / 99 of 100, the share of the row's own move that is foretold, by seconds from the blow, by the size of the blow, rises and falls. Gate: with all parts at their stamp the formula gives the printed row back; the length of the mean (30 s) is checked on the first week of October, because Binance changed it twice in 2025.

## Step 3. Who leads (his question)
Venues whose spot tape can be had for these days: OKX, Bybit, Bitget, Kraken, Binance (the vendor), Gate (its own public archive, to be checked). Not to be had: Binance Alpha, KuCoin, MEXC, Coinbase; they are named with their weight. On blows of 5 % of coins with two and more of these venues: ms from the futures' first 1 % to each venue's first 0.5 % and first 2 %, which one is first and how often, the venue's own turnover of the day before, and the part of the index's move in the next 1 / 2 / 5 / 10 s that each venue's own move at the send foretells beside the weighted sum of all. **Read:** «one leads» = the same venue is first in over half of the blows of its coins and foretells the index better than the weighted sum; «the more liquid leads» = the venue with the larger turnover is first in over half; else «the sum».

## Step 4. Only if 1 says yes and 2 foretells
The held cell of H-537 with the best of b - d in place of the row, each part known when it can be known: one cell, paired against + 250 ms and + 95 ms, 3-day blocks.

Tries: five delays in step 1 (one word), no try in 2 and 3, one cell in step 4. Seen days: at most a candidate.

## Not in it
The liquidations, which are called by the mark and not by the last price: a mark known sooner says who is thrown out next second. A page of its own if step 2 foretells.

## Drop basis
| condition | whose | formula | checked as a detector | removes |
|---|---|---|---|---|
| LYNUSDT | his (В-356) | by name | not needed | rejects |
| the time Binance had shut new positions before a delisting | the exchange's | its notice, as in H-537 | H-537 | as in H-537 |
| no book, no mark row | ours | the vendor's files | blind count | counted, beside |
| no known weights (3 coins) | ours | today's `constituents` | H-535 | out of c and d, counted |
| venues without a tape | ours | the vendor's list | step 3 | named with their weight |
