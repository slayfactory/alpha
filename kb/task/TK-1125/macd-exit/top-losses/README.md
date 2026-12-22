# TK-1125: why the largest losses exist (22.12.2026, descriptive; critic FIX, F1-F8 applied: `docs/research/reviews/tk1125-critic-2026-12-22-top-losses.md`)

Owner words: «мне нужен глубокий разбор топа убытков. почему они существуют. можно ли их снизить и за счет чего?» · «зацепиться за фитили и какие нибудь реакции внутри этих фитилей» · «покрутить дневной объём и объём за час» · «обе части отчасти артефакты стратегии» · «возможно кстати причина в наивности выставления лимиток, в наивной сетке и в целом в том как она сделана, как наивный DCA».

Material: the stored fills of the MACD rule P book (6/52/21, 0.25 s, phase 0, Oct 1 - Dec 18 2026, LYN out), 2 048 positions, 4 767 lots of 500 $. Seen data; every rule below was tried after looking (about 50 settings), exits are the stored ones (a rule that removes lots does not re-run the engine, so re-entries and stops are not re-derived). Features: `tools/p42/tk1125/top_loss_feats.py` (git tag `archive/tk1125-python-scans-20261222`, В-339) -> srv `/data/tk1125/top-loss/{pos,lots}.csv`. Grouping key = job, coin, pos, side; the earlier count without `job` (1 830 groups) mixed months and is replaced.

## Counts
- Book +2 140 $ = +13 642 / -11 502. Worst 10 / 20 / 50 / 100 = -2 642 / -3 912 / -5 905 / -7 668; best = +756 / +1 367 / +2 680 / +4 278.
- By lots in the position: 1 lot +1 821 (670 positions), 2 lots +3 183 (641), 3 lots +873 (367), 4-5 lots +265 (302), 6+ lots **-4 001 (68)**. The count of lots is known only after the fact: this is not a filter.
- Lot counts shuffled between positions (critic, 2 000 draws): worst 100 -4 338 $ against the actual -7 668, best 100 +4 889 against +4 278, net +7 719 against +2 140. Exposure explains about 57 % of the worst tail; the rest is that the ladder puts the most money into the worst positions. The best tail is NOT enlarged beyond exposure. The lot count is the record of the price going against us, known only afterwards.
- Scaled to the same money, one lot per position: +1 093 / loss -11 277 / worst 50 -3 483. The ladder adds about 1 050 $ at the same total loss.
- The multiplier: the worst 100 with one lot each (average price) = -1 550 instead of -7 668; the best 100 = +1 407 instead of +4 278.
- By rung: rung 0 -9 $ (+0.6 bps a lot), rungs 1-4 +549 / +556 / +544 / +186 (+10 ... +23 bps), rung 5 +22. By ORDER of filling: lots 1-5 +470 / +748 / +644 / +509 / +100 $, the 6th / 7th / 8th+ -129 / -36 / -165 $.
- Ladder fill: of 1 378 positions with 2+ lots 1 039 fill within 0.1 s (+3 076); 238 within 0.1-1 s (-498); 101 longer than 1 s (-2 258). But the LATE LOTS themselves do not lose (+13 ... +25 bps up to 1 s): cancelling the rest after 100 / 500 / 1 000 ms changes the net by -253 / -40 / +91 $.

## Rules known at the time (change against the book)
| rule | net | loss | worst 50 | note |
|---|---|---|---|---|
| book | +2 140 | -11 502 | -5 905 | |
| at most 5 lots | +2 470 | -10 962 | -5 260 | + in all three months (+48 / +150 / +131); without the best day +121; day bootstrap 5-95 % -66 ... +779 |
| (at most 5, other dumps) | | | | positive in 2 of 8 phase-ladder dumps (+257 / -2 / -72 / -271; +65 / -97 / -37 / -153), best-of-44 p 0.74: NOT a rule to run |
| at most 4 lots | +2 370 | -10 580 | -4 758 | without the best day -58 |
| at most 3 lots | +1 861 | -9 750 | -3 963 | |
| day volume >= 20 M$ | +2 486 | -10 199 | -5 534 | October only (+392 / +37 / -83) |
| day volume >= 82 M$ | +2 140 | -7 420 | -4 811 | the same net on 38 % fewer lots; by month +287 / +285 / -572 |
| hour volume >= 2.4 M$ | +2 361 | -9 500 | -5 513 | +324 / +177 / -280 |
| close at 0.5 s if > 100 bps worse than average | +2 236 | -11 199 | -5 184 | the best of 16 settings, 11 of the others lose 89-1 010 and 4 lose 1 386-1 799 |

## The reaction in the wick
- The size of the bounce at 0.25 / 0.5 / 1 s says nothing about what is left of the move (rank correlation about 0 on 2 045 positions). The medians (best 100: 164 bps, worst 100: 60) are circular: the best were picked by the profit that holds the bounce.
- Entry after a 20 % comeback, ONE even lot, 7.0 bps (taker + taker of this book): +514 $ at 4 ms, +287 $ at 100 ms on 1 725 entries, against +470 $ for a single first rung. Not distinguishable from zero, best of 18 readings. The earlier -3 396 ... -656 $ used the later lot count and 10 bps: withdrawn. The stored exits stay a limit.
- Waiting for calm (no new extreme for 100 / 250 / 500 / 1 000 ms): -91 / -704 / -426 / -295 $.
- As a cut it pays on the worst 100 (+1 970 at 0.5 s with x = 0) and costs more elsewhere (total -1 772).

## Artefact of fills?
- Volume that traded at or through the level within 100 ms of the fill was > 10 x the lot for 3 518 of 4 767 lots, and for 6 638 of the 7 668 $ of the worst 100 and 3 792 of the 4 278 $ of the best 100. The tape could have filled both tails. Strictly BEYOND the level (the queue cannot matter): at least one lot for 4 475 of 4 767 lots, 462 of 477 in the worst 100, 349 of 352 in the best 100. Open: the order's own arrival (rungs re-placed every second, 4 ms assumed) and our own money moving the price.
- Exit: the average price of the second after the exit costs about 504 $ on the whole book (142 on the worst 100, 147 on the best 100).

## Reading (after the critic)
The ladder puts the most money into the positions where the wick goes on. Rung spacing already follows the coin (largest 1-s range of the last 120 s); whether that unit fits is open. Half of the worst 100 fill within 0.1 s, 26 take over 1 s (-2 077 $): there is time to react only there. Hour volume relative to the coin's movement is a lead (+17 bps a position per sd, t 2.9; high half better in 3 of 3 months), not a finding.
Next, in this order: (1) the same cell with an order delay of 20 / 50 / 100 ms and a 25 % cap, split by tail; (2) the next rung as a maker order allowed only after a comeback of k of its own drop; (3) spacing under rule P; (4) hour volume relative to range. Equal money per ladder is not a lever of its own (L-1070, `size-levers`). F8: a registered count on the tape features goes to Rust first.
