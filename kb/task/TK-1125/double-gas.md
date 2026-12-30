# TK-1125 H-640: a larger order while the deposit stands near its top, the brake below it

Owner: «выясни как удвоить прибыль без просадки или с малой просадкой» · «или приблизиться к удвоению» · «ты куда то не туда свернул. опять взлом системы за счет риска» · «что угодно кроме можешь юзать как взлом системы но не просадку»

Frame: `double.md` (row 2; it binds). Thesis: the fall is made by rows of losses on one evening, not by single lots, so size taken where no row has begun buys $ cheaper than size everywhere; false if the plain larger order with the same brake earns as much at the same bad case.

## Result (30.12; the rule and the cells below were written first)

All numbers measured on stored lots. FJ = February - July, OD = 1 October - 18 December 2026. $ on a 500 $ deposit; fall and bad case in % of 500 $. Target: twice 8 720 | 2 730, near 7 415 | 2 320.

**Best row by the written choice: version 4, order x 2 while the fall is under 1 % (k 2, u 1).** Chosen on FJ and, in the mirror, on OD. The twin's repair moved this pick: with the first twin the rule chose k 1.25 u 1 on FJ (+27.3 | +7.4 % over it) and k 2 u 1 on OD (+6.4 | +14.0 %). The paired bar is passed forward (OD 89 %), not in the mirror (FJ 72 % < 80).

| 4 ms, version 4 | $ FJ \| OD | fall % | bad case % | risk-reward | worst lot $ | mean order \| most out $ | k filled | above plain twin % | paired % |
|---|---|---|---|---|---|---|---|---|---|
| ruler | 4 362 \| 1 366 | 7.11 \| 7.14 | 7.35 \| 7.53 | 1.98 \| 2.15 | -20.6 \| -15.7 | 266 \| 493 | 1.00 | - | - |
| **k 2 u 1** | **5 291 \| 1 725** | 7.78 \| 7.42 | 8.00 \| 8.12 | 1.85 \| 2.07 | -32.5 \| -14.9 | 349 \| 943 | 1.79 of 2 | +5.2 \| +12.6 | 72 \| 89 |
| k 1.5 u 2 (named) | 5 166 \| 1 647 | 7.62 \| 8.13 | 7.85 \| 8.42 | 1.88 \| 2.14 | -24.6 \| -15.6 | 333 \| 739 | 1.40 of 1.5 | +4.8 \| -5.1 | 90 \| 62 |
| k 1.5 u 1 | 4 953 \| 1 626 | 7.44 \| 7.35 | 7.67 \| 8.04 | 1.87 \| 2.12 | -24.6 \| -11.1 | 320 \| 708 | 1.40 of 1.5 | +2.8 \| +6.4 | 92 \| 92 |
| k 1.25 u 1 | 4 680 \| 1 528 | 7.26 \| 7.01 | 7.53 \| 7.81 | 1.91 \| 2.14 | -20.5 \| -12.9 | 296 \| 590 | 1.21 of 1.25 | +2.4 \| +7.4 | 83 \| 95 |
| plain k 1.5 | 5 234 \| 1 715 | 8.08 \| 6.93 | 8.20 \| 8.62 | 1.87 \| 2.13 | -24.6 \| -15.6 | 337 \| 739 | 1.40 of 1.5 | - | - |

**Why it pays.** Under 1 % of fall is where no row of losses has begun: 43 - 45 % of lots are made larger, and at 200 random placings of the same number the cell is ahead in 100 % (FJ) and 89 % (OD) of them. Every month with lots earns more than the ruler's. Partial compound: ruler 6 835 | 2 093 $ at 4.7 | 5.6 % of the top; k 2 u 1 7 642 | 2 737 $ at 5.1 | 6.3 % (risk-reward 1.57 | 1.90).

