# TK-1125 H-621: the four versions with the post-only rule an exchange has

Owner: «не забывай проверять себя в спеке на хуйню» · «какие то невероятные цифры. заливай сделки будем изучать их» · «меня интересует всегда просадка и риск ревард» · «убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит».

## The stop's charge, repaired (28.12, seen days; not verified)

**The fault.** The limit at the stop was judged taken at its arrival by the exit's own print alone, while the lot was charged the book's price. A book worse than the stop is a price a limit cannot pay (the critic of H-632, `docs/research/reviews/tk1125-critic-2026-12-28-second-order.md` section 3).

**The rule now** (fixed before any $; `looks/src/assembly/read.rs`, `limit_sale`; the same for a limit at an offset): the limit takes at its arrival only if both the exit's print and the price the lot is charged are at the limit or better. Otherwise it rests and fills as before (prints a step beyond it, our share), the rest to the market after the wait. Nothing else changed. The charged price is read back from the lot's net.

**Version 4 with a third off**, one 500 $ deposit, a grid. Largest fall of closed $, % of 500 $ / risk-reward / $:

| range, delay | before | after |
|---|---|---|
| February - July, 4 ms | 10.3 / 1.78 / 4 404 | **10.1 / 1.96 / 4 608** |
| October - December, 4 ms | 9.7 / 1.87 / 1 377 | **9.5 / 2.12 / 1 477** |
| February - July, 8 ms | 18.1 / 1.53 / 2 645 | **17.6 / 1.63 / 2 802** |
| October - December, 8 ms | 10.4 / 1.73 / 764 | **8.1 / 1.86 / 830** |

| after | side | fall % / R / $ | worst lot $ | longest losing run |
|---|---|---|---|---|
| Feb - Jul, 4 ms | all · long · short | 10.1 / 1.96 / 4 608 · 9.9 / 1.95 / 3 059 · 8.3 / 1.95 / 1 549 | -20.6 · -20.6 · -12.5 | 8 · 7 · 6 |
| Oct - Dec, 4 ms | all · long · short | 9.5 / 2.12 / 1 477 · 7.3 / 2.14 / 857 · 5.2 / 2.07 / 619 | -16.7 · -16.7 · -10.3 | 9 · 4 · 7 |
| Feb - Jul, 8 ms | all · long · short | 17.6 / 1.63 / 2 802 · 13.1 / 1.64 / 1 738 · 10.3 / 1.62 / 1 064 | -32.1 · -29.8 · -32.1 | 12 · 11 · 8 |
| Oct - Dec, 8 ms | all · long · short | 8.1 / 1.86 / 830 · 8.8 / 1.94 / 571 · 9.3 / 1.73 / 259 | -25.3 · -25.3 · -18.4 | 9 · 6 · 9 |

Months, $, before → after:

| delay | 2 | 3 | 4 | 5 | 6 | 7 | 10 | 11 | 12 |
|---|---|---|---|---|---|---|---|---|---|
| 4 ms | 283 → 285 | 482 → 516 | 1 183 → 1 265 | 800 → 839 | 1 046 → 1 073 | 610 → 630 | 749 → 828 | 409 → 417 | 219 → 231 |
| 8 ms | 164 → 182 | 235 → 258 | 729 → 756 | 554 → 565 | 637 → 685 | 326 → 356 | 406 → 456 | 238 → 249 | 120 → 124 |

**Changed lots** (dealt lots whose print was at the stop or better and whose charged price was not), a grid: 4 ms 120 and 53, 8 ms 102 and 40 (February - July, October - December). Version 4's $ move by +204 and +99 at 4 ms, +157 and +66 at 8 ms. The critic counted 112 / 53 and 94 / 40 lots and 4 596 / 1 477 $ with the tape's shares; the difference on February - July (8 lots) is not traced.

**Version 1 did not move by a cent** (versions, months and bands, both delays). Every version's rows: `post-only/repaired/`, `post-only/repaired8/` (the old `final/`, `final8/` stay). The other tables of this page and of the later pages stand on the reader before the repair.

**H-632's three rows against the bigger first order, 4 ms** (set / bigger first, $): February - July A 4 974 / 5 600, **B 4 851 / 4 515**, C 4 949 / 5 526; October - December A 1 477 / 1 636, B 1 538 / 1 659, C 1 436 / 1 647. No row passes on both ranges, as before (`second-order.md`).

