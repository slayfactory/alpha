# TK-1125 / H-588: the entry split into three to five limits, the mark says when (a look, 26.12.2026)

Owner (В-379): «попробуй поискать взлом на новой дате + частичных входах. типа не одной лимиткой входить тремя пятью» · «где купить в конце палки так чтобы ебало себе не сломать если что» · «если 5 стоп, тогда должна быть минимум 5 прибыль, а желатеьно соотношение 1к1.5 или 1к2 или даже 1к3» · «проверь еще с ебаным шагом цены монеты» · «только если пробуешь не упарывайся жестко. сначала мвп собирай».

**Frozen before any outcome of these rows** (this page's first commit). Seen days: 1 October - 18 December 2026. A candidate, never a proof; no engine run.

**Result (read once, 26.12): splitting the entry does not beat one limit at the tip. The named row C3 makes 867 $ a grid against live's 911 (173 % of the deposit against 182 %), -44 $ [-148 .. +60]; sum of minuses -1 070 against -1 051, fall 67 against 64: the bar is not met.** At live's total size C3 makes 741 $, -170 [-294 .. -46]. The ladder saves on the blows that go on and pays more than that on the blows that turn at the tip, and the print mark does not tell the two apart on the fine step. Seen days; a direction, not a closure.

## Thesis
On a blow that goes on, deeper parts under one common stop buy better and risk less a dollar; on a blow that turns at the tip only the first part fills. Equal parts lose the turned blows' gain, so the ladder pays only where the mark says the price is not done. **False if the ladder at low-mark sends is no better than the single limit at the same sends.**

## Definitions
- **Send**: a row of `/data/tk1125/exit-ahead/out/orders.tsv` (every entry order of the live cell, filled or not; fine price step < 0.01 % of the price, live's own filter; coarse step apart). Four grids, a grid = sum / 4. No LYNUSDT, no TradFi.
- **E** = the send's price (the stick's extreme), **D** = live's stop distance = a quarter of the largest 1-s move, clamped to 0.3 - 5 %. **S** = E moved by D against us: the common stop price. `sd` = +1 when we buy.
- **Places** of N parts: E moved by D·k/N beyond the extreme, k = 0 .. N-1, rounded to the nearest price step (a tie to the side of E). Two parts on one step = one order of both sizes (counted: how often). A place at or beyond S is not sent (counted).
- **Size**, two readings of each ladder: **risk 5 $** (the named one): equal parts in $, all filled and stopped at the stop price = 5 $ with fees 0.049 % (1 % of the 500 $ deposit), all parts together at most 500 $; **live's total**: live's size split into equal parts. Live's size = min(5 / (D + 0.00049), 500) $. The exchange's minimum taken as 5 $ (the smallest part printed). The deposit's limit across positions is not held.
- **Fill** (`deeper-limit.md`): sent at `t_send`, 4 ms of flight; a part is refused if the last print at or before the arrival is strictly beyond its price (post-only); it lives 5 s from the arrival; it fills on a print strictly beyond its price by the right aggressor. No queue, no size of the print.
- **Way out** (one position): stop on any print at or beyond S from the first fill on; else 10 s after the first fill (+4 ms). The stop's market order arrives 8 ms after the print that fired it; a part filled before that arrival stays in the position (our cancel is not faster than our stop), none after. Every market order gets the worst print of our side in its ms. Fees 0.014 % in, 0.035 % out.
- **The mark** (H-587, prints alone): over the order's own blow (`t_blow_ms`, `ref_price` of `blow-orders.tsv`), the return of the print known 4 ms before the send from the farthest print the stick had reached by then (prints since `t_blow` - 1 s), over the return of the send's print (our price less the last print at or before the send). Low = under **0.244**. No mark (no own blow, or the last print at or beyond our price) = treated as high (one limit), counted.

## Rows (no others chosen later)
| row | sends | entry |
|---|---|---|
| live | every | one limit at E |
| A3, A5 | every | N = 3 / 5 places, one common stop S |
| B3, B5 | every | the same places, each part with D from its own price and its own exit on that stop (same 10 s clock); size: all filled and stopped = 5 $ (and live's total) |
| **C3** (**named**, risk 5 $), C5 | mark >= 0.244 or none: live; mark < 0.244: A3 / A5 | |
| D1 | as C, but the same number of sends picked at random inside the coin-day (per grid), 200 draws | control: the mark or only the dollars at risk |
| D2 | the other side of the border: ladder at mark >= 0.244, live below | control |

## Printed per row
Sends, lots, positions by parts filled, $ and % of 500 $, minuses, won, plus / minus, worst, fall (per grid, averaged), Sharpe by days (daily $ over the 79 days, x √365), stopped <= 0.1 s and <= 1 s from the first fill; long / short / all; fine and coarse step; months; without the 3 best coins; the five days the mark was found on (1 Oct, 1 Nov, 1 Dec, 8 Dec, 9 Dec), 2 - 10 November, the other days. Difference to live by coin-days, 95 % band (sum ± 1.96·√Σx² of the paired coin-day differences). $ per $ of planned loss of the filled parts.

## The blows that turned and that went on
At the send: **went on** = an order 1 % beyond E would fill (same rule); **turned** = live fills and that one does not; **no tip** = live does not fill (refused or never). The difference of A3, A5, C3, C5 to live in $ on each.

## Avalanches
Positions with all parts filled and stopped within 0.1 s of the first fill: how many, how many $, beside live's stopped <= 0.1 s on the same sends.

## The new data, counts only (2 - 10 November, Tardis minutes, `depth@0ms`)
At low-mark sends of those days. The book = the sizes last reported by the diffs of the send's minute and the minute before (no snapshot in the files: a level not changed there is unseen; said how often), events before `t_send`. **Usual size** = the median of the seen non-empty levels on our side within D of E. A place is **backed** if a level within one price step behind it (the place or one step deeper) holds >= 3 x usual. A place is **reached** if a print at or beyond it comes within the order's life; the price **turns at it** if in the 5 s after reaching it no print goes beyond the next place (the stop for the last one); beside: no print beyond one price step past the place. Counts: places backed, and the share turned among reached places, backed against the rest. No money rule from it.

## Gate
One part = live must give 405 lots and 911 $ a grid (fine step) before any other row is printed.

## Prediction (written before the run)
- A3 and A5 earn less than live: the turned blows' gain falls with the first part (about half of live's size at risk 5 $). Guess A3 650 $ a grid against 911.
- C3 within ±150 $ of live, the band includes zero: the bar is not met on the first clause. Low-mark sends are a minority (about a third of the sends).
- Turned-and-went-on split: the ladder gains on the went-on blows and loses on the turned; at the low-mark sends the gain on the first exceeds the loss on the second by less than the band.
- 2 - 10 November: backed places are rare (under 1 in 5) and the turn share there is within noise of the rest.

## Bar
The named row C3 (risk 5 $) either beats live's single limit by coin-days (the 95 % band of the paired difference above 0), or holds the money (at least 0.95 of live's) with the sum of minuses or the fall smaller by a quarter or more. Otherwise a direction, not a closure: what part works and what to try next.

