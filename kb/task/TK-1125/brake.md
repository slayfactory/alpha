# TK-1125 H-635: the brake, and the line at which the robot is switched off

Owner: «ну давай ещзе поищешь взлом для сокращения риска и наверно все будем думать над запуском в прод» · «13% просадка мне не нравится» · «меня интересует всегда просадка и риск ревард» · «таймер мне совсем не нравится» · «только если пробуешь не упарывайся жестко. сначала мвп собирай»

Thesis: H-634 showed that no third of the sticks loses, so choosing sticks cannot cut the fall; what is left is the size after losses, and knowing early that the live robot is not the backtest.

Base (the ruler): version 4 with a third, repaired stop charge, 4 ms: 10.1 % / 1.96 / 4 608 $ (February - July), 9.5 % / 2.12 / 1 477 $ (1 October - 18 December). Stored lots (`/tmp/tk1125-po/{fj,oct}/new4`; 8 ms: `new8c`); no engine pass, no signs. Days February - July and 1 October - 18 December 2026 (seen); no other day. LYNUSDT out. Fees 0.014 / 0.035 %. **Gate:** the new dealing with no brake gives 4 608 and 1 477 $. **Fall here is % of 500 $; H-624's is % of the deposit's peak, where version 4 reads 4.6 | 4.7 % (critic's count). Live: a running sum of closed result / the working deposit the order was sized from.**

## The form for the launch (chosen on seen days)

**For a programmer (the critic's definition):** «Keep a running sum I. When a piece closes, add its result with fees divided by W, where W is the working deposit from which that order's size was computed (500 $ while the deposit is fixed). Fall = the highest I so far less I now. The size of the next order: full; half from a fall of 4 % until it is under 2 %; a quarter from 7 % until it is under 3.5 %. I, its highest and the two marks are written to disk and survive a restart. No clock; open lots are not counted.» In code: `sitecount::brake` (`Brake`, `LAUNCH`; state = `sum`, `peak`, `half`, `quarter`), the same function in the replay and in the size plan's counter.

**Replaced on 29.12** by the launch page (`launch.md` §5): at 6 ms a fall over 8.6 % alone, then 20 $ orders with the count on; the won part is only a message, since as a switch it calls a sound robot in 66 % of half-years like October - December.

**Switch off** (two steps on, looked at after every lot): **from the 20th lot on, won < 0.575 x lots - 13.6, or a fall over 7.5 %.** One sound robot in 20 is called within 300 lots on the counter's lots now in master (verifier's count). At 7.2 %, the line first written, it is 13.6 % there and 4.5 % on the critic's lots: falls stand just over it (over 7.2 % in 12.6 % of the draws, over 7.5 % in 3.3 %). **The won line goes on being counted while orders are at a quarter:** it needs no size. As written, the quarter lives between 7.0 and 7.5 % alone when the switch-off is obeyed (our reading of the two numbers).

- **For the programmer:** «won» = the lot's closed result with fees above 0; lots and won lots are counted from the robot's start and stored on disk with the brake's four values; both the won line and the fall line are read from the 20th lot.
- **After lot 300 the line has no count.** It was set for the first 300. Over 1 500 lots it calls a sound robot in 18 % (critic's lots) or 51 % (counter's lots); as lived, on the counter's lots it would have stopped the backtest itself on 7 July (February - July, after lot ~1 359 of 1 483, all four grids) and in one grid of four in October - December (verifier's count). What replaces it is open («Next»).

The form and both lines are chosen on seen days.

My count (the shared function; fall % of 500 $ / R / $, then the bad case %; a1 = half from 4 % alone):

