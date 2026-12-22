# TK-1125: a ladder limit that keeps its distance - reading of the registered run (22.12.2026)

Protocol PS-1465 with amendments PS-1467 and PS-1469. Engine `kd-wick` md5 e686f0a6, cells 6100 – 6113 and the twins 6117 – 6121, four grids; book: `alpha-wickentry book walk / read` (`t3/tk1125-book-rust`), tables on srv `/data/tk1125/keep-distance/read/`. Days 1 Oct – 18 Dec 2026, all seen; LYN out. Unit: one 500 $ order at a time, real book, sum of grids 0 and 500 / 2. Band: 3-day blocks, 4 000 draws; in brackets behind it the widened band (± 2.93 SE).

**Owner words.** «нет выход может быть любой какой придумаешь но соответствующий риску профит должен быть тогжа» · «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже» · «лонги надо отделить от шортов» · «500 одна лимитка» · «почему депозит 8000 если депозит 500?»

**First sentence for him: «планку 1 к 1 не проходит».** Mean win / mean loss of D1 is 0.77 at 63 % of wins, of D6 0.79 at 61 %, of the base 0.80 at 57 %. The rule adds dollars by dropping fills, not by a better ratio. It is an entry filter for the risk run, not a strategy offer.

## 1. Gates
| gate | result |
|---|---|
| (a) `kd=0` = the stored fills | equal, lot for lot |
| (b) grids 250 / 750 | D9 97.8 / 98.5 %, D10 97.4 / 98.4 %, bar 97 % |
| (c) no stop in a row without a stop | 0 |
| (d) unknown books | D0 1.5 %, D1 1.5 %, D6 1.3 % of the lots at most (73 of 4 920 a grid, 40 of 2 756, 39 of 3 095, the count over four grids), bar 5 %; all are frozen feeds |

## 2. The three main questions
| | long | short | both | label |
|---|---|---|---|---|
| **MAIN 1, D6 − D0** | +137 [−34..304] | +397 [267..531] | +534 [325..753] ([212..856]), 2.8 SE 308 | «the engine repeats the look» for shorts and the sum; longs «not visible», as said in advance |
| **MAIN 2, D1 − D0** | +227 [77..371] ([4..450]) | +560 [361..775] ([248..872]) | +786 [542..1 044] ([413..1 159]), 2.8 SE 356 | «the engine repeats the look», both sides |
| **MAIN 3, level of D6** | +724 [315..1 177] ([80..1 368]) | +140 [−396..669] | +864 [309..1 428] ([28..1 700]), 2.8 SE 799 | longs and the sum repeat the look; shorts «not visible», as said in advance |
| beside: level of D1 | +814 [417..1 237] | +303 [−235..862] | +1 116 [549..1 701], 2.8 SE 829 | |
| beside: level of D0 | +587 [239..956] | −257 [−813..291] | +330 [−181..869] | |

The look had +557, +746, +891. Four grids: +527 [341..716], +810 [552..1 070], +818 [282..1 374].

- **D6 against D1:** −252 [−391..−112] on two grids, −283 [−424..−138] on four. The protocol's word «the same» needs the lower edge above −393; it stands 2 $ above that on two grids and below it on four (−405). The band is below 0 on both, so the label is «weaker».
- **Distance, not depth:** the control by depth, D8 − D0, +189 [−136..527].
- **Not a race:** the row that is late in everything, D7 − D0, +514 [248..783], above half of D1 − D0 (393).
- **Neighbours:** 0.75 % +550 [360..758], 1.5 % +802 [416..1 197], 50 ms +748 [402..1 119], 500 ms +555 [342..773].

## 3. His rules before the dollars
**Waiting in a loss (В-363).** Exact twins whose lot leaves at its own first print beyond −5 % (PS-1469).
| | trades beyond −5 % | their $ | the twin's $ | way back | share of the cell | share of the difference to D0 |
|---|---|---|---|---|---|---|
| D0 | 61.5 | −1 391 | −1 471 | +80 | 24 % | – |
| D1 | 58.5 | −1 307 | −1 385 | +78 (long +100, short −23) | 7 % (long 12 %, short −7 %) | 10 % (long 44 %) |
| D6 | 60.5 | −1 346 | −1 446 | +100 (long +111, short −11) | 12 % (long 15 %, short −8 %) | 19 % (long 81 %) |