# Result

Gate: one limit = live gives 404.75 lots and 911.10 $ a grid (405 and 911). One pass, 16 - 23 s on srv. All $ are a grid (four grids / 4), fine step unless said.

## Rows, all sends
| row | size | lots | filled 1 / 2 / 3 / 4 / 5 parts | $ | % of 500 $ | minuses | won | plus / minus | worst | fall | Sharpe | stopped <= 0.1 / 1 s | $ per $ of planned loss | without 3 best coins | less live [95 %] |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| live | live | 405 | 405 / 0 / 0 / 0 / 0 | 911 | 182 | -1051 | 56 | 1.49 | -17.3 | 64 | 9.4 | 80 / 117 | 0.450 | 542 | +0 [0 .. 0] |
| A3 | 5 $ | 405 | 122 / 70 / 212 / 0 / 0 | 736 | 147 | -1064 | 58 | 1.23 | -22.8 | 64 | 7.9 | 80 / 117 | 0.458 | 381 | -175 [-324 .. -26] |
| A3 | total | 405 | 122 / 70 / 212 / 0 / 0 | 519 | 104 | -742 | 58 | 1.24 | -15.6 | 45 | 7.8 | 80 / 117 | 0.464 | 269 | -392 [-567 .. -217] |
| A5 | 5 $ | 405 | 75 / 59 / 41 / 38 / 191 | 698 | 140 | -1024 | 58 | 1.21 | -24.6 | 65 | 7.9 | 80 / 117 | 0.475 | 367 | -213 [-395 .. -31] |
| A5 | total | 405 | 75 / 59 / 41 / 38 / 191 | 478 | 96 | -682 | 58 | 1.23 | -15.3 | 43 | 7.9 | 80 / 117 | 0.491 | 255 | -433 [-638 .. -227] |
| B3 | 5 $ | 405 | 122 / 70 / 212 / 0 / 0 | 615 | 123 | -774 | 63 | 1.06 | -15.3 | 48 | 8.1 | 80 / 117 | 0.410 | 316 | -296 [-485 .. -106] |
| B5 | 5 $ | 405 | 75 / 59 / 41 / 38 / 191 | 582 | 116 | -743 | 64 | 1.02 | -15.0 | 58 | 8.1 | 80 / 117 | 0.408 | 301 | -329 [-547 .. -112] |
| C3 (named) | 5 $ | 405 | 232 / 41 / 132 / 0 / 0 | 867 | 173 | -1070 | 57 | 1.36 | -22.8 | 67 | 8.4 | 80 / 117 | 0.483 | 511 | -44 [-148 .. 60] |
| C3 | total | 405 | 232 / 41 / 132 / 0 / 0 | 741 | 148 | -872 | 57 | 1.39 | -17.3 | 54 | 8.9 | 80 / 117 | 0.497 | 467 | -170 [-294 .. -46] |
| C5 | 5 $ | 405 | 202 / 36 / 27 / 21 / 119 | 857 | 171 | -1058 | 57 | 1.34 | -24.6 | 65 | 8.6 | 80 / 117 | 0.496 | 518 | -54 [-172 .. 63] |
| C5 | total | 405 | 202 / 36 / 27 / 21 / 119 | 724 | 145 | -839 | 57 | 1.38 | -17.3 | 52 | 9.0 | 80 / 117 | 0.513 | 453 | -188 [-332 .. -43] |
| D2 ladder at high, 3 | 5 $ | 405 | 295 / 29 / 80 / 0 / 0 | 780 | 156 | -1044 | 56 | 1.35 | -22.1 | 56 | 8.7 | 80 / 117 | 0.425 | 413 | -131 [-235 .. -27] |
| D2 ladder at high, 5 | 5 $ | 405 | 278 / 23 / 14 / 18 / 72 | 752 | 150 | -1017 | 56 | 1.35 | -21.7 | 53 | 8.7 | 80 / 117 | 0.426 | 402 | -159 [-289 .. -29] |

