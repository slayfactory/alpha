# TK-1125 / H-549 step 2: the wave of the mark as a trade, open half (PS-1565, price by PS-1567)

Pages: `mark-fade-trade-draft.md`, amendment `mark-fade-trade-price-draft.md`. Tables: `mark-fade/trade.txt`, gate of the colour `mark-fade/trade-gate.txt`, level-by-level check `mark-fade/trade-price-check.txt`. All numbers measured. $ are of a 500 $ deposit, fine step, rule 1, 40 open days, after fees. Price: **every market order, in and out, takes the first book after it arrives**, our whole size.

## Result

- **Named and chosen: stop 1 push, O1. +0.45 $ a lot [+0.19; +0.78]**, 1 620 lots, +721 $ in 40 days, furthest fall -210 $ (42 % of the deposit). Seen + 0.445, expected at most + 0.36 (0.8 of it). p < 0.0005, Holm over six: yes.
- **The verifier's own level walk of all the rows: +0.41 $ a lot [+0.15; +0.76], +667 $, furthest fall -214 $** (LAND; `docs/research/reviews/tk1125-verifier-2026-12-25-mark-fade-trade.md` § 11).
- **It lives on speed.** The book 50 ms later: +0.31 [+0.09; +0.61]. 100 ms later: +0.19 [-0.01; +0.48], not above zero.
- **That is the named cell. A second row for new days, not a choice: stop 2 pushes, O1** - the same $ (+679; his +668) with half the fall (-119; his -114), and 100 ms later +0.32 [+0.11; +0.54] (his +0.31 [+0.12; +0.54]), fall -134 $. Seen on these lots.
- **The narrow stop fails now.** Stop 1/2 push, O1 and O2: +0.26 [-0.02; +0.62] and +0.35 [-0.01; +0.78], Holm no.
- **The coarse-step coins lose:** -0.36 [-0.77; -0.02], 875 lots, -317 $ (stored books only).
- **The mark is needed.** Against quiet seconds +1.05 [+0.80; +1.37] (both by the prints); the three harder zeros give +1.14 to +1.26.
- **The colour is in practice a clock:** a plain clock at 8.15 s gives +0.40 [+0.13; +0.74] against +0.45.

## The six cells (step (g): one deposit, without live)

| stop beyond the furthest print | way out | lots | $ a lot | $ in all | furthest fall $ | daily mean/SD | Holm | Oct / Nov / Dec $ | lots over 5.5 $ lost: n, $ |
|---|---|---|---|---|---|---|---|---|---|
| 1/2 push | O1 | 1 696 | +0.26 [-0.02; +0.62] | +441 | -235 | 0.33 | no | 408 / 31 / 2 | 188, -1 444 |
| 1/2 push | O2 | 1 637 | +0.35 [-0.01; +0.78] | +574 | -291 | 0.30 | no | 389 / 141 / 44 | 227, -1 797 |
| **1 push** | **O1** | 1 620 | **+0.45 [+0.19; +0.78]** | **+721** | **-210** | 0.66 | yes | 510 / 128 / 83 | 195, -1 431 |
| 1 push | O2 | 1 584 | +0.49 [+0.22; +0.80] | +769 | -205 | 0.56 | yes | 493 / 152 / 124 | 216, -1 603 |
| 2 pushes | O1 | 1 534 | +0.44 [+0.24; +0.66] | +679 | -119 | 0.79 | yes | 426 / 110 / 142 | 114, -804 |
| 2 pushes | O2 | 1 513 | +0.43 [+0.23; +0.65] | +650 | -111 | 0.67 | yes | 389 / 118 / 143 | 115, -824 |

The choice does not change: no passing cell beats the named one by the paired band (1 push O2 [-0.26; +0.08], 2 pushes O1 [-0.03; +0.29], 2 pushes O2 [-0.27; +0.29]). By $ the best is 1 push O2; by fall and mean/SD 2 pushes (-111 to -119 $).

The paired band is of the **difference in daily mean over SD** against the named cell. **2 pushes O1 is at the edge:** [-0.03; +0.29] here, +0.21 [-0.00; +0.42] in the verifier's count. The named cell stays by the rule, by a hair.

## The price columns (named cell)