| row | 4 ms, Feb - Jul | 4 ms, Oct - Dec | 8 ms, Feb - Jul | 8 ms, Oct - Dec |
|---|---|---|---|---|
| version 4 | 10.1 / 1.96 / 4 608 (10.6) | 9.5 / 2.12 / 1 477 (10.7) | 17.6 / 1.63 / 2 802 (24.6) | 8.1 / 1.86 / 830 (11.8) |
| a1 | 7.1 / 1.98 / 4 404 (7.4) | 7.1 / 2.15 / 1 412 (7.5) | 12.3 / 1.73 / 2 572 (15.2) | 6.4 / 1.85 / 694 (8.3) |
| **launch form** | **7.1 / 1.98 / 4 366 (7.3)** | **7.1 / 2.15 / 1 372 (7.5)** | **10.1 / 1.75 / 2 348 (11.4)** | **6.4 / 1.85 / 694 (7.8)** |
| the critic's count of it | 7.1 / 1.97 / 4 385 (7.4) | 7.1 / 2.15 / 1 370 (7.6) | 10.2 / 1.75 / 2 330 (11.6) | 6.4 / 1.84 / 692 (7.8) |
| the form on the counter's lots now in master (verifier) | **7.7** / 1.97 / 4 350 (7.9) | 7.1 / 2.15 / 1 372 (7.5) | 10.1 / 1.75 / 2 347 (11.3) | 6.4 / 1.85 / 694 (7.8) |
| long: version 4 -> form | 9.9 / 1.95 / 3 059 -> 7.0 / 1.97 / 2 898 | 7.3 / 2.14 / 857 -> 6.4 / 2.19 / 808 | 13.1 / 1.64 / 1 738 -> 9.8 / 1.79 / 1 509 | 8.8 / 1.94 / 571 -> 7.2 / 1.94 / 473 |
| short: version 4 -> form | 8.3 / 1.96 / 1 549 -> 6.6 / 1.98 / 1 468 | 5.2 / 2.07 / 619 -> 5.2 / 2.08 / 564 | 10.3 / 1.62 / 1 064 -> 7.5 / 1.69 / 839 | 9.3 / 1.73 / 259 -> 7.7 / 1.72 / 221 |
| $ per $ of bad case: version 4 -> form | 87 -> 119 | 28 -> 36 | 23 -> 41 | 14 -> 18 |
| paired redraws over version 4, % | 99.7 | 86.8 | 98.6 | 51.6 |
| lots at half / a quarter, a grid | 144 / 20 | 44 / 22 | 212 / 243 | 112 / 0 |

- **At 8 ms in October - December the form's $ per $ of bad case beats version 4 in half of the redraws only** (51.6 %): there it buys the smaller fall with 16 % of the $.
- **Where mine differs from the critic's** (at most 19 $): their lots are their own repair of the stop's charge (version 4 4 614 / 1 475 against 4 608 / 1 477), and the brake's state sits on its thresholds. It is not the order of the replay: with each lot's size set by what had closed at its own send, a1 gives the page's a1 to the cent.
- **On the counter's lots now in master February - July at 4 ms reads 7.7 / 1.97 / 4 350** (version 4 there 9.8): 33 lots at a quarter instead of 20.5 - another lot table, not a wrong number (verifier).
- **Reader:** `brake-rows`, `launch-rows` and `lines` are from the assembly reader before `sitefeed 3` was merged.

## The form inside H-624's money plan

H-624's counter (fill share 10 %, the walk through the book), the stop's charge repaired (the reader of 28.12 before `sitefeed 3`), all profit back, an order at most 0.5 % of the book. **Fall and bad case here are % of the deposit's peak**, not of 500 $. Largest fall / bad case / R / $; the deposit goes 500 -> 500 + $. Gate: 0.7x on the old lots gives 4 475 / 4.6 and 1 473 / 6.1.

