# TK-1125: a ladder limit that keeps its distance - pre-registration of the engine run, without a percent stop (22.12.2026)

Written before the run. Draft of the cells and of the reading: the critic (`docs/research/reviews/tk1125-critic-2026-12-22-distance-ladder.md`). Every earlier number of this rule is a Python look over seen days (`hypothesis-bank.md` § 7.3) and is no result.

**Owner words.** «возможно кстати причина в наивности выставления лимиток, в наивной сетке и в целом в том как она сделана, как наивный DCA» · «телега про длинный стоп откуда?» · «стоп 5% нигде не может быть» · «500 одна лимитка» · «почему депозит 8000 если депозит 500?» · «нет выход может быть любой какой придумаешь но соответствующий риску профит должен быть тогжа» · «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже» · «лонги надо отделить от шортов» · «брат у нас конвенция скорости. все долэно быть на раст за исключением мелких скриптов который не влияют ни на что»

**Thesis.** A limit the price creeps up to is filled by a move that goes on; a limit far from the price is filled by a stroke that returns. So a limit stands only while the price is 1 % away. Against it: the engine with the rule minus the engine without it is not above 0, or the control by depth does the same.

## 1. Cells
Base: the site's ladder (cell 4034, free re-entry), exit only by its MACD 6/52/21 (rule P), **no percent stop and no sleeping stop**, no clock. One rung = 500 $.

| cell | change | question |
|---|---|---|
| D0 | none | base |
| **D1** | a rung is in the book only while the price of 200 ms ago was ≥ 1 % away (`kd=1;kw=200`) | MAIN |
| D2, D3 | 0.75 %, 1.5 % | neighbours |
| D4, D5 | 50 ms, 500 ms | delay |
| **D6** | the distance read once, at the second's edge, when the rung is priced (`kw=e`) | the rule without extra messages |
| D7 | D1, and the new level of a second also stands only 200 ms after the edge (`kl=1`) | late in everything |
| D8 | D0 with the ladder's floor at 4 % from the centre instead of 2.5 % | control: depth |
| D9, D10 | D0, D1 with the 5 % stop from the average, awake | control only, ties to the scan; never the reading |
| D11, D12 | D0, D1 with re-entry only on a new impulse (В-361) | his re-entry rule |
| D13 | D1 and D6 read with one resting limit on the whole account | his 500 $ |

Bar grids 0 and 500 ms are the reading; 250 and 750 are printed beside. Days: 1 Oct – 18 Dec 2026, LYN out, all seen. No other month is opened (В-358).

## 2. Gates before any number is read
- (a) `kd=0` with the stored settings = the stored fills of 4000, 4030, 4034 lot for lot.
- (b) D9 against the scan's X = 0 and D10 against its X = 1 %: ≥ 97 % of the scan's lots (2 530 on grid 0, 2 666 on grid 500 at 1 %), the rest named by reason. Below 90 %: the scan is not this rule, and the run is read on its own.
- (c) No lot of D0 … D8 ends by a stop; lots ended by the end of the tape are listed.
- (d) Exits through the vendor's real book: unknown books ≤ 5 %, they keep the model price and are counted.
A failed gate = no reading.

