# TK-1125: a ladder limit that keeps its distance - pre-registration of the engine run, without a percent stop (22.12.2026)

Written before the run. Draft of the cells and of the reading: the critic (`docs/research/reviews/tk1125-critic-2026-12-22-distance-ladder.md`); round 2: FIX, 8 items, all taken with the critic's text (`docs/research/reviews/tk1125-critic-2026-12-22-distance-prereg.md`). Every earlier number of this rule is a Python look over seen days (`hypothesis-bank.md` § 7.3) and is no result.

**Owner words.** «возможно кстати причина в наивности выставления лимиток, в наивной сетке и в целом в том как она сделана, как наивный DCA» · «телега про длинный стоп откуда?» · «стоп 5% нигде не может быть» · «500 одна лимитка» · «почему депозит 8000 если депозит 500?» · «нет выход может быть любой какой придумаешь но соответствующий риску профит должен быть тогжа» · «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже» · «лонги надо отделить от шортов» · «брат у нас конвенция скорости. все долэно быть на раст за исключением мелких скриптов который не влияют ни на что»

**Thesis.** A limit the price creeps up to is filled by a move that goes on; a limit far from the price is filled by a stroke that returns. So a limit stands only while the price is 1 % away. Against it: the engine with the rule minus the engine without it is not above 0, or the control by depth does the same.

## 1. Cells
Base: the site's ladder (cell 4034, free re-entry), exit only by its MACD 6/52/21 (rule P), **no percent stop and no sleeping stop**, no clock. One rung = 500 $.

| cell | change | question |
|---|---|---|
| D0 | none | base |
| **D1** | a rung is in the book only while the price of 200 ms ago was ≥ 1 % away (`kd=1;kw=200`) | MAIN 2 |
| D2, D3 | 0.75 %, 1.5 % | neighbours |
| D4, D5 | 50 ms, 500 ms | delay |
| **D6** | the distance read once, at the second's edge, when the rung is priced (`kw=e`) | MAIN 1, 3: the rule without a pull inside a second |
| D7 | D1, and the new level of a second also stands only 200 ms after the edge (`kl=1`) | late in everything |
| D8 | D0 with the ladder's floor at 4 % from the centre instead of 2.5 % | control: depth |
| D9, D10 | D0, D1 with the 5 % stop from the average, awake | control only, ties to the scan; never the reading |
| D11, D12 | D0, D1 with re-entry only on a new impulse (В-361) | his re-entry rule |
| D13 | D0, D1 and D6 read with one resting limit on the whole account | his 500 $ |
| D14 | D11 with the led exit: minus leaves at the MACD break, plus is led to three weaker bars (`hs=1;zn=3;zf=6;zs=52;zg=21`) | read only as D14 − D11 (from PS-1464) |

Bar grids 0 and 500 ms are the reading; 250 and 750 are printed beside. Days: 1 Oct – 18 Dec 2026, LYN out, all seen. No other month is opened (В-358).

## 2. Gates before any number is read
- (a) `kd=0` with the stored settings = the stored fills of 4000, 4030, 4034 lot for lot.
- (b) It ran before this protocol was closed (`keep-distance-keys.md`): D9 finds 97.4 % of the scan's lots; D10 96.8 % (grid 0 97.8 %, grid 500 95.8 %, under the bar of 97 %). 144 of the 168 lots D10 misses stand on a rung whose earlier lot left by the 5 % stop: the engine arms a rung again only after a take or a signal. Rows without a percent stop have no such lot. The bar is changed after its result was known, so it is tested where nobody has looked: **grids 250 and 750, rungs spent by the stop set apart (count and $ printed), ≥ 97 % of the scan's lots for D9 and for D10 each** (the same count on 0 and 500: 99.7 and 99.5 %).
- (c) No lot of D0 … D8 ends by a stop; lots ended by the end of the tape are listed.
- (d) Exits through the vendor's real book: unknown books ≤ 5 %, they keep the model price and are counted.
(a), (c) or (d) failed = no reading. (b) failed = the control D9 / D10 is not quoted and the cause is named first; D0 … D8 have no twin in the scan and are read under (a), (c), (d).

