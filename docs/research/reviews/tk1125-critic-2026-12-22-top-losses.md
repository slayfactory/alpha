# TK-1125 critic: why the top losses exist (MACD rule P book), 22.12.2026

**Verdict: FIX.** The counts are right. Four sentences built on them are not: "the ladder makes both tails", "at most 5 lots", "rungs are laid without regard to the coin's wick", "as an entry the reaction does not pay".

Read: `t3/tk1125-two-set-run` @ 9ac9ebb60, `kb/task/TK-1125/macd-exit/top-losses/` (README, three scripts, two outputs), `tools/p42/tk1125/top_loss_feats.py`. Recomputed on srv from `/data/tk1125/retune-site-macd-p/dump/fills.tsv`, the minute bars and the tick store, with my own scripts (analysis only, not a base for a backtest). Oct 1 - Dec 18 2026 only; Feb - Jul and the reserve months not opened. All numbers are measured unless marked.

Owner words: «мне нужен глубокий разбор топа убытков. почему они существуют. можно ли их снизить и за счет чего?» · «зацепиться за фитили и какие нибудь реакции внутри этих фитилей» · «покрутить дневной объём и объём за час» · «я думаю что обе части отчасти артефакты стратегии» · «возможно кстати причина в наивности выставления лимиток, в наивной сетке и в целом в том как она сделана, как наивный DCA»

## Items

**1: done. The counts hold.** 2 048 positions, 4 767 lots, +2 140 = +13 642 / -11 502 $; worst 10 / 20 / 50 / 100 and best, the lots table, the rung table and the one-lot figures (-1 550 / +1 407) all reproduce from the raw fills. Volume before the entry excludes the entry minute (no look-ahead). Two notes:
- The engine's own `positions-all.tsv` has 2 046 positions, not 2 048 (the key job + coin + pos + side splits two). Money is the same.
- "Deeper lots are better" is true by rung index, not by order of filling. By order: lots 1 - 5 earn +470 / +748 / +644 / +509 / +100 $; the 6th, 7th and 8th+ lose -129 / -36 / -165 $. A deep rung reached first is good (165 lots of rung 5+ filled among the first five: +596 $); the same rung as the 6th+ lot is bad (90 lots: -282 $).

**2: done. Not arithmetic alone, and not "both tails".** I kept every position's return per dollar and shuffled the lot counts between positions (2 000 draws):

| | actual | lots shuffled | shuffled inside volatility deciles |
|---|---|---|---|
| worst 100, $ | -7 668 | -4 338 (5-95 %: -4 760 ... -3 930) | -4 344 |
| best 100, $ | +4 278 | +4 889 (+4 517 ... +5 282) | +4 862 |
| net, $ | +2 140 | +7 719 | +7 668 |

- Exposure explains about 57 % of the worst tail. The rest is that the most money goes to the worst positions; the best tail is smaller than exposure alone gives. The same sign in all 8 sibling dumps (two ladders x 4 phases, same months).
- Return per dollar falls by 29 bps per extra lot (t -7.1, clustered by day) after the volatility of the last hour and day, depth and month; by 17 bps inside 1 - 5 lots. Positions with 6+ lots did not come from more volatile coins (hour range 88 bps against 111 for all).
- This is not a cause that can be switched off: the lot count is itself the record of the price going against us (first to last rung -283 bps in the worst 100, -145 in the best 100). The two part after the last fill: -138 against +371 bps. The +7 719 is not reachable, the count is known only afterwards.
- A fair comparison is one lot per position scaled to the same money: net +1 093, loss -11 277, worst 50 -3 483, against +2 140 / -11 502 / -5 905. So the ladder adds about 1 050 $ at the same total loss, and packs that loss into fewer, larger positions.