## Plan and reading rule (pushed before any $)

**Claim.** The engine refuses a post-only send when the last print before its arrival is beyond its price; an exchange refuses it only when the other side's best quote crosses or equals it. So the engine drops orders that would rest while the stick still flies, and the stored $ of every version stand too high.

**Engine.** New value `bx=4` (`src/wickentry/blow.rs` `flight_fill`): a send that arrives rests unless it is on the crossed list (`--crossed-file`, `wickentry/crossed.rs`), whatever the last print says; it fills by the first print strictly beyond it. A listed send is refused and sent again, as under `bx=2`. The list is made from the new run's own sends against the stored books (`alpha-look bounce-grid --stage crossed`), and the new cells run a second time with it. `bx` 0 ... 3 unchanged.

**Gate.** In the same pass cells 1504 (live) and 6101 (near limit) as stored: their lots must equal the assembly's (`/data/tk1125/assembly/lots`), both ranges, four grids. A failed gate stops the reading.

**Data.** 1 February - 31 July and 1 October - 18 December 2026 (seen days), no other day. Four grids, fine step and every contract as the assembly reads them (the whole set it deals). 4 ms first; 8 ms after it is pushed.

**Versions** (`alpha-look assembly --versions`, one 500 $ deposit, stop / take / walk as in the assembly, lots of 1 February out): 1 base (live); 2 near limit 0.05 % short; 3 = 2 + the long on a still coin; 4 = 3 + the risk set and the limit at the stop, take none / a third / half at 2.5 %. Each on the new lots beside the same reader on the stored ones. Columns: largest fall of closed $ as % of 500 $, risk / reward (mean winning lot over mean losing one), $, won %, trades, worst lot; long / short; version 4 by month; version 4 less version 1 with its 95 % band by 3-day blocks.

**Reading rule.** The number is version 4 (half take), $ and fall %, new less stored, at 4 ms on both ranges. $ lower on both ranges: the claim holds and the new rows are the ones to quote. $ not lower on either range: the claim does not hold as a level. In between (one range lower): it is noise-sized and both tables are shown. The direction of every row against the others is read from the new tables only.

**The flying stick.** Lots whose arrival the last print is beyond (the stored rule would have refused the send) beside the rest: $ per lot, won, stopped, how far the price went on after the fill, and what the robot knows at the send (ms since the extreme, blow size, speed of the last 100 ms, whether the print is already beyond at the send) and how soon after arrival they filled (a cancel needs one flight). A mark counts as telling them apart only if it differs the same way on both ranges; description, no rule chosen.

**Prediction** (from `bounce-grid.md` § the quote: the print rule refuses about 5 % of sends and the replay lowered every level by 6 - 8 %): version 4 at half take makes 4 000 - 4 300 $ on February - July (stored 4 404) and 1 270 - 1 380 on October - December (stored 1 383); falls within 3 points of the stored; the flying lots win less and are stopped more than the rest.

**Check of the claim itself** (item 6): ten refused-by-print sends by hand, five a range, with best bid / ask and prints around the arrival, and the exchange's public rule for a post-only order.

## Is the claim itself right: ten refused sends by hand (live's order, stored rule, 4 ms; `bounce-grid --stage refused`)

Five a range, evenly spread over the dropped sends the run keeps (the engine keeps an order's last 8 drops). The book at the arrival lags inside a stick, so the evidence is the first book or print after it, which is not the state at the arrival.

| coin, range | our order | what the book / prints show around the arrival | verdict |
|---|---|---|---|
| DEGOUSDT, Feb - Jul | sell 0.6352 | a buyer lifted an offer at 0.633 1 ms after: offers under our price | rests |
| AIOTUSDT | buy 0.03243 | picture 27 minutes old; a buyer lifted 0.03258 1 ms after | rests |
| 龙虾USDT | buy 0.010701 | picture 1 ms old: bid 0.010682, ask 0.010823 | rests |
| PORTALUSDT | buy 0.01119 | a buyer lifted 0.01149 1 ms after | rests |
| NFPUSDT | buy 0.006097 | picture 475 ms old, only sellers after, under our price | unknown |
| 龙虾USDT, Oct - Dec | buy 0.0444 | picture at + 20 ms: ask 0.04553 | rests |
| MAGMAUSDT | sell 0.56366 | picture at + 4 ms: bid 0.55568 | rests |
| ICNTUSDT | sell 0.2935 | picture at + 20 ms: bid 0.2873 | rests |
| AKEUSDT | buy 0.000964 | picture at + 20 ms (6 ms old): ask 0.000946, under our buy | likely refused in life |
| POWERUSDT | sell 0.12407 | picture at + 4 ms (0 ms old): bid 0.12262 | rests |

**The exchange's rule.** Binance USDⓈ-M: `timeInForce = GTX` is post-only; the order is rejected (-5022) only when it could not be executed as maker, that is, when it would match the other side on arrival ([change log](https://developers.binance.com/docs/derivatives/usds-margined-futures/change-log), [definitions](https://developers.binance.com/docs/derivatives/portfolio-margin/common-definition); read through search, not the page's own text). A print at or beyond our price by a taker on **our own** side is not that.