| row | 4 ms, Feb - Jul | 4 ms, Oct - Dec | 8 ms, Feb - Jul | 8 ms, Oct - Dec |
|---|---|---|---|---|
| 0.7x | 4.6 / 6.0 / 1.67 / 4 725 | 4.9 / 6.7 / 1.99 / 1 642 | 8.0 / 11.4 / 1.52 / 2 798 | 6.3 / 9.5 / 1.58 / 541 |
| 0.7x, brake | 4.4 / 5.0 / 1.67 / 4 694 | 4.6 / 5.5 / 1.99 / 1 569 | 6.2 / 7.5 / 1.57 / 2 649 | 5.2 / 6.8 / 1.61 / 492 |
| 0.6x | 4.0 / 5.4 / 1.68 / 4 459 | 4.9 / 6.1 / 1.96 / 1 369 | 7.8 / 10.5 / 1.52 / 2 575 | 5.5 / 8.3 / 1.58 / 454 |
| 1x | 5.7 / 7.6 / 1.67 / 5 337 | 5.7 / 8.4 / 2.03 / 2 319 | 8.9 / 13.5 / 1.51 / 3 220 | 7.9 / 12.6 / 1.63 / 837 |
| **1x, brake** | **5.4 / 5.9 / 1.67 / 5 299** | **5.0 / 6.3 / 2.03 / 2 224** | **7.0 / 8.1 / 1.58 / 2 975** | **5.9 / 7.7 / 1.66 / 743** |
| fixed 500 $, 1x | 5.6 / 6.9 / 1.71 / 3 708 | 4.4 / 9.7 / 1.93 / 1 187 | 10.5 / 14.8 / 1.41 / 2 014 | 6.2 / 12.1 / 1.57 / 530 |
| fixed 500 $, 1x, brake | 5.1 / 5.5 / 1.72 / 3 498 | 4.0 / 7.0 / 1.98 / 1 091 | 5.6 / 8.4 / 1.50 / 1 644 | 5.0 / 7.5 / 1.59 / 426 |