**3: done. Nothing is left of "at most 5 lots".**
- Other phases of the same exit and ladder (stored dumps `retune-macd/offstop/H-J-p*`, cell 27, LYN out): +257 / -2 / -72 / -271 $. The wider ladder (H-H): +65 / -97 / -37 / -153 $. Positive in 2 of 8, both at phase 0, the phase it was picked on.
- Search: 44 of the about 50 settings rebuilt, 79 days, centred day bootstrap: pointwise p 0.13, best-of-44 p 0.74 (0.83 in raw $).
- Concentration: one position gives 166 of the 330 $, three give 353; 31 positions better, 37 worse; one day 224 $, AKE 155 $, POWER 144 $.
- It aims at the wrong lots: in the 68 positions with 6+ lots the first five lots lose -3 671 $, the later ones -330 $.
- As counted it cannot be executed: 55 of the 96 cut lots fill within 4 ms of the 5th, so no cancel arrives in time. It has to be "at most 5 orders resting", which gives other fills.
- **Direction for a registered run: spacing, with the first rung further out.** See Development.
  - *Equal money per whole ladder* with one rung count for all is a change of scale and moves nothing per dollar. It becomes a lever only if the count or the weights differ by coin; size by NATR was run (`size-levers`: money 69 - 80 % of the host, drawdown not lower), and rung weights too.
  - *Rung count*: the first five lots carry the loss, so the count alone has little to cut.
  - *Spacing against the coin's own wick* already exists: a rung = the running extreme minus a multiple of the largest 1-s range of the last 120 s (`grid.rs`, `Burst.v`), under a floor of 2.5 % from the centre. README line 36 says the opposite and must go. What is open is whether that unit is the right one: it looks back over 120 s and does not know the coin's usual wick length.
  - Ladder shape was already titrated under MACD exits C1 - C4 (run M-MACD, L-1070: 84 ladders; against run L's ladder "no" in 20 of 20 slices; against this ladder "partly" in 20 of 20, exploratory). Those were rules R and T; rule P has been read on two ladders only.

**4: done. "Does not pay" is decided by our definitions; "roughly break-even" is what the count shows.**
- The -3 396 ... -656 $ weight each entry by the number of lots that filled later. That number is not known at the signal. On one even lot the README's own output gives -198 / +28 / -57 / -75 $.
- 10 bps is not this book's fee: it charges 4.9 bps for maker + taker, so taker + taker is 7.0. The delay of 100 ms is not the engine's 4 ms, and the median comeback is over in 0.1 s.
- 20 % comeback, one lot, 7 bps: +4 ms **+514 $** (1 725 entries, +154 / +39 / +321 by month), +100 ms +287 $. The first rung alone, one lot: +470 $ on 2 048. Gross 13.0 bps, standard error 3.6, so about 1.7 errors above the fee. No slippage at the entry is charged; best of 18 readings, found after the look. Label: not distinguishable from zero, and not worse than a single resting lot.
- Against it: the size of the bounce at 0.25 / 0.5 / 1 s says nothing about what is left of the move (rank correlation 0.01 / 0.01 / 0.00 on about 2 045 positions; this check sees about 0.05 and more). "It separates the tails, 164 against 60 bps" is circular: the best positions were picked by the profit that contains the bounce.
- Stored exits stay a limit: rule P arms on a colour change after the entry, so a later entry could have another exit.
- Definitions I tried that are known in time (one lot, 7 bps, +4 ms): no new extreme for 100 / 250 / 500 / 1 000 ms -91 / -704 / -426 / -295 $; buyers above 60 % of the last 250 ms, with and without the quiet time, -704 / -683 $. Waiting for calm is worse than a fast comeback.
- **Not tried:** the reaction as a permission for the *next* resting rung, not as a market entry: after a fill, the next rung is placed only if the price came back by k of its own drop since the last fill, and it stays a maker order. It is known in time and keeps the maker price.

**5: done. Something is left per dollar, not proven in money.**
- After volatility (hour, day) and month, one standard deviation more volume adds +15 bps a position for the day (t 2.5) and +17 bps for the hour (t 2.9). In $ per position t 1.1 and 1.6.
- Halves by volume *inside* volatility fifths, $ a lot, low / high, by month: hour 0.06 / 0.52, -0.26 / 0.77, 0.80 / 1.46 (higher is better in 3 of 3); day 0.06 / 0.53, -0.42 / 0.80, 1.06 / 1.03 (2 of 3). The 5-95 % interval of the hour difference is -0.07 ... +1.33 $ a lot: a lead, not a finding.
- The absolute floors of the README (20 / 82 M$, 2.4 M$) mix volume with volatility (rank correlation 0.77 for hour volume and hour range), so their sign flips by month. The object to test is volume relative to the coin's movement.
- Volume does not explain the size of the tail: the link of day volume with the absolute return falls from t 4.4 to 1.5 once volatility is in.

**6: done. The queue is mostly settled; the arrival of the order is not.**
- "More than 10x the lot at or through the level" counts prints *at* the level too, where the queue decides. The stricter count: $ traded strictly *beyond* the level, where any order resting at the level must have been filled first. Within 100 ms it is at least one lot for 4 475 of 4 767 lots (94 %), 462 of 477 in the worst 100 and 349 of 352 in the best 100. No lot is touch-only. The weak 292 lots net 0 $.
- For the whole ladder at once: 512 lots have less volume beyond the level than their ladder's filled money; together -50 $.
- So "both parts are artefacts of the queue" is not supported here. This book also already runs with the fill cap at 100 % of the matching second.
- Still not proven: that the order was *there*. Rungs are re-placed every second with an assumed 4 ms. 262 lots (5.5 %) fill in the first 50 ms of a second, no more than chance (5 %), but in a burst real delays grow. Also open: our own 5 000 $ moving the price, and the taker exit in a thin second.
- "A burst fills all of them in milliseconds" is half true: of the worst 100, 44 fill within 20 ms, 53 within 100 ms, and **26 take over 1 s (-2 077 $)**. For those there is time to react.
- **The cheap count that decides:** the same cell with an order delay of 20 / 50 / 100 ms and with the cap at 25 % (both keys exist; a pass took about 20 s), split into worst 100 and best 100. At 25 % the C2 / C4 books kept 93 % of their 100 % money (`fill-cap/README.md`); rule P: not counted.

## FIX list (`kb/task/TK-1125/macd-exit/top-losses/README.md`)
- F1 `:36` -> delete "rungs are laid without regard to how far this coin's wick can go"; write: spacing follows the largest 1-s range of the last 120 s, whether that unit fits is open.
- F2 `:10`, `:36` -> replace "the size of both tails is made by the ladder" with the shuffle table: the ladder puts the most money into the worst positions; the best tail is not enlarged beyond exposure.
- F3 `:18` -> add: positive in 2 of 8 phase-ladder dumps, best-of-44 p 0.74, three positions carry it; a label, not a rule to run.
- F4 `:27`, `:28` -> one even lot, 7.0 bps, 4 and 100 ms; "not distinguishable from zero"; drop "separates the tails" as evidence.
- F5 `:11` -> add the table by order of filling beside the one by rung.
- F6 `:32` -> add the strictly-beyond count; name the order's arrival as the open part.
- F7 `:36` -> "a reaction cannot be awaited" holds for about half of the worst 100; "Next" must cite L-1070 and `size-levers`, and drop equal money per ladder as a lever of its own.
- F8 `tools/p42/tk1125/top_loss_feats.py` -> a Python pass over the tape: fine for this look; any registered count on it goes to Rust first (`В-339`).

## Rule lines
- Scope vs owner words: his four questions (why, can it be reduced, wicks and reactions, day and hour volume) and both hypotheses are covered. "At most N lots", 500 $ and the cut-offs are ours.
- Speed first: read-only python, 8 scripts, the tape pass 23 s on 3 processes, the rest seconds each; no engine run, no build, the engine lock not touched.
- Drop basis: 7 conditions, 0 checked as detectors, 6 only label (lot cap, day volume, hour volume, cancel after T, close at T, bounce cut), 1 rejects (LYN out, his: `В-356`).
- False positive: "at most 5 lots": 45 % of the gain in the best month, 50 % in one position, 107 % in three, 2 of 8 dumps positive. The book itself: best month (Dec 1 - 18) 49 % of net, top 10 trades 35 %; the last-quarter share is n/a, all data are one quarter.
- False negative: the wider ladder H-H (`ls` 0.5) under the same rule P earns more per lot in 4 of 4 phases (1.01 / 1.32 / 1.21 / 1.46 against 0.56 / 0.71 / 0.71 / 0.72 $) and its worst 100 are about half (-3 494 ... -4 067 against -6 745 ... -7 521 $), for 22 - 35 % less net. It has fewer than half the positions, so part of that is fewer trades.

## Development (ranked)
1. **Spacing under rule P.** What works: a wider ladder already shows better money per lot at half the tail. Why, as a guess: fewer rungs sit inside one ordinary wick. Register the geometric family of run M-MACD (`ls` 0.45 - 0.8, `lr` 1.1 - 1.25) under rule P, 4 phases, read by return at equal drawdown and by the worst 100 per lot. Add one new axis: the unit = the coin's own usual wick length known before the day, beside the 120-s range.
2. **A conditional next rung** (the maker reaction of item 4), aimed at the 26 of the worst 100 that fill over more than 1 s. It meets his «реакции внутри этих фитилей» directly and keeps the maker price.
3. **Arrival delay 20 / 50 / 100 ms and the 25 % cap**, split by tail. The cheapest count here, and it decides how much of his artefact thesis stands. Run it before 1 is read.
4. **Hour volume relative to the hour's range** as a label on every lot, then as a size weight, not as a filter. 3 of 3 months in the same direction, interval still touching zero.
5. **Fast comeback, 20 %, with its own exit.** An outsider worth keeping: +514 $ on one lot with a stored exit that was not made for it.
6. **After the last fill** is where the tails part (-138 against +371 bps). The exit of deep positions is a separate question; the lot count is known live there, so it may set the exit even though it cannot filter the entry.
7. A cap on resting orders stays alive only as an axis inside run 1, across all 4 phases.

What was not checked: other months, re-derived exits and re-entries, the order book, real order acknowledgements.