**A picture older than the last print beyond our price** is settled so: prints that went through a level clear it (the best can only move away from us), and a later print whose taker hit the **other** side at or past our price sets the best there and refuses the send (`seen`). With neither, the order rests. So a book that has not caught up with a stick errs towards "rests"; AKEUSDT above is such a case.

## Result at 4 ms (one 500 $ deposit; $ / largest fall of closed $, % of 500 $ / risk-reward)

Old = the stored print rule; first = the quote alone (FJ 0, OD 3 sends refused); final = quote or `seen`, coin named. Old rows equal the assembly's own (2 102 / 68 $, 954 / 52, A3 4 404 / 46 and 1 383 / 27).

### February - July

| version | old | first pass | final | final: won %, trades a grid, worst lot $ |
|---|---|---|---|---|
| 1 base | 2102 / 13.6 % / 1.57 | 2103 / 13.9 % / 1.52 | 2118 / 13.9 % / 1.52 | 54, 1144, -23.7 |
| 2 near limit | 3060 / 13.5 % / 1.62 | 2989 / 15.1 % / 1.57 | 3002 / 15.1 % / 1.57 | 57, 1274, -23.9 |
| 3 + still long | 4559 / 14.4 % / 1.62 | 4527 / 14.0 % / 1.57 | 4542 / 14.0 % / 1.58 | 59, 1684, -31.2 |
| 4 + risk set, stop limit, take none | 4406 / 11.1 % / 1.77 | 4393 / 11.4 % / 1.71 | 4400 / 11.4 % / 1.72 | 61, 1482, -23.9 |
| 4 + take a third | 4405 / 9.4 % / 1.83 | 4396 / 10.3 % / 1.76 | 4404 / 10.3 % / 1.78 | 62, 1484, -23.9 |
| 4 + take half | 4404 / 9.2 % / 1.62 | 4396 / 9.8 % / 1.55 | 4404 / 9.8 % / 1.57 | 66, 1486, -23.9 |

| version, side | old | final |
|---|---|---|
| 1 base, long | 936 / 15.3 % / 1.56 | 989 / 11.1 % / 1.51 |
| 1 base, short | 1166 / 11.4 % / 1.58 | 1128 / 12.6 % / 1.52 |
| 4 + take half, long | 2877 / 9.7 % / 1.65 | 2932 / 9.7 % / 1.62 |
| 4 + take half, short | 1526 / 7.3 % / 1.56 | 1473 / 8.5 % / 1.48 |

### 1 October - 18 December

| version | old | first pass | final | final: won %, trades a grid, worst lot $ |
|---|---|---|---|---|
| 1 base | 954 / 10.5 % / 1.53 | 909 / 14.2 % / 1.49 | 911 / 14.2 % / 1.50 | 54, 453, -32.6 |
| 2 near limit | 1033 / 10.3 % / 1.56 | 924 / 14.4 % / 1.49 | 959 / 14.4 % / 1.51 | 54, 465, -32.8 |
| 3 + still long | 1349 / 10.8 % / 1.58 | 1257 / 16.2 % / 1.52 | 1291 / 16.2 % / 1.55 | 55, 556, -32.8 |
| 4 + risk set, stop limit, take none | 1395 / 6.2 % / 1.87 | 1339 / 9.7 % / 1.82 | 1378 / 9.8 % / 1.88 | 56, 472, -17.6 |
| 4 + take a third | 1388 / 5.3 % / 1.91 | 1339 / 9.5 % / 1.80 | 1377 / 9.7 % / 1.87 | 58, 474, -17.6 |
| 4 + take half | 1383 / 5.3 % / 1.62 | 1333 / 9.5 % / 1.54 | 1370 / 9.7 % / 1.59 | 63, 474, -17.6 |