**The caveat that changes the decision.** As the bot lives it, the fall stops being small on FJ: at 3 ms 3 178 -> 3 537 $ (+11 %) for a bad case 9.5 -> 12.9 %; at 1.5 ms 3 731 -> 4 350 $ (+17 %) for 8.9 -> 12.6 %. OD keeps it: +21 % at 3 ms (bad 7.9 -> 8.1) and +24 % at 1.5 ms (7.8 -> 8.3). On FJ the jump is one lot, KOMAUSDT long of 5 April: -4.9 $ filled at 4 ms, -29.8 $ at 8 ms, doubled -60 $. Without it and DEXEUSDT short of 24 May the bad case of k 2 u 1 is 8.6 | 9.5 % at 1.5 | 3 ms against the ruler's 8.3 | 9.1 (verifier's count). Such lots are part of the road: at 8 ms 2 of 1 323 on FJ and 1 of 423 on OD lose over 8 % of their order. As lived k 2 u 1 is over its plain twin by +0.3 | +2.0 % on FJ, +19.9 | +20.5 % on OD; its risk-reward on FJ is 1.77 | 1.71, under 1.8.

**Twice or near: no.** Version 4 gives x 1.21 | 1.26. Most of it is simply a larger order: the plain twin at the same bad case already has 5 028 | 1 532 $.

**What works, and what to try.**
- The state is real but small: 4 of 9 cells beat the plain twin on both ranges at 4 ms, 7 of 9 at 3 ms. On SET 7 of 9, but SET's fall on FJ is 11 - 18 % (8 529 - 9 857 $), so no SET cell is a small-fall one there; OD SET stays at 7.4 - 11.4 % with 2 023 - 2 246 $ against 1 853. One small stick decides it (PIEVERSEUSDT, -42 $ on 406 $, doubled -84): without it k 2 u 1 makes about 9 960 $ at 7.9 | 7.9 % (verifier's count, 4 ms). Size near the top is still not carried onto the small sticks: at 8 ms two more lose 38 and 41 $ on 491 and 500 $, doubled 15 - 17 % of the deposit each. With k 2 u 1 on the version 4 lots of SET only: about 8 810 | 2 070 $ at a bad case 9.5 | 8.4 %.
- The small step costs least as lived. k 1.25 u 1 at 3 ms: 3 345 | 1 080 $ (+5 | +8 %) at a bad case 9.5 | 7.8 against 9.5 | 7.9 %. It passes the paired bar on both ranges at 4 ms. k 1.5 u 1: +8 | +13 % at 10.1 | 8.3 %.
- Moving the brake's steps to 3 % and 5 % cuts $ and the fall together; it is not a source of $.
- Next: carry k 1.25 - 1.5 u 1 as a lever on top of the other rows of `double.md`, and judge it on new days on the as-lived road.

**Item 7 (SET): no.** s = 0.115 % on 5 086 stopped lots, m = 1.096.

| SET, 4 ms | $ FJ \| OD | fall % | bad case % | worst lot $ | above plain twin % | paired % |
|---|---|---|---|---|---|---|
| ruler | 7 775 \| 1 853 | 8.68 \| 8.01 | 8.68 \| 8.17 | -42.2 \| -22.2 | - | - |
| a: S at most 250 $ (named) | 6 614 \| 1 578 | 7.19 \| 7.98 | 7.19 \| 7.98 | -25.7 \| -14.0 | +3.8 \| -16.7 | 81 \| 2 |
| a: S at most 300 $ (chosen on FJ) | 6 950 \| 1 669 | 7.29 \| 8.12 | 7.29 \| 8.00 | -30.8 \| -16.6 | +7.8 \| -11.8 | 94 \| not counted |
| b: both at most 250 $ | 5 952 \| 1 370 | 6.85 \| 7.69 | 6.85 \| 7.69 | -25.7 \| -14.0 | +1.1 \| -13.2 | 65 \| not counted |
| c: size by stop + slip (chosen on OD) | 7 760 \| 1 869 | 8.70 \| 7.82 | 8.70 \| 8.07 | -42.2 \| -22.2 | -0.2 \| -1.9 | not counted |
| a 250 $ + k 1.25 u 2 | 7 105 \| 1 703 | 7.83 \| 8.34 | 7.83 \| 8.01 | -25.9 \| -14.0 | +0.7 \| -10.6 | 45 \| not counted |
| a 250 $ + k 1.5 u 2 | 7 456 \| 1 846 | 8.24 \| 7.81 | 8.44 \| 8.25 | -31.2 \| -15.6 | -1.2 \| -7.5 | not counted |

