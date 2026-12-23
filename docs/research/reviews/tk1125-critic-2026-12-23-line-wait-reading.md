# TK-1125 critic: the reading of the waiting rule and the one robot for the site (23.12.2026)

Object: `kb/task/TK-1125/line-wait.md` @ 26b4168ac, the verifier's record @ 4c27d45a5, PS-1491 / PS-1492, the coordinator's reading. My counts: stored lots of the wait cells (501 – 533, 601 – 633) and the flight cells (401 – 435), Rust reader `/data/tk1125/critic-high/src/` (`wait.rs`, `more.rs`, `split.rs`, `last.rs`), the 500 $ deposit granted anew. 1 Oct – 18 Dec 2026, seen days, LYNUSDT out, mean of four grids, real price, bands by 3-day blocks.

**Verdict: FIX, 8 edits (§ 6). The site gets `whole` (cell 504): +660 $ [356..1010], after the price of the choice ≈ 620 $ = 124 % of the deposit.** «The rules cannot be ranked» is false at one end and «the order of prints moves it more than the rules» is false altogether.

Scope vs owner words: «так ну ты это считаешь лучшим вариантом на данный момент?» - one cell, one number, its weak side; «и 4мс даже длинная задержка для колокации» - 2 ms stands beside; «Действительно ли причина в магическом числе» - § 3, five delays; «запрещено пользоваться пересидкой» - § 4, the holds.
Speed first: 173 036 stored lots read in 7 s on one core, 833 orders against the tape in 10 s on 3 cores; no engine run, no download, no lock.
Drop basis: 7 conditions, 7 checked as detectors, 0 only label (tie, resend, arrival, choice, queue at the price, delay, days).
False positive: `whole` less plain, +282 $ [51..535] in the note, is measured against an unlucky row; fairly +182 $ [−127..474].
False negative: «only the delay can be ranked» would throw away a real ranking: `whole` less N = 8 is +397 $ [146..685], on source 4 % +581 $ [296..916].

Reproduction: 659 for 660, 387 for 378 (plain), 537 for 527 (N = 1), 528 for 529 (N = 2), 450 for 450 (cell 403). The gaps are one common charge for an unknown exit (0.76 %) instead of one a volume band.

## 1. `whole`: is there a look ahead?
**No. The honest number is 660 $ to 724 $, not 724 $ alone.**
- The stamp m means [m, m + 1). The robot sends when m is over, at m + 1.0, and arrives at m + 5.0. The engine puts all prints up to m + 4 before the order and the first possible fill at m + 5. That is the same moment.
- The lots say so too: no fill of cell 504 is earlier than 5 ms after the bounce print. The code settles it; the verifier's replay equals every fill, so I made no second one.
- 660 holds if the robot closes the millisecond by the clock of the exchange. If it waits 1 ms from the bounce print it arrives between m + 5 and m + 6: 660 to 724, middle 691 [356..1066].
- The after tie (810) lets the order in at m + 4.0, before it was sent. **For `whole` that column is out of reach and must go.**
- Resend after a rejection: sent at a print's stamp with the whole ms of it read. The same small look ahead in every row (verifier: +7 and −32 $), so it does not favour `whole`. The exit is common to all rows.
- For the plain order it is the other way round. It leaves inside its ms, so its truth is a mix of the two ties: 509 [128..926], not 378.

## 2. The three columns are three delays, not three opinions
After tie at 4 ms = arrival at 3 ms; engine tie = 4 ms; «1 ms later» = 5 ms (cell 503 equals the stored 5 ms cell 407 in sum and in count). A column flips **all** blows at once. In truth each blow has its own fraction of a ms, so I drew the arrival by a coin for each blow (875 of them, the same coin for all grids and rules, 1 000 draws, deposit anew):

| rule, source 5 % | arrival 3 or 4 ms (`whole` 4 or 5): mean, one SD | arrival 3, 4 or 5 ms | days: band of the mean |
|---|---|---|---|
| plain | 510 ± 54 | 525 ± 63 | [128..926] |
| `whole` | 691 ± 47 | 728 ± 54 | [356..1066] |
| N = 1 | 533 ± 51 | 538 ± 59 | [189..907] |
| N = 2 | 584 ± 33 | 561 ± 41 | [267..940] |
| N = 8 | 331 ± 6 | 333 ± 6 | [82..597] |

