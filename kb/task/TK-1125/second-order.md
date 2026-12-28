# TK-1125 H-632: one more order at the further extreme

## After the repair of the stop's charge (28.12; the tables below this section are the reading before it)

Same lots, same rule (`post-only.md`, «The stop's charge, repaired»). **No row is kept, as before.** Version 4: 10.1 % / 1.96 / 4 608 $ and 9.5 % / 2.12 / 1 477 $.

| row (set / bigger first at its bad case) | February - July: fall % / R / $ | October - December: fall % / R / $ |
|---|---|---|
| A | 11.9 / 1.93 / 4 974 · bigger 12.3 / 1.96 / 5 600 | 11.2 / 1.94 / 1 477 · bigger 10.8 / 2.12 / 1 636 |
| B | 8.8 / 1.94 / 4 851 · bigger 9.9 / 1.96 / 4 515 | 10.2 / 2.01 / 1 538 · bigger 11.0 / 2.12 / 1 659 |
| C | 11.7 / 1.92 / 4 949 · bigger 12.2 / 1.96 / 5 526 | 11.2 / 1.95 / 1 436 · bigger 10.9 / 2.12 / 1 647 |

Second lots, $ (February - July, October - December): A +366 / +53, B +243 / +74, C +341 / +17. They push 53 / 12 / 57 $ of first lots out of the deposit in October - December. Tables: `second-order/rows-4ms-repaired.tsv`, `verdict-4ms-repaired.tsv`, `lots-4ms-repaired.tsv`.

## Result (28.12, seen days, 4 ms; not read by a critic, not verified)

**Best working variant stays version 4 with a third off, no second order:** largest fall 10.3 % / risk-reward 1.78 / 4 404 $ on 1 February - 31 July, 9.7 % / 1.87 / 1 377 $ on 1 October - 18 December 2026. **No row of the second order is kept by the rule.**

**Why.** The second lots earn (+359 / +34 $ row A, +239 / +62 $ row B), but on October - December the first order simply made larger earns more at the same bad case in all three rows. Their risk-reward there is 1.00 - 1.11 against version 4's 1.87. The autumn miss of row B rests on three days (9, 10, 18 December; 6 lots a grid, -15 $): without them the set earns 1 443 against 1 389 $. With the second lots' days moved against the first lots' the rule passes row B on both ranges in about 43 of 100: it cannot see a lever of this size, so 'not kept' means not shown.

**The deposit.** On October - December the second lots push first lots worth 56 / 12 / 60 $ (A / B / C) out of the one deposit, so set A ends 22 $ under version 4 though its second lots earn 34 $. On February - July nothing is pushed out.

**The one caveat.** Three rows on days already seen: row B's pass on February - July is a candidate at most.

**What works: row B (the 5 % against a print 1 s back, the print after the first order is over).** On February - July the set passes: 4 642 $ against 4 473 $ for the bigger first order, largest fall 9.4 % against version 4's 10.3 %, bad case 12.0 % against 11.8 %. Its second lots are above zero in all nine months, but by little on October - December (+62 $ on 70 lots, below zero without its ten best events). At half size: 4 523 $ / 9.1 % and 1 407 / 10.3 %, +60 and -90 $ against the bigger first order: still no pass. $ over their daily swing for the nine months: version 4 13.6, with row B 13.6, at half 13.7.

Row B is 158 events on 79 days and 64 coins in February - July; its best event is 18 $.

**Row B is mostly not a new impulse** (the verifier): 117 of its 177 February - July lots are row A's own, and in 64 the first order left within 1 s of the blow, so their 5 % is measured from before it. **What is left when the 5 % must be made after the first order's fill, or its end, alone (the reference print and the move after it): not counted.** The stored lots do not carry the impulse's print or its reference print. It needs one more row in `book second-orders` with the reference print held to the first fill (or end) and one pass of that row on both ranges at 4 ms; not run.

Row B's lots that are not row A's: 60 and 28, +45 and +34 $, both bands hold zero.

One 500 $ deposit, sum of four grids / 4. Fall = largest fall of closed $, % of 500 $; bad = the bad case of the reading rule; R = mean winning lot / mean losing lot. "Bigger first" = control (a) at the row's own bad case.

| 1 February - 31 July | fall % | bad % | R | $ | longest losing row |
|---|---|---|---|---|---|
| version 4 | 10.3 | 11.8 | 1.78 | 4 404 | 8 |
| A: set | 12.1 | 14.0 | 1.78 | 4 763 | 13 |
| A: bigger first, x1.18 | 12.1 | 14.0 | 1.78 | **5 183** | 8 |
| **B: set** | 9.4 | 12.0 | 1.78 | **4 642** | 10 |
| B: bigger first, x1.02 | 10.4 | 12.0 | 1.78 | 4 473 | 8 |
| C (control b): set | 11.9 | 13.8 | 1.77 | 4 740 | 13 |
| C: bigger first, x1.17 | 12.0 | 13.8 | 1.78 | **5 119** | 8 |

| 1 October - 18 December | fall % | bad % | R | $ | longest losing row |
|---|---|---|---|---|---|
| version 4 | 9.7 | 11.4 | 1.87 | 1 377 | 9 |
| A: set | 12.6 | 14.3 | 1.71 | 1 356 | 8 |
| A: bigger first, x1.25 | 12.1 | 14.3 | 1.87 | **1 665** | 9 |
| B: set | 11.0 | 13.9 | 1.78 | 1 427 | 11 |
| B: bigger first, x1.22 | 11.8 | 13.9 | 1.87 | **1 630** | 9 |
| C: set | 12.6 | 14.3 | 1.72 | 1 311 | 8 |
| C: bigger first, x1.25 | 12.1 | 14.3 | 1.87 | **1 665** | 9 |

**The second lots alone, and by what became of the first order** ($ / lots / risk-reward; February - July, then October - December):

| row | all | first stopped | first not filled | fall % of them alone | ten best lots' share |
|---|---|---|---|---|---|
| A | 359 / 210 / 1.67 · 34 / 92 / 1.00 | 251 / 120 / 1.83 · 35 / 54 / 1.09 | 108 / 91 / 1.46 · -1 / 38 / 0.91 | 6.6 · 5.4 | 0.42 · 2.61 |
| B | 239 / 177 / 1.63 · 62 / 70 / 1.11 | 156 / 122 / 1.78 · 24 / 45 / 1.03 | 83 / 55 / 1.40 · 38 / 25 / 1.29 | 5.2 · 4.3 | 0.51 · 1.34 |
| C | 337 / 218 / 1.60 · -5 / 94 / 1.02 | 234 / 120 / 1.84 · 6 / 55 / 1.01 | 103 / 98 / 1.32 · -12 / 39 / 1.04 | 7.9 · 7.0 | 0.41 · the row loses |

A share above 1 means the other lots together lose. Row C (the further extreme only 0.05 % beyond) is close to row A: asking the first stop's distance adds little.

**Long / short** (set, $): A 3 090 / 1 673 · 781 / 575; B 3 056 / 1 586 · 813 / 614; version 4 2 930 / 1 474 · 818 / 559. **Months** of row B's second lots: 38, 38, 7, 44, 60, 52 (February - July), 36, 11, 15 (October - December). All sides, months and losing rows: `second-order/rows-4ms.tsv`.

The control is fair: with the takers of the fill's second as a ceiling x1.18 makes 5 156 instead of 5 182 and x1.25 makes 1 647 instead of 1 667 $; no lot reaches 500 $.

**Gate.** Version 4's stored first orders and lots are reproduced exactly on both ranges and all four grids: 31 860 and 14 556 orders, 14 031 and 5 910 filled, 0 differ.

**Found after the look** (critic): row B's second lot taken whole at +2.5 % makes +311 and +109 $ instead of +239 and +62, won 74 and 75 %; the set passes February - July by 424 $ and misses October - December by 160 $. A candidate.

## Ten largest second lots against the raw tape (five won, five lost)

`tools/p42/tk1125/second-order/hand.py` prints the prints, read by eye. In all ten: the further extreme is beyond the first send's extreme, the order follows a bounce of 2.0 - 2.8 % by 0.04 - 0.05 % short of the extreme, arrives 4 ms later, a later print goes through its price, the stop is a quarter of the whole way (1.4 - 2.8 %). Row and grid: the first that holds the lot.

| row | coin, side, range | $ | beyond E1 | fill after arrival | how it ended |
|---|---|---|---|---|---|
| A | RDNT long, Feb | +28.13 | 3.65 % | 1 ms | the stop printed in the fill's own ms; sold 8 ms later at 0.005748 on the rebound |
| A | HUSDT long, Feb | +20.21 | 2.48 % | 318 ms | a third at 2.5 %, the rest at +11.9 % on the colour |
| A | SIREN short, Feb | +16.93 | 2.33 % | 160 ms | a third at 2.5 %, the rest at +10.8 % |
| A | LAB long, Feb | +15.29 | 5.81 % | 556 ms | a third at 2.5 %, the rest at +11.6 % |
| C | SIREN long, Feb | +13.38 | 0.20 % | 418 ms | a third at 2.5 %, the rest at +4.6 % |
| A | EDEN short, Oct | -11.81 | 2.21 % | 1 ms | stopped in 6 ms; the thin book sold at 0.128, beyond the stop 0.1247 |
| A | RAVE long, Feb | -11.07 | 4.51 % | 637 ms | stopped |
| A | DAM long, Feb | -10.09 | 1.75 % | 730 ms | stopped |
| A | POWER short, Oct | -10.09 | 3.20 % | 156 ms | stopped |
| C | IDOL long, Oct | -9.95 | 1.26 % | 752 ms | stopped |

- The largest win is luck: the price went 0.0050 -> 0.0047 -> 0.0057 within 8 ms. It is on all four grids, so it is 28 $ of row A's 359 $.
- EDEN: the exit's own print (0.12106) is better than the stop, so the reader takes the limit as filled at once, yet charges the book's price (0.128), which a limit at 0.1247 cannot pay (`looks/src/assembly/read.rs:298`). Version 4's own lots: 112 and 53 a grid at 4 ms, 94 and 40 at 8 ms, always against us. Charged at the limit version 4 reads 4 614 $ / 10.1 % / 1.96 and 1 475 / 9.5 / 2.12 at 4 ms, 2 794 / 18.1 / 1.63 and 827 / 8.1 / 1.86 at 8 ms (critic's count; the reader is repaired since, its figures are in the section on top). No row's verdict turns: B +192 and -108 $.
- In the two lots whose first order filled and yet counts as "not filled" (SIREN long, IDOL), it filled over 1 s after arrival, so the life rule drops it.