B at live's total is the same as at 5 $. Every column of every row and stratum: `split-entry/rows.tsv`.

## By stratum (size 5 $)
| stratum | sends | live lots | live $ | A3 less live | B3 less live | C3 less live | C5 less live |
|---|---|---|---|---|---|---|---|
| all | 873 | 405 | 911 | -175 [-324 .. -26] | -296 [-485 .. -106] | -44 [-148 .. 60] | -54 [-172 .. 63] |
| long | 366 | 153 | 570 | -106 [-203 .. -9] | -194 [-367 .. -21] | -23 [-94 .. 48] | -57 [-135 .. 22] |
| short | 507 | 252 | 342 | -69 [-175 .. 37] | -102 [-279 .. 75] | -21 [-87 .. 45] | +2 [-74 .. 79] |
| Oct | 478 | 216 | 560 | -89 [-191 .. 14] | -152 [-289 .. -14] | -21 [-96 .. 53] | -56 [-144 .. 31] |
| Nov | 199 | 86 | 240 | -48 [-136 .. 40] | -114 [-208 .. -19] | -1 [-59 .. 57] | +19 [-38 .. 75] |
| Dec | 196 | 103 | 111 | -38 [-102 .. 25] | -31 [-122 .. 60] | -22 [-65 .. 22] | -17 [-71 .. 38] |
| five days of the mark | 52 | 31 | 110 | +32 [-14 .. 76] | -10 [-50 .. 30] | +40 [4 .. 77] | +40 [3 .. 76] |
| 2-10 Nov | 63 | 28 | 31 | -26 [-57 .. 6] | -29 [-78 .. 19] | -17 [-40 .. 6] | -14 [-37 .. 10] |
| other days | 757 | 346 | 770 | -181 [-320 .. -43] | -257 [-436 .. -78] | -67 [-161 .. 27] | -81 [-190 .. 28] |
| coarse step | 2432 | 926 | 618 | -294 [-534 .. -53] | -86 [-410 .. 238] | +6 [-166 .. 179] | -75 [-284 .. 134] |

