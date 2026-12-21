# TK-1125: idea scan over all wins and losses of the MACD rule P book (22.12.2026, descriptive, no critic record yet)

Owner words: «я хочу штобы ты поштормил на основе минусов всех и плюсов и посмотрел че можно сделать» · on IRYSUSDT short 24.10 05:25:43 GMT+4: «это че похоже на то что мы ищем? похоже на мпульс?»

Material: cell 4034 (= the site book) in the four phases of the two-set run, 8 308 positions (2 077 a phase, +2 278 $ a phase), Oct 1 - Dec 18 2026, LYN out. Train = before 16.11 00:00 GMT+4, test = after; the same months were looked at before in phase 0, so the test half is not untouched. About 45 features, about 60 exit cells, about 25 filters looked at. All figures are $ per phase. Python over the tape: a look, a registered count goes to Rust.

Features and exits: `tools/p42/tk1125/idea_scan_feats.py`, `idea_scan_exits.py` -> srv `/data/tk1125/top-loss/{storm,exits}.pkl`; readings `scan.py`, `comb*.py`, outputs `*.out`.

## Entry: a sharp impulse out of a calm market
| filter | positions | net | loss | worst 50 | max dd (daily close) | train / test |
|---|---|---|---|---|---|---|
| book | 2 077 | +2 278 | -11 705 | -5 657 | -716 | +967 / +1 312 |
| hour before the entry (to -10 s) went <= 3 % toward the wick | 1 117 | +2 674 | -5 243 | -3 350 | -414 | +1 347 / +1 328 |
| the rest (> 3 %) | 960 | -396 | -6 462 | -4 116 | -966 | -380 / -16 |
| move of the last 5 s >= 1.87 % (train 40 % quantile) | 1 238 | +2 729 | -7 511 | -4 430 | -411 | +1 396 / +1 333 |
| both | 681 | +2 604 | -3 396 | -2 589 | -281 | +1 406 / +1 199 |

- Both filters with the book's exit: 1.62 $ a lot against 0.46; day bootstrap 5-95 % of the net +1 553 ... +3 681; + in every phase (2 800 / 2 454 / 2 178 / 2 986) and month (1 120 / 806 / 678).
- For the twin (3 % + the last 1 s >= 40 % quantile): kept flags shuffled inside day x volatility tercile (500 draws) give +921 on average, 1 618 at most, against the actual +2 311.
- Trending and weak impulse: 388 positions, -1 040 $, negative in all four phases.
- The 3 % line was picked on phase 0 after seeing it; 2 / 3 / 5 % give +2 127 / +2 674 / +2 762.

## Exit: the MACD break leaves early (median hold 5.2 s)
Tape simulation from the LAST fill, stored lots, taker fee and the book's own exit slippage charged; later rungs and new entries during a longer hold are NOT modelled (they add risk to the long holds).
| exit | net | loss | gain over MACD, 5-95 % | Oct / Nov / Dec |
|---|---|---|---|---|
| MACD rule P | +2 278 | -11 705 | | see `comb3.out` |
| timer 5 s | +1 963 | -12 495 | -1 063 ... +407 | 369 / 579 / 1 014 |
| timer 10 s | +5 497 | -13 924 | +1 809 ... +4 740 | 2 424 / 1 686 / 1 386 |
| half way back to the centre, else 20 s | +7 784 | -16 342 | +3 395 ... +7 832 | 4 165 / 2 451 / 1 167 |
| half way back, else 300 s | +15 769 | -26 948 | +8 486 ... +18 383 | 8 652 / 5 951 / 1 166 |
The gain is October and November; December gives nothing over the MACD exit.
