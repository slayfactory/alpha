# TK-1129 critic: cell C by the live crowd's door, and half size in the crowd (2.01.2027)

Read: `t3/tk1129-late-exits` @ 74aa3f32c: `money-by-ms.md`, `late-exits.md`, `money.rs`, the glue; `t3/tk1129-live-day`: `first-trade.md`, `dummies.md`; the live record on srv up to 2.01 01:53 UTC (read only).
Owner: «над посмотреть сколько реально очередь задержки и все прочее и вытащить попробовать максимальный профил» · «меня интересует всегда просадка и риск ревард» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии».

Recounts: the stored lots, changed in size or exit, dealt by the same `alpha-rows`. Controls equal the page to the dollar (9 955 and 5 517 $). Cells: fall % / risk-reward / $ / lots, one 500 $ deposit, 11 months. All are a **model**, except what is marked live.

## Verdicts

| item | verdict | the count behind it |
|---|---|---|
| 1. order of the three rows | **holds** with the engine's exits and with own sale; the levels are too high | $: C 8 334, C half 7 390, version 4 4 615 |
| 2. fills of the sticks in a crowd | doubtful, but **little rests on them** | C without any of them still makes 8 094 $ |
| 3. half size in the crowd | **mostly less risk, partly selection**: selection shows in $ and R:R, not in the fall | +570 $ and +0.11 R:R over halves dealt at random |
| 4. live weeks | needed for the fills and for late news at the entry, which the count does not have | 7 of 27 live stick signals were heard 19 - 419 ms late |
| 5. the entry queue | the best lead: the 294 cut looks too strict | 6 of 6 live dummies at 311 - 659 prints did not wait |

## Item 1: like with like, and honest levels

