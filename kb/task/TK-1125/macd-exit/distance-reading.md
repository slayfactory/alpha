# TK-1125: a ladder limit that keeps its distance - reading of the registered run (22.12.2026)

Protocol PS-1465 with amendments PS-1467 and PS-1469. Engine `kd-wick` md5 e686f0a6, cells 6100 – 6113 and the twins 6117 – 6121, four grids; book: `alpha-wickentry book walk / read` (`t3/tk1125-book-rust`), tables on srv `/data/tk1125/keep-distance/read2/` (`read/` = the first print, its way back is wrong). Chronicle: L-1077. Days 1 Oct – 18 Dec 2026, all seen; LYN out. Critic: `docs/research/reviews/tk1125-critic-2026-12-22-distance-reading.md`, its nine texts are in. Unit: one 500 $ order at a time, real book, sum of grids 0 and 500 / 2. Band: 3-day blocks, 4 000 draws; in brackets behind it the widened band (± 2.93 SE).

**Owner words.** «нет выход может быть любой какой придумаешь но соответствующий риску профит должен быть тогжа» · «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже» · «лонги надо отделить от шортов» · «500 одна лимитка» · «почему депозит 8000 если депозит 500?»

**First sentence for him: «планку 1 к 1 не проходит».** Mean win / mean loss of D1 is 0.77 at 63 % of wins, of D6 0.79 at 61 %, of the base 0.80 at 57 %. One trade can cost 14 average wins: mean win 5.6 $, mean loss 7.3 $, the worst −80 $, 16 % of a 500 $ deposit. In December the rule added almost nothing (+70 of +786 $). The rule adds dollars by dropping fills, not by a better ratio. It is an entry filter for the risk run, not a strategy offer.

## 1. Gates
| gate | result |
|---|---|
| (a) `kd=0` = the stored fills | equal, lot for lot |
| (b) grids 250 / 750 | D9 97.8 / 98.5 %, D10 97.4 / 98.4 %, bar 97 % |
| (c) no stop in a row without a stop | 0 |
| (d) unknown books | D0 73 of 19 679 lots over four grids, D1 40 of 11 023, D6 39 of 12 378: 0.3 – 0.4 %, bar 5 %; all are frozen feeds |

## 2. The three main questions
| | long | short | both | label |
|---|---|---|---|---|
| **MAIN 1, D6 − D0** | +137 [−34..304] ([−113..387]), 2.8 SE 239 | +397 [267..531] ([200..594]), 188 | +534 [325..753] ([212..856]), 308 | «the engine repeats the look» for shorts and the sum; longs «not visible», as said in advance |
| **MAIN 2, D1 − D0** | +227 [77..371] ([4..450]), 2.8 SE 213 | +560 [361..775] ([248..872]), 298 | +786 [542..1 044] ([413..1 159]), 356 | «the engine repeats the look», both sides; the longs stand at the edge |
| **MAIN 3, level of D6** | +724 [315..1 177] ([80..1 368]), 2.8 SE 615 | +140 [−396..669] ([−670..950]), 774 | +864 [309..1 428] ([28..1 700]), 799 | longs and the sum repeat the look; shorts «not visible», as said in advance |
| beside: level of D1 | +814 [417..1 237] | +303 [−235..862] | +1 116 [549..1 701] ([249..1 983]), 2.8 SE 829 | |
| beside: level of D0 | +587 [239..956] | −257 [−813..291] | +330 [−181..869] | |

The look had +557, +746, +891. Four grids: +527 [341..716], +810 [552..1 070], +818 [282..1 374]. Holm over the three sums: p < 0.0001, < 0.0001, 0.0025, all hold; it decides nothing.

- **D6 against D1: «weaker».** −252 [−391..−112] on two grids, −283 [−424..−138] on four; shorts −163 [−287..−48], longs −90 [−184..1] cannot be told apart. The protocol's «the same» would pass by 2 $ on two grids; that bar was badly made (a band wholly below 0 can pass it) and is not used.
- **Distance or depth:** the control by depth, D8 − D0, +189 [−136..527]. For longs the effect is distance (depth −111). For shorts depth alone gives +301 [53..567], about half of their +560.
- **Not a race, but speed costs:** late in everything, D7 − D0 +514 [248..783], above half of D1 − D0; against D1 it loses 272 $ [81..476], a third.
- **Neighbours:** 0.75 % +550 [360..758], 1.5 % +802 [416..1 197], 50 ms +748 [402..1 119], 500 ms +555 [342..773].

