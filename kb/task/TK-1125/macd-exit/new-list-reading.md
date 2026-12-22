# TK-1125: another list for the blow entry, at the real price — reading of PS-1480 / PS-1481

Written 22.12.2026. Tables `new-list-res-*.tsv` (`t3/tk1125-new-list` @ 6ab2ead04, reader's note `new-list-results.md`). $ = four grids / 4 on one 500 $ deposit, 1 Oct – 18 Dec 2026, days seen hundreds of times; entry by the fill rule, exit at the real book; […] = 3-day blocks. Lists: **A** = a known wick in the last 24 h, **B** = none in the last 30 days or ever, **added** = A or B and not on the old list. «of the deposit» = of 500 $. Critic: FIX, 8 edits, all in with the critic's text: `docs/research/reviews/tk1125-critic-2026-12-22-new-list-reading.md`; the critic's own counts have no fill rule.
**Two things over every number here.** (1) The first print of this table counted the order's flight twice and took 5 trades a grid as nothing (one not filled, four in part); after the repair it is 2.75, all in part. The numbers are those of the repair, the critic saw the older ones. (2) All of it is at 50 / 100 ms and under the engine's rule that takes an order back when a new extreme prints in flight. The owner's delay is 4 ms (В-372), and at an exchange the order in flight stays: PS-1485 counts that for the old list only (cells M and L). For the added list nothing is registered; its sums are the old base, not a forecast.

Owner: «проверь еще с ебаным шагом цены монеты. туда в любом случае не получится ни заходить ни выходить хорошо, но на бумаге давать будут хорошо» · «если сджелки реально охуевше приносят» · «просадки нет. почему метрики не написал основные?»

## Correction 23.12.2026: the real prices of this page are too good
The walk sold stops into a book older than the crash (PS-1488). Cut at the tape's last print (verifier, `docs/research/reviews/tk1125-verifier-2026-12-22-stale-book.md` § 6), one deposit, the fill rule:

| | told below | **cut** | $ a trade | win / loss | without the ten best |
|---|---|---|---|---|---|
| X3 added | +190 | **+150 [-23..339]** | 0.64 [-0.09..1.47] | 1.21 | **-6** |
| `a` added | +201 | **+164 [-111..478]** | 0.71 [-0.47..2.17] | 1.34 | -146 |
| X3 old | +299 | **+283 [86..488]** | 1.29 | 1.46 | +85 |
| `a` old | +316 | **+272 [-109..669]** | 1.23 | 1.56 | -68 |

1. The registered word «держит стакан (виденные дни)» stays: both added sums are above zero. Both bands cross zero; without the ten best trades nothing is left of the added list.
2. MAIN, the cost: -0.41 $ a trade on X3, -0.77 on `a`; the old list -0.26 and -0.44.
3. A +37 $ on 58 trades, B +132 on 178.
4. Months, sides, the price-step table and the reinvested deposit below stand at the old prices and were not counted again. 14 % of the added trades have a stored book hour, the rest is held by the print alone.

## Answer: by the registered stop line «держит стакан (виденные дни)»
| | trades | model | real price | $ a trade [95 %] | win / loss | without the ten best |
|---|---|---|---|---|---|---|
| X3 added | 234 | +230 | **+190 $ (38.0 %)** | 0.81 [0.02..1.64] | 1.28 | +34 |
| `a` added | 231 | +313 | **+201 $ (40.2 %)** | 0.87 [−0.34..2.32] | 1.36 | −110 |
| X3 old, same rules | 220 | +334 | +299 $ (59.8 %) | 1.36 [0.58..1.99] | 1.50 | +100 |
| `a` old, same rules | 221 | +368 | +316 $ (63.2 %) | 1.43 [−0.29..3.18] | 1.61 | −25 |

1. **Both sums are above zero; the band of `a` crosses it, that of X3 begins at it (+0.02), and with the crowds of point 3 at about −0.2.** The two cells are one test (99 % the same blows). It says «the book does not eat them», not «they earn». Whether an added trade is worse than an old one is not visible: −0.50 $ [−1.43..0.54] (before the repair). Win / loss 1.28 – 1.36 against 1.5. Without the ten best trades the added sum on X3 is +34 $; the old `a` loses its sum (−25).
2. **MAIN, the cost: −0.24 $ a trade [−0.52..0.01] on X3 and −0.62 [−1.03..−0.24] on `a`; the old list −0.19 and −0.25.** Of the added 56 $ on X3: stops 34, exits by signal 3, entry 18: 2.75 trades a grid are filled in part and counted as nothing. With those parts put back added is +190 to +208 $, `a` +201 to +236. The old list on X3: 28, 5, 8 of 41 $.
3. **A and B:** A +45 $ on 58 trades, B +165 on 178. A had 26 of its 36 $ of cost at the entry. B comes in crowds: 23 orders at once at the most, 17 % of the time two and more; one deposit refuses 64 of its fills. 177 trades are about 117 separate moments on 55 days; the largest (4 December 22:46) has 25 orders. The crowds do not carry the sum. The band of the added list is about 30 % too narrow for them.
4. **Months:** October −1, November +72, December +120 $ by the day of the exit. The old list: +183, +52, +65. Three months do not show that one list fills the gaps of the other.
5. **Sides:** long +111 [−23..249] on 121, short +79 [−39..205] on 113; `a` long +197, short +3. Only `a` long is above zero by its band, by 2 $; the other three are not visible alone.

## The price step (his question)
| step over the price | old: trades, model → real | added: trades, model → real |
|---|---|---|
| under 0.01 % | 88, +275 → **+255 [105..462]** | 59, +79 → +67 |
| 0.01 – 0.03 % | 82, +82 → +68 | 82, +94 → +74 |
| 0.03 – 0.1 % | 46, +5 → +5 | 74, +73 → +67 |
| 0.1 % and more | 6, −20 → −20 | 22, +2 → −1 |

(All fills on one deposit, without the fill rule.) Steps of 0.1 % and more give nothing even on paper (28 trades, −19 → −21 $); 0.03 – 0.1 % gives +5 $ on the old list and +67 [−55..199] on the added one; our fill asks for a print one step beyond the price, which is strict on them. On the old list the finest step brings 2.33 $ a trade more than the rest [0.29..4.59], inside the large coins as well, so it is not volume; but it is 14 coins, three of them hold 173 of 242 $, and the added list does not repeat it. No filter by step or volume follows (70 M$ a day and more 1.58 $ a trade, the rest 1.06: noise).

## The deposit that reinvests (another queue: the money is held from the fill, not from the order)
| 500 $ → | end | months | drawdown | Sharpe | wins | win / loss | worst | days + / − | trades |
|---|---|---|---|---|---|---|---|---|---|
| old | 968 | 55.5 / 10.4 / 12.8 % | 7.9 % | 5.5 | 52 % | 1.55 | −2.9 % | 30 / 22 | 224 |
| added | 767 | 3.7 / 14.4 / 29.3 % | 10.5 % | 4.6 | 51 % | 1.28 | −3.4 % | 40 / 27 | 263 |
| both | **1 475** | 61.3 / 26.3 / 44.8 % | 10.9 % | 7.6 | 52 % | 1.40 | −3.4 % | 46 / 27 | 485 |

- **The same days redrawn end between 860 and 2 880 $, Sharpe 4 to 11 (before the fill rule). With C put back the end is about 1 000 instead of 1 600 $: more than half of the gain is the choice of the list on these days.**
- Both together: longs 823, shorts 895. The two lists hardly meet: 2 trades refused.
- The added row here is +226 $ fixed on 263 trades against +190 on 234 in the answer: only the queue differs. An order that holds its money while it waits takes 29 trades and 36 $.
- МПУ of both lists: median −1.6 %, worst twentieth −4.2 %, worst −7.7 % of the price (the last two before the fill rule).

## What this cannot say
- **The lists were cut on these days.** Shuffled wick ages give a cut as good in 3 % of cases, but the best of 25 cuts by chance already gives +102 $ of our +167 (model). A cut chosen on two months beat «everything outside» in the third in five cases of six. So something is there; about half of the sum may be the choice.
- **The stops were in sight before the registration** (PS-1481): the critic's record of the outside reading prints the whole new list with real stops, and its subtraction from the old list gives the added stops to a dollar.
- The entry is a rule on the $ traded beyond our price, not a queue.
- 4 December out: +146 $; the last 72 h of a contract out: +188 $. Neither carries the sum.

## What follows
1. The added trades go to the site as a second list, A and B marked apart (the registered consequence), **and C as the control**: if C earns on new days as well, the list is dead and the 5 % stays.
2. The base of the search stays the old list. The added one is a second set of coins on the same days: the same sign on both strengthens a rule a little, opposite signs mean «не видно».
3. Only days nobody has seen can tell whether the cut A / B is real; that needs the owner's word (В-358). At 0.81 $ a trade it takes about 490 added trades, half a year, by the 3-day blocks (the critic's 690 at 0.68, scaled), and about 820, nine months, with the band 30 % wider; «A or B less C» (+1.56 $ a trade [0.56..2.46]) about 380 trades of all three, two months.
4. A look on stored rows, no run: a blow 1 – 7 days after a wick, does it follow the wick's direction? Then C is a trend and not a wick, and the cut gets a reason. **Looked (X3, model price, every fill, no deposit): not visible.** Outside the list, 1 – 3 days after a wick: with its sign −44 $ on 60, against +7 on 49; 3 – 7 days: +18 on 59, against −60 on 62; together −80 [−291..106] on 231; 7 – 30 days: +49 [−35..139] on 78. On one deposit: −142 [−350..54] on 208, of it −124 against the wick's sign and −18 with it, difference +107 [−97..301]; 7 – 30 days +4 on 54. So neither the loss of days 1 – 7 nor its direction is shown; the hole has no reason yet, and a border at 7 days would be one more cut on the same days.