## 3. Reading, written before the run
Unit: **one 500 $ order at a time** (first lot of a position, all coins on one 500 $ deposit, first come first served), real book, $ = the sum of the grids read / their number. Longs and shorts are two strategies: labels are given to each side, the sum is a reference line. Band: 3-day blocks, 4 000 draws; the widened band stands in the same line.
- **MAIN 1, D1 − D0.** 2.8 SE = 349 $ (longs 239, shorts 315); the look has +775 (+225, +550). Above 0 → «the engine repeats the scan»; across 0 → «not visible». The word «earns» is not used: the days are seen.
- **MAIN 2, level of D1.** 2.8 SE = 793 $ against +1 088; longs 543 against +762, shorts 747 against +325: the short side is «not visible» in advance.
- D6 − D1 inside ±349 $ → D6 is carried beside D1 as the one that needs no extra messages. D8 − D0 as large as D1 − D0 → the effect is depth, not distance. D7 below half of D1 − D0 → the rule is a race.
- **Lots the scan could not see** (engine only): count, $, by size of position. Positions with 6 and more lots and their $: D1 against D0; more of them, or a larger loss → the rule feeds the avalanches. Bar for the whole (lots the scan could not see included): D1 − D0 above **+530 $** for one order without a percent stop, above **+946 $** for the ladder with the 5 % stop (D10 − D9); above 0 but below it → «weaker than the look».
- **No stop must not become waiting in a loss (В-363).** For D0 and D1, longs and shorts apart, printed before any dollar is quoted:
  1. the ten worst trades by name (coin, time, worst move, hold, $), the sum of the worst 1 %; МПУ at 50 / 25 / 10 / 5 / 1 % and the deepest; МПП beside it;
  2. trades beyond −3, −5, −8 %: count, $, how many ended in plus and with how much, how many came back above that line but stayed in minus;
  3. the way back = $ of the trades beyond −5 % minus what they make when each leaves at its first print beyond −5 % (the same trades in D10), as a share of D1 and of D1 − D0. Look: 16 %;
  4. hold and seconds in minus: mean, median, 95 %, longest, for trades in plus and in minus.
  Label (25 % and 50 % are ours: he is asked in the chat before the reading; until he answers the share is printed without a label): way back above 25 % of a side's result → its first sentence is «часть прибыли — пересидка: N %»; above half → the side is not proposed.
- **Risk and profit (В-368: «соответствующий риску профит должен быть»).** Mean win / mean loss of D0, D1, D6 by side, beside the share of wins. This run has the MACD exit only: a ratio below 1 → its first sentence says «планку 1 к 1 не проходит», whatever the dollars; the exits tied to the risk and the size from the risk (1 or 2 % of the deposit at the stop) are the next run (`t3/tk1125-risk-reward`), on the entries this run leaves standing.
- **Messages:** peak of the account in 10 s and 60 s over all coins, placements, moves, pulls and puts, one limit a coin and side and the whole ladder, against 300 and 1 200.
- **Deposit:** share of the one-order fills at whose moment another coin's limit was already resting; D13. **Bar: one-order dollars of D1 with one resting limit on the account at or below +662 $ (the base +313 + the 349 these days can see) → on his 500 $ the rule is not shown.**
- Beside: months (his calendar, GMT+4), without the best 3 coins, without the best 10 trades, drawdown, days to a new high, the ladder as a whole. They decide nothing.
No verdict on the strategy follows from this run.

## 4. Trials
456 cells of the scan before it, thousands before on the same days; 14 cells here. Two main questions, Holm printed beside, decides nothing.

## 5. Drop basis
| rule | whose | measured from | checked on his cases | cost |
|---|---|---|---|---|
| 1 % distance | ours | the rung's level | AKE 28.11 −379 → −327 $, POWER 12.12 −228 → −198 $: does not remove them | 2 299 of 4 881 lots, 834 of 2 076 positions |
| 200 ms | ours | the print before | — | 50 and 500 ms beside |
| 5 % stop | ours, **he refused it** | the average | — | control only |
| book older than 2 s keeps the model price | ours | the last message | — | 0.3 % |
| LYN out | his | — | — | — |

## 6. Speed
Engine: 48 cells took 62 s a grid; 14 cells × 4 grids ≈ 3 min. The book: from the store (`t3/tk1125-book-rust`), only hours not there are fetched. The reading is Rust (`book walk`, `book read`).

## 7. After it
D1 − D0 above 0 → the rule goes to the site as a book of its own when he asks for it, and D6 is built first for the live form. Next by the critic's development: the rule and the no-clock entry on one deposit; longs and shorts with their own X; the upper side beyond 3 %. «Not visible» → the split by lots the scan could not see, no new setting on these days.