## 3. His rules before the dollars
**Waiting in a loss (В-363).** Exact twins whose lot leaves at its own first print beyond −5 % (PS-1469).
| | trades beyond −5 % | with a twin | their $ | the twin's $ | way back | share of the cell |
|---|---|---|---|---|---|---|
| D0 | 67.5 | 61.5 | −1 392 | −1 546 | +155 (long +148, short +7) | 47 % (long 25 %) |
| D1 | 64.5 | 58.5 | −1 307 | −1 461 | +153 (long +144, short +9) | 14 % (long 18 %, short 3 %) |
| D6 | 67.5 | 60.5 | −1 346 | −1 517 | +171 (long +151, short +21) | 20 % (long 21 %, short 15 %) |

The rule adds nothing to the way back: D1 − D0 −1 [−44..43], D6 − D0 +17 [−17..58]. The first print of this table was half as large: the reader took the exit of another rung filled in the same millisecond. The share of the difference is not printed: it divided the way back of the whole cell by a difference that holds almost none of it. **The line of −5 % is ours.** At −3 % (a model from the twins' slip) the way back is +411 $ of D1 and +487 of D6, against +561 of D0; 28 trades of D1 stood beyond −3 % and ended in plus, +198 $. So a part of the level lives on sitting out about 3 %, with the rule less than without it. No label of his exists yet for a share or for the line (he is asked).
Against D10, the stop from the average, D1's way back is +42 $ (3.8 %): 21.5 of its 57.5 trades are not stopped there, so that number is too small and is not used. The lines −3 / −5 / −8 % in full: `beyond.tsv`. Days to a new high: D0 44, D1 14, D6 16.

- «МПУ» / «МПП» in %, median · 5 % · 1 % of the trades: D0 −0.68 · −4.1 · −8.3 / +0.85 · +2.9 · +5.0; D1 −0.79 · −5.0 · −10.4 / +1.18 · +3.4 · +6.1; D6 −0.78 · −4.8 · −9.9 / +1.11 · +3.2 · +5.6. Worst 5 % by side: D1 long −4.3, short −5.5; D6 −4.2, −5.3; D0 −3.6, −4.5. The deepest −21.0 % in all three (AIN 04.10). **The rule does not remove the deep trades:** beyond −5 % 64.5 stay of 67.5. It drops 1 232 trades and takes 460 others, mostly a later rung of the same ladder.
- The ten worst of D1: AIN 04.10 10:12 −80 and −73 $, EVAA 01.12 03:41 −79, PTB 22.10 12:35 −71 and −69, AVAAI 07.12 03:45 −71, AGT 17.10 03:16 −63 and −60, AGT 17.10 04:35 −54, PORTAL 28.11 06:00 −54 (GMT+4). Nine of them are in D0 too (AKE 28.11 09:45 −54 in place of PORTAL). The worst 1 % sums to −659 $ in D1, −888 $ in D0.
- Hold: trades in plus 4.8 s in the median, in minus 6.0 s; the longest loss 17 s. Losing trades are held longer than winning ones. Seconds in minus are **not computed**, the table of fills has no price path; PS-1465 asked for them before any dollar, so this is a deviation. They cannot exceed the hold: no losing trade of D1 or D6 lasted over 16.8 s, 95 % under 9.8 s; the longest winning trade 46.5 s. The risk run prints them.

**Risk and profit (В-368).** All rows with one order stand below 1 to 1: D0 0.80, D1 0.77, D3 0.76, D6 0.79, D10 0.75, D12 0.76. The led exit (D14) 0.93 at 55 %, long 0.99. The unit is one 500 $ order, in dollars. The whole ladder with the led exit shows 1.17 only in per cent of each position's own money; in dollars it is 0.71 (long 0.72, short 0.71), since losers carry more lots, and it needs up to 5 000 $. Squeezed into 500 $ (ten rungs of 50 $, one position at a time): 0.72, +172 $ [−77..393]. **No row of this run reaches 1 to 1.**

**His 500 $ (D13).** Every fill with another coin's limit resting struck out: D1 − D0 +755 [525..982] → «stands on his 500 $»; level D1 +890 [335..1 483], D6 +673 [114..1 260], D0 +136 [−425..719]. D6 − D0 in the same reading +538 [335..740]; its shorts stand at +34 $.

**Messages.** D6 with one limit a coin and side: 43 / 47 in 10 s, 151 / 153 a minute, under 300 and 1 200. D1 279 / 304: over the limit on one grid, «в таком виде биржа не примет». Whole ladders: D0 – D7 and D12 are over, D6 by a hair (299 – 319 in 10 s on four grids). D8, D11 and D14 are under: 254 – 283 in 10 s, 835 – 910 a minute. Own cancels are not counted, so all peaks are lower bounds.

**Avalanches (6 lots and more), whole ladder.** D0 69.5 positions −4 130 $, D1 32.5 −2 901 $, D6 32.5 −3 088 $: the rule halves their number and does not feed them; three quarters of their loss stay.

## 4. Beside
- Months of D1 (one order, $): October +378, November +331, December +408; longs +316 / +286 / +212, shorts +62 / +45 / +196. D6: +235 / +267 / +362, its shorts −54 / −10 / +204. D0: −20 / +13 / +337. The differences by month: D1 − D0 +398 / +318 / +70 (December [−18..177]), D6 − D0 +256 / +254 / +25 (December [−61..102]), D12 − D11 +377 / +297 / −58.
- Without the best ten trades D1 +759, D6 +514; without the best three coins +752, +566. Drawdown 206 and 191 $ (D0 344 $).
- The whole ladder: D1 +2 074 [188..3 928], D6 +1 694 [−232..3 547], D0 +504 [−1 757..2 728]; D1 − D0 +1 570 [743..2 410].
- His re-entry rule: D12 − D11 +616 [357..880], long +204 [53..350], short +412 [199..637]; level D12 +983 [405..1 556].
- **D11 and D14 first (PS-1467 item 3).** Trades beyond −3 / −5 / −8 %: D11 148.5 / 54 / 15.5, D14 150 / 54 / 15.5; beyond −5 % ended in plus 3 and 2.5. Way back at −5 %: D11 +129 $ (35 % of the cell; long +136, 26 %; short −7), D14 +133 $ (22 %; long +139, 21 %; short −7): the led exit adds 3 $ to it. The ten worst are the same in both: AIN 04.10 10:12 −80 and −73 $, PTB 22.10 12:35 −71 and −69, AKE 28.11 09:45 −54, AGT 17.10 04:35 −54, PORTAL 28.11 06:00 −54, 1000000BOB 01.10 18:30 −53, IRYS 24.10 05:25 −50 and −48 (GMT+4). Hold of the losing trades 5.8 and 6.0 s in the median, the longest 22 and 17 s; of the winning ones 4.7 and 6.4 s. Positions of 6 and more lots: 53.5 in both, −2 624 and −2 557 $. Seconds in minus, asked for D11 and D14 too, are not computed: the same deviation. This block was printed after the difference, not before it.
- The led exit: D14 − D11 +250 [101..406], 2.8 SE 221; long +149 [58..242], short +101 [−19..232]; whole ladder +639 [266..1 029]. Its trades beyond −5 %: 54, the same as D11.
- The controls with the stop from the average are not quoted as a result.

## 5. What it says and what not
- **Works:** the engine repeats the look through the real book, on four grids and on one 500 $ order. For shorts the limit the price creeps up to is the bad fill: the dropped ones had made −555 $. For longs the dropped fills made +9 $; the gain (+236) comes from the deeper rung that gets the order instead. The gain is October's and November's; December shows almost none.
- **Does not:** it leaves the deep losses and the ratio below 1 to 1. Shorts alone are not visible as a level.
- **Next:** the rule as a filter on the entries of the risk run. The led exit together with the rule was not run; 87 % of its trades stand in the stored lots: led − rule +172 $ [68..276], ratio 0.86 at 62 % of wins (longs 0.93, shorts 0.81). It adds dollars and does not reach 1 to 1, so it is one row of the risk run, not a run of its own.
- **Engine against the look, block by block:** D6 − D0 −23 $ [−70..18], D1 − D0 +40 [−17..102]: neither is «weaker than the look». The look is made of the engine's own stored fills of these days, so this checks the replay, not the rule. **Lots the scan could not see:** D1 158 a grid, +90 $ (in positions of 6 and more lots 14, −117 $); D6 84, −21 $ (9, −36 $). They do not eat the gain. In the one-order reading 60 trades of D1's 1 268, +65 $.
- The trades beyond −5 % without a twin (6 a grid in D0 and D1, 7 in D6) are in `unmatched.tsv`.