| price of our market orders | $ a lot | $ in all | furthest fall $ |
|---|---|---|---|
| **first book after the arrival (the word)** | **+0.45 [+0.19; +0.78]** | +721 | -210 |
| the same, stop line and limit moved with the real entry | +0.43 [+0.18; +0.77] | +701 | -208 |
| book before, the levels the tape passed taken away | +0.50 [+0.25; +0.82] | +804 | -193 |
| first book after + 50 ms | +0.31 [+0.09; +0.61] | +494 | -213 |
| first book after + 100 ms | +0.19 [-0.01; +0.48] | +312 | -235 |
| first print of our side (the top of the book for somebody's small order) | +0.88 [+0.64; +1.19] | +1 425 | -114 |
| the book before, too good (the first run) | +1.14 [+0.95; +1.36] | +1 840 | -48 |

Stops against their own line, by the word: mean -0.19 %, 10 / 50 / 90 -0.70 / -0.06 / +0.25, 179 of 474 better than the line.

## Gate: the verifier's counts

| named cell | mine $ / fall | his $ / fall |
|---|---|---|
| told before | +1 840 / -48 | +1 840 / -48 |
| exits alone, levels passed gone | +922 / -177 | +907 / -178 |
| exits alone, first book after | +778 / -215 | +768 / -215 |
| exits alone + 50 / + 100 ms, $ a lot | +0.47 / +0.46 | +0.47 / +0.47 |
| **in and out, first book after** | **+721 / -210** | **+673 / -208** |
| in and out + 50 / + 100 ms | +494 / +312 (limit held); +499 / +373 (limit moved) | +560 / +448 |

- His per-lot files are gone (his scratch was removed), so **no lot-by-lot match with his reader**. In their place: a sample walked level by level through the vendor's raw books (below).
- Word, 48 $ apart: he let the limit move with the new entry (this explains 20 $: +701). The rest is of the size of the bands' spread against a level walk: on the old book he had +1.11 against +1.14 $ a lot.
- The + 50 / + 100 ms rows with a late entry differed by 61 - 75 $ with the limit moved too. His is the kinder reading. **The cause (his § 11.2), two parts in $ at + 50 / + 100 ms:** lots that left another way were paid by the first print (-42 / -31 by their book); the last book known at that moment was taken where an order that arrives then meets the next one (-62 / -84). By his rebuilt count: +450 / +326 against +499 / +373 here, the rest being the bands against the levels.

**Level by level** (`mark-fade/trade-price-check.txt`): 41 lots of the named cell (12 of each way out, the 5 worst), own Python walk of the vendor's raw books. Hand minus reader, % of the entry: mean -0.009, 10 / 90 of 100 -0.028 / +0.013, largest -0.081; -1.5 $ on the 41. 10 lots are off by over 0.02 %: the reader spreads the $ of a band evenly, the walk takes the levels (cause of every one of the ten: entry or exit price inside a band). Scaled to 1 620 lots the sample says about -60 $. **The verifier measured it on all the lots: -58 $, +0.41 $ a lot.** His per-lot file: srv `/data/tk1125/mark-fade/verify/perlot.tsv`.

## Where the money and the fall are (named cell)

- **Furthest fall -210 $: 23.10 18:30 - 24.10 01:29 UTC**, 198 lots, 112 losing; IRYSUSDT 140 lots -128 $, AGTUSDT 23 lots -44, BIRBUSDT 32 lots -40. One coin that runs for hours is the danger of this trade.
- Five worst coins over the 40 days:

| coin | lots | $ | its own furthest fall $ |
|---|---|---|---|
| GRIFFAINUSDT | 15 | -38 | -46 |
| BIRBUSDT | 50 | -33 | -59 |
| POWERUSDT | 88 | -29 | -55 |
| INITUSDT | 11 | -19 | -24 |
| 4USDT | 7 | -16 | -16 |

- 195 lots lose over 5.5 $ (-1 431 $), 21 over 10 $ (-295 $); worst lot -24.95 $ (AGTUSDT). «5 $ at the stop» holds at the middle, not in a sweep.
- МПУ (best print on the way) 0.17 / 1.09 / 2.44 %, МПП (worst) -2.34 / -0.68 / -0.09 %.
- Buy 695 lots +382 $, sell 925 lots +339 $. Without the largest coin (IDOLUSDT) +624, without the largest day +658. Won 60 of 100, plus over minus 1.25.
- Left by: limit 633, stop 474, colour 513. 6 lots had a leg without a book within 1 s and took the prints (+4.5 $).

## The stairs, named cell

| step | lots | $ a lot | $ in all | furthest fall $ |
|---|---|---|---|---|
| (a) + 250, prints, out at + 10 s | 1 407 | +2.76 | +3 876 | -341 |
| (b) the book | 1 408 | +2.08 | +2 933 | -414 |
| (c) + 350 | 1 408 | +1.66 | +2 336 | -373 |
| (d) the stop, out at + 10 s | 1 408 | +0.83 | +1 166 | -571 |
| (e) the way out | 1 408 | +0.72 | +1 017 | -356 |
| (f) 5 $ at the stop | 1 408 | +0.38 | +531 | -219 |
| (g) one deposit, every row | 1 620 | +0.45 | +721 | -210 |
| (h) live first (four grids / 4) | 1 525 | +0.43 | +651 | -141 |

The stop is the large step down: it takes half of what was left. It is two things (the verifier, 1 408 rows, 458 stopped within 10 s, -1 111 $ in his count against -1 171 here): **the cut itself -614 $** (out at the line instead of at + 10 s) and **the price of the stop -497 $** (the real one less the line; the 20 worst swept are -292 $ of it).

## Rows beside (named cell, step (g); no word)

| row | lots | $ a lot |
|---|---|---|
| way in + 250 / + 300 / + 500 | 1 660 / 1 641 / 1 602 | +0.69 / +0.58 / +0.18 [-0.01; +0.44] |
| without the 99 of 1 948 rows whose news were late | 1 569 | +0.45 |
| limit at the price before the stamp, stop 1/2 / 1 / 2 | 1 766 / 1 734 / 1 683 | +0.03 / +0.07 / +0.09, none above 0 |
| alone / 1-7 others / 8 and more | 1 520 / 94 / 6 | +0.48 / -0.17 / +2.35 |
| live lot open at our send / none / comes later (hindsight) | 95 / 1 488 / 37 | +0.56 / +0.55 / -4.22 |
| room over 0.6 % / 0.6 and under | 638 / 982 | +0.55 / +0.38 |
| every row at 500 $, no bound at all | 1 948 | +1.26 |

Partial fills: filling only what printed beyond the limit by the time the market order comes gives +700 $ instead of +721.

**Both on one deposit, live first** (the live deposit book priced `--beyond-after`, four grids / 4; no engine, an upper edge): live alone +582 $ (fall -76), the wave beside it +651 (-141), both +1 233 (-134); daily mean/SD 0.59 / 0.73 / 0.85; correlation of days +0.17. The wave's fall is larger than the live one's. What «an upper edge» hides is small: about **-20 $** of live lots that fill while a wave lot stands (the verifier).
At the live strategy's own fall the whole wave adds + 1 % to its $, a half of it + 10 %, 2 pushes O1 at a half + 53 % (the critic, 25.12, the verifier's price). 5 $ planned at the stop are 5.5 paid in the mean, 7.5 in one stop of ten, 17 in one of a hundred.