- **The unseen order of prints is worth ± 50 $; the rules span 660 to 313 $; the days ± 330 $.** The days are the bar, not the millisecond.
- `whole` is above plain in 99 % of the draws. By days it is not proven.
- «380 – 810» joins the lowest column of one rule with an impossible column of another.

## 3. What can be ranked
| difference | source 5 % | source 4 % |
|---|---|---|
| `whole` − plain, fair arrivals | +182 [−127..474] | +174 [−160..531] |
| the same, mean of delays 2, 4, 5, 8, 50 ms | +176 [−10..353] | +226 [12..448] |
| `whole` − own cancel (on the site) | +209 [47..388] | +277 [70..505] |
| `whole` − N = 1, fair arrivals | +159 [22..300] | −1 [−239..243] |
| `whole` − N = 8, mean of three arrivals | +397 [146..685] | +581 [296..916] |
| N = 1 − plain, mean of three arrivals | +11 [−206..196] | +254 [97..425] |
| plain, 2 ms − 4 ms, ties averaged | +687 [352..1071] | +1 082 [619..1595] |
| plain, 4 ms − 8 ms, ties averaged | +143 [−106..415] | +474 [126..866] |

- **Yes:** long waits (N = 8, 20) lose; 2 ms beats 4 ms.
- **Direction, no proof:** `whole` over the site's robot (2.8 SE is 248 $, the difference 209 $; seven rivals). It is above plain at all five delays on both sources, but those are the same blows.
- **No:** N = 1, N = 2 and plain among each other; 4 against 5 ms (−177 [−400..48]); 4 against 8 ms on source 5 %. So «the delay can be ranked» holds for 2 ms only.
- «At 2 ms every wait costs» is true for N = 2 and 8, false for `whole`: 1 218 against 1 120 $, +99 [−154..370].
- No magic number: `whole` makes 1 218 / 659 / 723 / 573 / 259 $ at 2 / 4 / 5 / 8 / 50 ms (the exit slower too; at 50 the band crosses zero, [−76..640]). The plain order at 4 ms is the unlucky point: 634 / 378 / 566 at 3 / 4 / 5 ms.

## 4. One robot for the site
**`whole`, cell 504.** The reasons that do not look at sums:
1. It is the only row whose stored order is exactly one a robot can send; every other row hides a coin of ± 50 $.
2. It takes nothing back in flight. The site's robot does: its cancel 1 ms late makes 318 instead of 443 $.
3. My record of 22.12 (order in flight, § 4) called it doable before this run.

**What must be said:** PS-1492 puts `whole` «beside», so the choice came after the sums. The registered rule gives N = 1 on source 5 %, and only by luck: its spread of 2 $ comes from 168 trades a grid that differ. Re-drawn, N = 1 moves by 51 $, plain by 52. Measured so, the rule gives N = 4 on both sources (24 against 52; 28 against 73): 457 $.

**The price of the choice:** the best of two months, read on the third, is `whole` three times of three under each tie: no loss. Re-drawing the days over eight rows: 36 – 43 $. On source 4 % the choice jumps (873 becomes 726). I take 40 $ off.

| real price | `whole` (504) | on the site now (403) | N = 1 (507) |
|---|---|---|---|
| $ on 500 $ | **660** [356..1010] | 443 [163..737] | 527 [172..938] |
| after the choice | **≈ 620 = 124 %** [316..970] | – | – |
| trades, won | 365, 51 % | 319, 49 % | 400, 48 % |
| win / loss | 1.68 | 1.64 | 1.62 |
| drawdown, mean / worst grid | 43 / 46 $ (9 %) | 44 / 45 $ | 53 / 56 $ |
| Sharpe | 8.3 | 6.2 | 5.7 |
| long | 410 [171..745] | 306 [84..630] | 372 [101..720] |
| short | 250 [56..463] | 144 [−78..368] | 155 [−86..416] |
| Oct / Nov / Dec to 18 | 435 / 125 / 100 | 308 / 56 / 86 | 345 / 90 / 92 |
| best / worst move in the trade («мпп» / «мпу») | 3.41 % / 1.60 % | 3.11 % / 1.63 % | 3.12 % / 1.59 % |
| without ten best, without two coins | 403, 345 | 197, 215 | 266, 258 |

