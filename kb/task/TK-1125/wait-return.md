# TK-1125 / H-589: wait instead of skip - hold a fresh send until its return has stood (a look, 26.12.2026)

Owner: «либо не входили с лимитками там, где палка ещё летит» · «проверь еще с ебаным шагом цены монеты» · «только если пробуешь не упарывайся жестко. сначала мвп собирай».

**Frozen before any outcome of these rows** (this page's first commit). Seen days: 1 October - 18 December 2026. A candidate, never a proof; no engine run. Known before the freeze: item 3b of `return-speed.md` (counts from prints: 1 615 held sends a grid on H-587's days, all price steps; 995 sent at the same extreme, 620 at a further one by 0.51 % at the middle, none never; wait 4 ms at the middle, 106 ms at 90 %; 368 stored fills fall before the held order stands, +384 $) and `split-entry.md` (live's money at the low-mark sends, fine step: 470 $ on 241 lots).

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