## Deviations

- **8 ms not run:** the rule is a conjunction and 4 ms already fails. Set against the bigger first order, $: February - July A -420, **B +169**, C -379; October - December A -310, B -203, C -354. No row passes on both ranges.
- The first reading was to be one grid: the reader needs all four, so row A ran on four.
- The first lots' send lists are the ones their stored runs used: the third list for February - July at 4 ms, the first for October - December (`run.sh`).
- The second send was judged crossed once; the sends of the pass built with that list were not judged again.
- Binaries built in tmpfs by `second-order/build.sh` (the system disk on srv is full), not by the repository's build script.
- No Chronicle entry and no critic yet.

# Plan and reading rule (pushed before any $)

Owner: «где купить в конце палки так чтобы ебало себе не сломать если что» · «сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит» · «да если был новый импульс мы пока такое рассматриваем» · «2 раза не попали в сделку, на третий идеально попали» · «только если пробуешь не упарывайся жестко. сначала мвп собирай» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии» · «меня интересует всегда просадка и риск ревард».

**Thesis.** A stick that goes through our limit and our stop ends further on; the 60 s quiet lets nobody stand at its real end. One more limit there, on its own 2 % bounce, buys the end that the first order missed. **False** if the second orders lose, or only add risk that a bigger first order would add as well.

