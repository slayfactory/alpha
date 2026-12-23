# TK-1125 verifier: `t3/tk1125-calm-before` @ 4281c2784ca6ec79afda3417946d99e0f821d72b (PS-1509, H-504)

RETURN t3/tk1125-calm-before 4281c2784ca6ec79afda3417946d99e0f821d72b

The word stands, also with the step of the day before. Returned for the money table: it is headed «one 500 $ deposit», but the code never applies the limit. With the limit the mark does not make more at an equal drawdown (1 197 against 1 215 $), the note shows 1 398 against 1 162. And for one sentence the protocol forbids («firm on rises only»).

Scope vs owner words: «проверь еще с ебаным шагом цены монеты» - the object is the fine step, as asked. «то есть глобально нам надо отделить / падение / рост с обычным импульсным подходом / рост со зверским импульсным подходом типа как на power» - the rows by side stand beside MAIN without a word, as the protocol says; line 77 of the note gives a word all the same (§ 4).
Speed first: the marks of 4 062 blows from raw prints in 28 s on 3 threads (own decoder, built in 48 s), the money from stored lots in 15 - 30 s a pass on one core; no engine run, no lock. Scratch `/data/tk1125/ver-calm/` (340 KB).

Object: what stands on top of `t3/tk1125-meta` (302d9586c; the branch forks from it at a542a6ddc). The branch also carries `t3/tk1125-records-2` (8bfa6bc92), which is not in master: about twenty records, the card's items 10 - 18 and three drafts land with it. I did not review them; item 15 of the card («the critic's eight edits are under repair») is out of date.

## 1. Code: as the protocol says, but for the deposit
- **No print after the blow began by the mark's own rule.** `ref` is the last print at or before the 5 % print less one second; the ten minutes end on it. Counted again from raw prints with my own decoder: all 4 062 blows of the three cells equal, six without ten minutes in both; the window ending 10 s earlier equal too. At the blow print the price stands 5 % or more from `ref` in every blow.
- A slow blow does count its own start, as the protocol warns: in 15 of 411 fine blows the price had already gone 1 % its way in the second before `ref`, in 5 of them 2 %.
- Border 14.6, frozen. Shuffle: whole blows with their lots over the four grids, inside month x size (under 7 %, 7 % and more), 4 000, seed 1509. Blocks of three days from 1 October, coins beside. R = net $ over 5. The gate was written before the money (00:41 against 00:43 UTC), the protocol 37 minutes earlier.
- **The deposit is missing.** `calm/read.rs`, `row` and `path_of`: a blow's $ are its lots over four, summed in the order of the sends. No `grant`, no 500 $: up to 748 $ are held at once. The protocol asks for «one 500 $ deposit».

## 2. Numbers, own count
| | mine | the note |
|---|---|---|
| fine blows / lots / coins / no copy | 413 / 1 632 / 54 / 300 | same |
| MAIN | +0.4264 (0.6558 less 0.2294), 1 102 / 522 lots | same |
| p, three seeds of 12 000 | 0.0067, 0.0057, 0.0062 | 0.0057 |
| no copy | +0.4938, p 0.014 | +0.49, p 0.016 |
| rises / falls | +0.67 / +0.25 | same |
| without AGTUSDT | +0.36 [-0.04..0.78], p 0.024 | same |
| 2 ms / 8 ms | +0.29, p 0.046 / +0.23, p 0.077 | +0.29, 0.050 / +0.23, 0.077 |
| rises over / under the border | -38 $ on 69 / +509 on 185 | same |

The money rows come out the same when I leave the limit out as the reader does (1 053 / 903 / 150 $, 45 / 32 / 75). With it (lots granted by the time of the fill as in `book flight`, mean of four grids):

| cell 1504, fine step | trades | $ | drawdown | **$ at a drawdown of 50** | profit factor | in the note: $, drawdown, at 50 |
|---|---|---|---|---|---|---|
| all | 400 | 1 023 | 42 | **1 215** | 2.07 | 1 053, 45, 1 162 |
| under the border | 273 | 880 | 37 | **1 197** | 2.62 | 903, 32, 1 398 |
| over the border | 130 | 150 | 75 | 100 | 1.36 | same |

