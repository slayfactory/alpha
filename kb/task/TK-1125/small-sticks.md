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

## Result (28.12; seen days; verified, not read by a critic: a candidate at most)

**Best working variant: version 4 + S (SET) on a line of 4 ms.** At 6 and 8 ms it is worse than version 4 alone on October - December, so SET and SET-half are both marked **«only on a line of 4 ms or less»**.

Largest fall % of 500 $ / risk-reward / $ / $ per 1 $ of bad case:

| line | row | February - July | October - December |
|---|---|---|---|
| 4 ms | version 4 | 10.1 / 1.96 / 4 608 / 84.9 | 9.5 / 2.12 / 1 477 / 26.7 |
| 4 ms | SET | 10.7 / 1.90 / 8 172 / 140.1 | 10.2 / 1.99 / 2 040 / 34.0 |
| 4 ms | SET-half | 9.4 / 1.86 / 6 217 / 131.9 | 10.6 / 2.05 / 1 609 / 27.3 |
| 6 ms | version 4 | 12.4 / 1.83 / 3 789 / 52.6 | 11.4 / 1.98 / 1 011 / 15.7 |
| 6 ms | SET | 11.3 / 1.78 / 6 730 / 100.8 | 12.2 / 1.85 / 1 169 / 13.8 |
| 6 ms | SET-half | 10.1 / 1.75 / 5 133 / 84.7 | 10.6 / 1.90 / 943 / 13.6 |
| 8 ms | version 4 | 17.6 / 1.63 / 2 802 / 26.7 | 8.1 / 1.86 / 830 / 14.2 |
| 8 ms | SET | 20.1 / 1.62 / 4 631 / 42.5 | 13.5 / 1.84 / 805 / 7.9 |
| 8 ms | SET-half | 18.9 / 1.62 / 3 623 / 37.5 | 9.9 / 1.89 / 664 / 8.4 |

**The rule at 4 ms** (share of paired draws with more $ per bad case than version 4; need 80 % / over 50 %, risk-reward 1.8 on both): SET 99.6 % / 87.0 %, 1.90 / 1.99 - **kept**; SET-half 97.1 % / 59.6 %, 1.86 / 2.05 - kept. At 6 ms SET 99.9 % / 20.9 %, at 8 ms 97.6 % / 1.1 %.

**The bar** (`small-sticks/bar.tsv`): planted lots of version 4's own quality passed the whole rule in 100 % of 200 plantings; with half their edge in 0 % (the October - December condition alone 54 %); with none in 0 %. Each planting is read by 300 paired draws of 100 redraws a grid, not the rule's 2 000 of 250.

