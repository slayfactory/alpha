# TK-1125: idea scan over all wins and losses of the MACD rule P book (22.12.2026, descriptive; critic FIX, 9 items, taken)

Owner words: «я хочу штобы ты поштормил на основе минусов всех и плюсов и посмотрел че можно сделать» · on IRYSUSDT short 24.10 05:25:43 GMT+4: «это че похоже на то что мы ищем? похоже на мпульс?»

Material: cell 4034 (= the site book) in the four phases of the two-set run, 8 308 positions (2 077 a phase, +2 278 $ a phase), Oct 1 - Dec 18 2026, LYN out. Train = before 16.11 00:00 GMT+4, test = after; the same months were looked at before in phase 0, so the test half is not untouched. About 45 features, about 60 exit cells, about 25 filters looked at. All figures are $ per phase. Python over the tape: a look; no figure of it goes into a protocol before the Rust port (В-339). Critic, source of every corrected figure below: `docs/research/reviews/tk1125-critic-2026-12-22-idea-scan.md`.

Features and exits: `tools/p42/tk1125/idea_scan_feats.py`, `idea_scan_exits.py` (Python passes, В-339: git tag `archive/tk1125-python-scans-20261222`, srv `/data/tk1125/top-loss/`) -> srv `/data/tk1125/top-loss/{storm,exits}.pkl`; readings `scan.py`, `comb*.py`, outputs `*.out`.

## Entry: a sharp impulse when the hour was not already running toward the wick
Not a «calm market»: 465 of the 1 117 kept positions had moved more than 3 % the OTHER way in that hour and earn the same (2.44 against 2.36 $ a position).

| filter | positions | net | loss | worst 50 | max dd (daily close) | train / test |
|---|---|---|---|---|---|---|
| book | 2 077 | +2 278 | -11 705 | -5 657 | -716 | +967 / +1 312 |
| hour before the entry (to -10 s) went <= 3 % toward the wick | 1 117 | +2 674 | -5 243 | -3 350 | -414 | +1 347 / +1 328 |
| the rest (> 3 %) | 960 | -396 | -6 462 | -4 116 | -966 | -380 / -16 |
| move of the last 5 s >= 1.87 % (train 40 % quantile) | 1 238 | +2 729 | -7 511 | -4 430 | -411 | +1 396 / +1 333 |
| both | 681 | +2 604 | -3 396 | -2 589 | -281 | +1 406 / +1 199 |

- Both filters with the book's exit: 1.62 $ a lot against 0.46; day bootstrap 5-95 % of the net +1 553 ... +3 681; + in every phase (2 800 / 2 454 / 2 178 / 2 986) and month (1 120 / 806 / 678).
- After the search: the hour filter alone p 0.70 of 351 filters, the pair p 0.03 - 0.05 of 784 pairs (shuffled inside day x hour range / inside coin).
- In money the pair adds only +348 $ [-1 353 ... +2 392]; December 678 against the book's 1 308. The four phases are the same wicks: 8 308 positions = 2 982 events, not four tests.
- `m5` measured to the fill price is NOT known when the order is placed. Placement form: the rung stands at least 187 bps beyond the price of 5 s before; both filters in that form 827 positions, +2 776 $, loss -4 011, months 1 249 / 684 / 843. A rung refused in one second may be placed in the next: only the engine can say.
- MFE / MAE, bps ($-weighted, engine's columns), kept | dropped: hour 121 / -126 | 135 / -144; m5 157 / -155 | 87 / -105; both 147 / -146 | 118 / -128; book 128 / -134. The share of MFE kept: book 7 %, both 22 %.
- Trending and weak impulse: 388 positions, -1 040 $, negative in all four phases.
- The 3 % line was picked on phase 0 after seeing it; 2 / 3 / 5 % give +2 127 / +2 674 / +2 762.

## Exit: the MACD break leaves early (median hold 5.2 s)
The first table here had no stop, unrounded targets and counted a rung twice while it was still held; replaced by the critic's count (filled size, 2 ticks on a taker exit, busy rung, the book's stop, tick-rounded target).
| exit (controls, not ideas) | gain over the book | of it from lots in minus | MFE / MAE, bps (plain 93 / -79) |
|---|---|---|---|
| timer 10 s | +2 620 | +959 | 124 / -107 |
| half way back, else 20 s | +4 559 | +1 708 | 134 / -110 |
| half way back, else 300 s | +4 136 | +1 290 | 188 / -124 |

31 - 37 % of the gain is «пересидка» (В-363), so none of the three is a candidate; timers are refused by the owner as well. October and November carry the gain (10-s timer: +1 419 / +1 023 / +47 $). The gain is hold time, not a better signal. The clean form, a lot in minus leaves at the plain break and only a lot in plus is held, is H-466 (PS-1461).
