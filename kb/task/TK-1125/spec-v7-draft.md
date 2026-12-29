> **Old page. The spec is now `spec-v10.md` (29.12.2026), built from the code.**

# TK-1125: the live spec, v7 (23.12.2026)

Edits of `docs/research/reviews/tk1125-critic-2026-12-23-spec-v7-recheck.md` § 2 are in.

What the engine really does today in cell 504 («Терпеливый» on «Список») and 1504 (the same on every contract). Written from the key string and the code (`blow.rs`, `riskexit.rs`), not from memory. It replaces v6: the ladder is out. Not a verdict: 1 Oct - 18 Dec 2026, days seen hundreds of times.

Owner words: «в общем настало время чекнуть спеку, перепроверить заново весь пул чем у нас есть по этой страте и за работу» · «ты куда то не туда свернул. опять взлом системы за счет риска» · «не забывай проверять себя в спеке на хуйню».

**The trade in four lines.** A coin moves 5 % within a second. The price comes back 2 %. One post-only limit stands at the extreme, against the move. It is filled only if the price goes there again and beyond; then either a stop a quarter of the blow away, or the MACD colour breaks and we leave.

| # | rule | value | whose | where the number comes from | state |
|---|---|---|---|---|---|
| 1 | coins «Список» | top 25 of the hour by the 3-h NATR, 1 M$ a day and more, a known wick in the last 24 h (72 h for the top 20), no LYN | his idea («топ 20 монет по волатильности за которыми следим»), 25 and the hours ours | measured on the old entry (1 % stop, 50 ms) | all contracts give more $ and less for each $ of drawdown; which rule of the list does it is not counted |
| 2 | blow | 5 % or more against the last print at or before 1 s ago | ours | seen days; no step at 5 % (+0.01 R) | map P01 - P06 |
| 3 | quiet | one blow a coin and side in 60 s, counted from the blow that opened the minute, order or no order | ours, a clock; he: «таймер мне совсем не нравится» | never counted in $ | **synthetic**, map P09, P10 |
| 4 | bounce | first print 2 % or more back from the running extreme; the last print of that millisecond must be 2 % back too | his: «можно на этой заходить когда откат пошел»; 2 % ours | 1 / 2 / 3 % not told apart on the old entry | map P07, P08 |
| 5 | send | at the end of the millisecond of that print, the extreme of the whole millisecond | ours | one tie of prints moved the result by up to 390 $ | keep: the only form that does not hang on the order of prints inside a millisecond |
| 6 | flight | 4 ms to the book, 4 ms to leave; they hold the feed, the decision and the order. Half of the R sits in lots filled within 4 ms of the arrival: at 2 / 4 / 8 ms a lot makes +0.40 / +0.22 / +0.17 R | his: «4мс даже длинная задержка для колокации» | В-372 | 2 and 8 ms beside |
| 7 | order | one limit exactly at the extreme, post-only: rejected if the price is already through, then sent again (106 lots). In 479 of 1 318 lots it rests at an extreme already passed while it flew | his: «500 одна лимитка»; «exactly at» ours | offsets not counted | map P11, P12 |
| 8 | fill | a print strictly beyond our price; the size not above the $ traded at our price or beyond in the second after the touch | fact | 96 % of the $ survives the cut to the $ beyond | keep |
| 9 | life of the order | taken away when MACD 6/52/21 breaks | ours, a second MACD beside the exit's | against a clock not told apart | **synthetic**, map P13 |
| 10 | stop | a quarter of the blow (from the price 1 s before to the extreme), never under 0.3 % or over 5 % of the price, awake at once; median 1.5 % | his notion («за импульсный хай от которого лимитки»), a quarter ours | chosen among 0.15 and 0.25 on these days | map P19 - P22 |
| 11 | exit | MACD 12/104/42 on 0.25-s bars: leaves at the first weaker bar after the histogram has crossed zero into our favour; until that cross only the stop works, and an entry already in our colour waits for a new cross | his rule («выход должжен был быть как только тренд зеленых прервется»), periods ours; his own are 2/39/15 | chosen on the old ladder | map P14 - P18 |
| 12 | size | 5 $ at the stop (1 % of 500 $), at most 500 $, one deposit, first come first served. 5 $ is the plan: a stop costs 5.09 $ on average, 17 % of stops cost more than 7.5 $, the worst 31.5 $ | his | В-364, В-368 | keep; $ are always read beside the drawdown |
| 13 | price of the exit | our side's print 4 ms later: 1 354 $. The worst of the three readings for each lot: 830 $ [258..1 460], drawdown 209; a floor, not the expected value | fact | В-368 checks | keep |
| 14 | fees | maker 0.014 %, taker 0.035 % | his (В-269) | at 0.02 / 0.05 % the book makes 1 286 instead of 1 354 $ | keep |
| 15 | four bar grids | one sample, sum / 4 | a measurement | | keep, never pick one |

**Dead keys, written in the string and doing nothing for this entry:** `120:2.5:a0.275@2`, `2880:0`, `kg cl nw sf taux`, `rg`, `ls lk ln`, `rn`, `dmax`. They leave the string in the next cell file; the gate is a byte-equal `fills.tsv`.

**The exchange's bound of a market order.** Binance fills a market order only within a bound of the mark price (15 % on most contracts, 3 - 40 % on the rest). Measured from the price before the blow 78 of 1 318 lots a grid stand past it; with the mark price of the exit's minute 23 stops do. In all 23 the market itself traded past the bound, so the mark had moved. The rule: on a stop answered with an unfilled rest the robot sends the rest again at once, until it is flat, and counts it in the log. No lot is refused for the bound: that filter would drop 58 - 78 lots that make money.

**The price step, the newest finding (critics' count, border found on these days, a candidate).** Contracts with a step under 0.01 % of the price: 1 040 $, 402 trades, won 57 %, win / loss 1.56, drawdown 42 $; every contract 1 354 and 156; the list 608 and 50. At 2 / 4 / 8 ms the fine step makes 1 535 / 1 040 / 596 $ with drawdowns of 39 / 42 / 47. The step may only name a kind of coin: inside one coin the slope is not seen.

**The race.** 386 of 1 318 lots are filled within 4 ms of the arrival and carry half of the R; the lots filled later than 1 s make nothing (378 lots, -0.05 R).

**What the spec does not know, said openly.** No day after 18 December was read (В-358). No live order has ever been sent: the 4 ms, the post-only reject in a fast millisecond and the place in the queue are model. Every number of rules 2, 4, 9, 10, 11 was chosen on the same 79 days.