**The base beside every row:** version 4 with a third off at +2.5 % (`post-only.md`): 4 404 $ / largest fall 10.3 % of 500 $ / risk-reward 1.78 on 1 February - 31 July and 1 377 / 9.7 % / 1.87 on 1 October - 18 December 2026 (4 ms); 2 645 / 18.1 % / 1.53 and 764 / 10.4 % / 1.73 (8 ms).

**Known against it (H-514):** with the 60 s quiet dropped altogether money and fall both grew by about a half. This task differs: ONE second order a stick, only at a further extreme.

## Definitions (the long; the short is the mirror)

- **Stick** = version 4's blow (coin, side, grid, the blow's print) and its order: a fine-step coin, or a long on a still coin.
- **E1** = the extreme the first order's first send was priced from.
- **The first order is over** at the time the robot knows it:
  - *stopped*: its stop's market sale + 100 ms (the stop's limit) + two flights + one flight of news;
  - *not filled*: taken back by the wave, or by the 1 s of life (list coins: arrival + 1 000 ms) or refused and never sent again; + one flight;
  - a lot that left by the take or the colour, not by the stop: **no second order**.
- **Further extreme**: a print within 60 s of the blow, beyond E1 by at least X. It may be printed before the first order is over.
  - **row A**: X = the first order's own stop distance (a quarter of the blow, 0.3 - 5 %);
  - **row B** (a new impulse): a print after the first order is over, 5 % or more against the last print at least 1 s back, itself within 60 s of the blow and beyond E1 (any distance);
  - **control (b)**: X = 0.05 %.
