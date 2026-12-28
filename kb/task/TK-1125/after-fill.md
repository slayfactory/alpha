# TK-1125 H-631: the first 100 ms after our fill (plan and reading rule, pushed before any $)

**Read before the repair of the stop's charge: version 4's $ here are too low, its fall and risk / reward slightly too bad; see `post-only.md`.** Its numbers stand on the reader before that repair; not rerun.

Owner: «В общем-то, ключевой запрос, ключевая задача — это убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит.» · «где купить в конце палки так чтобы ебало себе не сломать если что» · «только если пробуешь не упарывайся жестко. сначала мвп собирай» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии» · «меня интересует всегда просадка и риск ревард» · «таймер мне совсем не нравится»

**Thesis.** 21 - 27 % of version 4's lots go on against us by over a quarter of the stick within 1 s and hold 50 - 57 % of all minuses. What the tape does right after our fill (who trades beyond us, how much, does anybody buy back) shows it before the stop, and a limit on the first bounce back sells dearer than the stop. False if the ceiling of step 1 is small, or if no sign beats the price itself.

**Against it (known).** H-516: 1.2 s after the fill, beyond our price, holding = leaving at market («the state is the price»); H-596, H-617: marks after the fill with a market sale sold the bottom. New here: the first 100 ms, and the exit is a limit.

## Data

Version 4 with a third at +2.5 % (the lots H-621 and the site use): `/tmp/tk1125-po/{fj,oct}/new4`, one 500 $ deposit, four grids, 4 ms, 1 February - 31 July and 1 October - 18 December 2026. Tape `/data/p42-tk599/tick-store`. No other day is read. **Gate:** the rows reproduce 4 404 $ / fall 10.3 % and 1 377 $ / 9.7 %. Reader `alpha-look assembly --after-fill` (no engine run).

## Definitions

- **Stick** S = the move from the blow's reference price to our price. **Goes on** = the furthest a print stands against us within 1 s of the fill, G. **Flying lot** = G / (S + G) > 1/4.
- **Clock.** The news of the moment w is every print stamped up to fill + w (exchange's clock). The order is sent one flight after that moment and arrives one flight later: it stands from fill + w + 2 flights.
- **Open lot.** A lot that still holds coins when the new order arrives. The rest are unchanged.

## Step 1: the ceiling (an all-knowing eye marks the flying lots)

w = 5, 20, 50, 100 ms. On a marked open lot a new limit sells all that is left, standing beside version 4's stop and exit: (a) at our fill price; (b) halfway between the furthest print of [fill, fill + w] and our fill price (on the price step, never nearer than asked). It fills by prints strictly beyond it, maker fee, from its arrival to the stored exit; what is left leaves at the stored exit. It is nearer than the take at +2.5 %, so it takes that part too. Beside: each print gives our order 10 % of itself (the site's share note). Read per w and exit: $ and largest fall (% of 500 $), the change against version 4.

**Reading rule 1.** An exit passes when, at its best w, the ceiling adds at least 300 $ on February - July **and** 100 $ on October - December. If neither exit passes: stop and report.

## Step 2: the signs at fill + w (read only if step 1 passes)

On open lots: (1) takers' prints beyond our price, number; (2) their $ against the $ of the fill's own moment; (3) distance beyond, as a share of the stick from the reference price (**the price itself**); (4) prints on our side (takers buying back), number; (5) mean time between prints; (6) share of the last second's $ printed after the fill; (7) the still coin; plus (8) $ of our-side prints against the $ that filled us. A sign is read beside the price: AUC within bins of the same distance (0, (0, 2], (2, 5], (5, 10], (10, 15], (15, 25], over 25 % of the stick), pooled by the pairs in each bin. Target: the flying lot. The direction and w of each sign are chosen on October - December and read on February - July, then the mirror. Also printed: the plain AUC, the share of flying lots in the best fifth, beside the same for the distance alone.

**Reading rule 2.** A sign beats the price when its within-distance AUC, on the range it was **not** chosen on, is at least 0.55 in **both** directions. 8 signs × 4 w are looked at: the AUCs of the chosen ones are printed with the number of looks.

## Step 3 (only if a sign passes rule 2)

One row of version 4: open lots in the sign's best fifth (threshold from the chosen range) get the better exit of step 1. Read: largest fall %, bad case % (one in twenty of 4 000 redraws of 3-day blocks), risk / reward, then $, long / short / all, months, the ten best lots' share, the longest losing run. Control: the same number of random open lots of the same distance bin, treated the same. Then 8 ms for that row alone. **Kept** if on both ranges at 4 ms the fall and the bad case are not larger, risk / reward not lower, $ higher than the control.