- The ceiling was seen from one lot, so FJ cannot test it. OD: every ceiling row earns less than the plain twin, and the fall does not move (7.7 - 8.3 against 8.0 %).
- FJ without that lot's stick (`SET-x`, ruler 7 884 $ at 7.60 %): no ceiling row beats the plain twin by more than 0.3 %. Its gain on FJ was that one lot.
- After the 250 $ ceiling the fall on FJ, 7.19 %, is no longer one lot but a row of lots. The thesis is false as a source of $: the freed room, filled by k, ends below the ruler's $ on both ranges.
- Size by stop + slip changes nothing: the slip is small against the stop and fees, and the worst lot keeps its size.

**Limits.** Book rows: deposit admission by the ruler's size, so up to 1 000 $ out (2 000 $ in the compound). Our larger order's effect on the tape is not seen. "As lived" mixes the 4 ms and 8 ms lots only, version 4 only; 3 ms version 4 only. 313 (FJ) and 23 (OD) SET lots have no book picture. SET gate 7 775 | 1 853 $ against the brief's "about 7 778 | 1 865 before R5"; version 4 exact. The two fast-fill stresses of `double.md` were not run here; the verifier's count: every fill of the first ms missed, k 2 u 1 4 259 | 774 $ against the ruler's 3 443 | 708 at a bad case 9.0 | 6.8 %; half of the fast won lots missed, 2 501 | 728 against 2 352 | 666 at 9.1 | 8.5 %. The gain, +21 | +26 % at 4 ms, is then +24 | +9 % and +6 | +9 %, and the bad case on FJ stands at the 9 % limit.

**Files** (`double-gas/`): `read4/` 4 ms, `read3/` 3 ms, `life/` as lived, `ceil/` item 7. Reader: `assembly --brake-gas` (`--gas-ceil`), glue `tools/p42/tk1125/double-gas/run.sh`.

## The rule and the cells (written before any $ of a new row)

**State.** Fall = top of the closed $ so far less the closed $ now, % of 500 $, over the pieces closed by the send (the brake's own sum). No clock, open lots not counted.

**Order** = version 4's size x g:
1. the launch brake first: half from 4 % until under 2 %, a quarter from 7 % until under 3.5 % (g = 0.5 or 0.25);
2. else g = k while the fall is under u;
3. else g = 1.

**Cells:** k in 1.25 / 1.5 / 2, u in 1 / 2 / 3 %. **Named: k 1.5, u 2 %.**

**Beside:** plain k everywhere with the same brake (k 1.25 / 1.5 / 2); the brake moved (half from 3 % until under 1.5 %, a quarter from 5 % until under 2.5 %; «off» at half of «on», as the launch form) with k 1.5 and 2, plain and while under 2 %.

**A larger order is a real one.** b = version 4's order (at most 500 $). The order sent at g > 1 is s = max(b, min(g x b, the $ that traded against it in its second x the size rule, 10 % of the $ printed beyond its price within 100 ms)). The part up to b keeps the ruler's own assumption; only the part above it must be filled. Printed: mean g asked and mean s / b filled.

**The exit at the larger size.** The lot's result per $ = the stored result per $ + (the counter's result per $ at s − at b), both by `sitecount`'s count (book walked at that size, take and limit at the stop with 10 % of each print, as in `size-plan.md`). At s = b it is the stored result to the cent.

**Deposit.** A lot is taken when the ruler would take it: b (braked: b x g) fits into the 500 $ of ruler orders held. The lots are so the ruler's own; the real $ out is at most 2 x 500 = 1 000 $; the most that was out is printed. SET: the same rule, one lot a coin and side between the two streams (`small-sticks.md`).