- **Like with like: yes.** Same days, four grids, brake, door, exits and 500 $ of room (`d4`'s own 1 000 is overridden). The caps differ by design: 500 $ an order for version 4, 300 $ for the sticks.
- **«+22 - 23 % kinder» understates it.** The gap is about 20 bps a lot (18 - 24 by stream), not a percentage. At the door a lot earns less, so the same bps cost more. The last months are kinder still: +34 % for C on 1 October - 18 December.
- **Anchoring:** each lot gets the engine's exit minus the reader's exit of the same send at 4 ms (the class mean where there is none). Where the stop on the exchange did the closing, an engine exit over 1 % worse is not applied, since that is the engine's own late stop.

| row | the page | engine's exits, stop on the exchange | engine's exits, own sale |
|---|---|---|---|
| version 4 | 7.39 / 1.97 / 5 517 | **8.27 / 1.80 / 4 615** | 10.86 / 1.63 / 3 484 |
| C | 8.19 / 1.82 / 9 955 | **9.69 / 1.68 / 8 334** | 10.59 / 1.60 / 6 594 |
| C half in the crowd | 5.74 / 1.94 / 8 670 | **7.35 / 1.80 / 7 390** | 8.35 / 1.71 / 6 233 |

| engine's exits, stop on the exchange | February - July | 1 October - 18 December |
|---|---|---|
| version 4 | 7.24 / 1.80 / 3 096 | 7.92 / 1.71 / 738 |
| C | 7.67 / 1.69 / 6 368 | 7.74 / 1.75 / 880 |
| C half in the crowd | 6.33 / 1.82 / 5 703 | 4.93 / 1.89 / 767 |

- C half beats version 4 in $ and in fall on all three spans. The fall gap on the year shrinks from 1.65 to 0.92 points. In October - December the $ are equal (767 against 738); only the fall differs.
- By month (the page's exits): smaller fall in 10 of 11 months, more $ in 9 of 11 (not September, December).
- Without the anchoring rule above the fall of C half and version 4 is the same (11.71 and 11.58 %), so the fall's advantage leans on the stop on the exchange working as counted.
- **Error on the page:** February in the month table is wrong in the three columns with sticks. C, limit stop: page 4.20 / 1.89 / 541 / 209, `rows.tsv` 5.96 / 1.83 / 381 / 165. C, own sale: 460 against 307 $. Sticks: 328 against 172 $. The other months and the totals agree.

## Item 2: the sticks' fills in a crowd

- **The model does not flatter where it can be checked.** Version 4's crowded sends, same days: model 655 lots / 1 480 $, exact 11 ms pass 804 / 1 706 (before the deposit). It misses 171 lots worth 258 $ and invents 22. Per lot it is 6 - 7 % kinder. Carrying this over to sticks is my assumption.
- **«Often stays unfilled» is already in the count.** Only 23 % of crowded stick sends fill (851 of 3 710), 9 % of calm ones on listed coins (666 of 7 771). Live: 1 of 3 version 4 entries filled; its model says 35 %.
- **What the doubt is worth:**

| C, the page's exits | fall / R:R / $ |
|---|---|
| as is | 8.19 / 1.82 / 9 955 |
| 30 % of crowded stick fills lost at random, 3 draws | 7.72 - 8.46 / 1.81 - 1.83 / 9 770 - 9 900 |
| 50 % lost at random, 3 draws | 7.22 - 7.67 / 1.80 - 1.81 / 9 529 - 9 699 |
| the best 10 % lost | 8.19 / 1.78 / 9 186 |
| the best 20 % lost | 8.08 / 1.78 / 8 560 |
| all lost | 7.95 / 1.81 / 9 253 |
| all lost, engine's exits | 8.81 / 1.70 / 8 094 |

- So C's lead over version 4 comes from the calm sticks and the `c` coins. Losing the best ones is worse than losing all: the harm would be selection, not a low count.
- A crowded stick pays 49 bps a lot against 112 calm (before the deposit, the page's exits), about 31 with the engine's. It fades: 40 - 90 bps by month in February - July, 15 - 58 in August - December.

## Item 3: half size

| the page's exits, year | brake on | brake off |
|---|---|---|
| C | 8.19 / 1.82 / 9 955 | 9.15 / 1.78 / 10 252 |
| C, half in the crowd (halved in the table) | 5.83 / 1.97 / 8 595 | 7.40 / 1.96 / 8 677 |
| C at x0.85 everywhere (the same $) | 6.42 / 1.79 / 8 573 | 7.78 / 1.79 / 8 827 |
| halves at random, the same share of $, 8 draws (4 with the brake off) | 5.48 - 6.97 / 1.84 - 1.89 / 7 947 - 8 198 | 6.58 - 7.19 / 1.82 - 1.86 / 8 068 - 8 190 |
| version 4 at x1.5 | 8.57 / 2.00 / 7 451 | not counted |

- **Fall: about three quarters is size.** At equal $ the fall is 6.42 against 5.83, so 1.8 of the 2.4 points come from trading less. Random halves reach 6.2 on average, and with the brake off they fall less than the crowd rule (6.6 - 7.2 against 7.40).
- **Money and R:R are selection.** The crowd rule beats all 8 random draws: +570 $ and +0.11 R:R. The reason is plain: a crowded version 4 lot pays 74 bps against 120 calm at the same risk.
- **The brake makes 0.6 of the 2.4 points** (2.36 with it, 1.75 without). C half stays ahead of version 4 without the brake: 7.40 / 8 677 against 9.10 / 5 857.
- With the engine's exits it is the same: at equal $ (C at x0.9, 7 411 $) 7.72 / 1.67 against 7.35 / 1.80.
- Halving only the sticks gives 6.70 / 1.88 / 9 496, only the others 7.50 / 1.90 / 9 068. With the brake off the first has 8.78 %, so its small fall is the brake's.
- «Compared after the count»: true, and the comparison survives a larger version 4, which is the fair rival, on the year and in February - July (8.51 / 1.97 / 4 859). **Not in October - 18 December:** there version 4 at x1.5 makes 7.48 / 2.10 / 1 255, more $ than C half (3.61 / 2.24 / 1 026) at twice its fall.

## Item 4: what the count cannot see, and the live test

1. **Late news at the entry.** The page makes only the exits late. Live, 7 of 27 stick dummies left 22 - 421 ms after the signal, because the print itself was heard late; our own part was 1 - 3 ms. Some came in market-wide moves (21:18, 22:43, 00:13 UTC). Taking out lots with 3 or more other coins filled within 5 s leaves C 8.17 / 1.82 / 9 679, C half 5.83 / 1.99 / 8 313, version 4 7.35 / 1.97 / 5 215. So storms cost about 300 $ each and keep the order; a lone late one (CETUS, 56 ms) is not covered.
2. **Which orders stay unfilled**: the good ones or any.
3. **Size.** 20 $ says nothing of a 300 $ fill. Half of 20 $ cannot be tested either: a third of 10 $ is under the 5 $ minimum order. Trade 20 $ everywhere, write the prints at the send, halve in the reading.
4. **The stop on the exchange for sticks**: its gain (+786 $ for C) rests on levels touched within about 3 ms of arrival, which no live stop has met.

| what | expected from the count | by when | stop or hold |
|---|---|---|---|
| all stick fills | 48 sends, about 7 fills a day | 14 days, about 100 fills | under 60 |
| crowded stick fills | 11 sends a day, 23 % filled | 7 days, about 75 sends, 17 fills | under 10 |
| the same sends replayed: filled there, unfilled live | 0 - 20 % | 14 days | over 40 %, or the missed lots pay over 50 bps more than the filled |
| net of all stick lots | 86 bps by the page's exits, 67 by the engine's (one lot spreads about 150) | 100 fills (error 15) | under 30 bps |
| net of crowded stick lots | 31 - 49 bps | 100 fills, about 40 days | under 0; until then no larger size in the crowd |
| signals heard over 15 ms late | 7 of 27 so far | 7 days | over 25 %: the lines come first |

The limits are mine, set before any stick is traded. «Stop» means stop and open the cause.

## Item 5 / Development

1. **Move the crowd's cut (strongest).** Live, 6 of 6 dummies at 311 - 659 prints came within 1.6 ms of our send, road included; the 5 sent at over 900, or in a crowd of that size, took 1 - 18 ms. The count puts 11 ms on everything over 294. On version 4's exact spans the sends at 295 - 660 prints carry 2 343 $ at 4 ms against 1 124 at the door: **62 % of the queue's price** sits where live shows no queue. Against it: a dummy stands far from the price, and the one real order in a large crowd waited 8 - 11 ms. Cheapest check: about 30 more dummies at 300 - 900 prints (about 2 days at the rate of the first 8 hours), then one `money-by-ms.sh run 4,11,660` (28 min).
2. **Move size from the crowd to the calm.** Half in the crowd and version 4's calm orders at x1.5: 7.16 / 1.98 / 9 759, that is C's money with a point less of fall; at x1.25: 6.88 / 1.97 / 9 163. February - July 7.11 / 1.94 / 7 256, October - 18 December 4.28 / 2.26 / 1 183. Chosen after the count, and the larger order risks 7.5 $ at its stop. Cheapest check: the stored books at the send, whether x1.5 fills.
3. **Pay for the place in the crowd.** 922 crowded stick lots fill at 4 ms and are lost at 11 ms; they pay 2.61 $ each against 1.37 for those that stay. That is 2 408 $ before the deposit, and 10 bps of worse price on every crowded stick order would cost about 625 $. Cheapest check: one scenario in `xdoor money`, crowded sends 10 and 20 bps nearer the market, February - July first.

C half is **true+** in $ and R:R against version 4, unproven live. Its small fall is partly **false+** (size and brake). «Crowded sticks not sent» is a possible **false−** until the cut is measured.

## Record lines

- Scope vs owner words: «максимальный профил» is answered by C (8 334 $ by the engine's exits), «просадка и риск ревард» by C half (7.35 % / 1.80); «сколько реально очередь» is only begun: 29 live dummies and 1 trade.
- Speed first: n/a for the reading. 90 or so deals of about 12 s of processor each at low priority, no engine or tape pass; the next step costs 28 min after the dummies.
- Drop basis: 3 conditions, 1 checked as detectors (over 294 prints: 74 against 120 bps a lot), 1 only label (October - 18 December, read once); 1 rejects (less $ on both spans).
- False positive: C half has 14 % of its $ in the last quarter (27 % of the months), 19 % in the best month (April), 2.9 % in its top-10 sticks.
- False negative: «crowd not sent» is steadiest in October - 18 December (3.13 / 2.15 / 746) and costs 2 854 $ a year; a quarter size in the crowd has the best R:R (6.30 / 2.11 / 7 849) and costs 750 $ against half.
- Not checked: partly filled 300 $ orders, crowded sends in August and September beyond the model, the cause of the wrong February cells.

Scripts: `tk1129-critic-2027-01-02-money-by-ms.py.txt`.