## Result: the ceiling is too small on October - December, stop (steps 2 and 3 not read)

**Version 4 stays as it is.** Even an eye that knows which lot will fly saves at most +443 $ on February - July and +96 $ on October - December. Rule 1 asks one exit for 300 **and** 100 $; neither has it (at the fill 443 / 91, half way back 387 / 96). Measured, seen days, 4 ms; the gate holds (4 404 $ / 10.3 %, 1 377 $ / 9.7 %).

**The best ceiling, and why it pays.** A limit half way back, 5 ms after the fill, on the flying lots only: largest fall 10.3 -> 9.4 % and 9.7 -> 8.9 %, risk / reward 1.78 -> 2.16 and 1.87 -> 2.03, +387 and +96 $. It sells on the first bounce what version 4 sells at the stop. It is not tradable: the lots are picked by their next second.

Flying lots only (all-knowing eye), one 500 $ deposit; largest fall % / risk-reward / $ over version 4 (`after-fill/ceiling.tsv`):

| mark w, exit | February - July | October - December |
|---|---|---|
| version 4 | 10.3 / 1.78 / 4 404 $ | 9.7 / 1.87 / 1 377 $ |
| 5 ms, at the fill | 9.6 / 2.22 / +443 | 9.5 / 2.00 / +91 |
| 5 ms, half way back | 9.4 / 2.16 / +387 | 8.9 / 2.03 / +96 |
| 20 ms, at the fill | 9.4 / 2.13 / +361 | 9.7 / 2.00 / +70 |
| 20 ms, half way back | 9.2 / 2.09 / +323 | 9.7 / 1.98 / +63 |
| 50 ms, at the fill | 9.3 / 2.04 / +287 | 9.7 / 1.99 / +60 |
| 50 ms, half way back | 9.1 / 2.02 / +259 | 9.7 / 1.98 / +53 |
| 100 ms, at the fill | 10.0 / 1.98 / +236 | 9.7 / 1.93 / +53 |
| 100 ms, half way back | 9.1 / 1.99 / +242 | 9.7 / 1.94 / +54 |

With 10 % of each print for our order: +405 / +88 (at the fill), +366 / +81 (half way), 5 ms.

**Why so small: the stop is faster than the news** (`after-fill/reach.tsv`). The new order arrives at fill + w + 8 ms.

| | February - July | October - December |
|---|---|---|
| flying lots: share of lots; of all minuses | 21.4 %; 50.3 % | 24.5 %; 50.6 % |
| their exit after the fill, ms: quarter / half / three quarters | 8 / 13 / 196 | 8 / 9 / 68 |
| flying lots a grid still open when the order arrives, w = 5 ms | 158.5 of 317.5 | 41 of 116 |
| their minuses still open then, w = 5 / 100 ms | 59.5 / 43.8 % | 40.7 / 28.5 % |

8 ms is the earliest exit the clock allows (the fill's news and the stop, one flight each): a quarter of the flying lots are out before any sign after the fill could move an order.

**Added after the first read, not in the plan.** The new limit is often marketable when it arrives (91 of 170.5 orders on February - July at 5 ms: the price had already bounced past it), and by the plan's fill rule it still waits for a later print. Beside: it takes at once at its own price with the taker's fee: +439 / +90 (at the fill), +373 / +95 (half way). The verdict of rule 1 does not move.

**Limits.** The eye knows who flies, not who loses: a flying lot that would have come back to win is cut too. October - December misses rule 1 by 4 $, but a ceiling is the most a sign could get; a real sign takes a part of it. Seen days. 8 ms not run (step 3 only). The signs of step 2 were computed in the same read and were not looked at (srv `/tmp/tk1125-af/out4/signs.tsv`, tmpfs).

**What to try next (not measured).** The loss of the flying lot is mostly decided within one round trip of the fill, so the lever is what the robot does before the fill (how it sends, what size) or a shorter flight.

**Command.** `systemd-run --unit=tk1125-af-run bash /tmp/tk1125-af/src/tools/p42/tk1125/after-fill/srv.sh build read` (reader `alpha-look assembly --after-fill`, `looks/src/assembly/rows/after/`). Wall on srv: build 1 048 s, read 803 s for both ranges at 3 threads.
