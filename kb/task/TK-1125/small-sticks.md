# TK-1125 H-633: version 4 with the 3 - 5 % sticks added (row, rule and count plan, pushed before any number)

Owner: «ну давай ещзе поищешь взлом для сокращения риска и наверно все будем думать над запуском в прод» · «ключевая задача — это убрать фиксированные 5%» · «13% просадка мне не нравится» · «меня интересует всегда просадка и риск ревард» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии» · «только если пробуешь не упарывайся жестко. сначала мвп собирай».

**Thesis.** The 3 - 5 % sticks caught by an order that lives 20 ms are lots of the same quality as the 5 % ones and fall on other minutes; more independent small bets carry the same income on a smaller largest fall, and the fixed 5 % goes.

**Base (the ruler).** Version 4 with a third off at +2.5 %, repaired stop charge, 4 ms, 500 $ a grid. Largest fall % of 500 $ / risk-reward / $: February - July 10.1 / 1.96 / 4 608; 1 October - 18 December 9.5 / 2.12 / 1 477. At 8 ms 17.6 / 1.63 / 2 802 and 8.1 / 1.86 / 830 (`post-only.md`, top).

**What was seen before.** H-539 (`quick-small.md`) found 3 % / 20 ms on 1 October - 18 December with version 1's order at the extreme and closed it there (collapse at 8 ms: 192 $ against live's 575). No February - July row under 5 % with a short life was found: `bounce-grid.md`'s February - July cells are all 5 %, `recheck-map.md` (blow 3 and 4 %), `all-coins.md` (blow 4 %) and the other blow-size pages were made before February - July was opened (`new-days-result.md`), and no script under `tools/p42/tk1125/` with February dates sets `be` below 5. Pages and scripts were searched, nothing more.

## The row (one cell of values; no grid of borders or lives)

- **S** = version 4's order for list coins: 0.05 % short of the extreme, bounce 2 %, post-only by the crossed list (`bx=4`), size by the book behind, stop a quarter of the blow, a third at +2.5 %, the rest on the colour, limit at the stop 100 ms, repaired charge. No still-coin long.
- The blow is **3 % or more and under 5 % at the send** (reference print to the extreme of the send that filled). Engine cell: version 4's cell with `be=3`, one order a stick (60 s quiet from the first 3 % print).
- The order **lives 20 ms from its arrival**: the engine's lot is kept only if it filled 20 ms or less after the arrival (a sieve, as version 4's 1 s life). A send refused and sent again has its own 20 ms. H-539's engine clock ran from the blow print instead: this row is not H-539's.
- A stick that later reaches 5 % still gives version 4 its own lot by its own rule.
- **SET** = version 4 + S in one 500 $ deposit a grid, first come first served, never over 500 $ out. **One lot a coin and side at a time** between the two streams: S is not taken while a lot of version 4 or of S is open on the coin and side; a lot of version 4 is not taken while an S lot is open on it. Version 4 against itself is unchanged. The $ of version 4's lots that S pushes out are printed.
- **SET-half** = S at half size. Nothing else.
- Flights 4, 6, 8 ms (the MACD exit flies the same). February - July is the reading; October - December is where the lever was found.

## Rule (before the $)

**Bad case** = the largest fall of closed $ that one in twenty of 4 000 redraws exceeds (1 000 a grid, no shared seed; blocks of 3 days that start on any day, the range's end wrapping), as in `size-weight.md`.

**Paired draws:** 2 000 redraws of the range's days in such blocks, the same days for version 4 and for the set; in each, both rows' $ and bad case are counted anew (the bad case by redrawing that draw's own blocks). The mark is the share of draws where the set's $ per $ of bad case is above version 4's.

A set is **kept** if at 4 ms: the share is 80 % or more on February - July, above 50 % on October - December, and its risk / reward is 1.8 or more on both. At 8 ms: if its $ per $ of bad case is below version 4's own at 8 ms, the row is marked «only on a line of N ms or less», N from the 4 / 6 / 8 ms curve. SET-half is read by the same rule.

**The bar, checked before the S $ are read** (from version 4's stored lots and the S count alone). A planted lever: as many lots as S has, drawn from version 4's own, moved by a random number of days (round the range), so they are of version 4's quality on other minutes; 200 plantings. Printed: how often the rule passes it, and how often it passes the same lots with half their edge and with none. «Not kept» means only «not shown» as far as the first figure is low.

## Count first (no $)

S lots a grid: by month, side, coin; the share on a coin and minute where version 4 has a lot; time from arrival to the fill (≤ 1, 2 - 4, 5 - 10, 11 - 20 ms) and the share within 4 ms. **Under 100 lots a grid on February - July: stop and say so.**

## Tables (after the count)

Largest fall % / risk-reward / $ first, then bad case, won, worst lot, longest losing run, mean win and mean loss in R (МПП / МПУ), months; long, short, all apart; the S lots alone in R and $; without the ten best sticks; blows of 3 - 4 and 4 - 5 % as a label.

## Gates and run

- The 5 % cell of the pass (same engine, same lists) equals H-621's lots on both ranges and four grids, before and after the exit news.
- The reader gives version 4 4 608 | 1 477 $ at 4 ms before an S row is read.
- Version 4's lots are H-623's stored ones (cells 8504 / 8506 / 8508, srv `/tmp/tk1125-es`); S's cells are new. Crossed list: H-623's last list, then the new cells' own sends judged, up to three passes (a third one if the second finds over 10 % new).
- Days: 1 February - 31 July and 1 October - 18 December 2026, four grids. No other day is read (August - September not read for this lever). LYNUSDT out. Fees 0.014 / 0.035 %. Seen days: a candidate at most.