## 3. Reading, written before the run
Unit: **one 500 $ order at a time** (first lot of a position, all coins on one 500 $ deposit, first come first served), real book, $ = the sum of the grids read / their number. Longs and shorts are two strategies: labels are given to each side, the sum is a reference line. Band: 3-day blocks, 4 000 draws; the widened band stands in the same line.
- **MAIN 1, D6 − D0:** the form that has a chance to be sent (D1 is over the venue's limit, see Messages; the choice was made by the messages, in the look D6 is the weaker one). On grids 0 and 500: 2.8 SE = 276 $ (longs 239, shorts 173); the look has +557 [362..750] (longs +140 [−33..304], shorts +417 [299..544]). The long side's difference is «not visible» in advance.
- **MAIN 2, D1 − D0:** the mechanism, ties to the scan. 2.8 SE = 357 $ (longs 243, shorts 295); the look has +746 [501..1 002] (longs +210 [39..374], shorts +537 [338..754]). Longs «not visible» in advance.
- **MAIN 3, level of D6.** 2.8 SE = 802 $ against +891 [334..1 445]; longs 597 against +723 [316..1 151], shorts 793 against +168 [−393..712]: the short side's level is «not visible» in advance. The level of D1 stands beside: 857 against +1 080 [481..1 681].
Above 0 → «the engine repeats the look»; across 0 → «not visible». The word «earns» is not used: the days are seen. The widened band = the sum ± 2.93 SE (sup-t over the scan's 456 cells). Holm over the three stands beside and decides nothing.
- D6 − D1 is printed with its paired band (the look: −189 [−336..−48]); «the same» is said only if the lower edge is above minus half of D1 − D0, otherwise «weaker» (band below 0) or «cannot be told apart». D8 − D0 as large as D1 − D0 → the effect is depth, not distance. D7 below half of D1 − D0 → the rule is a race.
- **Lots the scan could not see** (engine only): count, $, by size of position. Positions with 6 and more lots and their $: D1 against D0; more of them, or a larger loss → the rule feeds the avalanches. The label comes from the engine's own differences (D6 − D0, D1 − D0) and their bands. Beside each: the engine's difference minus the look's, block by block on the same days; its band below 0 → «weaker than the look: the lots the scan could not see», with both groups of lots in $. The +530 $ is withdrawn: it was the lower edge of the look's band over days, and the engine runs the same days. **The control is not blind:** the gate has printed D10 − D9 at the model price, +861 and +967 $ (the scan +903 and +879). Open in it is only the walk through the real book (the scan: +1 835 $ on these grids); it gets no bar and no label.
- **No stop must not become waiting in a loss (В-363).** For D0, D1 and D6, longs and shorts apart, printed before any dollar is quoted:
  1. the ten worst trades by name (coin, time, worst move, hold, $), the sum of the worst 1 %; МПУ at 50 / 25 / 10 / 5 / 1 % and the deepest; МПП beside it;
  2. trades beyond −3, −5, −8 %: count, $, how many ended in plus and with how much, how many came back above that line but stayed in minus;
  3. the way back = $ of the trades beyond −5 % minus what they make when each leaves at its first print beyond −5 % (the same trades in D10), as a share of D1 and of D1 − D0. Look: 16 %;
  4. hold and seconds in minus: mean, median, 95 %, longest, for trades in plus and in minus.
  Label (25 % and 50 % are ours: he is asked in the chat before the reading; until he answers the share is printed without a label): way back above 25 % of a side's result → its first sentence is «часть прибыли — пересидка: N %»; above half → the side is not proposed.
- **Risk and profit (В-368: «соответствующий риску профит должен быть»).** Mean win / mean loss of D0, D1, D6 by side, beside the share of wins. This run has the MACD exit only: a ratio below 1 → its first sentence says «планку 1 к 1 не проходит», whatever the dollars; the exits tied to the risk and the size from the risk (1 or 2 % of the deposit at the stop) are the next run (`t3/tk1125-risk-reward`), on the entries this run leaves standing. Known in advance from the look: D0 0.80 (longs 0.81, shorts 0.80) at 57 % of wins, D1 0.78 (longs 0.82, shorts 0.76) at 63 %. Both are expected to fail 1 to 1. The rule is an entry filter for `t3/tk1125-risk-reward`, not an answer to В-369, and is not offered to him as a strategy.
- **Messages:** peak of the account in 10 s and 60 s over all coins, placements, moves, pulls and puts, one limit a coin and side and the whole ladder, against 300 and 1 200. Known from the gate run (the 5 % row): the whole ladder of D1 502 / 453 in 10 s and 1 374 in a minute, over both limits; one limit a coin and side 279 / 304 in 10 s. The strategy's own cancels are not counted, so the peaks are lower bounds. A row over 300 or 1 200 → its sentence says «в таком виде биржа не примет», whatever its dollars; this holds for D6 too, whose messages nobody has measured. If D6 with one limit a coin and side is over as well, no row of this run can be sent, and that is the first sentence of the reading.
- **Deposit, D13.** `first-lots.tsv` tells at each first fill how many other coins had a limit resting. The worst case is read: every fill with another limit resting is struck out, in D0, D1 and D6 alike (in the gate run 7.5 / 7.9 % of the fills at `kd=0`, 8.1 / 12.0 % at `kd=1`). Bar: D1 − D0 in this reading, paired, its band above 0 → «stands on his 500 $»; across 0 → «not shown on his 500 $». The level of D1 stands beside. The +662 $ is withdrawn: it held D1 with one limit against a base whose resting limits were free.
- Also printed: D14 − D11, the same lots and the lots of one book only apart, positions of 6 and more lots first, its own 2.8 SE beside the label; seconds a led position stands in minus.
- Beside: months (his calendar, GMT+4), without the best 3 coins, without the best 10 trades, drawdown, days to a new high, the ladder as a whole. They decide nothing.
No verdict on the strategy follows from this run.

## 4. Trials
456 cells of the scan before it, thousands before on the same days; 14 engine cells here (D0 – D12, D14; D13 is read off). Three main questions, Holm printed beside, decides nothing.

## 5. Drop basis
| rule | whose | measured from | checked on his cases | cost |
|---|---|---|---|---|
| 1 % distance | ours | the rung's level | AKE 28.11 −379 → −327 $, POWER 12.12 −228 → −198 $: does not remove them | 2 299 of 4 881 lots, 834 of 2 076 positions |
| 200 ms | ours | the print before | — | 50 and 500 ms beside |
| 5 % stop | ours, **he refused it** | the average | — | control only |
| book older than 2 s keeps the model price | ours | the last message | — | 0.3 % |
| LYN out | his | — | — | — |
| one 500 $ order at a time, first come | his; «first come» is ours | the fill | — | about 12 of 1 242 trades |
| fills with another coin's limit resting (D13 only) | ours, the worst case | `first-lots.tsv` | — | 7.5 – 12 % of first fills |
| coin list and armed hours, floor 2.5 %, one price (`np=1`) | ours, the engine's | — | — | the same in every row |
| volume cap (`fc=100`) | ours | traded volume | fill-cap record | 2.2 % of the lots |
| a level crossed while the limit was pulled is not put back | the venue's (post-only) | the print | hand tape | 2 lots |

## 6. Speed
Engine: 48 cells took 62 s a grid; 14 cells × 4 grids ≈ 3 min. The book: from the store (`t3/tk1125-book-rust`), only hours not there are fetched. The reading is Rust (`book walk`, `book read`).

## 7. After it
D1 − D0 above 0 → the rule goes to the site as a book of its own when he asks for it, and D6 is built first for the live form. Next by the critic's development: the rule and the no-clock entry on one deposit; longs and shorts with their own X; the upper side beyond 3 %. «Not visible» → the split by lots the scan could not see, no new setting on these days.
