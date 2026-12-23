# TK-1125 verifier: `t3/tk1125-recheck-map` @ c22774917 (PS-1508, the map of 29 one-change cells)

RETURN for five sentences of the note, no code and no rerun. The cells change what the protocol names and nothing else, the reader is right in every row I counted. But two of the first lines hang on things the note does not say: the peak rule on the 500 $ cap of one neighbour, «the step carries» on prints after the blow.

Scope vs owner words: «перепроверить заново весь пул чем у нас есть по этой страте» - 29 rules by one change each, none missing from the protocol's table. «проверь еще с ебаным шагом цены монеты» - the words stand on the fine step; with the step of the day before the six words hold and the word of MAIN 3a does not (point 1). «таймер мне совсем не нравится» - two cells carry a hidden one (point 3).
Speed first: my count from the stored walk, 161 444 rows and 30 cells in under a minute on 2 cores; 18 429 windows counted from raw prints in 48 s on 4; no engine run, no build, no lock.

## 1. To repair (text only)
1. **MAIN 3a, «the step carries», does not survive the step that is known before the blow.** `price()` takes the step from the prints of the whole day of the blow, also those after it; the letter of PS-1508 allows it («the step of the day»).

   | step | base lots, R | book | 3a slope, 798.5 lots (100 000 draws) | word |
   |---|---|---|---|---|
   | of the day (the note) | 408, 214 R | 1 039 $, drawdown 42, 0.52 | -0.273 [-0.552..**-0.006**] | carries |
   | of the day before (the day's own on 1 October) | 413, 212 R | 1 000 $, 52, 0.54 | -0.267 [-0.545..**+0.008**] | not told apart |

   24 lots of 3 194 have another step. On the base's own lots the slope stays: -0.31 [-0.47..-0.19] (a label). To write at result 6 and in the task card: with the step of the day before the word is «not told apart»; MAIN 3b is read only if 3a carries, so its cost is to be weighed with this.
2. **The peak rule on the fine step rests on the 500 $ cap of P19.** «R = 5 $ in every cell» is not true there: 234 of its 408 lots a grid are cut at 500 $ and risk 4.10 - 5 $, median 4.45. The protocol allows the cap, so «2 of 4» stands by the letter. At a full 5 $ of risk P19 makes 190 R, not 178, and the peak of the stop is 32.7 [**-0.7**..71.9] in place of 38.8 [5.2..78.3]: then 1 of 4, the exit alone. The exit is firm: 22.6 [3.2..48.9], with the step of the day before 22.1 [2.7..48.3]. On every contract the bounce passes by a hair: 71 [0.7..145] on 200 000 draws. Say it in result 1: the owner hears this line first.
3. **P23 and P24 have a clock.** Without the MACD exit a lot can wait to the end of the stored tape (`how` 3): 11 and 43 lots a grid, held 36 minutes at the median and 44 at most; on the fine step 3 (+2 R) and 15 (**+18 of its 150 R**). Without those lots D is -62 [-125..-2] and -65 [-126..-14]: «carries» stays. The note names neither the number nor the clock.
4. **The head of the note** says «one 500 $ deposit, R = 5 $» for all of it. The deposit is in the books only. MAIN 1, the peaks, P01 - P06, the waits, 3a and the labels take every lot, as the protocol asks. My count of the six words under one deposit: the same (D -35 to -88 R for the four, +38 and +42 for P09 and P22, no band changes its side).
5. **«My error»: `--timeout-s` is no wall clock, and 1800 loses lots too** (section 3). The line reads as if 1800 were the full set.

## 2. What is clear
- **The 29 strings, compared by script as they ran, four grids:** every cell differs from 1700 by the named keys only, no key twice, every other column equal. The defaults they replace are the base's: `bw` 1 000 ms, `bq` 60 s, `bo` 0, `wf/ws/wg` 6/52/21; `ml=4` is in the base. In the lots: 1714, 1716, 1718 - 1725 and 1727 have the base's entries and prices one for one; least blow 3.0 / 3.97 / 6.0 / 8.0 %; the order 0.107 and 0.307 % beyond the extreme; 5 and 6 ms from the send to the arrival; the unfilled order lives 5.95 s in the base, 10.9 in P13, 3.1 in P26.
- **P20 and P21 change two keys, as the protocol names them:** `rsh=20` lifts the cap of the stop from 5 % too. It touches 12 and 38 fine lots a grid and -2 of -42, -10 of -94 R. No word hangs on it.
- **Reader against my own code from `walk.tsv`:** 87 of 87 rows of D, 60 of 60 rows of the books ($, drawdown, mean over SD, trades, worst) equal to the fourth digit; kept / lost / new of P01 - P06 equal in both sets; the wait table of the fine step equal; the four peaks equal. The eight tables on srv are the committed ones (md5).

  | cell, fine step | D, the note | D, mine (20 000 draws) | book |
  |---|---|---|---|
  | base | 408 lots, 214 R | 408, 213.8 | 1 039 $, 42.1 |
  | P20 | -42 [-68..-16] | -41.9 [-66.8..-16.0] | 865, 44 |
  | P22 | +45 [-3..94] | +44.5 [-3.6..94.3] | 1 248, 61 |
  | P24 | -64 [-128..-13] | -64.2 [-125.9..-13.0] | 705, 98 |
  | P26 | -0 [-11..12] | -0.3 [-11.7..11.8] | 1 041, 40 |
  | P23 | -61 [-125..-3] | -60.9 [-125.9..-0.3] | 727, 76 |
  | P09 | +38 [-16..133] | +38.4 [-16.4..127.2] | 1 227, 53 |

  P23 stands on its edge: 97.7 % of the draws are below 0.
- **Parts of a lot:** 106 and 149 lots of P23 and P24 leave in two rows; merged by size, capital held to the last part, a test beside it. The one 500 $ deposit is in every row of the books; no money table without it, as there was in the other branch.
- **The six words with the step of the day before:** P20 -41 [-66..-15], P21 -93 [-141..-51], P23 -62 [-129..-1], P24 -65 [-130..-11] carry; P09 +38 [-16..127], P22 +44 [-4..94] can go; all «only there». None changes. P05 is then no longer below the base by its band.
- **Holm:** the least p is 0.034 (P22), 0.0009 is asked. The list of the cells that weaken a rule was in the code before the walk existed (23:53 against 00:04 UTC).
- `recount.py` is a small second path with the glue line; no number of the tables comes from it.

## 3. The engine defect behind `--timeout-s`
`--timeout-s` is the stored tape kept after the end of a window, in seconds of event time, not a limit of the run. `retune/driver.rs:1475 - 1500` cuts the slice from 2 h before the window to its end + the tail + 60 s and skips the whole window when the slice has fewer than 1 000 prints (the same rule in `gridrun.rs:260`, `run.rs:1931`). So:
- a longer tail lets more thin windows in: 32 of 18 429 are skipped at 600 s, **27 at 1 800**, 21 at 3 600 (my count from raw prints);
- the 27 are GUAUSDT of 16 and 17 December, one AZTECUSDT and one AGLDUSDT. They hold 9 blows of 5 % and more, 4 of them would have filled within 15 s by my replay (without the wave's end). Three lie in windows that open at 3 600: these are the executor's three extra lots. **The run at 1 800 loses about 4 lots a grid of 1 322** (5 of the 4 % cell, 6 of the 3 % cell). The base's other GUAUSDT lots of those days make -2 R together, no lot beyond 1.8 R, so no word moves;
- it is a look ahead: whether a lot exists depends on how many prints come after the blow, up to half an hour later. A live robot has no such rule.

Not this branch's: the base must stay equal to the stored cell 1504. It needs its own card: count the prints before the window only, or drop the rule for cells that read no ladder (`ba=1`); every stored run then changes by its thin windows.

## 4. CI and merge
GC and Quality are a success on the full SHA (read by me). Master is 5db68fa40, with next-extreme inside: no conflict. Over it the merged tree adds only the files of all-coins and `book/recheck.rs`, its tests, and lines in `book/flight.rs`, `book/mod.rs`; `recheck.rs` takes from `book::read`, `book::tsv`, `wickentry::tape`, `retune::natr`, `wickwalk::num`, none of them changed since the branch was built. It compiles by my reading, not built.

Not checked: the labels but the wait, the coins that changed their step, 3c, the walk itself (its base equals the stored one by the note), P19's queue at the cap.

RETURN t3/tk1125-recheck-map c227749170485b6b113620085ea8a6400159fd82

**Re-check @ 28d5ca31933f9cd20c599b4fd5d0919a05afe64f: LAND.** My five sentences and the critic's eight texts are in; tables, reader and scripts are untouched since c22774917, both merges are only merges, GC and Quality success. Each new number is in `recheck-books.tsv` / `recheck-main1.tsv` (rows 2 - 4, 6, 7, 11, 13 of the table of 14; 98 of 1 239 $), in the critic's outputs (994 / 995 / 1 008, 746, +38.4 on one coin and block, -0.18, 17 - 53 %, 226 and 296) or in this record. Left, no contradiction in a result: the labels table still calls the 3 - 4 % blows «unopened», result 6 now says they were read as a mean by size; 296 $ is the SD of the mean of four grids, one book of every contract has about 325 (mean/SD 0.47); «the point rule» of 3b is explained in the critic's record only.