- **1x with the brake against 0.7x without: more $ at a bad case no larger in all four cells** (+574 $ at 5.9 against 6.0; +582 at 6.3 against 6.7; +177 at 8.1 against 11.4; +202 at 7.7 against 9.5).
- **It wins the one-in-20 case, not the usual one:** at 4 ms the fall of 1x with the brake is the larger in 80 - 85 % of the same redraws; February - July at 4 ms is a tie (5.9 against 6.0) (verifier's count).
- The path's own largest fall is not smaller everywhere: 5.4 against 4.6 and 5.0 against 4.9 at 4 ms. February - July at 4 ms wins the bad case by 0.1 only.
- Against 0.7x **with** the brake, 1x with it earns more at a larger bad case (5.9 / 6.3 / 8.1 / 7.7 against 5.0 / 5.5 / 7.5 / 6.8).
- Long and short apart: `brake/plan.tsv`.
- **The same on the reader now in master** (`sitefeed 3`, landed while this ran: the limit at the stop judged at the lot's own size; counted in a scratch tree with its branch merged in): every $ within 11 $, fall and bad case within 0.2, the same answer in four cells (`brake/plan-sitefeed3.tsv`).

## Result (28.12, executor; seen days; critic FIX 9 texts applied, not verified)

**Best working row: a1, version 4 with a third and the next orders halved from a 4 % fall until it is under 2 %. Largest fall 10.1 → 7.1 % and 9.5 → 7.1 %, for 4.4 % of the income: 4 404 $ / 1.98 (February - July) and 1 412 $ / 2.15 (October - December).** The one-in-twenty bad case goes 10.6 → 7.4 % and 10.7 → 7.5 %. Kept by the rule written before (paired redraws 99.7 / 86.8 % against 80).

**For the launch (the critic's form, chosen on seen days): two steps, half from 4 % until under 2 %, a quarter from 7 % until under 3.5 %.** Its rows from the shared function are in «The form for the launch» above: fall 7.1 / 7.1 % at 4 ms (4 366 / 1 372 $), 10.1 / 6.4 % at 8 ms. With the edge at zero the one-in-20 fall of the first 300 lots is 19 %, a1 31, version 4 52 (critic's count, not counted again).

**The one caveat that changes the decision.** One of the four rows passes. a2 (from 6 %) passes February - July only (84.9 / 21.9 %), and on October - December a1 is not far above the line (86.8). a1 is an insurance, not a forecast: the halved lots still earn.

### A. The brake (4 ms; fall = largest fall of closed $, % of 500 $; bad case with the brake replayed in every redraw)

| range, row | fall % / R / $ | bad case % | $ per $ bad | paired over v4, % | random cut under, % | won % | worst lot $ | losing run |
|---|---|---|---|---|---|---|---|---|
| Feb - Jul, version 4 | 10.1 / 1.96 / 4 608 | 10.6 | 87.2 | - | - | 62.3 | -20.6 | 8 |
| Feb - Jul, **a1 half from 4 %** | **7.1 / 1.98 / 4 404** | **7.4** | **118.3** | 99.7 | 100 | 62.3 | -20.6 | 8 |
| Feb - Jul, a2 half from 6 % | 8.5 / 1.97 / 4 530 | 8.8 | 103.4 | 84.9 | 100 | 62.3 | -20.6 | 8 |
| Feb - Jul, a3 none from 4 % | 8.0 / 1.97 / 4 419 | 11.7 | 75.6 | 42.1 | 0.2 | 62.6 | -20.6 | 9 |
| Feb - Jul, a4 none from 6 % | 10.0 / 1.96 / 4 532 | 11.3 | 80.1 | 29.5 | 0.8 | 62.4 | -20.6 | 12 |
| Oct - Dec, version 4 | 9.5 / 2.12 / 1 477 | 10.7 | 27.5 | - | - | 58.5 | -16.7 | 9 |
| Oct - Dec, **a1 half from 4 %** | **7.1 / 2.15 / 1 412** | **7.5** | **37.5** | 86.8 | 100 | 58.3 | -15.7 | 10 |
| Oct - Dec, a2 half from 6 % | 8.2 / 2.11 / 1 429 | 9.2 | 31.2 | 21.9 | 100 | 58.3 | -16.7 | 10 |
| Oct - Dec, a3 none from 4 % | 6.7 / 2.17 / 1 437 | 8.0 | 36.0 | 72.7 | 100 | 58.7 | -15.7 | 5 |
| Oct - Dec, a4 none from 6 % | 7.5 / 2.15 / 1 439 | 9.8 | 29.5 | 20.0 | 94.4 | 58.2 | -16.7 | 8 |

- **More than a smaller size:** version 4 at the flat share that earns a1's $ (0.950 / 0.966 of every order) falls 9.6 / 9.1 %, bad case 10.0 / 10.4 % ($ per $ bad 87.7 / 27.2).
- **Lots cut, a grid:** a1 halves 158 of 1 484 (February - July) and 50 of 474; a3 does not send 83 and 23, a4 40 and 11 (with them = version 4's row).

| a1 by side: fall % / R / $ | Feb - Jul | Oct - Dec |
|---|---|---|
| long | 7.0 / 1.97 / 2 927 | 6.4 / 2.23 / 834 |
| short | 6.6 / 1.98 / 1 477 | 5.2 / 2.04 / 578 |

Months, $, version 4 → a1: Feb 285 → 272 · Mar 516 → 486 · Apr 1 265 → 1 190 · May 839 → 825 · Jun 1 073 → 1 058 · Jul 630 → 573 · Oct 828 → 781 · Nov 417 → 417 · Dec 231 → 214.

**What it costs in the best stretches** ($ left out after version 4's three largest falls, a grid): a1 29 / 24 / 18 (February - July) and 26 / 20 / 10; a3 32 / 30 / 21 and 28 / 23 / 16.

**Why it pays (the critic's count).** Arithmetic: past 4 % a fall grows at half speed. With the lots drawn one by one, no memory left, the bad case still goes 9.4 -> 7.3 and 8.5 -> 6.7, 56 - 66 % of the gain; the rest is that losses come in the same days. 95 of 100 histories with no memory pass our rule, so the pass is no find. Lots inside a fall earn a fifth less than others and still earn; the brake would turn into a cost only if they earned about twice the usual. Stopping altogether (a3, a4) is worse on February - July: the deposit stays in its hole while the recovery goes by.

### B. The switch-off line (version 4 at 4 ms; one grid = one 500 $ deposit; a stick = a lot; both ranges together)

**Version 4 without the brake, one look.** With two steps on: $ under -2 / 62 / 163 / 406 / 657, fall over 5.5 / 5.9 / 6.4 / 6.5 / 6.7 % after 20 / 50 / 100 / 200 / 300 lots (critic's count); won % the same. A live robot is worse than the backtest in only one draw of 20 / of 100 if:

| after | $ under | fall from the peak over, % of 500 $ | losing run over | mean slip past the stop over, % | won under, % |
|---|---|---|---|---|---|
| 20 lots | 3 / -16 | 6.6 / 8.3 | 6 / 8 | 0.47 / 0.70 | 40 / 31 |
| 50 lots | 72 / 42 | 7.5 / 8.7 | 8 / 8 | 0.35 / 0.46 | 48 / 43 |
| 100 lots | 193 / 155 | 8.7 / 9.3 | 8 / 8 | 0.28 / 0.36 | 51 / 48 |
| 200 lots | 451 / 387 | 8.7 / 10.5 | 8 / 8 | 0.24 / 0.29 | 54 / 52 |
| 300 lots | 730 / 645 | 8.9 / 10.8 | 8 / 8 | 0.22 / 0.26 | 56 / 53 |
| 7 days | 46 / 21 | 7.5 / 8.7 | 8 / 8 | 0.35 / 0.46 | 47 / 42 |
| 14 days | 151 / 103 | 8.7 / 9.4 | 8 / 8 | 0.29 / 0.38 | 52 / 48 |
| 30 days | 431 / 339 | 8.7 / 10.5 | 8 / 8 | 0.23 / 0.28 | 55 / 52 |

Each range apart and long / short: `brake/lines.tsv` (also the lines of the fast stops and of the fill share). The ranges apart differ little, except the $ after 14 / 30 days (169 / 479 February - July, 110 / 322 October - December: fewer sticks a day).

**How soon the line calls a robot that is not the backtest** (one look after N lots; N from which on half / 80 % of the draws are over the one-in-20 line; both ranges):

| figure | queue robot: 70 % of the fills, the missing ones winners | version 4 at 8 ms |
|---|---|---|
| **won %** | **30 / 60** | 360 / 810 |
| **$** | **30 / 70** | **160 / 390** |
| largest fall | 70 / 190 | 160 / 640 |
| losing run | 160 / 360 | 550 / over 1 000 |
| share of sent orders that fill | 270 / 420 | over 1 000 |
| share stopped within 13 ms | 480 / 890 | 30 / 30 (mechanical, below) |
| mean slip past the stop | over 1 000 | 220 / 560 |

- **Replaced on 29.12** by the fall line alone, over 8.6 % at 6 ms (`launch.md` §5). Before that, **on the launch page: the switch-off line of «The form for the launch» above** (won < 0.575 x lots - 13.6, or a fall over 7.5 %, from the 20th lot). With the fall line at 7.2 % it calls the 70 % queue at a median of 67 lots, an 85 % queue at 212, 8 ms at 166 (critic's count; not counted again at 7.5 %). $ adds nothing beside won and changes with every size plan. By one look (the table above, mine) the 70 % queue is seen in 30 lots half the time and in 60 four times of five by won %.
- **A slower line is not found soon by results** ($: 160 / 390 lots). The 13 ms share sees 8 ms at once only because a stop's market sale at 8 ms cannot happen within 13 ms: it is the delay itself, which the robot measures from its own timestamps.
- The fill share tells late: it swings widely from block to block in the backtest itself.

### What is weak (checked by the writer, not by a critic)

- Closed $ is enough for the brake: at most 4 lots are open, 3 % of the deposit to their stops; counting them changes 2 lots of 1 484 (critic's count). Not seen: a stop sold far past its price with several open.
- At 8 ms a1 costs 8 | 16 % of $ (the form's rows above: 2 572 of 2 802, 694 of 830) and passes the 80 % rule in October - December on one block start of three (critic's count). Not run on new days.
- A line is for **one look** at its count. A robot watched after every lot crosses a one-in-20 line in 33 % (won), 26 % ($), 20 % (fall) of the draws within 300 lots (critic's count).
- The queue robot is a drastic one (57 % of the winning fills never happen: won % about 62 → 41, arithmetic); with 85 % of the fills one look needs 165 lots for half and 360 for 80 % by won %, 165 and 382 by $ (critic's count).
- The lines take 3-day blocks as independent, and their blocks are the same seen days the version was built on: a new season can be outside them with the robot sound.
- Changed after the first run: «the fewest lots» is counted from there on (the first crossing was a spike of the fill share at 10 lots).

### Next, one line each

- The launch page: the definition and the switch-off above; the won line also while orders are at a quarter; the delay read from the robot's timestamps.
- **Open, not counted: the line after lot 300** - the same line on the last 300 lots, or a restart at every 300.
- Decide the quarter against the 7.5 % line: one of the two moves (not counted).
- The brake beside version 4 in the one reading of 2025; then new days.

**Algorithm.** A grid's lots are dealt again in time under the 500 $ rule; after every closed piece the brake's state moves, and an order's size is set when it is sent; the redraws deal the drawn blocks the same way.

Run of the form: `tools/p42/tk1125/brake/build.sh`, `launch.sh <bin> <out> replay gate feeds plan` (`alpha-look assembly --brake --brake-launch`, `sizeplan ... brake`); the gate (run before `sitefeed 3` was merged) reads the old feeds with their header renamed `sitefeed 1` -> `2`. Run of A and B: `tools/p42/tk1125/brake/run.sh [--brake-lines]` (srv, stored lots; 1 597 s, the lines alone 571 s), reader `alpha-look assembly --brake` (`looks/src/assembly/rows/brake/`). Tables: `brake/`.

## A. The brake (four rows, fixed and pushed before any $; no clock)

A grid is one 500 $ deposit. The fall is from the last peak of its closed $, % of 500 $, looked at after every closed piece. An order's size is set when it is sent. Open lots are not counted.

| row | on | what it does | off |
|---|---|---|---|
| a1 | fall 4 % and more | next orders half | fall under 2 % |
| a2 | fall 6 % and more | next orders half | fall under 3 % |
| a3 | fall 4 % and more | no orders | version 4, followed on paper, has won back half of it (ours, below) |
| a4 | fall 6 % and more | no orders | the same |

- a3 / a4, «half of it»: the top is paper's closed $ at the trip plus the real fall there; the low is paper's lowest since; off when paper stands half way back from the low to the top. After letting go the fall is counted afresh from the closed $ of that moment (else the row would trip again at once).
- **Against:** version 4; version 4 at the flat share of every order that gives the same $ (is the brake more than a smaller size?); the same number of lots cut at random (halved for a1 / a2, not sent for a3 / a4), 500 deals.
- **Bad case** = one in twenty of the largest falls over 4 000 redraws of 3-day blocks of the range; **the brake is replayed inside every redraw** (lots moved with their block, dealt again, paper with them). Random deals: 1 000 redraws each.
- **Kept:** $ per $ of the largest fall above version 4's in 80 % of the paired redraws on both ranges.
- **What it costs in the best stretches:** after each of a grid's three largest falls of version 4, from its low until version 4 is back at the peak (or the range ends), version 4's $ less the row's.

| table | columns |
|---|---|
| rows (all, long, short; both ranges) | fall % / risk-reward / $ first; bad case $, $ per $ bad; won, worst lot, longest losing run, trades; months |
| reading | $ per $ of bad case; paired share over version 4; share of random deals under; the flat share |
| best stretches | $ left out after falls 1, 2, 3 |

## B. The switch-off line (a table, no choice)

- **A lot = a stick** in one grid; the four grids are four readings (the line is the mean of the four), not four times the sample.
- Redraws of version 4's own lots by the 3-day blocks, 4 000 a grid: after 20, 50, 100, 200, 300 lots and after 7, 14, 30 days. February - July, October - December, and both together (a block from a range in proportion to its days).
- **Lines** (only one draw in 20 and one in 100 is worse): $; largest fall from the peak, % of 500 $; longest losing run; mean slip beyond the stop of the stopped lots, % of price; won %; share of lots stopped within 13 ms of the fill; share of sent orders that filled.
- **Slip beyond the stop** = the loss of a stopped lot above its stop's distance and the two fees, at least 0. **Stopped within 13 ms** = the stop's sale of the stored run at most 13 ms after the fill. **Fill share** = orders filled / orders sent by the cell (every order of the engine).
- **The bad side of a figure:** $ and won % and fill share low; fall, losing run, slip high; the share stopped within 13 ms either side (one draw in 40 at each end).
- **The eye of it**, two robots that are not the backtest: (1) version 4 at 8 ms (stored lots); (2) limits fill at 70 % of the backtest's fills, the missing ones all taken at random among winning lots (the losing ones always fill).
- For each figure: the fewest lots (step 10, to 1 000) from which on the one-in-20 line of the 4 ms backtest calls the robot in half of the draws, and in 80 %. The figure that needs the fewest goes first on the page of the launch.

**Drop basis.** a3 / a4 do not send orders while off: those lots are counted and the result with and without them stands side by side (the row and version 4).