- The grids agree: 650 / 642 / 665 / 678 $; the page draws grid 0: 367 trades, 650 $, drawdown 39 $.
- No sitting out of losses: a lost trade is held 1 s at the median (9 of 10 under 9 s), a won one 10 s. Worst trade −17.5 $ = 3.5 % of the deposit. The bar of 1.5 for win / loss is met.
- **The weak side:** October is 14 $ a day, November and December 4.7 $. And 437 of the 687 $ before the deposit limit come from fills in the first 10 ms after the bounce, where 4 ms must hold in the busiest moment of the coin. At 8 ms `whole` still makes 573 $ [214..989], the plain order 313.

## 5. The sentence for the owner (33 words)
«Лучший на эти дни: дождаться конца миллисекунды отскока и поставить лимитку на край. С 1 октября +660 $ на 500 $ (с поправкой на выбор ≈620 $, 124 %), просадка 43 $, две трети — октябрь; дни уже виденные.»

## 6. Edits
1. The reading → "The robot's sum at 4 ms is 510 $ for the plain order and 660 – 724 $ for the one that waits for the end of the millisecond. The unseen order of prints is worth ± 50 $, the days ± 330 $. Waits of 8 ms and more lose; 2 ms beats 4 ms; the small rules among each other are not told apart."
2. Column heads → "arrival at 3 ms, 4 ms, 5 ms", not "engine tie, after tie, 1 ms later".
3. Row `whole` → "660 – 724 $; the after tie is out of reach for it".
4. Row N = 0 → "378 $ is its lowest point; between the ties 509 [128..926]". «+282 [51..535]» → "+182 [−127..474] against the plain order between its ties".
5. «source 5 % N = 1» → "by the letter N = 1; its spread of 2 $ is chance (168 trades a grid differ, 51 $ when re-drawn); re-drawn, the rule gives N = 4 on both sources".
6. «At a 2 ms entry waiting costs» → "N = 2 and N = 8 cost; `whole` does not: +99 [−154..370]".
7. The Chronicle → "The site shows `whole` (cell 504). Chosen on 23.12 after the sums were seen, because it is the only row a robot can send exactly as stored; price of the choice 40 $. The registered N = 1 (527 $) stands beside."
8. The page → cell 504 in place of 403, with one line: "at 2 ms 1 218 $, at 8 ms 573 $, at 50 ms 259 $".

## Development
**Not the queue.** Of 463 orders of grid 0 that were never filled only 10 were touched at their price. Being first in the row adds at most 10 trades to 370; every fill had the price go through it. What decides is whether the order lies there before the **second hit**: 87 of 370 fills come 1 ms after the arrival, 139 within 6 ms.

**Being in time, not a better price.** The 2 ms order less the 4 ms order: +492 $ [258..773] from 74 blows a grid that only it enters, −67 $ from 21 that only the slower one enters, +256 $ [41..467] from another fill in the same blow.

**The one count:** the time from the bounce print to the second hit, for every blow of 5 % and more on the tape, with the result of an entry at the extreme by exit P. One curve «$ against ms», summed from the right it gives every delay without an engine run. One mark beside: is the second hit the same burst (no pause over 5 ms since the blow) or a new one.
- Power: a fast fill swings by 7.6 $. With 270 of them (the 2 ms row) the mean is told from zero at 1.3 $; seen 3.2 $: enough. Hits at 1 – 4 ms (≈ 150) against 5 – 10 ms (≈ 100) only from 2.7 $ a trade apart; a single millisecond never.
- What it changes: if the money sits in the same burst, 2 ms and a robot nearer to the exchange are worth more than any rule of the entry. If it sits in new bursts, `whole` at 8 ms is nearly as good and speed need not be bought.
- Second, only if cheap: fills 11 – 50 ms after the bounce lose in 10 of 11 rows of source 5 % that have them (`whole` −63 $ [−124..−6] on 28 trades a grid). Seen after the fact, one of three classes: a hypothesis, no rule.

## Not checked
The bands of cell 403 with a late cancel (its 318 $ is quoted, not recounted); how long 4 ms holds in a burst (no stored measurement); source 4 % for the site; other prices of the exit for the differences of § 3.