| version, side | old | final |
|---|---|---|
| 1 base, long | 525 / 6.5 % / 1.79 | 483 / 9.5 % / 1.65 |
| 1 base, short | 429 / 13.6 % / 1.38 | 427 / 19.5 % / 1.40 |
| 4 + take half, long | 814 / 4.5 % / 1.70 | 800 / 8.9 % / 1.67 |
| 4 + take half, short | 569 / 7.8 % / 1.51 | 570 / 7.8 % / 1.50 |

**Version 4 (half) by month, $:**

| | Feb | Mar | Apr | May | Jun | Jul | Oct | Nov | Dec |
|---|---|---|---|---|---|---|---|---|---|
| old | 259 | 472 | 1142 | 788 | 1058 | 685 | 706 | 401 | 276 |
| final | 279 | 505 | 1163 | 776 | 1057 | 625 | 728 | 414 | 228 |

**Version 4 less version 1, $ [95 % by 3-day blocks]:**

| | February - July | October - December |
|---|---|---|
| old, take half | +2302 [1814; 2794] | +429 [132; 751] |
| old, take a third | +2303 [1830; 2793] | +434 [148; 750] |
| final, take half | +2287 [1811; 2765] | +459 [132; 800] |
| final, take a third | +2286 [1813; 2758] | +467 [159; 789] |

**The lots the flying stick gives.** 4 ms, final list against the old rule, every contract of the cell, a grid (`final/diff.tsv`): 

| | new lots, their $ | moved lots, $ old -> new | gone |
|---|---|---|---|
| Feb - Jul, live | 128, +617 | 142, +125 -> -474 | 2 |
| Feb - Jul, near | 142, +615 | 176, +307 -> -375 | 0 |
| Oct - Dec, live | 95, +336 | 102, +231 -> -402 | 0 |
| Oct - Dec, near | 90, +372 | 122, +341 -> -410 | 0 |

These are the cells' raw lots at their own sizes, outside the deposit rules: their level is not the book's, the difference is what changed.

**Flying lots against the rest, every contract of the cell** (final list, 4 ms; `final/flight.tsv`; "on" = how far the price goes on past the fill within 1 s):

| | lots a grid, flying / rest | won % | stopped % | on, % |
|---|---|---|---|---|
| Feb - Jul, live | 267 / 2 970 | 50 / 53 | 59 / 48 | 1.64 / 0.92 |
| Feb - Jul, near | 323 / 3 185 | 52 / 55 | 56 / 46 | 1.40 / 0.80 |
| Oct - Dec, live | 197 / 1 218 | 49 / 47 | 63 / 53 | 1.73 / 0.94 |
| Oct - Dec, near | 218 / 1 259 | 50 / 48 | 62 / 51 | 1.74 / 0.84 |

**Against the reading rule.** Version 4 (half) new less old: February - July 0 $ (4 404 and 4 404), October - December -13 $ (1 370 and 1 383). Not lower on one range, lower by 1 % on the other: by the rule it is noise-sized as a level and both tables stand. The claim holds for the fall, not for the $: the largest fall rises by 1 - 4 % of the deposit, and in autumn version 1's goes from 10.5 to 14.2 %.

**Against the prediction:** $ said 4 000 - 4 300 and 1 270 - 1 380, measured 4 404 and 1 370 (above on February - July); falls said within 3 points: half take February - July +0.6, October - December +4.4 (wrong); the flying lots win less and stop more: yes (below).

**New sends of the passes.** October - December: list 1 45 sends, pass 2 adds 2. February - July: list 1 53, pass 2 adds 6 (over a tenth), pass 3 adds 6 more, left unlisted. By `seen` the near limit loses 35 sends a grid (February - July, the last pass; 29 in pass 1) and 27 (October - December); with the quote alone 0 and 0.75.

**State not known.** Near limit, a grid: no picture of the book 174 of 7 332 sends (February - July) and 4 of 3 338 (October - December). A print beyond our price with no picture, or one older than 20 ms, and no trade with the other side last: at most 223 and 85 sends at 4 ms, 251 and 69 at 8 ms. They rest by the rule. Refused instead, version 4 (a third) reads 4 369 / 47 $ and 1 362 / 46 $ at 4 ms, 2 725 / 72 $ and 847 / 35 $ at 8 ms: the doubt errs against us in the fall.

