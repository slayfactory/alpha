### The re-check of the whole pool: one change at a time around the live entry (before the run; TK-1125)

**Owner words.** «в общем настало время чекнуть спеку, перепроверить заново весь пул чем у нас есть по этой страте и за работу» · «ты куда то не туда свернул. опять взлом системы за счет риска» · «проверь еще с ебаным шагом цены монеты» · «таймер мне совсем не нравится» · «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже».

**Thesis.** The entry pays because a hole in the book closes: we stand at its bottom and leave when the return breaks. If that is the source, the money stands on a plateau around each of our numbers, it is larger where the levels are thin (a fine price step), and it sits in the second hit of the same burst.

**Critic.** `docs/research/reviews/tk1125-critic-2026-12-23-spec-v7-recheck.md`: FIX, 15 texts, all in. The base's sums are known (1504: 1 354 $, 292 R a grid; by step, by wait, 2 and 8 ms, 4 %); no cell P01, P03, P05 - P29 was run on this entry.

**Base.** Cell 1504 (every contract), key string as in `spec-v7-draft.md`. One run on every contract; the step of the day stands beside each lot. The words of MAIN 1 stand on the lots of the fine step, under 0.01 % of the price; every contract and the rest have D with bands and no word of their own. A word of the fine step gets «only there» if the rest does not show the same sign by its band, and is withdrawn if the rest shows the other sign by its band. The border of 0.01 % was chosen after a look: a row of the drop basis, a label until the honest look. The fine step is a choice of risk and not yet a result: mean over SD of a day 0.53 against 0.47 of every contract, difference +0.05 [-0.15..0.24]. 5 $ at the stop, at most 500 $, 4 ms in and out, four grids = one sample, 1 Oct - 18 Dec 2026, LYNUSDT out, seen days.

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

**MAIN 1, a word for each rule.** D = sum of R of the cell less the base, 3-day blocks, 4 000 draws. 2.8 SE of D is printed first, in R and as a share of the base's sum (on the fine step 2 ms / 8 ms see from 58 / 41 % of their base).
- «Carries»: the cell that takes the rule out or weakens it is below zero by its band.
- «Can go»: the lower edge of its D is above -10 % of the base's sum.
- Everything else: «not told apart (sees from X R)»; the rule stays, marked unproven, nothing is replaced.
- «Candidate»: D above zero by its band after Holm, the same sign in October and in November - December, above zero without the best coin.
- Two replacements are decided now by the owner's words, not by the map: one MACD for the order and the exit (P13), and no clock of the quiet as soon as a form without a clock exists; each is refused only if its cell is below the base by its band.

**A peak or a plateau.** Peak = the base less the mean of its two neighbours (`be` 4 and 6, `bb` 1 and 3, `rs` 0.15 and 0.35, periods 8/70/28 and 18/156/63), with its band. Above zero by the band in two of the four = the live number is a fit, and the owner hears that first.

**MAIN 3, the price step («проверь еще с ебаным шагом цены монеты»), first whether, then why.** x = log10 of the step of the day over our price, v = log10 of the $ of the day before. Lots: blows of 3 - 4 % of P01 with no lot of 1504 or 1604 of the same coin and side within 60 s (nobody has opened them). 3-day blocks, 2.8 SE first.
- **3a, whether.** The slope of R on x beside v. «The step carries»: below zero by its band; else «not told apart (sees from X)».
- **3b, why: a sparse book.** S = log10 of the $ standing within 2 % of the best price on the side the blow eats, in the last book at least 1 s before the print of the blow, less v. Three things must hold: S rises with x beside v; R falls with S beside x and v; with S put in, the slope of x loses at least half. Refuted if S does not rise with x by its band, or the upper edge of the share lost is under a half. Else «not told apart». Read only if 3a carries; more than 15 % of books unknown = not read. A second step with its own cost line before it starts.
- **3c, the other reasons,** the same regression: log10 of the age of the listing and of the price beside x and v. If the slope of x loses half to one of them, that one is the reason and the sparse book is not.
- Labels: the slope inside one coin (sees from 0.34 R); R before and after on the 55 coins whose step changed; three classes of step; the same on 1504. No lot is dropped.

**Labels on the lots of the base, without words.** A rise / a fall after a bounce or in one run (H-500: its lots are the seen ones, the test is new days); the largest return before the fill as a share of the blow, by quarters (H-502, the form without a clock); list / outside; day volume; first three minutes of a quarter hour; the extreme beyond the high / low of 24 h and of 7 days; spot market yes / no.

**Drop basis.** Conditions that drop lots and were never checked as detectors: the list, 5 %, the minute, the 2 % bounce, the post-only reject, the life of the order, LYNUSDT, the word «Can go», the step of 0.01 %; P01 - P13, P22, P26 are their check.
**Gate.** The base equals cell 1504 of `/data/tk1125/all-coins/run` in every column of `fills.tsv`; without the dead keys (`rg`, `ls lk ln`, `rn`, `dmax`, `kg cl nw sf taux`) in every column but `centre`; `np=1` stays.
**Cost.** The engine about 4 min a grid, 16 in all; the walk 40 - 60 min (model from 452 s for 7 552 exit moments). 19 GB free, the run stops under 15.
**After the map.** At most three changes and the base go to the closed days, once, if the owner opens them (В-358). The honest look is planned at half of the stored rate (6.5 $ a day): 108 days for a chance of 80 %, or February - July 2026, 181 days (В-348), 98 %. One look, the rule and the word written before, nothing read on the way.
