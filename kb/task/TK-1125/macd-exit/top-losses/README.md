# TK-1125: why the largest losses exist (22.12.2026, descriptive, no critic record yet)

Owner words: «мне нужен глубокий разбор топа убытков. почему они существуют. можно ли их снизить и за счет чего?» · «зацепиться за фитили и какие нибудь реакции внутри этих фитилей» · «покрутить дневной объём и объём за час» · «обе части отчасти артефакты стратегии» · «возможно кстати причина в наивности выставления лимиток, в наивной сетке и в целом в том как она сделана, как наивный DCA».

Material: the stored fills of the MACD rule P book (6/52/21, 0.25 s, phase 0, Oct 1 - Dec 18 2026, LYN out), 2 048 positions, 4 767 lots of 500 $. Seen data; every rule below was tried after looking (about 50 settings), exits are the stored ones (a rule that removes lots does not re-run the engine, so re-entries and stops are not re-derived). Features: `tools/p42/tk1125/top_loss_feats.py` -> srv `/data/tk1125/top-loss/{pos,lots}.csv`. Grouping key = job, coin, pos, side; the earlier count without `job` (1 830 groups) mixed months and is replaced.

## Counts
- Book +2 140 $ = +13 642 / -11 502. Worst 10 / 20 / 50 / 100 = -2 642 / -3 912 / -5 905 / -7 668; best = +756 / +1 367 / +2 680 / +4 278.
- By lots in the position: 1 lot +1 821 (670 positions), 2 lots +3 183 (641), 3 lots +873 (367), 4-5 lots +265 (302), 6+ lots **-4 001 (68)**. The count of lots is known only after the fact: this is not a filter.
- The multiplier: the worst 100 with one lot each (average price) = -1 550 instead of -7 668; the best 100 = +1 407 instead of +4 278.
- By rung: rung 0 -9 $ (+0.6 bps a lot), rungs 1-4 +549 / +556 / +544 / +186 (+10 ... +23 bps), rung 5 +22. The deeper lots are better on average; the tail is their simultaneous fill.
- Ladder fill: of 1 378 positions with 2+ lots 1 039 fill within 0.1 s (+3 076); 238 within 0.1-1 s (-498); 101 longer than 1 s (-2 258). But the LATE LOTS themselves do not lose (+13 ... +25 bps up to 1 s): cancelling the rest after 100 / 500 / 1 000 ms changes the net by -253 / -40 / +91 $.

## Rules known at the time (change against the book)
| rule | net | loss | worst 50 | note |
|---|---|---|---|---|
| book | +2 140 | -11 502 | -5 905 | |
| at most 5 lots | +2 470 | -10 962 | -5 260 | + in all three months (+48 / +150 / +131); without the best day +121; day bootstrap 5-95 % -66 ... +779 |
| at most 4 lots | +2 370 | -10 580 | -4 758 | without the best day -58 |
| at most 3 lots | +1 861 | -9 750 | -3 963 | |
| day volume >= 20 M$ | +2 486 | -10 199 | -5 534 | October only (+392 / +37 / -83) |
| day volume >= 82 M$ | +2 140 | -7 420 | -4 811 | the same net on 38 % fewer lots; by month +287 / +285 / -572 |
| hour volume >= 2.4 M$ | +2 361 | -9 500 | -5 513 | +324 / +177 / -280 |
| close at 0.5 s if > 100 bps worse than average | +2 236 | -11 199 | -5 184 | the best of 16 settings, 11 of the others lose 89-1 010 and 4 lose 1 386-1 799 |

## The reaction in the wick
- It separates the tails: bounce from the extreme within 0.25 s = 164 bps (median) for the best 100, 60 for the worst 100, 57 for all; at 1 s 213 / 59 / 65.
- As an entry it does not pay: waiting for a comeback of 10 / 20 / 30 / 50 % of the wick, +100 ms, taker both ways: -3 396 / -1 984 / -1 446 / -656 $ on the same lots (stored exits); -2 ... +0.3 bps a lot. The comeback is over in about 0.1 s (median), so the profit is the resting limit at the bottom.
- As a cut it pays on the worst 100 (+1 970 at 0.5 s with x = 0) and costs more elsewhere (total -1 772).

## Artefact of fills?
- Volume that traded at or through the level within 100 ms of the fill was > 10 x the lot for 3 518 of 4 767 lots, and for 6 638 of the 7 668 $ of the worst 100 and 3 792 of the 4 278 $ of the best 100. The tape could have filled both tails. Not checked: the place in the queue, the order's own arrival in a burst.
- Exit: the average price of the second after the exit costs about 504 $ on the whole book (142 on the worst 100, 147 on the best 100).

## Reading (coordinator's reasoning, not a verdict)
The size of both tails is made by the ladder: rungs are laid without regard to how far this coin's wick can go, and a burst fills all of them in milliseconds, so the position is largest exactly when the wick continues. A reaction cannot be awaited between rungs when they fill in one burst; what can be set is made before it: the number of rungs, their spacing against the coin's own wick length, the money per rung (equal risk for the whole ladder, not 500 $ per rung). Next: a registered run of ladder shapes with equal money per ladder.
