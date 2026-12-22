# TK-1125: the border of the blow with the order at 4 ms (PS-1487), then border and cancel together (PS-1489 / PS-1490)

Owner: «Почему именно 4% за одну секунду?» · «искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «и 4мс даже длинная задержка для колокации».

Tables only, not reviewed. Part 1: PS-1487 (model price, then the real price of the repaired walk). Part 2: both together.

## Run
- Six cells from row 56 of `blow-map` (blow 2.5 % and more; bounce 1 / 2 / 3 % x `first` / `whole`; bf=4, ml=4, bx=2), four grids, 1 Oct - 18 Dec 2026, LYNUSDT out. $ = sum of the grids / 4, one deposit of 500 $ a grid **within each class**.
- Engine: the neighbour's binary `line-flight/alpha-wickentry.b90a731e`. His bx=0 gate, re-run read-only with `eq.py`: 0 differing rows in all 8 comparisons.
- Glue `tools/p42/tk1125/{border_cells.py,run-border.sh,read-border.sh}`; code `book flight --border` (`src/wickentry/book/border.rs`); table binary md5 7b8f137d. srv `/data/tk1125/border/`.
- Tables, every price: `macd-exit/border-res-size.tsv` (sides, months, drawdown, Sharpe, worst, without the two best coins), `border-res-diff.tsv`, `border-res-gate.tsv`, `border-res-coarse.tsv`. $ / 5 = % of the deposit.

## MAIN cell (bounce 2 %, `first`), MODEL price
| blow at the send, % | trades | $ | % of 500 | $ a trade [band] | wins | win/loss | dd worst $ | Sharpe | worst $ | $ without 2 best coins |
|---|---|---|---|---|---|---|---|---|---|---|
| 2.5-3 | 439.2 | -43 | -9 | -0.10 [-0.69..0.62] | 183 | 1.34 | 183 | -0.7 | -27.6 | -110 |
| 3-4 | 377.5 | -34 | -7 | -0.09 [-1.48..1.03] | 154 | 1.41 | 336 | -0.4 | -21.4 | -164 |
| 4-5 | 170 | +351 | +70 | +2.06 [0.92..3.19] | 91 | 1.69 | 42 | 6.6 | -11.3 | +208 |
| 5-7 | 129 | +186 | +37 | +1.44 [0.50..2.32] | 70 | 1.41 | 47 | 4.7 | -13.4 | +107 |
| 7+ | 92.2 | +126 | +25 | +1.37 [-0.07..2.82] | 48 | 1.54 | 36 | 3.9 | -8.6 | +16 |
| line, border 4 | 389.2 | +659 | +132 | +1.69 [0.92..2.37] | 208 | 1.56 | 70 | 7.4 | -13.4 | +384 |
| line, border 5 | 221.2 | +312 | +62 | +1.41 [0.61..2.24] | 118 | 1.46 | 48 | 6.2 | -13.4 | +133 |

- 4-5 against 5+, $ a trade: **+0.65 [-0.56..1.98]**. 3-4 against 5+: -1.50 [-3.02..-0.32].
- 4-5: long 213 $ (86 trades), short 138 $ (84); Oct 236, Nov 88, Dec 27 $ (December to the 18th).
- Line border 4: months 384 / 195 / 80 $; border 5: 148 / 107 / 57 $.

## Neighbours (bounce, reading), $ a trade at MODEL price
| cell | 3-4 | 4-5 | 5+ | 4-5 minus 5+ |
|---|---|---|---|---|
| b1 first | -0.31 | +1.03 [-0.02..2.13] | +0.86 | +0.16 [-1.17..1.64] |
| b1 whole | +0.20 | +1.59 [0.66..2.74] | +1.30 | +0.28 [-0.58..1.38] |
| b2 whole | -0.18 | +2.62 [1.57..3.82] | +1.94 | +0.68 [-0.61..1.95] |
| b3 first | -0.42 | +1.73 [0.19..2.97] | +1.58 | +0.15 [-1.32..1.60] |
| b3 whole | +0.22 | +1.69 [0.68..2.77] | +1.65 | +0.04 [-1.19..1.27] |

## Gate: 5 % and more of this source against the M cell (border 5 %) of the neighbour's run
They differ, at model price:

| | b2 first vs 401 | b2 whole vs 402 |
|---|---|---|
| source 5+: lots, $ | 222.25, 312 | 225.25, 435 |
| M: lots, $ | 422.5, 578 | 368, 847 |
| lots in both | 159 | 202 |
| M only: an earlier blow under 5 % within the quiet minute before | 186.5 (408 $) | 147 (420 $) |
| M only: another order within a minute / same order under 5 % at its send | 73 / 4 | 19 / 0 |
| source only | 63.25 (209 $) | 23.25 (89 $) |

So "line, border 5" here is NOT the M line: with the source at 2.5 % an earlier small blow holds the quiet minute and M's later blow is never sent. The same holds for "border 4". A robot that skips the small blows without holding the minute would be another cell (not run).

