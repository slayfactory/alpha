# TK-1125: another list for the blow entry, at the real price — reading of PS-1480 / PS-1481

Written 22.12.2026. Tables `new-list-res-*.tsv` (`t3/tk1125-new-list` @ d3eb1b5ab, reader's note `new-list-results.md`). $ = four grids / 4 on one 500 $ deposit, 1 Oct – 18 Dec 2026, days seen hundreds of times; entry by the fill rule, exit at the real book; […] = 3-day blocks. Lists: **A** = a known wick in the last 24 h, **B** = none in the last 30 days or ever, **added** = A or B and not on the old list. «of the deposit» = of 500 $.

Owner: «проверь еще с ебаным шагом цены монеты. туда в любом случае не получится ни заходить ни выходить хорошо, но на бумаге давать будут хорошо» · «если сджелки реально охуевше приносят» · «просадки нет. почему метрики не написал основные?»

## Answer: by the registered stop line «держит стакан (виденные дни)»
| | trades | model | real price | $ a trade [95 %] | win / loss | without the ten best |
|---|---|---|---|---|---|---|
| X3 added | 232 | +198 | **+159 $ (31.7 %)** | 0.68 [−0.10..1.54] | 1.26 | +5 |
| `a` added | 229 | +264 | **+152 $ (30.5 %)** | 0.67 [−0.55..2.25] | 1.34 | −156 |
| X3 old, same rules | 220 | +334 | +299 $ (59.8 %) | 1.36 [0.58..1.99] | 1.50 | +100 |
| `a` old, same rules | 221 | +368 | +316 $ (63.2 %) | 1.43 [−0.29..3.18] | 1.61 | −25 |

1. **The line asked only for a sum above zero on both cells, and it is; both bands cross zero.** So it says «the book does not eat them», not «they earn». An added trade brings half of an old one, and ten trades carry the whole sum. They are not the «охуевше» of В-369: win / loss 1.26 – 1.34 against 1.5.
2. **MAIN, the cost: −0.37 $ a trade [−0.82..0.00] on X3 and −0.82 [−1.58..−0.24] on `a`; the old list −0.19 and −0.25.** Of the added 87 $ on X3: the stops 34, the exits by signal 3, the entry 50. On the old list 41: 28, 5, 8. The loss sits at the entry (fills nobody can count on) and at the stops, not at the signal.
3. **A and B:** A +19 $ on 56 trades, B +143 on 177. A had 53 of its 62 $ of cost at the entry. B comes in crowds: 23 orders at once at the most, 17 % of the time two and more; one deposit refuses 63 of its fills.
4. **Months:** October −1, November +72, December +88 $ by the day of the exit. The old list: +187, +56, +65. The added trades pay where the old list was thin, and nothing in October.
5. **Sides:** long +105 [−28..244] on 121, short +54 [−55..174] on 111; `a` long +188, short −36. No side is visible alone.

## The price step (his question)
| step over the price | old: trades, model → real | added: trades, model → real |
|---|---|---|
| under 0.01 % | 88, +275 → **+255 [105..462]** | 59, +79 → +67 |
| 0.01 – 0.03 % | 82, +82 → +68 | 82, +94 → +74 |
| 0.03 – 0.1 % | 46, +5 → +5 | 74, +73 → +67 |
| 0.1 % and more | 6, −20 → −20 | 22, +2 → −1 |

(All fills on one deposit, without the fill rule.) Coarse steps give nothing even on paper here, so the paper does not flatter them; there are few of them. **On the old list 255 of the 308 $ come from the finest step.** On the added coins no step stands out.

## The deposit that reinvests (another queue: the money is held from the fill, not from the order)
| 500 $ → | end | months | drawdown | Sharpe | wins | win / loss | worst | days + / − | trades |
|---|---|---|---|---|---|---|---|---|---|
| old | 968 | 55.5 / 10.3 / 12.7 % | 7.9 % | 5.5 | 52 % | 1.55 | −2.9 % | 30 / 22 | 224 |
| added | 731 | 3.7 / 14.4 / 23.2 % | 10.5 % | 4.2 | 51 % | 1.28 | −3.4 % | 39 / 28 | 261 |
| both | **1 405** | 61.3 / 26.2 / 37.9 % | 10.9 % | 7.2 | 51 % | 1.39 | −3.4 % | 45 / 28 | 482 |

- Both together: longs 806, shorts 872. The two lists hardly meet: 2 trades refused.
- The added row here is +202 $ fixed on 261 trades against +159 on 232 in the answer: only the queue differs. An order that holds its money while it waits takes 29 trades and 43 $.
- МПУ of both lists: median −1.6 %, worst twentieth −4.2 %, worst −7.7 % of the price (the last two before the fill rule).

## What this cannot say
- **The lists were cut on these days.** A and B were seen in the outside run (PS-1477) before they became a rule, and C (1 – 30 days, −138 $ in the model) was left out by its sum. The Sharpe of 7 carries that.
- **The stops were in sight before the registration** (PS-1481): the critic's record of the outside reading prints the whole new list with real stops, and its subtraction from the old list gives the added stops to a dollar.
- The entry is a rule on the $ traded beyond our price, not a queue.
- 4 December out: +136 $; the last 72 h of a contract out: +156 $. Neither carries the sum.

## What follows
1. The added trades go to the site as a second list, A and B marked apart (the registered consequence), with the sentence of point 1 beside them.
2. The base of the search stays the old list. The added one is a second set of coins for every next check of the line (delay, timer, stop: PS-1482): a rule that helps on one and hurts on the other is a rule of the days.
3. Only days nobody has seen can tell whether the cut A / B is real; that needs the owner's word (В-358).
