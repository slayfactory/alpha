# TK-1125: the live spec, v7, DRAFT (23.12.2026)

What the engine really does today in cell 504 («Терпеливый» on «Список») and 1504 (the same on every contract). Written from the key string and the code (`blow.rs`, `riskexit.rs`), not from memory. It replaces v6: the ladder is out. Not a verdict: 1 Oct - 18 Dec 2026, days seen hundreds of times.

Owner words: «в общем настало время чекнуть спеку, перепроверить заново весь пул чем у нас есть по этой страте и за работу» · «ты куда то не туда свернул. опять взлом системы за счет риска» · «не забывай проверять себя в спеке на хуйню».

**The trade in four lines.** A coin moves 5 % within a second. The price comes back 2 %. One post-only limit stands at the extreme, against the move. It is filled only if the price goes there again and beyond; then either a stop a quarter of the blow away, or the MACD colour breaks and we leave.

| # | rule | value | whose | where the number comes from | state |
|---|---|---|---|---|---|
| 1 | coins «Список» | top 25 of the hour by the 3-h NATR, 1 M$ a day and more, a known wick in the last 24 h (72 h for the top 20), no LYN | his idea («топ 20 монет по волатильности за которыми следим»), 25 and the hours ours | measured on the old entry (1 % stop, 50 ms) | all contracts give more $ and less for each $ of drawdown; which rule of the list does it is not counted |
| 2 | blow | 5 % or more against the last print at or before 1 s ago | ours | seen days; no step at 5 % (+0.01 R) | map P01 - P06 |
| 3 | quiet | one blow a coin and side in 60 s, counted from the last blow | ours, a clock; he: «таймер мне совсем не нравится» | never counted in $ | **synthetic**, map P09, P10 |
| 4 | bounce | first print 2 % or more back from the running extreme | his: «можно на этой заходить когда откат пошел»; 2 % ours | 1 / 2 / 3 % not told apart on the old entry | map P07, P08 |
| 5 | send | at the end of the millisecond of that print, the extreme of the whole millisecond | ours | one tie of prints moved the result by up to 390 $ | keep: the only form that does not hang on the order of prints inside a millisecond |
| 6 | flight | 4 ms to the book, 4 ms to leave | his: «4мс даже длинная задержка для колокации» | В-372 | 2 and 8 ms beside |
| 7 | order | one limit exactly at the extreme, post-only: rejected if the price is already through | his: «500 одна лимитка»; «exactly at» ours | offsets not counted | map P11, P12 |
| 8 | fill | a print strictly beyond our price, our size not above what traded beyond | fact | 96 % of the $ survives the cut to the $ beyond | keep |
| 9 | life of the order | taken away when MACD 6/52/21 breaks | ours, a second MACD beside the exit's | against a clock not told apart | **synthetic**, map P13 |
| 10 | stop | a quarter of the blow (from the price 1 s before to the extreme), awake at once; median 1.5 % of the price | his notion («за импульсный хай от которого лимитки»), a quarter ours | chosen among 0.15 and 0.25 on these days | map P19 - P22 |
| 11 | exit | the colour of MACD 12/104/42 on 0.25-s bars breaks, in plus and in minus alike | his rule («выход должжен был быть как только тренд зеленых прервется»), periods ours; his own are 2/39/15 | chosen on the old ladder | map P14 - P18 |
| 12 | size | 5 $ at the stop (1 % of 500 $), at most 500 $, one deposit, first come first served | his | В-364, В-368 | keep; $ are always read beside the drawdown |
| 13 | price of the exit | what the book offers our side 4 ms later; the worst of three readings beside | fact | В-368 checks | keep |
| 14 | four bar grids | one sample, sum / 4 | a measurement | | keep, never pick one |

**Dead keys, written in the string and doing nothing for this entry:** `120:2.5:a0.275@2`, `2880:0`, `kg cl nw sf taux`, `rg`, `ls lk ln`, `rn`, `dmax`. They leave the string in the next cell file; the gate is a byte-equal `fills.tsv`.

**Found while writing it (mine, 23.12, not checked by a critic).** Binance fills a market order only within a bound of the mark price (`marketTakeBound`, `PERCENT_PRICE`: 15 % on 502 of 916 contracts, 3 - 40 % on the rest). In 78 of 1 318 lots a grid (21 of 368 on the list) the stop lies farther from the price before the blow than that bound; these lots make +97 $ of +1 475 (every lot taken), 33 of them lose. In such a lot the stop may stay unfilled exactly when it is needed. The mark price moves with the blow, so this is the upper count. The spec had no word on it. Rule to test: no order when the stop would lie past the bound.

**What the spec does not know, said openly.** No day after 18 December was read (В-358). No live order has ever been sent: the 4 ms, the post-only reject in a fast millisecond and the place in the queue are model. Every number of rules 2, 4, 9, 10, 11 was chosen on the same 79 days.