The way back was there before the rule: longs +103 in D0, +100 in D1, +111 in D6. So the 44 and 81 % are not what the rule added. No label of his exists yet for a share (he is asked).
- МПУ (worst move of a trade) in D1: half of the trades beyond −0.79 %, a quarter −1.9 %, 10 % −3.3 %, 5 % −5.0 %, 1 % −10.4 %, the deepest −21.0 %. МПП: half beyond +1.18 %, 10 % +2.6 %, 1 % +6.1 %. **The rule does not remove the deep trades:** beyond −5 % stay 58.5 of 61.5, beyond −8 % 21.5 of 22.5; it removes 772 of 2 040 trades, nearly all of the shallow kind.
- The ten worst of D1: AIN 04.10 10:12 −80 and −73 $, EVAA 01.12 03:41 −79, PTB 22.10 12:35 −71 and −69, AVAAI 07.12 03:45 −71, AGT 17.10 03:16 −63 and −60, AGT 17.10 04:35 −54, PORTAL 28.11 06:00 −54 (GMT+4). The same in D0. The worst 1 % sums to −659 $ in D1, −888 $ in D0.
- Hold: trades in plus 4.8 s in the median, in minus 6.0 s; the longest loss 17 s. Seconds in minus are **not computed**: the table of fills has no price path. This leaves a line of PS-1465 § 3 open.

**Risk and profit (В-368).** All rows with one order stand below 1 to 1: D0 0.80, D1 0.77, D3 0.76, D6 0.79, D10 0.75, D12 0.76. The led exit (D14) 0.93 at 55 %, long 0.99. The only rows above 1: the whole ladder with the led exit, 1.17 at 62 % (long 1.19, short 1.15).

**His 500 $ (D13).** Every fill with another coin's limit resting struck out: D1 − D0 +755 [525..982] → «stands on his 500 $»; level D1 +890 [335..1 483], D6 +673 [114..1 260], D0 +136 [−425..719].

**Messages.** D6 with one limit a coin and side: 43 / 47 in 10 s, 151 / 153 a minute, under 300 and 1 200. D1 279 / 304: over the limit on one grid, «в таком виде биржа не примет». Every whole ladder is over.

**Avalanches (6 lots and more), whole ladder.** D0 69.5 positions −4 130 $, D1 32.5 −2 901 $, D6 32.5 −3 088 $: the rule halves their number and does not feed them; three quarters of their loss stay.

## 4. Beside
- Months of D1 (one order, $): October +378, November +331, December +408; longs +316 / +286 / +212, shorts +62 / +45 / +196. D6: +235 / +267 / +362, its shorts −54 / −10 / +204. D0: −20 / +13 / +337.
- Without the best ten trades D1 +759, D6 +514; without the best three coins +752, +566. Drawdown 206 and 191 $ (D0 344 $).
- The whole ladder: D1 +2 074 [188..3 928], D6 +1 694 [−232..3 547], D0 +504 [−1 757..2 728]; D1 − D0 +1 570 [743..2 410].
- His re-entry rule: D12 − D11 +616 [357..880], long +204 [53..350], short +412 [199..637]; level D12 +983 [405..1 556].
- The led exit: D14 − D11 +250 [101..406], 2.8 SE 221; long +149 [58..242], short +101 [−19..232]; whole ladder +639 [266..1 029]. Its trades beyond −5 %: 54, the same as D11.
- The controls with the stop from the average are not quoted as a result.

## 5. What it says and what not
- **Works:** a limit that the price creeps up to is the bad fill. Taking it away gives the same dollars in the engine as in the look, on both sides, in every month, on four grids, through the real book, on one 500 $ order.
- **Does not:** it leaves the deep losses and the ratio below 1 to 1. Shorts alone are not visible as a level.
- **Next:** the rule as a filter on the entries of the risk run; the led exit together with the rule was not run and is the one pair missing (the led exit lifts the ratio, the rule lifts the dollars). Not a verdict on the strategy; the days are seen.
- **Open:** the engine's difference against the look's block by block, and the lots the scan could not see (PS-1465 § 3): the critic counts them from his own stored trades. The three positions a cell which the twin did not stop, and the 6 trades without a twin, are in `unmatched.tsv` and `wayback.tsv`.