**Books:** version 4 (a third, 4 ms) and SET (version 4 + the 3 - 5 % sticks). Days February - July and 1 October - 18 December 2026. LYNUSDT out, fees 0.014 / 0.035 %.

**Gate:** g = 1 gives 4 362 | 1 366 $ on version 4 and about 7 778 | 1 865 $ on SET.

**Measures.** Largest fall % of 500 $, risk-reward, $; all / long / short; months; worst lot; longest losing run; $ without the ten best sticks and without the best coin; lots; mean order; most out. **Bad case** = one in twenty of 4 000 redraws in 3-day blocks, the brake and the state replayed in every redraw (`brake.md`).

**Not risk in disguise.** Each row stands beside the plain larger order (same book, launch brake, same fill rule) at the same bad case. The row **beats** it when its $ are larger on both ranges. *Changed after the first read (30.12), a repair:* the first count found k by bisection, which assumes the bad case rises with k; with the brake it does not (plain 0.83 and 1.12 gave the same bad case), and the weaker k flattered the cells. Now the twin is the plain k of 0.50 - 2.00 (step 0.01) that earns most at a bad case no larger than the row's. The paired draws are counted only where the row earns more than its twin, and for the named cell.

**Paired draws** (`small-sticks.md`): the range's days redrawn in blocks, the same days for the row and for its plain twin; in each draw $ and the bad case (that draw's own blocks redrawn) are counted anew; the mark is the share of draws with more $ per $ of bad case. 1 000 draws of the days, 100 inner draws a grid. 80 % on the range that did not choose, over 50 % on the other.

**Choice.** On February - July: among the nine cells with small fall (`double.md`: fall 8.5 % or less, bad case 9 % or less, risk-reward 1.8 or more), the one with the largest $ above its plain twin, in %; none small: the same over all nine. Read on October - December; then the mirror.

**Random control.** The cell's own number of enlarged lots (a grid) are enlarged at random moments instead (the brake still first), 200 draws: the share of draws the cell beats in $ per $ of largest fall, and the random $ and fall in the middle. Says whether «near the top» knows anything.

**Money growth** (only for the best row and the ruler): all profit back in until the deposit is 1 000 $, then fixed; the order and the deposit's room grow with it (a loss below 500 $ shrinks it); the brake counts each result over the deposit its order came from. Fall in % of the running top, risk-reward, $.

**Roads.** 4 ms first; then 3 ms for version 4 (stored lots of `neighbours.md`) and as in life.

**Not seen by construction.** Our larger order's effect on the tape and on the queue; two orders of one coin in one second sharing the same prints.

## Item 7: an order ceiling and a size by stop + slip, on SET (rule written before its numbers)

Added by the coordinator after the first table: on SET every k above 1 only made one lot deeper. The risk a stop does not see is the slip, and it grows with the $ of the order; the short sticks have the shortest stops and so the largest orders.

**The ceiling was seen from one lot, so February - July cannot test it; October - December and the bad case without that lot can.**

- **a.** S's order at most c = **250** (named: a sale 10 % off the entry costs 25 $, near version 4's worst lot), 300, 400 $; version 4's lots untouched.
- **b.** the same ceiling on both streams.
- **c.** size by stop + slip: each order x m x (stop + fees) / (stop + fees + s). s = one number for all lots, the mean slip beyond the stop (loss above the stop and the two fees, at least 0) on February - July's stopped lots of SET; m = one number, so that February - July's mean version-4 order of the lots of SET stays as it is; both carried to October - December. A lot made larger must fill as above.
- **Each alone with the launch brake**; then a at 250 $ with the named states for both streams: k 1.25 u 2 and k 1.5 u 2, S's order at most 250 $ after k.
- A lot made smaller holds less of the deposit (the freed room is the point); the ruler's lots are unchanged by this.
- Beside each the plain twin, the paired draws where the row earns more than its twin, the mirror, the worst five lots of each row, and on February - July the same rows with the ruler's worst lot's stick taken out of the book (`SET-x`).