## Other checks

- **Colour gate:** the engine's reader gives back 1 235 of 1 235 colour exits of cell 3404 to the ms.
- **Books:** every fine row has them (379 coin-hours fetched, none lacking). At the fill: 3 older than 10 s, 0 crossed.
- **Tests:** a sweep passes the line while the book is stale: the price is not better than the tape's last print. No book within 1 s: our size in prints. A day of the closed half is refused.

## Choices the pages did not fix

- The colour's bars have offset 0. Stairs (a)-(f) read rule 1's own lots with a book at + 250 and at + 350.
- The price columns keep the lot (stop line, limit, moments); only the prices change. The «moved» rows rebuild them from the late entry.
- Rows at + 250 / + 300 / + 500 take the furthest print to their own send. The plain clock is the middle of the colour's own exit.
- Quiet seconds are compared by the prints (their books were not fetched). Push matched = a sixth matched number.
- A «1 % row» = a mark row of 1 % and more in the 10 min before the quiet second.

## Not checked

- Our own order's effect on the book; others with the same stop in the same ms; our place in the book's queue.
- The real delay of our market order in a rush. All arrival stamps are the data vendor's recorder's; our own server's lag to the row and to the last print is not measured. Each 10 ms later costs about 0.02 $ a lot.
- A pause for a coin after stops in a row (seen on these lots; a page of its own).
- Whether the exchange lets the live order and ours stand on 500 $.
- The closed half (spent) and new days.
