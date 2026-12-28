# TK-1125 H-631: the first 100 ms after our fill (plan and reading rule, pushed before any $)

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
