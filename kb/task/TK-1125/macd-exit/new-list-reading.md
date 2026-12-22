# TK-1125: another list for the blow entry, at the real price — reading of PS-1480 / PS-1481

Written 22.12.2026. Tables `new-list-res-*.tsv` (`t3/tk1125-new-list` @ d3eb1b5ab, reader's note `new-list-results.md`). $ = four grids / 4 on one 500 $ deposit, 1 Oct – 18 Dec 2026, days seen hundreds of times; entry by the fill rule, exit at the real book; […] = 3-day blocks. Lists: **A** = a known wick in the last 24 h, **B** = none in the last 30 days or ever, **added** = A or B and not on the old list. «of the deposit» = of 500 $. Critic: FIX, 8 edits, all in with the critic's text: `docs/research/reviews/tk1125-critic-2026-12-22-new-list-reading.md`; the critic's own counts have no fill rule.

Owner: «проверь еще с ебаным шагом цены монеты. туда в любом случае не получится ни заходить ни выходить хорошо, но на бумаге давать будут хорошо» · «если сджелки реально охуевше приносят» · «просадки нет. почему метрики не написал основные?»

## Answer: by the registered stop line «держит стакан (виденные дни)»
| | trades | model | real price | $ a trade [95 %] | win / loss | without the ten best |
|---|---|---|---|---|---|---|
| X3 added | 232 | +198 | **+159 $ (31.7 %)** | 0.68 [−0.10..1.54] | 1.26 | +5 |
| `a` added | 229 | +264 | **+152 $ (30.5 %)** | 0.67 [−0.55..2.25] | 1.34 | −156 |
| X3 old, same rules | 220 | +334 | +299 $ (59.8 %) | 1.36 [0.58..1.99] | 1.50 | +100 |
| `a` old, same rules | 221 | +368 | +316 $ (63.2 %) | 1.43 [−0.29..3.18] | 1.61 | −25 |

1. **Both sums are above zero, both bands cross it.** The two cells are one test (99 % the same blows). It says «the book does not eat them», not «they earn». Whether an added trade is worse than an old one is not visible: −0.50 $ [−1.43..0.54]. Win / loss 1.26 – 1.34 against 1.5. Without the ten best trades the added sum on X3 is +5 $; the old `a` loses its sum the same way (−25).
2. **MAIN, the cost: −0.37 $ a trade [−0.82..0.00] on X3 and −0.82 [−1.58..−0.24] on `a`; the old list −0.19 and −0.25.** Of the added 87 $ on X3: stops 34, exits by signal 3, entry 50. The entry part is 5 trades a grid: one not filled (16 $), four filled in part and counted as nothing (35 $). So added is +159 to +193 $, `a` +152 to +209. The old list on X3: 28, 5, 8 of 41 $.
3. **A and B:** A +19 $ on 56 trades, B +143 on 177. A had 53 of its 62 $ of cost at the entry. B comes in crowds: 23 orders at once at the most, 17 % of the time two and more; one deposit refuses 63 of its fills. 177 trades are about 117 separate moments on 55 days; the largest (4 December 22:46) has 25 orders. The crowds do not carry the sum. The band of the added list is about 30 % too narrow for them.
4. **Months:** October −1, November +72, December +88 $ by the day of the exit. The old list: +187, +56, +65. Three months do not show that one list fills the gaps of the other.
5. **Sides:** long +105 [−28..244] on 121, short +54 [−55..174] on 111; `a` long +188, short −36. No side is visible alone.

## The price step (his question)
| step over the price | old: trades, model → real | added: trades, model → real |
|---|---|---|
| under 0.01 % | 88, +275 → **+255 [105..462]** | 59, +79 → +67 |
| 0.01 – 0.03 % | 82, +82 → +68 | 82, +94 → +74 |
| 0.03 – 0.1 % | 46, +5 → +5 | 74, +73 → +67 |
| 0.1 % and more | 6, −20 → −20 | 22, +2 → −1 |

(All fills on one deposit, without the fill rule.) Coarse steps give nothing even on paper; our fill asks for a print one step beyond the price, which is strict on them. On the old list the finest step brings 2.33 $ a trade more than the rest [0.29..4.59], inside the large coins as well, so it is not volume; but it is 14 coins, three of them hold 173 of 242 $, and the added list does not repeat it. No filter by step or volume follows (70 M$ a day and more 1.58 $ a trade, the rest 1.06: noise).

## The deposit that reinvests (another queue: the money is held from the fill, not from the order)
| 500 $ → | end | months | drawdown | Sharpe | wins | win / loss | worst | days + / − | trades |
|---|---|---|---|---|---|---|---|---|---|
| old | 968 | 55.5 / 10.3 / 12.7 % | 7.9 % | 5.5 | 52 % | 1.55 | −2.9 % | 30 / 22 | 224 |
| added | 731 | 3.7 / 14.4 / 23.2 % | 10.5 % | 4.2 | 51 % | 1.28 | −3.4 % | 39 / 28 | 261 |
| both | **1 405** | 61.3 / 26.2 / 37.9 % | 10.9 % | 7.2 | 51 % | 1.39 | −3.4 % | 45 / 28 | 482 |

- **The same days redrawn end between 860 and 2 880 $, Sharpe 4 to 11 (before the fill rule). With C put back the end is about 1 000 instead of 1 600 $: more than half of the gain is the choice of the list on these days.**
- Both together: longs 806, shorts 872. The two lists hardly meet: 2 trades refused.
- The added row here is +202 $ fixed on 261 trades against +159 on 232 in the answer: only the queue differs. An order that holds its money while it waits takes 29 trades and 43 $.
- МПУ of both lists: median −1.6 %, worst twentieth −4.2 %, worst −7.7 % of the price (the last two before the fill rule).

## What this cannot say
- **The lists were cut on these days.** Shuffled wick ages give a cut as good in 3 % of cases, but the best of 25 cuts by chance already gives +102 $ of our +167 (model). A cut chosen on two months beat «everything outside» in the third in five cases of six. So something is there; about half of the sum may be the choice.
- **The stops were in sight before the registration** (PS-1481): the critic's record of the outside reading prints the whole new list with real stops, and its subtraction from the old list gives the added stops to a dollar.
- The entry is a rule on the $ traded beyond our price, not a queue.
- 4 December out: +136 $; the last 72 h of a contract out: +156 $. Neither carries the sum.

## What follows
1. The added trades go to the site as a second list, A and B marked apart (the registered consequence), **and C as the control**: if C earns on new days as well, the list is dead and the 5 % stays.
2. The base of the search stays the old list. The added one is a second set of coins on the same days: the same sign on both strengthens a rule a little, opposite signs mean «не видно».
3. Only days nobody has seen can tell whether the cut A / B is real; that needs the owner's word (В-358). At 0.68 $ a trade it takes about 690 added trades, eight months; «A or B less C» (+1.56 $ a trade [0.56..2.46]) about 380 trades of all three, two months.
4. A look on stored rows, no run: a blow 1 – 7 days after a wick, does it follow the wick's direction? Then C is a trend and not a wick, and the cut gets a reason. **Looked (X3, model price, four grids / 4): no.** Outside the list, 1 – 3 days after a wick: with its sign −44 $ on 60, against +7 on 49; 3 – 7 days: +18 on 59, against −60 on 62; 7 – 30 days: +49 on 78, no loss at all. So C loses on days 1 – 7 only (−79 $ on 231), in no steady direction; the hole has no reason yet, and 30 days as the border of B is wider than the hole.
