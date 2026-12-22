### The re-check of the whole pool: one change at a time around the live entry (before the run; TK-1125)

**Owner words.** «в общем настало время чекнуть спеку, перепроверить заново весь пул чем у нас есть по этой страте и за работу» · «ты куда то не туда свернул. опять взлом системы за счет риска» · «проверь еще с ебаным шагом цены монеты» · «таймер мне совсем не нравится» · «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже».

**Thesis.** The entry pays because a hole in the book closes: we stand at its bottom and leave when the return breaks. If that is the source, the money stands on a plateau around each of our numbers, it is larger where the levels are thin (a fine price step), and it sits in the second hit of the same burst.

**Critic.** `docs/research/reviews/tk1125-critic-2026-12-23-spec-v7-recheck.md`: FIX, 13 texts, all in. The base's sums are known (1504: 1 354 $, 292 R a grid; by step, by wait, 2 and 8 ms, 4 %); no cell P01, P03, P05 - P29 was run on this entry.

**Base.** Cell 1504 (every contract), key string as in `spec-v7-draft.md`. Two books are read of every cell: every contract (the power) and the fine step, under 0.01 % of the price by the step of the day (the money for the risk; its border was found on these days). 5 $ at the stop, at most 500 $, 4 ms in and out, four grids = one sample, 1 Oct - 18 Dec 2026, LYNUSDT out, seen days.

**Changes, one a cell, 29 cells.**

| ids | rule | values (base) |
|---|---|---|
| P01 - P04 | blow `be` | 3, 4, 6, 8 % (5) |
| P05, P06 | its window `bw` | 300, 3 000 ms (1 000) |
| P07, P08 | bounce `bb` | 1, 3 % (2) |
| P09, P10 | quiet `bq` | 15, 300 s (60). P09: lots that open while one of the same coin and side is open are counted, the cell is read with and without them. It says whether the minute matters, not that the clock is gone |
| P11, P12 | place of the order `bo` | 0.1, 0.3 % beyond the extreme (0) |
| P13 | life of the order `wf/ws/wg` | 12/104/42, one MACD for both (6/52/21) |
| P14 - P18 | exit periods | 2/39/15 (his), 6/52/21, 8/70/28, 18/156/63, 24/208/84 (12/104/42) |
| P19 - P21 | stop, share of the blow `rs` | 0.15; 0.35 and 0.5 with `rsh=20` (0.25) |
| P22 | stop | `ihs=1;sr=a;sg=0` in place of `rs=0.25` |
| P23, P24 | `rx=t` | without the colour: stop or target of 2 / 3 risks only. This takes the MACD exit out |
| P25 | `rx=r;rt=1` | after +1 risk the stop goes to the entry, the next break leaves |
| P26 | life of the order | 3/26/10, shorter than 6/52/21 (found by the critic on these days) |
| P27 | `rx=s;rw=1:0;rn3=3` | led, three weaker bars in minus leave |
| P28, P29 | the entry later | `bf=5;ml=4`, `bf=6;ml=4` |

Targets and moved stops (P23 - P25, P27) are live 50 ms after their print, not 4: a loss there is not a word against the form. Not run: two MACD settings (H-465), the engine refuses them with a real stop.

**Read for each cell.** Every lot taken: lots, mean R, sum R, share won, win / loss, MFE and MAE in R, sides, months. For P01 - P06 three rows: lots kept, lost, new, each with its R. One 500 $ deposit, both books: $, drawdown, mean over the SD of the daily $ (79 days, days without a trade counted), Sharpe, worst trade. Two books are compared at an equal SD of the daily $ with a paired band; the drawdown is printed, no word stands on it. Price: our own side; the worst of the three lot by lot beside. By the wait from the arrival to the fill: 1 / 2 / 3 / 4 / 5 - 20 / 21 - 1 000 ms / later, and the R of the lots filled later than 20 ms. R in every cell = 5 $: a wider stop is a smaller lot, not a bigger risk.

**MAIN 1, a word for each rule.** D = sum of R of the cell less the base, 3-day blocks, 4 000 draws. 2.8 SE of D is printed first, in R and as a share of the base's sum (the stored cells say 102 - 275 R of 292).
- «Carries»: the cell that takes the rule out or weakens it is below zero by its band.
- «Can go»: the lower edge of its D is above -29 R (10 % of the base).
- Everything else: «not told apart (sees from X R)»; the rule stays, marked unproven, nothing is replaced.
- «Candidate»: D above zero by its band after Holm, the same sign in October and in November - December, above zero without the best coin.
- Two replacements are decided now by the owner's words, not by the map: one MACD for the order and the exit (P13), and no clock of the quiet as soon as a form without a clock exists; each is refused only if its cell is below the base by its band.

**A peak or a plateau.** Peak = the base less the mean of its two neighbours (`be` 4 and 6, `bb` 1 and 3, `rs` 0.15 and 0.35, periods 8/70/28 and 18/156/63), with its band. Above zero by the band in two of the four = the live number is a fit, and the owner hears that first.

**MAIN 3, the price step.** x = log10 of the step of the day over our price. Lots: blows of 3 - 4 % of P01 with no lot of 1504 or 1604 of the same coin and side within 60 s (nobody has opened them). One number: the slope of R on x beside log10 of the volume of the day before, 3-day blocks, 2.8 SE first. «The step carries»: below zero by its band; else «not told apart (sees from X)». Beside, no words: under 0.01 / 0.01 - 0.05 / 0.05 % and more; the slope inside one coin; the same on 1504. No lot is dropped.

**Labels on the lots of the base, without words.** A rise / a fall after a bounce or in one run (H-500: its lots are the seen ones, the test is new days); the largest return before the fill as a share of the blow, by quarters (H-502, the form without a clock); list / outside; day volume; first three minutes of a quarter hour; the extreme beyond the high / low of 24 h and of 7 days; spot market yes / no.

**Drop basis.** Conditions that drop lots and were never checked as detectors: the list, 5 %, the minute, the 2 % bounce, the post-only reject, the life of the order, LYNUSDT, the word «Can go»; P01 - P13, P22, P26 are their check.
**Gate.** The base equals cell 1504 of `/data/tk1125/all-coins/run` in every column of `fills.tsv`; without the dead keys (`rg`, `ls lk ln`, `rn`, `dmax`, `kg cl nw sf taux`) in every column but `centre`; `np=1` stays.
**Cost.** The engine about 4 min a grid, 16 in all; the walk 40 - 60 min (model from 452 s for 7 552 exit moments). 19 GB free, the run stops under 15.
**After the map.** At most three changes and the base go to the closed days, once, if the owner opens them (В-358).