**Lots and command.** Final lots: srv `/tmp/tk1125-po/{fj,oct}/new4` (`sn/p*`, `walk.tsv`, `store/`; tmpfs), copy `/data/tk1125/post-only/lots/{fj,oct}/new4-final.tgz` with `list*.tsv`; first pass `new4-pass1.tgz`. All six versions: `bash /tmp/tk1125-po/versions.sh <out> both` (`alpha-look assembly --versions --flights 4 --range <newdays> <from> <to> <new4> 0 0 0`, `--stored-range` the same with `/dev/shm/tk1125-assembly/{fj,oct}`). Passes: `tools/p42/tk1125/post-only/srv.sh`, `final.sh`.

## The flying stick: does anything known at the send tell those lots apart (version 4, a third; final list; `final/flying-money.tsv`, `final/marks.tsv`)

Flying = the last print before the order's arrival is beyond its price (the old rule refused this send). One 500 $ deposit, the lots of each group as the deposit dealt them.

| | lots a grid | $ | largest fall $ | risk / reward | won % |
|---|---|---|---|---|---|
| Feb - Jul, flying | 174 | 271 | 31 | 1.47 | 55.7 |
| Feb - Jul, rest | 1 310 | 4 133 | 56 | 1.82 | 63.1 |
| Oct - Dec, flying | 115 | 249 | 47 | 1.60 | 56.3 |
| Oct - Dec, rest | 359 | 1 128 | 31 | 1.97 | 59.2 |

Marks the robot has when it sends: median flying / rest, and the share of pairs where the flying lot's value is the larger (0.5 = tells nothing).

| mark | Feb - Jul | Oct - Dec |
|---|---|---|
| ms since the extreme's last print | 0 / 1, **0.38** | 0 / 0, **0.38** |
| $ printed in the 100 ms before the send | 273k / 168k, **0.62** | 494k / 293k, **0.60** |
| $ between the extreme and the stop in the book | 90k / 61k, 0.59 | 138k / 108k, 0.58 |
| speed over the last 100 ms, % | 2.25 / 1.71, 0.59 | 1.77 / 2.05, 0.50 |
| bounce, ms from the 5 % print | 2 / 2, 0.48 | 2 / 3, 0.40 |
| blow size, % | 5.8 / 6.0, 0.48 | 5.8 / 6.0, 0.46 |
| distance to the other side's best, % | 5.4 / 5.1, 0.56 | 4.8 / 4.7, 0.53 |
| age of the book's picture, ms | 27 / 22, 0.53 | 12 / 16, 0.45 |
| print already beyond our price at the send | 0.3 % more, 0.50 | 0.4 % more, 0.50 |

**Reading (description, no rule).** Two marks of this table differ the same way on both ranges and at both delays: the flying lot is sent sooner after the extreme and with more $ printed in the last 100 ms; the thicker book to the stop does not repeat at 8 ms (0.50 on February - July). They tell flying, not money: for a losing lot the same marks read 0.48 - 0.53. Each separates weakly (0.38 - 0.62): no single mark picks them out. They are the weaker lots and still earn (+271 and +249 $).

**A cancel in time.** On every contract of live's cell 89 % (February - July) and 93 % (October - December) of the flying lots fill within 4 ms of the arrival, the rest of the lots 37 % and 28 % (`final/flight.tsv`, `wait_le4`; that reader ran on the same lots). A cancel needs one flight: sent on seeing the print beyond, it is too late for nine in ten.

## Result at 8 ms (final rule; `final8/`; one 500 $ deposit; $ / largest fall of closed $, % of 500 $ / risk-reward)

| version | Feb - Jul, old rule | Feb - Jul, final list | Oct - Dec, old rule | Oct - Dec, final list |
|---|---|---|---|---|
| 1 base | 1 389 / 16.5 / 1.50 | 1 197 / 21.1 / 1.39 | 520 / 10.3 / 1.46 | 310 / 19.5 / 1.38 |
| 2 near limit | 1 930 / 18.2 / 1.51 | 1 798 / 22.6 / 1.41 | 602 / 9.9 / 1.43 | 333 / 18.3 / 1.35 |
| 3 + long on a still coin | 2 631 / 21.2 / 1.46 | 2 509 / 24.2 / 1.37 | 951 / 10.0 / 1.51 | 627 / 17.9 / 1.41 |
| 4 risk set, take none | 2 694 / 13.1 / 1.64 | 2 694 / 18.5 / 1.54 | 974 / 7.5 / 1.77 | 799 / 10.4 / 1.78 |
| 4, take a third | 2 639 / 12.8 / 1.64 | 2 645 / 18.1 / 1.53 | 928 / 7.0 / 1.75 | 764 / 10.4 / 1.73 |
| 4, take half | 2 619 / 12.7 / 1.44 | 2 620 / 17.9 / 1.36 | 901 / 6.7 / 1.57 | 741 / 10.4 / 1.57 |