- **The send**: the first 2 % bounce off the furthest extreme that stands after both the first order is over and the further extreme is printed; 0.05 % short of that extreme; the engine's own order rules (whole ms of the bounce, the wave's life, post-only refused by the quote or a later taker with the H-621 crossed list, resend after a refusal).
- **Life**: version 4's own: the wave, and a lot filled over 1 000 ms after its arrival is dropped (here also on still coins). The wave's life starts at the print the order is built from: the later of the further extreme's print and the last print before the first order is known to be over, not at the extreme (said after the run).
- **Stop**: a quarter (0.3 - 5 %) of the whole way from the blow's reference print to the further extreme; size 5 $ at the stop, at most 500 $, capped by the takers of the second after the fill, times the book to the stop (list coins).
- **Exits**: as version 4: a third at +2.5 % (list coins), the rest on the colour, a limit at the stop 100 ms, then market.
- **Deposit**: first and second lots in one 500 $ deposit a grid, dealt in the order of the fills.
- One second order a stick.

The second lots are built from the stored first orders by the engine's own order, exit and size functions (no engine pass), then priced by the same chain as the first lots (stop news, book walk). **Gate:** the same functions on the stored first orders give version 4's stored lots exactly; if not, stop.

## Rows and controls

- **A**, **B**, each split by the first order's fate (stopped / not filled).
- **Control (a)**: no second order, every first lot larger by one factor (500 $ a lot at most), the factor at which its bad case equals the set's.
- **Control (b)**: as A with X = 0.05 %.

## Reading rule

**Bad case** = the largest fall of closed $ that one in twenty of 4 000 redraws of whole 3-day blocks exceeds (mean of four grids).

A row is **kept** if on BOTH ranges at 4 ms the set (version 4 + the second orders) earns more than control (a) at the same bad case, and at 8 ms the second orders' own $ are not below zero on either range.

Printed first: largest fall %, bad case %, risk / reward; then $; all / long / short; months; the ten best lots' share; the longest row of losses.

Ranges: 1 February - 31 July and 1 October - 18 December 2026, four grids, 4 and 8 ms. Seen days: a candidate, never a proof. No other day is read; no other threshold is tried.

First reading (MVP): row A, 4 ms, February - July, one grid.