## PS-1487 at the real price (repaired walk, PS-1488): label «не видно»
MAIN = cell 903 (bounce 2 %, `first`), class 4-5 %, one deposit within the class (169 trades).

| price | $ a trade 4-5 [band] | $ | 4-5 minus 5+ [band] | by this price alone |
|---|---|---|---|---|
| real (capped at the tape's last print) | +1.31 [0.23..2.26] | 222 | +0.11 [-0.87..1.11] | goes to 4 |
| cap at our own side's print | +0.99 [-0.08..1.90] | 168 | +0.01 [-1.02..1.06] | не видно |
| first book strictly after the exit | +0.94 [-0.27..2.08] | 158 | -0.21 [-1.35..1.06] | не видно |

The worse price decides: **«не видно»**. Both borders are printed from then on; the line stays at 5 %.

| blow, % (real price) | trades | $ | % of 500 | $ a trade [band] | wins | win/loss | dd worst $ | Sharpe | worst $ | $ without 2 best coins |
|---|---|---|---|---|---|---|---|---|---|---|
| 2.5-3 | 437.2 | -233 | -47 | -0.53 [-1.15..0.20] | 160 | 1.40 | 266 | -3.3 | -19.0 | -277 |
| 3-4 | 377.5 | -262 | -52 | -0.69 [-2.34..0.63] | 142 | 1.33 | 487 | -2.6 | -52.0 | -372 |
| 4-5 | 169 | 222 | 44 | +1.31 [0.23..2.26] | 84 | 1.50 | 80 | 4.6 | -13.2 | 99 |
| 5-7 | 129 | 144 | 29 | +1.11 [0.12..2.05] | 65 | 1.43 | 38 | 3.7 | -12.3 | 71 |
| 7+ | 92.2 | 122 | 24 | +1.33 [-0.14..2.73] | 48 | 1.49 | 35 | 3.7 | -9.5 | 14 |
| line, border 4 | 388.2 | 483 | 97 | +1.24 [0.44..1.99] | 196 | 1.46 | 102 | 5.7 | -13.2 | 242 |
| line, border 5 | 221.2 | 266 | 53 | +1.20 [0.37..2.00] | 114 | 1.45 | 49 | 5.0 | -12.3 | 88 |

3-4 against 5+: -1.90 [-3.67..-0.55]. Neighbours, 4-5 $ a trade at real: b1 first +0.48, b1 whole +0.93, b2 whole +1.93, b3 first +1.19, b3 whole +0.74. Gate at real: M cell 401 = 380 $ on 422.5 lots, source 5+ = 266 $ on 222.25.

## Part 2, both together (PS-1489 with the edits of PS-1490)
Cells of `line-flight/run` (his binary b90a731e), no new engine run. MAIN = cell 423 (`bx=3`, `first`, 4 / 4 ms), every blow of 4 % and more, one deposit of 500 $. Code `book flight --joint` (`src/wickentry/book/joint.rs`), glue `tools/p42/tk1125/read-both.sh`, table binary md5 f392e3b2. Walk: 280 of 21 705 lots without a book (charged the worst-quarter gap of their volume band); 41 coin-hours the store lacked, fetched to RAM.

**With the cancel as in the engine: «the line earns, the gains are not seen apart», at all three real prices. With the cancel 4 ms later: «not seen»** (651 $ [146..1171] at the last print, 445 [-68..955] at our own side's print; the worse price decides). The same with 2 and 6 ms and with the tie against us (section «Later cancel»). The border and the cancel are not seen apart in any row.

| price | MAIN $ [band] | % of 500 | border: 2.8 SE; MAIN less 403 [band] | cancel: 2.8 SE; MAIN less 421 [band] |
|---|---|---|---|---|
| model (no word) | 849 [474..1281] | 170 | 481; +263 [-102..579] | 508; -184 [-547..163] |
| real | 598 [229..1002] | 120 | 463; +148 [-198..451] | 376; -100 [-364..166] |
| own-side cap | 550 [189..939] | 110 | 461; +128 [-219..423] | 427; +67 [-228..361] |
| book after | 540 [170..949] | 108 | 490; +114 [-253..432] | 419; -25 [-310..272] |

MAIN at real: 460.5 trades, 226.5 wins, win/loss 1.54, drawdown mean 83 $ / worst 89 $ (17 / 18 %), Sharpe 6.1, worst trade -17.9 $, worst chain -38.6 $ (-7.7 %), MFE median 230 bps, MAE median -129 bps (worst -946), months 247 / 211 / 140 $, without two best coins 350 $, without ten best trades 343 $. Long 190 $ [-48..427] (217 trades), short 408 $ [224..619] (243).

**Class, beside** (size at the send of the filled order, real): 4-5 = 100 $ [-193..381] on 213.5 trades; 5+ of the same cell = 473 $ on 254 (a part of the 4 % line, not the 5 % robot). Blows first sent under 5 % and filled at 5 % and more: 47 trades, 129 $.

**Price of choosing** (eight rows, border 5 = cells 401-404), real: best on two months read on the third = 642 $ (rows: 421, 422, 422); mean of the eight 617 $; MAIN 598 $. Not under half of MAIN. At the other prices: own-side 431 (mean 527, MAIN 550), book after 863 (584, 540). All rows: `border-res-both-choice.tsv`.

**Beside, no word** (real; every metric, sides and months: `border-res-both.tsv`)
| cell | 4+ $ [band] (trades) | 4-5 $ | 5+ $ | dd worst % | Sharpe |
|---|---|---|---|---|---|
| 421 post-only, first | 697 [170..1297] (649) | 421 | 253 | 32 | 5.5 |
| 422 post-only, whole ms | 874 [432..1351] (524) | 397 | 446 | 14 | 7.6 |
| **423 own cancel, first (MAIN)** | 598 [229..1002] (460) | 100 | 473 | 18 | 6.1 |
| 424 own cancel, whole ms | 739 [336..1196] (470) | 309 | 407 | 16 | 7.2 |
| 425 2 ms, first | 1751 [979..2645] (738) | 1063 | 650 | 17 | 9.8 |
| 426 2 ms, whole ms | 1792 [1106..2569] (583) | 893 | 852 | 13 | 10.3 |
| 434 engine's rule | 866 [457..1321] (480) | 201 | 636 | 15 | 8.4 |

| robot with the border at 5 % | $ [band] (trades) | dd worst % | Sharpe |
|---|---|---|---|
| 401 post-only, first | 379 [-7..781] (418) | 16 | 4.0 |
| 403 own cancel, first | 450 [176..756] (319) | 9 | 6.3 |
| 402 post-only, whole ms | 659 [355..1010] (365) | 9 | 8.3 |
| 404 own cancel, whole ms | 543 [241..913] (330) | 11 | 7.4 |

**500 $ reinvested, real**, at the end of Oct / Nov / Dec 18: MAIN 793 / 1 197 / 1 558 $ (dd 15 %, worst grid 17 %); 421 790 / 1 547 / 1 853 $ (28 %); 403 899 / 1 000 / 1 181 $ (8 %). `border-res-both-reinvest.tsv`.

## Coarse price step (day's step over the price above 0.05 %), real price
| row | all: trades, $ | coarse: trades, $ |
|---|---|---|
| MAIN 423, 4+ | 460.5, 598 | 52.8, -1 |
| 423, 4-5 | 213.5, 100 | 21, -21 |
| 421, 4+ | 649, 697 | 69.5, -52 |
| 403 (border 5) | 319, 450 | 38.2, +7 |
| 903 PS-1487, 2.5+ | 1182.2, 2 | 113.2, +4 |
| 903, 4-5 | 169, 222 | 11, +28 |
| 903, line border 4 | 388.2, 483 | 45.8, +44 |

`border-res-both-coarse.tsv`, `border-res-coarse.tsv`. The step here is the most frequent gap between neighbouring prices of the day. By the finest step of the day (greatest common divisor) the coarse part of MAIN is 34 trades and +63 $ (AGTUSDT, AKEUSDT, 1000000BOBUSDT stand on two grids on some days), so «coarse coins earn nothing» is not shown.

## Later cancel (2 / 4 / 6 ms) and ties against us
PS-1490, edit 5. Fills: the critic's replay (`/data/tk1125/critic-flight/O.pkl`, set L); prices, account and count: the verifier, `docs/research/reviews/tk1125-verifier-2026-12-22-line-late-border.md` § 2.3. MAIN (cell 423, 4 % and more), $:

| cancel | real | own side | book after | cancel less 421 (real) | word by the worst price |
|---|---|---|---|---|---|
| as in the engine (stored: 593, 545, 535) | 593 [220..997] | 545 [180..939] | 536 [163..951] | -85 [-346..185] | the line earns |
| tie against us (1 ms after the order) | 493 [8..1011] | 323 [-175..836] | 348 [-152..848] | -185 [-391..7] | not seen |
| 2 ms later | 525 [24..1019] | 324 [-179..807] | 394 [-124..883] | -153 [-333..19] | not seen |
| **4 ms later** | 651 [146..1171] | 445 [-68..955] | 512 [-9..1022] | -27 [-171..116] | **not seen** |
| 6 ms later | 687 [167..1223] | 464 [-57..979] | 540 [6..1063] | +9 [-145..160] | not seen |

At the last print alone the line earns in every row; the own-side price is what crosses zero. The cancel is never a gain. The word turns on when the exchange sees the cancel, by one millisecond, and the archive has whole milliseconds.

## Also seen
- The old walk (not used above) sold at bids from before the crash: on stop exits of cells 903 / 904 it beat the model by -3 bps with a book 0-5 ms old, +114 bps at 6-30 ms, +318 bps at 31-100 ms. PS-1488 repaired it.
- 2 ms against 4 ms (cell 425 against 421) is 1751 against 697 $: the line is very sensitive to the delay.