**What works.**
- S is mostly other minutes: 1 434 lots a grid against version 4's 1 511 on February - July (18 % on a coin and minute of version 4), 423 against 497 on October - December (29 %). It pushes out 107 / 57 version-4 lots worth 358 / 267 $ (on October - December 55 by the open S lot, 2 by the 500 $).
- At 4 ms the set earns +77 % and +38 % in $ at a slightly higher fall (+0.6 and +0.8 points) and slightly lower risk-reward. Arithmetic, not a run: scaled to version 4's $, the largest fall would be 6.0 % instead of 10.1 and 7.4 % instead of 9.5.
- Without the ten best sticks: 7 922 against 4 362 $ and 1 816 against 1 237 $.
- Short and long both add (`rows-4ms.tsv`, with months: every month of SET is above version 4's).

**What does not.**
- «Same income on a smaller largest fall» is not shown as run: at full size the fall is not smaller. SET-half is smaller only on February - July.
- Many S orders rest although the last print at their arrival was already past our price: 174 of 418 S lots a grid on October - December and 170 of 1 417 on February - July, 0.23 and 0.27 R a lot against 0.63 and 0.88 for the rest (verifier). Without them SET is still above version 4: 10.7 / 1.90 / 8 037 and 10.5 / 2.09 / 1 944 $ (paired share 99.5 and 98.4 %). A check, not a rule: at the send nobody knows whether the print will be past.
- «Lots of the same quality»: February - July yes (0.81 R a lot against 0.68), October - December no (0.47 against 0.65).
- The fixed 5 % does not go: S stands beside version 4 with its own 20 ms life.
- The speed: the S lots alone on October - December earn 831 $ at 4 ms, 419 at 6, 249 at 8 (in SET). 74 % (February - July) and 92 % (October - December) of them fill within 4 ms of arrival.
- Risk: the worst lot is -42 $, twice version 4's. A small stop gives a large size, and a gap goes through it: PIEVERSEUSDT, 20 April 05:00 UTC, stop 1.2 %, the sale about 10 % above the entry (net -10.4 %) 0.23 s after the fill. SET-half's worst is -21 $.

**By blow size (a label, chosen after seeing, not a row), R a lot at 4 / 6 / 8 ms:** blows of 3 - 4 %: February - July 0.82 / 0.72 / 0.53, October - December 0.42 / 0.15 / 0.05; blows of 4 - 5 %: 0.80 / 0.73 / 0.62 and 0.55 / 0.42 / 0.40. What dies with the line on October - December is mostly the 3 - 4 % part.

**Next step.** Measure the real time from our send to the arrival on Binance from the machine that would trade: the row lives or dies between 4 and 6 ms. A row «S of 4 - 5 % only» would be a new try on seen days and needs naming before it is read.

## Count (no $, 4 ms; `small-sticks/count.tsv`)

| | February - July | October - December |
|---|---|---|
| S lots a grid / version 4 | 1 434.5 / 1 511.5 | 423 / 496.75 |
| blow 3 - 4 / 4 - 5 % | 885 / 549.5 | 274 / 149 |
| long / short | 814.5 / 620 | 181 / 242 |
| fill after arrival ≤ 1 / 2 - 4 / 5 - 10 / 11 - 20 ms | 409 / 655 / 319.5 / 51 | 307 / 80 / 25 / 11 |
| coins, the largest | 106, SIREN 81 | 51, EVAA 52 |

The count was taken at 4 ms only. Over the floor of 100 lots.

## Checks

- Engine gate: the 5 % cell of this pass equals H-621's lots on both ranges and four grids, before and after the exit news (12 «equal» lines a range, no difference).
- Reader gate: version 4 4 608 | 1 477 $ at 4 ms; at 8 ms 2 802 | 830 $, as `post-only.md`.
- Ten S lots of SET by hand against the raw tape (`tools/p42/tk1125/small-sticks/hand.py`; five largest wins, five largest losses): each blow 3 - 5 %, the fill on the first print through our price within 20 ms, the exit print as booked.
- February - July has 28 S lots a grid whose exit no book priced (86 $) and 18 whose send had no picture of the book (57 $) (verifier).
- Verifier: LAND (`docs/research/reviews/tk1125-verifier-2026-12-29-small-sticks.md`): its own deal and its own fills from the prints agree.
- Not checked: the queue at our price (a print through it is the fill, as in version 4); the critic's record is not in yet.

## How it was run

- srv, `tools/p42/tk1125/small-sticks/engine.sh` then `reader.sh`; cells 3504 (gate), 3704 / 3706 / 3708 (S at 4 / 6 / 8 ms). Lots: srv `/tmp/tk1125-ss` (`out-tables-4|6|8/lots.tsv`, not in git; the dealt lots of 4 ms are 4.5 MB). The raw files there are 3.87 GB and `/tmp` on srv is memory: a restart of the machine takes them, and version 4's own in `/tmp/tk1125-es`.
- Deviations: the judge was restarted once (the data key was missing from the unit); the crossed list was seeded from H-623's last list, two passes (3 and 6 new refusals in the second); February - July judge books were seeded from H-623's; version 4's lots at 6 and 8 ms are H-623's stored ones; the reader ran one flight at a time (the three together ran out of memory).