- Gate: old rule, version 4 half gives the assembly's 8 ms 2 619 / 63 $ and 901 / 34 $.
- Version 4, a third: February - July the same $ with the fall 64 -> 90 $; October - December -164 $ (928 -> 764) with the fall 35 -> 52 $. The fall of 90 $ is soft: 16 raw lots a grid without any picture of the book hold 16 $ of it (refused, 2 688 / 74 $).
- Version 4 (a third) less version 1, band by 3-day blocks, final list: February - July +1 447 [1 064; 1 820], October - December +454 [140; 802].
- New sends of the pass: February - July list 164, pass 2 adds 11; October - December 115, adds 2; both under a tenth, no third pass.
- **The charge cell.** The reader charges an exit without a book from live's 4 ms lots (cell 1504); the 8 ms passes keep only 8 ms cells, so the same rule's 4 ms rows were appended (`new8c`), as the stored reading takes the stored 4 ms rows. With the 8 ms lots' own charge version 4 (a third) makes 2 661 and 765 $ instead of 2 645 and 764: the 4 ms rows err against us by 17 and 1 $.
- Flying lots at 8 ms (version 4, a third): February - July 219 lots 133 $ (fall 84, risk / reward 1.32, won 48 %) against 1 071 lots 2 511 $ (54, 1.60, 59 %); October - December 84 lots 9 $ (58, 1.75, 37 %) against 315 lots 755 $ (32, 1.73, 56 %). Marks at the send (`final8/marks.tsv`, AUC): $ in 100 ms 0.58 and 0.70, ms since the extreme 0.39 and 0.39; again no single mark picks them out.
- Lots: srv `/tmp/tk1125-po/{fj,oct}/new8c`, copy `/data/tk1125/post-only/lots/{fj,oct}/new8-final.tgz`; command `bash /tmp/tk1125-po/versions8.sh <out> both 8`.
- **From 4 to 8 ms** version 4 (a third) loses 1 759 and 613 $. 80 and 88 % of it are orders that fill at 4 ms and never at 8 (197 and 77 lots a grid, 7 $ each): the stick has ended and the price does not come back. Refused and never filled: 7 and 83 $. The flying lots carry the fall, not the loss: without them 2 501 / 54 $ and 754 / 33 $.

## The list stage and the engine's guard, run once on the stored orders (after the verifier's RETURN)

- **List stage** (`bounce-grid --stage crossed`, October - December, 4 ms, books of the pass, srv `/tmp/tk1125-poc/{new4,run4b}`): on the stored lots' orders (`oct/new4`, cells 1504 and 7101) and on the pass's own run (`oct/run4b`, 2504 and 9101, no 3404 in `cells.tsv`) the new `crossed.tsv` is its header line `#  2026-10-01  2026-12-18  4` and exactly the 47 sends of the stored `list2-4.tsv` (the sends of these orders). The list the pass ran with, `list1-4.tsv`, is 45 of them (the 2 new sends of the second pass).
- **Engine** (4 coins with sends, one grid, no lock, `/tmp/tk1125-poc/e-*`): with the new list 764 orders, 23 refused sends, exit 0; without a list, with a headerless list, or with the 8 ms list: exit 1 with the reason; `--crossed-first-pass` runs and refuses nothing.
- **Stored lists with the header**, written beside the old ones (the old files are unchanged; the engine now takes only these): srv `/tmp/tk1125-po/oct/list{1,2}-{4,8}.h.tsv`, `/tmp/tk1125-po/fj/list{1,2}-{4,8}.h.tsv` and `list3-4.h.tsv`; the exam's `/tmp/tk1125-exam2/A/list1.h.tsv`, `B/list{1,3}.h.tsv`. The forward keeps no list of its own. All on tmpfs.
