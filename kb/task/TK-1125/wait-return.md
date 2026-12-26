# TK-1125 / H-589: wait instead of skip - hold a fresh send until its return has stood (a look, 26.12.2026)

Owner: «либо не входили с лимитками там, где палка ещё летит» · «проверь еще с ебаным шагом цены монеты» · «только если пробуешь не упарывайся жестко. сначала мвп собирай».

**Frozen before any outcome of these rows** (this page's first commit). Seen days: 1 October - 18 December 2026. A candidate, never a proof; no engine run. Known before the freeze: item 3b of `return-speed.md` (counts from prints: 1 615 held sends a grid on H-587's days, all price steps; 995 sent at the same extreme, 620 at a further one by 0.51 % at the middle, none never; wait 4 ms at the middle, 106 ms at 90 %; 368 stored fills fall before the held order stands, +384 $) and `split-entry.md` (live's money at the low-mark sends, fine step: 470 $ on 241 lots).

## Result (read once, 26.12; seen days, no engine run)
**On the fine step, which live trades, waiting does not beat live: W 720 $ (144 % of the deposit) against 911 $ (182 %), -191 $ a grid [-437 .. +55], 326 lots against 405. Bar not met.** The sum of minuses is 21 % smaller (-833 vs -1051) and the fall 26 % smaller (47 vs 64), but the money is 0.79 of live's, under 0.95; per $ of planned loss 0.442 against 0.450. Against random holding (R: 704 $ [652 .. 750], 60 of 200 draws at or above W) the mark's choice is not told apart, so the thesis does not hold on the fine step.

What works: the further extreme. The same 103 lots earn -201 $ at the old place and +119 $ at the new (+320 [171 .. 470]; per lot -1.95 → +1.16), so it is the place, not fewer lots. What eats it: 81 lots live fills and W does not, +503 $ (6 $ a lot). Both groups are sorted by what the price did later, so only the net is a choice: -191 $.

**Coarse step, beside: W 925 $ against 618 $, +307 $ [40 .. 573]**; minuses -2389 vs -2933, fall 117 vs 204; R 654 $ [565 .. 729], no draw of 200 at or above; long +123, short +184, October +168, November +96, December +43; without the 3 best coins 612 vs 348 $; without the evening of 23.10 904 vs 581 $. Live does not trade this step, the bar was read on the fine one, and the row sent only at a print gives +248 $ [-36 .. 533]. A direction, not a proof.

**The coarse figures above have no deposit limit and one deposit cannot make them** (mended after the reading, from the verifier of 7f74103a6, `docs/research/reviews/tk1125-verifier-2026-12-26-split-wait.md`; its figures, not this page's replay):
- With one 500 $ deposit on the coarse step live makes 66 $, not 618, and W 368 $, not 925: +302 $ [+44 .. +559]; sent only at a print +243 [-79 .. +564].
- Live on the fine step with the row on the coarse step, one deposit, 1 255 $ against live on the fine step alone 886 $: +368 $ [-94 .. +830] (at a print only +283 [-158 .. +724]). This is the choice for real money, since live does not trade the coarse step, and its band crosses zero.
- **The +302 is the replay's; the engine's run gives +49** (`wait-engine.md`; the verifier of 88c15390f): the replay's comparable row, sent only at a print, is +243; resends, refusals and the wave's life change +10 $; the deposit's room takes 85 $ and the stop and exit through the book 121 $, both mostly on one evening (4 December).
- **Most of the gain is the new extreme, not the mark:** the same hold without the mark (the bounce stood 4 ms, sent at the new extreme) makes +192 of the +307 (+120 of 302 with the deposit); on the fine step it gives 734 $ against W's 720.
- **Book depth is not in the replay:** the engine's own coarse lots are 678 $ by the tape with one deposit and about 325 $ walked through the book (model).
- «No draw of 200» overstates the mark: R is not sent again after a refusal and asks for no 2 % back, and for 476.5 of 1 269.8 low sends the coin-day holds no other send, so R only shuffles waits there.

**To try next:** an engine run of the wait on both steps with a plain 4 ms beside (the engine's life of the order and its refusals); on the fine step, a way to get the further place without giving up the first fill.

## Thesis
A send whose return is younger than 4 ms is too early; held until the return has stood, it goes to the last extreme of the stick, so it buys nearer to the end. **False if it is no better than live, or no better than holding the same number of random sends.**

## Definitions
Sends, the replay of one order (4 ms flight, post-only, life 5 s, fill strictly through the price, stop on a print at the stop, else 10 s after the fill, worst print of our side, fees 0.014 / 0.035 %), size (5 $ at the stop, at most 500 $), a grid = four grids / 4, fine step = under 0.01 %: all as `split-entry.md`; one limit, live.

- **The mark** as there; **low** = under 0.244.
- **Held** (item 3b): at every later ms the order goes if the price (the last print) stands 2 % or more back from the running extreme (prints after the send move it; it starts at the send's price) **and** the return as of 4 ms earlier over the return now is 0.244 or more. It is sent at that extreme, at that ms. Given up 60 s after the last new extreme (the send's ms counts as the first). Nothing after that ms is read to decide it.
- **Stop** at the new send: a quarter (0.3 - 5 %) of the largest 1-s move of the blow known then: the engine's `max_1s` over the prints from the blow's reference print (the last one 1 s before `t_blow`) to the new send. The same function at the stored send is compared with the stored figure (how often equal, printed).
- **Refused** on arrival (the price is already beyond): as live, which sends again - the order is held on from 4 ms after the arrival, by the same rule. Counted.
- **One order a stick**: live has one order per blow and side and the next blow of the side comes over 60 s later. A later stored send of the same coin, side and grid that falls while the held one is still waiting or in the book is the same stick: dropped from the row, counted. The deposit's limit is not held.

## Rows (no others chosen later)
| row | what is held |
|---|---|
| live | nothing |
| **W** (named) | the low-mark sends; the rest as live |
| W-all | every send until the rule holds. A send with a mark of 0.244 or more holds it at its own ms and goes as live, so W-all is W plus the sends with no mark |
| R (control, 200 draws) | per coin-day and grid, as many random sends as W holds, each for one of W's waits there, then sent at the extreme reached by that ms, no other condition, not sent again if refused |
| L4 (control) | each low-mark send a plain 4 ms later at its own extreme and stop: is W only a delay? |
| all 4 ms later (beside) | every send, 4 ms later at its own extreme |

## Printed
The columns and strata of `split-entry.md` (fine step first, coarse beside; long / short / all; months; the five days of the mark, 2 - 10 November, the other days; without the 3 best coins; without the evening of 23.10), the difference to live by coin-days with its 95 % band. Where the difference comes from, held sends by: fill lost (live fills, W does not), same extreme later (both fill), further extreme (both fill: the same blows' money at the old and at the new place), new fill, neither. The counts of item 3b again (H-587's days, all steps) as a check of the code.

## Prediction (written before the run)
- Fine step: W 780 $ a grid against live's 911, difference -130 [-260 .. 0]; W-all within 10 $ of W.
- Lost fills cost more than waiting brings: on the further extremes a lot earns more at the new place than the same blows did at the old, but fewer lots fill.
- L4: 850 $. R: mean 850 $, W inside its 2.5 - 97.5 % span.
- Coarse step: W below live.

## Bar
As `split-entry.md`: W beats live by coin-days (the 95 % band of the paired difference above 0), or holds at least 0.95 of live's money with the sum of minuses or the fall a quarter smaller or more. Otherwise a direction: what part works and what to try next.

## Where the difference comes from, fine step (W, a grid; all groups and both steps: `wait-return/wait-split.md`)
| what the send became | live lots | live $ | W lots | W $ | W less live [95 % by coin-days] |
|---|---|---|---|---|---|
| fill lost: sent further, not filled | 77 | 465 | 0 | 0 | -465 [-673 .. -258] |
| fill lost: same extreme later or never sent | 4 | 38 | 0 | 0 | -38 [-77 .. +1] |
| both fill, same extreme | 57 | 168 | 57 | 168 | 0 |
| both fill, further extreme | 103 | -201 | 103 | 119 | +320 [171 .. 470] |
| new fill | 0 | 0 | 2 | -8 | -8 |
| not held | 164 | 441 | 164 | 441 | 0 |

## Attack
- **Best coin-day and coin.** Fine: the largest coin-day is MAGMAUSDT (day 20748), -50 $; coins run from BTWUSDT -69 $ to EVAAUSDT +53 $. Coarse (+307 $): the largest coins VELVET +65, BULLA +60, AGT +53 $, the largest coin-day +35 $.
- **Parts of the days** (added after the reading): fine - no part has W above live (long -171 [-322 .. -19], short -20, months -139 / -2 / -51); coarse - every part above, two of them with the band above zero (short, the days without the five of the mark).
- **One order a stick:** no later stored send fell inside a held one (0 dropped). A refused held order is held on and sent again, as live resends: 23 sends on the fine step, 27 on the coarse.

## Checks
- Gate: one limit = live, 405 lots and 911 $ a grid. The fill is the engine's rule (a print of the arrival's ms counts as before the order), `sim::fill` in `looks/src/splitentry/`; `fill_and_dead` of `tipquotes/live.rs` is not used here, nor in the split page's replay.
- Item 3b reproduced on H-587's days: 1 615 held, 995 same extreme, 620 further by 0.51 / 2.83 %, never 0, wait 4 / 106 ms.
- The recomputed largest 1-s move equals the stored one in all but 11 sends a grid of 3 305.

## Beside, after the reading (the verifier's five points, `4a17923a6`)
- **W at a print only** (a held order goes only in a ms that has a print): fine 719 $, -192 $ [-438 .. +54] - the same; coarse +248 $ [-36 .. 533]. Its counts: 948 same extreme, 666 further, 1 never, wait 4 / 539 ms (the verifier's, with the wave's close: 919 / 677 / 19, 4 / 441 ms).
- **Live fills before the held order stands:** fine, H-587's days 135 lots +179 $ (the verifier: +208 $), all days 147 lots +209 $, 75 of them filled by the held order all the same; coarse, all days 222 lots -53 $, 110 filled.
- **Refusal** was in W from the start (fine 23 sends, coarse 27). **Plain 4 ms** is L4: fine 667 $, -244 [-426 .. -63], so on the fine step the wait is worth more than the bare delay (W 720 $); that speaks for the new extreme, not for the mark (the hold without the mark: 734 $); coarse 663 $.
- **The order's life** here is 5 s from arrival, as in the split page; the engine's close by the wave is not replayed (the verifier: 2 sends).

## Against the prediction
W fine guessed 780, got 720; the band crosses zero (guessed -260 .. 0); W-all 713, within 10 $ of W: right. L4 guessed 850, got 667; R guessed 850, got 704, W inside its span: right. Coarse W guessed below live, got above: wrong.