- The limit refuses 23 lots in four grids, +30 $ a grid. So «takes the drawdown from 45 to 32 $» is 42 to 37, and the gain at an equal drawdown is gone in the path we have. With whole days drawn again (4 000) the books under the border have more profit a $ of drawdown in 80 %: a lean, not shown. What is better by every count is the trade: profit factor 2.62 against 2.07, R 0.66 against 0.23.
- 2 ms: 1 517 / 1 191 / 339 $, drawdown 39 / 29 / 64, at 50 1 953 / 2 080 / 263. 8 ms: 581 / 473 / 118 $, 47 / 40 / 62, 620 / 588 / 95.
- This matters because it is the owner's own measure of today, profit against risk.

## 3. The step of the day before the blow (1 October by the day's own step)
| | step of the day | step of the day before |
|---|---|---|
| blows under / over | 279 / 132 | 283 / 133 |
| **MAIN** | +0.426, p 0.006 | **+0.423 [0.08..0.80], p 0.006 - 0.008** |
| **no copy** | +0.494, p 0.014 | **+0.472 [0.03..1.00], p 0.022** |
| rises / falls | +0.67 / +0.25 | +0.68 / +0.21 |
| 2 ms / 8 ms | +0.29 / +0.23 | +0.30, p 0.042 / +0.24, p 0.062 |
| with the limit: all, under, over $ | 1 023 / 880 / 150 | 984 / 875 / 117 |
| drawdown | 42 / 37 / 75 | 52 / 37 / 75 |
| $ at a drawdown of 50 | 1 215 / 1 197 / 100 | 939 / 1 189 / 78 |
| rises over the border | -38 $ | -44 $ on 70 blows |

**The word holds.** With 1 October left out: +0.404, p 0.012; no copy +0.460, p 0.027. Here the books under the border are better at an equal drawdown (1 189 against 939), by the day's step they are not: the comparison turns on a few lots of AGTUSDT and QUSDT and carries no sentence.

## 4. The word and the text
- By the letter: p under 0.05 and the part that is no copy above zero, so «Carries over to the live order, on seen days» is right, and «Кандидат» is rightly not given.
- **The two shares must stand in the same sentence.** In the note they are in the next one; in the card (item 18) and in H-504's «next step» the word stands without them.
- **«The effect is firm on rises only» (line 77) is a word by side; the protocol gives none.** It does not hold either: rises less falls is +0.42 R [-0.54..1.20], one standard error; on rises at 2 ms the band is -0.28..1.20. And in the pool it was the other way round: firm on falls (+1.91 $ [0.85..2.82]), not on rises (+0.98 [-0.23..2.08]), by the critic's record in this branch. Two samples of the same days that disagree on the side say: the side is noise so far.
- The rest keeps to the protocol: borders after the word without a word, neighbour delays named as the caveat, the reason called untested, the mark not in the engine.

## 5. To repair
1. `calm/read.rs`: the 500 $ limit in the money rows (`grant`, as the other books), tables made again; lines 54 - 63 of the note with the new figures, and the sentence on the drawdown.
2. Line 77: out, or «by side nothing can be said; the pool leaned to falls, the live order leans to rises».
3. The two shares into the sentence of the word: note, card item 18, H-504.
4. One line: with the step of the day before +0.42 R, p 0.006 - 0.008, no copy +0.47: the word holds.
5. Card item 15 is out of date.

## 6. CI
GC (ubuntu, windows, one worker) and Quality (strict lints, lint budget, coverage, the rest): success on exactly 4281c2784, runs 51211295589 and 51211295419. A trial merge with master, with the heads of meta and of all-coins has no conflict.

## Not checked
`t3/tk1125-meta` and the records of `t3/tk1125-records-2`; the critic's shares (42 - 46 %, 8 - 11 %); the coarse step's money; MAE, MFE, Sharpe and weeks of `calm-tables.tsv`; days after 18 December.