- C3's gain stands only on the five days the mark was found on (+40 [4 .. 77]); 2 - 10 November -17, the other days -67.
- Without the evening of 23.10: live 971, C3 928. Without the 3 best coins: live 542, C3 511.
- Coarse step (not live's): C3 624 against 618, A3 324. Two parts on one price step: 1 send a grid at N = 3 and 20 at N = 5 of 2 432; none on the fine step. No place at or beyond the stop; smallest order 19.8 $.

## Where the difference comes from
| blows | live lots | live $ | A3 less live | C3 less live |
|---|---|---|---|---|
| turned before 1 % beyond the tip | 188 | +1 515 | -391 [-525 .. -257] | -193 [-280 .. -106] |
| went 1 % beyond | 216 | -603 | +216 [124 .. 308] | +149 [74 .. 224] |
| no fill at the tip | 0 | 0 | 0 | 0 |

At live's total size: A3 -720 and +328, C3 -376 and +206. The whole table, by the mark too: `split-entry/split.md`.

**Why the mark does not carry it.** At low-mark sends 137 of 241 lots go on, at the rest (mark high or none) 80 of 164. Without the five days, stopped within 1 s: 66 of 223 filled (30 of 100) under the border, 45 of 147 (31) over it: on the fine step this mark does not separate the stops (H-587 read the same: 29 against 29). The mark is H-587's: its sends without the five days come out exactly (406.0 / 388.2 / 26.0 a grid).

**Thesis: not confirmed.** At the low-mark sends the ladder is not better than the single limit (-44 [-148 .. 60] at 5 $, -170 at live's size).

## Attack
- **Mark or dollars?** The same number of ladders at random sends of the coin-day (`split-entry/draws.md`): at 5 $ random gives 829 [802 .. 855] against C3's 867, none of 200 draws reaches it; C5 857 against 808 [778 .. 835]. At live's total size 741 against 724 [692 .. 756], 26 of 200 at or above. So the mark picks sends where the ladder costs less than at random, by some 40 $, not enough to beat live, and at equal dollars not told apart from chance. Only 416 of 1 260 coin-days (per grid) have sends on both sides.
- **Money a dollar risked**: live 0.450, C3 0.483, C5 0.496, A3 0.458, B3 0.410 (planned loss of the filled parts). A3 at live's size: minuses -742 against -1 051, money 519 against 911 — the smaller bill is fewer dollars filled: a dollar risked earns about the same (0.464 against 0.450).
- **The plain ladder (B)**: B3 615 $, minuses -774, fall 48: a quarter less pain for a third less money.
- **One evening, one coin**: C3 less live by coin-day is at most 20 $ (EVAAUSDT, day 20787), by coin 15 $: no single event makes the number.
- **Avalanches** (`split-entry/attack.md`): 80 positions a grid are stopped within 0.1 s and every one has all its parts filled; live loses 383 $ on them, A3 361, C3 369, B3 214. The ladder gives no new ones back.
- **The 5 $ is at the stop price, not in a gap**: the worst position is -22.8 $ (A3, C3) and -24.6 (A5, C5) against live's -17.3; at 5 $ the ladder's total size is 1.5 - 1.7 x live's.

## The new data, counts (2 - 10 November)
28 coin-moments of low-mark sends (`split-entry/book.md`): 1.4 of 3 places and 2.1 of 5 stand in front of a level of 3 x usual or more. The price turns before the next place at 29 of 100 reached backed places against 36 unbacked (N = 3; 14 and 11 reached a grid), 24 against 17 (N = 5; 21 and 18). Within one price step: none on either side. No difference that keeps its sign, on very few events. The book is diffs only, no snapshot: at 17 of 84 and 31 of 140 places nothing was reported within a step behind.

## The prediction, scored
A3 guessed 650, got 736. C3 within ±150 $ with zero in the band: yes. Low-mark share "about a third": wrong, 430 of 873 sends. The gain on the went-on blows at low-mark sends was to exceed the loss on the turned: wrong (+149 against -193). Backed places rare: wrong (4 of 10); turn share within noise: yes.

## What works, and what to try next
- Works: under one common stop the deeper parts take back a quarter to 45 of 100 of the loss of the blows that go on (+149 .. +272 of -603 at 5 $).
- Does not: equal parts give up more on the turned blows. A ladder is worth reading again only with a mark that tells at the send which of the two it is; H-587's does not on the fine step.

## Heavier first part, nearer places (the verifier's table, looked at after)
Fine step: forms with a heavier first part or places nearer the tip come nearer to live, none above it (80 / 10 / 10: -33 $ [-67 .. +1]; 20 / 30 / 50: -298 [-503 .. -93]); `docs/research/reviews/tk1125-verifier-2026-12-26-split-wait.md`. The replay here does not use `fill_and_dead` of `tipquotes/live.rs`.

## Not checked
The colour exit in place of the 10 s clock; our queue and the printed size at a place (at 5 $ the ladder is 1.5 x live's size); the deposit's limit; the engine; days after 18 December.

## How
`alpha-look split-entry --out <dir>` (`looks/src/splitentry/`), on srv `/data/tk1125/split/`.
