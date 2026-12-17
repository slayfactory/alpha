# TK-1125: a tape reaction on the return at the D1 touch, by coin class (executor, 17.12.2026) — a count on the Binance tape of srv

Owner words: «скорее всего без реакций на возврат это будет чудовищно плохо» · «можно приделать какую нибудь реакцию на возврат чтобы было за что зацепиться нупример реакцией может быть повторяющийся объём или скорость ленты или затухание или что то еще надо придумать» · «проверить можно ли движком например эмулировать движение лимиток, "виртуально", и подсовывать лимитки ТОЛЬКО на возврат».

**Scope.** Seen data only: the D1 touches of the three stored samples (12.12.2025 – 13.12.2026; the window 14.11 – 13.12.2026 is no longer blind for this family, as the card says); no date after 13.12.2026 is read; **nothing is registered** (a description and a lead, not a trial; the Chronicle counter of P-TK1125 stays 5). Binance tape on srv only (`/data/p42-tk599/tick-store`), no book, no queue, no impact; the data see the object for the tape reactions; Bybit and the book are not seen.

**Thesis.** At the D1 touch (buy >= 4 % under the centre, one position per rung) a tape reaction measured right after the touch (repeated volume, tape speed, decay of the fall) separates fills that return from fills that keep falling, by coin class.

**Reading rule (written before the numbers; a label, not a closure).** A reaction row LEADS on a coin class when, under the cap of 25 and line B at 500 $, its money sum is above the resting row's sum of the same class AND above zero in each of H1c, a and W, AND on P above the sum of its wait-only twin (the grid delay nearest to the median delay of the reaction in the class); otherwise NOT HELD. A skipped touch earns 0; the measure is the money sum of the row on the class, against the resting sum and against zero. A per-fill lift without the sum is a description.

**Definitions (ours; the owner named none).** Reactions are computed from the prints up to the decision instant (windows end at the deciding print, inclusive), the order reaches the exchange 4 ms later; the cut points are the ones of `pass5.py` / `coin_mode.refill_rows`: decay = >= 500 ms after the touch and the notional of the last 500 ms <= 25 % of its peak since the touch (also evaluated when a print leaves the window); flip = >= 5 prints in the last 1 s and the taker-buy share of their notional >= 60 %; repeat = >= 500 ms after the touch and the last 500 ms >= the notional of the 500 ms that ended at the touch (the bucket «>= 1» of the repeating-volume column of `pass5.py`); turn = the price retraced >= 25 % of the way from the lowest print since the touch to the centre (the price-alone twin). Entry: taker = the first taker-buy print at >= decision + 4 ms (price of that print, fee 3.5 bps); maker = a limit at the last print known at the decision, filled only by a later print strictly through it (fee 1.4 bps, no queue). Exit as registered: a sell limit at the centre of the touch armed 4 ms after the entry, the time-out a taker exit at the first print later than 600 s after the touch; no stop; 1.4 / 3.5 bps. Size: the touch's own resting size min(500 $, capA) (the capacity at the entry instant is not seen: an upper bound, as line A / B); a win's exit capacity is the kernel's own (at-or-through-the-centre notional within 230 ms after the exit print). Twins: WAIT = every touch still open at touch + w (w = 0.5 … 300 s, nine delays), no condition; SHIFTED = the reaction delay of another touch of the same coin-day.

**Rows tried (the counter of the family).** 4 reactions × 2 entries = 8 reaction rows + 8 shifted twins + 9 × 2 = 18 wait twins = 42 rows per class group, three groups (all, rarely, often) = 126 cells + the resting row of each; the family of the reading rule = the 8 reaction rows of each of the two classes (16); the class is the cut «count before the day under 5, L = 30» of the coin-mode reading, not re-chosen here. Shuffle null: 2000 random thinnings of the class's resting touches to each row's entered size per sample, the cap applied.

## 0. The data sheet and the reference check

- Touches: 7904 stored D1 fills ([3274, 3741, 889] by set), 3828 coin-days with a fill; read here: 7904 touches with the tape (status ok), 0 touch print not found, 0 without a tape. Shards: 8, wall per shard 77 s, 88 s, 95 s, 74 s, 74 s, 89 s, 91 s, 89 s (coin-days read 3828, without tape 0).
- **Reference check (the resting limit replayed by this kernel against the stored fill, 7904 touches):** class differs 0, exit time differs 0, net % differs 0, line B differs 0.
- P = 6744 touches, 3179 coin-days; rarely filled 3395, often filled 3349 (the coin-mode reading: 3 395 and 3 349).
- Class used: the coin's own D1 fills in the 30 days before its first fill of the day (the critic's `prior0`); the history of the seen samples is cut by the frame, as the coin-mode card says.

## 1. The reaction instants (P, touches with the tape)

| class | reaction | touches | fired before the episode ended | median delay | 10th – 90th percentile |
|---|---|---|---|---|---|
| rare | decay | 3395 | 3204 (94 %) | 0.5 s | 0.5 – 1.1 s |
| rare | flip | 3395 | 3180 (94 %) | 1.3 s | 1.0 – 3.9 s |
| rare | repeat | 3395 | 2052 (60 %) | 0.9 s | 0.5 – 61.7 s |
| rare | turn | 3395 | 3254 (96 %) | 0.0 s | 0.0 – 7.4 s |
| often | decay | 3349 | 3257 (97 %) | 0.5 s | 0.5 – 1.0 s |
| often | flip | 3349 | 3253 (97 %) | 1.1 s | 1.0 – 3.9 s |
| often | repeat | 3349 | 2149 (64 %) | 0.6 s | 0.5 – 96.8 s |
| often | turn | 3349 | 3281 (98 %) | 0.0 s | 0.0 – 7.6 s |

The episode of a touch ends at the first print through the centre or 600 s after the touch; share of the touches whose episode ended within the time (all touches of P): 1 s 5 %, 10 s 7 %, 60 s 13 %, 600 s 37 %.

## 1b. Does a reaction separate the fills that return from the fills that keep falling? (P; the resting limit's own outcome of each touch; the reaction as known BEFORE the exit)

| class | reaction | exits at the centre: touches · reaction fired · median delay | exits at the centre later than 10 s: touches · fired | time-outs: touches · fired · median delay | time-outs at net <= −10 %: touches · fired · median delay |
|---|---|---|---|---|---|
| rare | decay | 1260 · 1090 (87 %) · 0.5 s | 979 · 969 (99 %) | 2127 · 2106 (99 %) · 0.5 s | 131 · 128 (98 %) · 0.5 s |
| rare | flip | 1260 · 1067 (85 %) · 1.1 s | 979 · 968 (99 %) | 2127 · 2106 (99 %) · 1.4 s | 131 · 128 (98 %) · 2.1 s |
| rare | repeat | 1260 · 627 (50 %) · 1.0 s | 979 · 589 (60 %) | 2127 · 1420 (67 %) · 0.7 s | 131 · 114 (87 %) · 0.6 s |
| rare | turn | 1260 · 1137 (90 %) · 0.1 s | 979 · 972 (99 %) | 2127 · 2110 (99 %) · 0.0 s | 131 · 127 (97 %) · 0.4 s |
| often | decay | 1197 · 1132 (95 %) · 0.5 s | 1110 · 1098 (99 %) | 2145 · 2118 (99 %) · 0.5 s | 231 · 225 (97 %) · 0.5 s |
| often | flip | 1197 · 1128 (94 %) · 1.1 s | 1110 · 1097 (99 %) | 2145 · 2118 (99 %) · 1.2 s | 231 · 225 (97 %) · 1.5 s |
| often | repeat | 1197 · 676 (56 %) · 0.6 s | 1110 · 660 (59 %) | 2145 · 1470 (69 %) · 0.6 s | 231 · 204 (88 %) · 0.7 s |
| often | turn | 1197 · 1155 (96 %) · 0.0 s | 1110 · 1100 (99 %) | 2145 · 2119 (99 %) · 0.0 s | 231 · 225 (97 %) · 0.0 s |

A reaction that fires on nearly every touch of both groups does not separate them; a share that differs between the exits at the centre and the time-outs is the separation (the resting limit's outcome is the label, known only after the exit).

## 2. RARE — RARELY FILLED: fewer than 5 own D1 fills in the 30 days before the day (the class known before the day, L = 30, X = 5 of the turbo-critic's reading): P, cap 25, line B at 500 $ (измерено for the tape; line B is модель)

**The resting limit, the reaction rows, their wait-only twins (the grid delay nearest to the median delay of the reaction) and their shifted twins**

| row | touches entered of the class (no cap) | fills (cap 25) | net % of the limit a fill [coin-days] [dates] | line B at 500 $ a fill [coin-days] [dates] | line A a fill | B sum | months with B sum > 0 | label |
|---|---|---|---|---|---|---|---|---|
| resting limit (the stored fill) | 3395 of 3395 | 3007 | +1.071 % [+0.629, +1.576] [+0.612, +1.570] | +2.55 $ [+1.16, +4.11] [+1.04, +4.17] | +4.26 $ | +7,673 $ | 7 of 10 | 1 |
| decay / taker | 3166 of 3395 | 2839 | +0.630 % [+0.393, +0.871] [+0.385, +0.874] | +1.65 $ [+0.55, +2.67] [+0.51, +2.74] | +2.80 $ | +4,677 $ | 5 of 10 | 1 |
| decay / maker | 3100 of 3395 | 2797 | +0.595 % [+0.370, +0.810] [+0.365, +0.811] | +1.50 $ [+0.46, +2.48] [+0.40, +2.55] | +2.64 $ | +4,183 $ | 7 of 10 | 1 |
| flip / taker | 3164 of 3395 | 2836 | +0.657 % [+0.439, +0.868] [+0.417, +0.881] | +1.81 $ [+0.81, +2.78] [+0.66, +2.89] | +2.94 $ | +5,141 $ | 7 of 10 | 1 |
| flip / maker | 3091 of 3395 | 2784 | +0.623 % [+0.407, +0.833] [+0.382, +0.849] | +1.72 $ [+0.69, +2.71] [+0.54, +2.80] | +2.81 $ | +4,777 $ | 6 of 10 | 1 |
| repeat / taker | 2037 of 3395 | 1821 | +0.539 % [+0.249, +0.825] [+0.229, +0.834] | +1.28 $ [-0.10, +2.64] [-0.23, +2.70] | +2.35 $ | +2,335 $ | 5 of 10 | 2 |
| repeat / maker | 1979 of 3395 | 1770 | +0.528 % [+0.230, +0.824] [+0.195, +0.848] | +1.32 $ [-0.10, +2.74] [-0.29, +2.88] | +2.36 $ | +2,345 $ | 4 of 10 | 2 |
| turn / taker | 3189 of 3395 | 2843 | +0.359 % [+0.113, +0.624] [+0.107, +0.622] | +0.26 $ [-0.77, +1.29] [-0.81, +1.32] | +1.47 $ | +752 $ | 6 of 10 | 2 |
| turn / maker | 3155 of 3395 | 2813 | -0.337 % [-0.581, -0.084] [-0.588, -0.084] | -2.89 $ [-3.94, -1.86] [-3.98, -1.81] | -1.88 $ | -8,120 $ | 2 of 10 | 3 |

Wait-only twins (the delay of the grid nearest to the reaction's median: decay 0.5 s, flip 1 s, repeat 1 s, turn 0.5 s):

| row | touches entered of the class (no cap) | fills (cap 25) | net % of the limit a fill [coin-days] [dates] | line B at 500 $ a fill [coin-days] [dates] | line A a fill | B sum | months with B sum > 0 | label |
|---|---|---|---|---|---|---|---|---|
| wait 0.5 s / taker | 3172 of 3395 | 2841 | +0.628 % [+0.391, +0.869] [+0.382, +0.873] | +1.64 $ [+0.57, +2.66] [+0.50, +2.74] | +2.80 $ | +4,658 $ | 5 of 10 | 1 |
| wait 0.5 s / maker | 3101 of 3395 | 2796 | +0.601 % [+0.381, +0.814] [+0.370, +0.820] | +1.49 $ [+0.45, +2.48] [+0.39, +2.55] | +2.64 $ | +4,156 $ | 6 of 10 | 1 |
| wait 1 s / taker | 3155 of 3395 | 2833 | +0.616 % [+0.391, +0.835] [+0.383, +0.846] | +1.63 $ [+0.58, +2.61] [+0.50, +2.70] | +2.77 $ | +4,606 $ | 6 of 10 | 1 |
| wait 1 s / maker | 3096 of 3395 | 2791 | +0.597 % [+0.380, +0.809] [+0.366, +0.816] | +1.61 $ [+0.58, +2.60] [+0.50, +2.68] | +2.70 $ | +4,499 $ | 6 of 10 | 1 |

Shifted twins (the reaction delay of another touch of the same coin-day):

| row | touches entered of the class (no cap) | fills (cap 25) | net % of the limit a fill [coin-days] [dates] | line B at 500 $ a fill [coin-days] [dates] | line A a fill | B sum | months with B sum > 0 | label |
|---|---|---|---|---|---|---|---|---|
| decay / taker shifted | 1888 of 3395 | 1767 | +0.677 % [+0.318, +1.053] [+0.314, +1.044] | +1.60 $ [-0.02, +3.20] [-0.07, +3.20] | +2.92 $ | +2,828 $ | 6 of 10 | 2 |
| decay / maker shifted | 1837 of 3395 | 1734 | +0.610 % [+0.272, +0.941] [+0.253, +0.952] | +1.29 $ [-0.28, +2.81] [-0.37, +2.87] | +2.64 $ | +2,236 $ | 6 of 10 | 2 |
| flip / taker shifted | 1882 of 3395 | 1761 | +0.660 % [+0.325, +0.992] [+0.307, +0.999] | +1.55 $ [+0.01, +3.00] [-0.07, +3.09] | +2.86 $ | +2,730 $ | 6 of 10 | 2 |
| flip / maker shifted | 1833 of 3395 | 1726 | +0.621 % [+0.285, +0.933] [+0.254, +0.971] | +1.49 $ [-0.06, +2.98] [-0.23, +3.13] | +2.78 $ | +2,578 $ | 6 of 10 | 2 |
| repeat / taker shifted | 1536 of 3395 | 1465 | +0.491 % [+0.112, +0.854] [+0.065, +0.895] | +0.85 $ [-0.91, +2.53] [-1.06, +2.64] | +2.17 $ | +1,238 $ | 5 of 10 | 2 |
| repeat / maker shifted | 1489 of 3395 | 1423 | +0.417 % [+0.032, +0.785] [-0.035, +0.844] | +0.50 $ [-1.34, +2.22] [-1.51, +2.38] | +1.87 $ | +711 $ | 5 of 10 | 2 |
| turn / taker shifted | 1918 of 3395 | 1776 | +0.614 % [+0.155, +1.143] [+0.151, +1.126] | +1.11 $ [-0.74, +3.02] [-0.77, +3.04] | +2.55 $ | +1,963 $ | 5 of 10 | 2 |
| turn / maker shifted | 1826 of 3395 | 1717 | +0.585 % [+0.215, +0.969] [+0.206, +0.956] | +1.07 $ [-0.53, +2.64] [-0.62, +2.68] | +2.43 $ | +1,830 $ | 5 of 10 | 2 |

Concentration and the uncapped list (resting, reaction rows):

| row | fills | best coin-day share of the B sum | best date share | worst coin | worst date | no cap: fills · B a fill · B sum · peak |
|---|---|---|---|---|---|---|
| resting limit (the stored fill) | 3007 | 29 % | 30 % | HUSDT -669 $ | -804 $ | 3395 · +4.37 $ · +14,836 $ · 127 |
| decay / taker | 2839 | 12 % | 13 % | HUSDT -716 $ | -838 $ | 3166 · +2.86 $ · +9,039 $ · 126 |
| decay / maker | 2797 | 8 % | 10 % | HUSDT -714 $ | -836 $ | 3100 · +2.77 $ · +8,596 $ · 125 |
| flip / taker | 2836 | 7 % | 10 % | HUSDT -702 $ | -830 $ | 3164 · +3.13 $ · +9,901 $ · 126 |
| flip / maker | 2784 | 8 % | 10 % | HUSDT -701 $ | -826 $ | 3091 · +3.06 $ · +9,451 $ · 126 |
| repeat / taker | 1821 | 9 % | 17 % | HUSDT -596 $ | -737 $ | 2037 · +2.92 $ · +5,944 $ · 107 |
| repeat / maker | 1770 | 10 % | 22 % | HUSDT -584 $ | -724 $ | 1979 · +3.53 $ · +6,979 $ · 106 |
| turn / taker | 2843 | 107 % | 109 % | HUSDT -711 $ | -863 $ | 3189 · +1.48 $ · +4,710 $ · 127 |
| turn / maker | 2813 | – | – | HUSDT -765 $ | -901 $ | 3155 · -1.54 $ · -4,863 $ · 126 |

Without the best coin-days of the RESTING row (HFTUSDT 2026-08-07 +2,254 $, MITOUSDT 2026-10-23 +367 $, MOVRUSDT 2026-04-17 +248 $): B sums of the capped lists of P, the fills of those coin-days taken out (no re-admission):

| row | all | without the best | without the best 3 | without its own best 3 coin-days |
|---|---|---|---|---|
| resting limit (the stored fill) | +7,673 $ | +5,419 $ | +4,805 $ | +4,805 $ |
| decay / taker | +4,677 $ | +4,115 $ | +3,871 $ | +3,513 $ |
| decay / maker | +4,183 $ | +4,048 $ | +3,793 $ | +3,430 $ |
| flip / taker | +5,141 $ | +4,980 $ | +4,757 $ | +4,350 $ |
| flip / maker | +4,777 $ | +4,708 $ | +4,486 $ | +3,988 $ |
| repeat / taker | +2,335 $ | +2,328 $ | +2,171 $ | +1,741 $ |
| repeat / maker | +2,345 $ | +2,508 $ | +2,352 $ | +1,742 $ |
| turn / taker | +752 $ | -56 $ | -285 $ | -487 $ |
| turn / maker | -8,120 $ | -8,772 $ | -8,982 $ | -9,135 $ |
| wait 0.5 s / taker | +4,658 $ | +4,095 $ | +3,849 $ | +3,485 $ |
| wait 0.5 s / maker | +4,156 $ | +4,019 $ | +3,764 $ | +3,404 $ |
| wait 1 s / taker | +4,606 $ | +4,263 $ | +4,019 $ | +3,664 $ |
| wait 1 s / maker | +4,499 $ | +4,380 $ | +4,122 $ | +3,687 $ |

**The reading rule on each reaction row** (B sums under the cap of 25, $; the resting row of the class: H1c +1,366, a +5,479, W +828, P +7,673):

| row | H1c | a | W | P | its wait-only twin, P | above the resting sum and above zero in H1c, a, W | above the twin on P | held |
|---|---|---|---|---|---|---|---|---|
| decay / taker | +1,444 (891) | +2,775 (1617) | +457 (331) | +4,677 (2839) | +4,658 | no (H1c y, a n, W n) | yes | **not held** |
| decay / maker | +1,410 (882) | +2,227 (1584) | +546 (331) | +4,183 (2797) | +4,156 | no (H1c y, a n, W n) | yes | **not held** |
| flip / taker | +1,749 (892) | +2,827 (1612) | +566 (332) | +5,141 (2836) | +4,606 | no (H1c y, a n, W n) | yes | **not held** |
| flip / maker | +1,687 (881) | +2,487 (1577) | +603 (326) | +4,777 (2784) | +4,499 | no (H1c y, a n, W n) | yes | **not held** |
| repeat / taker | +732 (567) | +1,240 (1034) | +364 (220) | +2,335 (1821) | +4,606 | no (H1c n, a n, W n) | no | **not held** |
| repeat / maker | +887 (560) | +1,164 (996) | +294 (214) | +2,345 (1770) | +4,499 | no (H1c n, a n, W n) | no | **not held** |
| turn / taker | +545 (889) | +13 (1621) | +194 (333) | +752 (2843) | +4,658 | no (H1c n, a n, W n) | no | **not held** |
| turn / maker | -1,587 (886) | -5,458 (1595) | -1,074 (332) | -8,120 (2813) | +4,156 | no (H1c n, a n, W n) | no | **not held** |

Rows held: 0 of 8; without the twin condition 0 of 8.

## 3. OFTEN — OFTEN FILLED: 5 or more: P, cap 25, line B at 500 $ (измерено for the tape; line B is модель)

**The resting limit, the reaction rows, their wait-only twins (the grid delay nearest to the median delay of the reaction) and their shifted twins**

| row | touches entered of the class (no cap) | fills (cap 25) | net % of the limit a fill [coin-days] [dates] | line B at 500 $ a fill [coin-days] [dates] | line A a fill | B sum | months with B sum > 0 | label |
|---|---|---|---|---|---|---|---|---|
| resting limit (the stored fill) | 3349 of 3349 | 3349 | +0.507 % [+0.256, +0.747] [+0.219, +0.798] | +0.57 $ [-0.50, +1.61] [-0.64, +1.76] | +2.12 $ | +1,913 $ | 6 of 10 | 2 |
| decay / taker | 3256 of 3349 | 3256 | +0.384 % [+0.143, +0.613] [+0.125, +0.638] | +0.36 $ [-0.66, +1.38] [-0.74, +1.47] | +1.63 $ | +1,180 $ | 5 of 10 | 2 |
| decay / maker | 3212 of 3349 | 3212 | +0.355 % [+0.109, +0.587] [+0.084, +0.618] | +0.27 $ [-0.78, +1.30] [-0.89, +1.39] | +1.53 $ | +856 $ | 5 of 10 | 2 |
| flip / taker | 3251 of 3349 | 3251 | +0.352 % [+0.117, +0.575] [+0.099, +0.603] | +0.28 $ [-0.73, +1.28] [-0.82, +1.37] | +1.51 $ | +916 $ | 5 of 10 | 2 |
| flip / maker | 3216 of 3349 | 3216 | +0.336 % [+0.102, +0.561] [+0.080, +0.589] | +0.21 $ [-0.82, +1.22] [-0.91, +1.32] | +1.44 $ | +666 $ | 5 of 10 | 2 |
| repeat / taker | 2141 of 3349 | 2141 | +0.318 % [-0.014, +0.630] [-0.012, +0.648] | +0.21 $ [-1.26, +1.58] [-1.24, +1.65] | +1.40 $ | +440 $ | 5 of 10 | 2 |
| repeat / maker | 2103 of 3349 | 2103 | +0.312 % [-0.023, +0.630] [-0.031, +0.649] | +0.18 $ [-1.30, +1.58] [-1.29, +1.67] | +1.37 $ | +384 $ | 5 of 10 | 2 |
| turn / taker | 3260 of 3349 | 3260 | +0.052 % [-0.187, +0.272] [-0.198, +0.294] | -1.26 $ [-2.27, -0.28] [-2.31, -0.24] | +0.03 $ | -4,107 $ | 4 of 10 | 3 |
| turn / maker | 3236 of 3349 | 3236 | -0.645 % [-0.885, -0.418] [-0.900, -0.397] | -4.42 $ [-5.47, -3.42] [-5.51, -3.35] | -3.35 $ | -14,287 $ | 0 of 10 | 3 |

Wait-only twins (the delay of the grid nearest to the reaction's median: decay 0.5 s, flip 1 s, repeat 0.5 s, turn 0.5 s):

| row | touches entered of the class (no cap) | fills (cap 25) | net % of the limit a fill [coin-days] [dates] | line B at 500 $ a fill [coin-days] [dates] | line A a fill | B sum | months with B sum > 0 | label |
|---|---|---|---|---|---|---|---|---|
| wait 0.5 s / taker | 3259 of 3349 | 3259 | +0.372 % [+0.128, +0.602] [+0.109, +0.626] | +0.29 $ [-0.73, +1.31] [-0.83, +1.40] | +1.57 $ | +943 $ | 5 of 10 | 2 |
| wait 0.5 s / maker | 3221 of 3349 | 3221 | +0.348 % [+0.102, +0.580] [+0.081, +0.611] | +0.23 $ [-0.81, +1.26] [-0.92, +1.35] | +1.49 $ | +728 $ | 5 of 10 | 2 |
| wait 1 s / taker | 3254 of 3349 | 3254 | +0.348 % [+0.110, +0.576] [+0.095, +0.596] | +0.23 $ [-0.78, +1.23] [-0.86, +1.32] | +1.48 $ | +756 $ | 5 of 10 | 2 |
| wait 1 s / maker | 3219 of 3349 | 3219 | +0.335 % [+0.090, +0.567] [+0.076, +0.587] | +0.21 $ [-0.81, +1.23] [-0.91, +1.30] | +1.45 $ | +674 $ | 5 of 10 | 2 |

Shifted twins (the reaction delay of another touch of the same coin-day):

| row | touches entered of the class (no cap) | fills (cap 25) | net % of the limit a fill [coin-days] [dates] | line B at 500 $ a fill [coin-days] [dates] | line A a fill | B sum | months with B sum > 0 | label |
|---|---|---|---|---|---|---|---|---|
| decay / taker shifted | 2617 of 3349 | 2617 | +0.321 % [+0.029, +0.603] [+0.010, +0.626] | -0.00 $ [-1.27, +1.21] [-1.30, +1.30] | +1.40 $ | -4 $ | 4 of 10 | 3 |
| decay / maker shifted | 2586 of 3349 | 2586 | +0.291 % [-0.004, +0.577] [-0.018, +0.598] | -0.08 $ [-1.35, +1.14] [-1.40, +1.24] | +1.28 $ | -219 $ | 4 of 10 | 3 |
| flip / taker shifted | 2609 of 3349 | 2609 | +0.281 % [+0.001, +0.556] [-0.021, +0.579] | -0.16 $ [-1.41, +1.04] [-1.45, +1.13] | +1.19 $ | -427 $ | 4 of 10 | 3 |
| flip / maker shifted | 2581 of 3349 | 2581 | +0.276 % [-0.008, +0.552] [-0.029, +0.579] | -0.17 $ [-1.42, +1.04] [-1.49, +1.12] | +1.16 $ | -449 $ | 4 of 10 | 3 |
| repeat / taker shifted | 2271 of 3349 | 2271 | +0.238 % [-0.076, +0.533] [-0.100, +0.568] | -0.25 $ [-1.61, +1.06] [-1.69, +1.18] | +1.02 $ | -563 $ | 5 of 10 | 3 |
| repeat / maker shifted | 2240 of 3349 | 2240 | +0.204 % [-0.107, +0.504] [-0.138, +0.540] | -0.40 $ [-1.77, +0.92] [-1.86, +1.03] | +0.88 $ | -900 $ | 5 of 10 | 3 |
| turn / taker shifted | 2621 of 3349 | 2621 | +0.189 % [-0.097, +0.462] [-0.117, +0.485] | -0.68 $ [-1.93, +0.51] [-2.00, +0.59] | +0.72 $ | -1,792 $ | 3 of 10 | 3 |
| turn / maker shifted | 2551 of 3349 | 2551 | +0.222 % [-0.074, +0.503] [-0.098, +0.544] | -0.50 $ [-1.79, +0.74] [-1.90, +0.84] | +0.92 $ | -1,282 $ | 4 of 10 | 3 |

Concentration and the uncapped list (resting, reaction rows):

| row | fills | best coin-day share of the B sum | best date share | worst coin | worst date | no cap: fills · B a fill · B sum · peak |
|---|---|---|---|---|---|---|
| resting limit (the stored fill) | 3349 | 16 % | 44 % | BULLAUSDT -1,198 $ | -805 $ | 3349 · +0.57 $ · +1,913 $ · 18 |
| decay / taker | 3256 | 28 % | 50 % | BULLAUSDT -1,016 $ | -764 $ | 3256 · +0.36 $ · +1,180 $ · 18 |
| decay / maker | 3212 | 39 % | 68 % | BULLAUSDT -1,034 $ | -764 $ | 3212 · +0.27 $ · +856 $ · 18 |
| flip / taker | 3251 | 36 % | 64 % | BULLAUSDT -1,013 $ | -777 $ | 3251 · +0.28 $ · +916 $ · 17 |
| flip / maker | 3216 | 50 % | 88 % | BULLAUSDT -1,100 $ | -762 $ | 3216 · +0.21 $ · +666 $ · 17 |
| repeat / taker | 2141 | 73 % | 115 % | BULLAUSDT -810 $ | -771 $ | 2141 · +0.21 $ · +440 $ · 16 |
| repeat / maker | 2103 | 87 % | 150 % | BULLAUSDT -845 $ | -766 $ | 2103 · +0.18 $ · +384 $ · 16 |
| turn / taker | 3260 | – | – | BULLAUSDT -1,324 $ | -760 $ | 3260 · -1.26 $ · -4,107 $ · 18 |
| turn / maker | 3236 | – | – | BULLAUSDT -1,844 $ | -771 $ | 3236 · -4.42 $ · -14,287 $ · 18 |

Without the best coin-days of the RESTING row (ARIAUSDT 2026-04-09 +310 $, SIRENUSDT 2026-04-04 +294 $, GUAUSDT 2026-08-22 +270 $): B sums of the capped lists of P, the fills of those coin-days taken out (no re-admission):

| row | all | without the best | without the best 3 | without its own best 3 coin-days |
|---|---|---|---|---|
| resting limit (the stored fill) | +1,913 $ | +1,603 $ | +1,039 $ | +1,039 $ |
| decay / taker | +1,180 $ | +847 $ | +452 $ | +244 $ |
| decay / maker | +856 $ | +523 $ | +104 $ | -79 $ |
| flip / taker | +916 $ | +604 $ | +216 $ | -4 $ |
| flip / maker | +666 $ | +361 $ | +16 $ | -249 $ |
| repeat / taker | +440 $ | +117 $ | -229 $ | -350 $ |
| repeat / maker | +384 $ | +49 $ | -316 $ | -428 $ |
| turn / taker | -4,107 $ | -4,372 $ | -4,754 $ | -4,896 $ |
| turn / maker | -14,287 $ | -14,517 $ | -14,843 $ | -14,922 $ |
| wait 0.5 s / taker | +943 $ | +598 $ | +193 $ | +3 $ |
| wait 0.5 s / maker | +728 $ | +382 $ | -37 $ | -210 $ |
| wait 1 s / taker | +756 $ | +438 $ | +91 $ | -131 $ |
| wait 1 s / maker | +674 $ | +352 $ | -23 $ | -215 $ |

**The reading rule on each reaction row** (B sums under the cap of 25, $; the resting row of the class: H1c +1,771, a +1,251, W -1,109, P +1,913):

| row | H1c | a | W | P | its wait-only twin, P | above the resting sum and above zero in H1c, a, W | above the twin on P | held |
|---|---|---|---|---|---|---|---|---|
| decay / taker | +1,445 (1195) | +1,113 (1667) | -1,378 (394) | +1,180 (3256) | +943 | no (H1c n, a n, W n) | yes | **not held** |
| decay / maker | +1,280 (1183) | +958 (1638) | -1,382 (391) | +856 (3212) | +728 | no (H1c n, a n, W n) | yes | **not held** |
| flip / taker | +1,060 (1195) | +1,303 (1662) | -1,447 (394) | +916 (3251) | +756 | no (H1c n, a y, W n) | yes | **not held** |
| flip / maker | +977 (1181) | +1,238 (1649) | -1,549 (386) | +666 (3216) | +674 | no (H1c n, a n, W n) | no | **not held** |
| repeat / taker | +68 (771) | +1,203 (1085) | -832 (285) | +440 (2141) | +943 | no (H1c n, a n, W n) | no | **not held** |
| repeat / maker | +144 (760) | +1,051 (1061) | -811 (282) | +384 (2103) | +728 | no (H1c n, a n, W n) | no | **not held** |
| turn / taker | -544 (1194) | -1,796 (1674) | -1,766 (392) | -4,107 (3260) | +943 | no (H1c n, a n, W n) | no | **not held** |
| turn / maker | -3,722 (1189) | -7,337 (1657) | -3,228 (390) | -14,287 (3236) | +728 | no (H1c n, a n, W n) | no | **not held** |

Rows held: 0 of 8; without the twin condition 0 of 8.

## 4. ALL — ALL FILLS (the registered row's touches): P, cap 25, line B at 500 $ (измерено for the tape; line B is модель)

**The resting limit, the reaction rows, their wait-only twins (the grid delay nearest to the median delay of the reaction) and their shifted twins**

| row | touches entered of the class (no cap) | fills (cap 25) | net % of the limit a fill [coin-days] [dates] | line B at 500 $ a fill [coin-days] [dates] | line A a fill | B sum | months with B sum > 0 | label |
|---|---|---|---|---|---|---|---|---|
| resting limit (the stored fill) | 6744 of 6744 | 6273 | +0.721 % [+0.466, +1.010] [+0.445, +1.011] | +1.36 $ [+0.49, +2.33] [+0.36, +2.34] | +2.92 $ | +8,501 $ | 7 of 10 | 1 |
| decay / taker | 6422 of 6744 | 6024 | +0.471 % [+0.302, +0.642] [+0.287, +0.652] | +0.89 $ [+0.16, +1.62] [+0.07, +1.70] | +2.07 $ | +5,355 $ | 7 of 10 | 1 |
| decay / maker | 6312 of 6744 | 5939 | +0.427 % [+0.264, +0.593] [+0.246, +0.603] | +0.71 $ [-0.03, +1.45] [-0.10, +1.51] | +1.88 $ | +4,218 $ | 7 of 10 | 2 |
| flip / taker | 6415 of 6744 | 6018 | +0.456 % [+0.301, +0.613] [+0.282, +0.624] | +0.87 $ [+0.18, +1.59] [+0.07, +1.65] | +2.02 $ | +5,223 $ | 7 of 10 | 1 |
| flip / maker | 6307 of 6744 | 5931 | +0.429 % [+0.273, +0.588] [+0.252, +0.600] | +0.77 $ [+0.05, +1.50] [-0.05, +1.56] | +1.90 $ | +4,554 $ | 7 of 10 | 2 |
| repeat / taker | 4178 of 6744 | 3902 | +0.363 % [+0.138, +0.583] [+0.137, +0.585] | +0.52 $ [-0.49, +1.53] [-0.54, +1.57] | +1.60 $ | +2,014 $ | 6 of 10 | 2 |
| repeat / maker | 4082 of 6744 | 3814 | +0.351 % [+0.123, +0.579] [+0.116, +0.590] | +0.49 $ [-0.54, +1.54] [-0.62, +1.60] | +1.56 $ | +1,872 $ | 7 of 10 | 2 |
| turn / taker | 6449 of 6744 | 6027 | +0.164 % [-0.010, +0.341] [-0.023, +0.343] | -0.63 $ [-1.36, +0.08] [-1.44, +0.11] | +0.58 $ | -3,827 $ | 4 of 10 | 3 |
| turn / maker | 6391 of 6744 | 5975 | -0.535 % [-0.706, -0.365] [-0.718, -0.361] | -3.81 $ [-4.55, -3.07] [-4.61, -3.05] | -2.79 $ | -22,736 $ | 0 of 10 | 3 |

Wait-only twins (the delay of the grid nearest to the reaction's median: decay 0.5 s, flip 1 s, repeat 1 s, turn 0.5 s):

| row | touches entered of the class (no cap) | fills (cap 25) | net % of the limit a fill [coin-days] [dates] | line B at 500 $ a fill [coin-days] [dates] | line A a fill | B sum | months with B sum > 0 | label |
|---|---|---|---|---|---|---|---|---|
| wait 0.5 s / taker | 6431 of 6744 | 6029 | +0.464 % [+0.294, +0.635] [+0.277, +0.644] | +0.85 $ [+0.12, +1.59] [+0.02, +1.67] | +2.04 $ | +5,134 $ | 7 of 10 | 1 |
| wait 0.5 s / maker | 6322 of 6744 | 5945 | +0.425 % [+0.259, +0.590] [+0.245, +0.601] | +0.69 $ [-0.04, +1.43] [-0.13, +1.50] | +1.86 $ | +4,120 $ | 7 of 10 | 2 |
| wait 1 s / taker | 6409 of 6744 | 6017 | +0.445 % [+0.281, +0.608] [+0.266, +0.616] | +0.81 $ [+0.09, +1.54] [+0.01, +1.58] | +1.98 $ | +4,847 $ | 7 of 10 | 1 |
| wait 1 s / maker | 6315 of 6744 | 5940 | +0.420 % [+0.260, +0.584] [+0.243, +0.591] | +0.74 $ [+0.02, +1.48] [-0.06, +1.52] | +1.88 $ | +4,404 $ | 7 of 10 | 2 |

Shifted twins (the reaction delay of another touch of the same coin-day):

| row | touches entered of the class (no cap) | fills (cap 25) | net % of the limit a fill [coin-days] [dates] | line B at 500 $ a fill [coin-days] [dates] | line A a fill | B sum | months with B sum > 0 | label |
|---|---|---|---|---|---|---|---|---|
| decay / taker shifted | 4505 of 6744 | 4345 | +0.425 % [+0.203, +0.657] [+0.177, +0.663] | +0.54 $ [-0.44, +1.56] [-0.55, +1.60] | +1.87 $ | +2,359 $ | 6 of 10 | 2 |
| decay / maker shifted | 4423 of 6744 | 4285 | +0.383 % [+0.172, +0.602] [+0.136, +0.622] | +0.36 $ [-0.61, +1.35] [-0.73, +1.44] | +1.68 $ | +1,560 $ | 6 of 10 | 2 |
| flip / taker shifted | 4491 of 6744 | 4327 | +0.386 % [+0.176, +0.602] [+0.148, +0.610] | +0.39 $ [-0.57, +1.36] [-0.68, +1.41] | +1.69 $ | +1,672 $ | 6 of 10 | 2 |
| flip / maker shifted | 4414 of 6744 | 4269 | +0.362 % [+0.151, +0.575] [+0.120, +0.596] | +0.33 $ [-0.65, +1.31] [-0.77, +1.39] | +1.60 $ | +1,397 $ | 5 of 10 | 2 |
| repeat / taker shifted | 3807 of 6744 | 3698 | +0.282 % [+0.047, +0.524] [+0.016, +0.537] | -0.02 $ [-1.07, +1.05] [-1.20, +1.12] | +1.26 $ | -79 $ | 5 of 10 | 3 |
| repeat / maker shifted | 3729 of 6744 | 3627 | +0.229 % [-0.007, +0.468] [-0.040, +0.491] | -0.24 $ [-1.32, +0.84] [-1.46, +0.93] | +1.04 $ | -877 $ | 4 of 10 | 3 |
| turn / taker shifted | 4539 of 6744 | 4353 | +0.321 % [+0.070, +0.598] [+0.042, +0.592] | -0.04 $ [-1.09, +1.05] [-1.22, +1.06] | +1.32 $ | -195 $ | 5 of 10 | 3 |
| turn / maker shifted | 4377 of 6744 | 4226 | +0.317 % [+0.089, +0.553] [+0.063, +0.555] | -0.01 $ [-1.00, +1.01] [-1.13, +1.04] | +1.33 $ | -35 $ | 4 of 10 | 3 |

Concentration and the uncapped list (resting, reaction rows):

| row | fills | best coin-day share of the B sum | best date share | worst coin | worst date | no cap: fills · B a fill · B sum · peak |
|---|---|---|---|---|---|---|
| resting limit (the stored fill) | 6273 | 27 % | 28 % | BULLAUSDT -1,150 $ | -805 $ | 6744 · +2.48 $ · +16,749 $ · 144 |
| decay / taker | 6024 | 10 % | 13 % | BULLAUSDT -965 $ | -775 $ | 6422 · +1.59 $ · +10,219 $ · 143 |
| decay / maker | 5939 | 8 % | 16 % | BULLAUSDT -983 $ | -775 $ | 6312 · +1.50 $ · +9,453 $ · 142 |
| flip / taker | 6018 | 7 % | 13 % | BULLAUSDT -975 $ | -777 $ | 6415 · +1.69 $ · +10,817 $ · 143 |
| flip / maker | 5931 | 8 % | 15 % | BULLAUSDT -1,069 $ | -762 $ | 6307 · +1.60 $ · +10,117 $ · 142 |
| repeat / taker | 3902 | 16 % | 29 % | BULLAUSDT -839 $ | -771 $ | 4178 · +1.53 $ · +6,383 $ · 123 |
| repeat / maker | 3814 | 18 % | 33 % | BULLAUSDT -893 $ | -766 $ | 4082 · +1.80 $ · +7,363 $ · 122 |
| turn / taker | 6027 | – | – | BULLAUSDT -1,310 $ | -825 $ | 6449 · +0.09 $ · +604 $ · 145 |
| turn / maker | 5975 | – | – | BULLAUSDT -1,942 $ | -1,091 $ | 6391 · -3.00 $ · -19,150 $ · 144 |

Without the best coin-days of the RESTING row (HFTUSDT 2026-08-07 +2,254 $, MITOUSDT 2026-10-23 +367 $, ARIAUSDT 2026-04-09 +310 $): B sums of the capped lists of P, the fills of those coin-days taken out (no re-admission):

| row | all | without the best | without the best 3 | without its own best 3 coin-days |
|---|---|---|---|---|
| resting limit (the stored fill) | +8,501 $ | +6,247 $ | +5,570 $ | +5,570 $ |
| decay / taker | +5,355 $ | +4,793 $ | +4,453 $ | +4,095 $ |
| decay / maker | +4,218 $ | +4,083 $ | +3,736 $ | +3,249 $ |
| flip / taker | +5,223 $ | +5,061 $ | +4,749 $ | +4,217 $ |
| flip / maker | +4,554 $ | +4,485 $ | +4,180 $ | +3,556 $ |
| repeat / taker | +2,014 $ | +2,007 $ | +1,685 $ | +1,225 $ |
| repeat / maker | +1,872 $ | +2,035 $ | +1,700 $ | +1,061 $ |
| turn / taker | -3,827 $ | -4,634 $ | -4,906 $ | -5,171 $ |
| turn / maker | -22,736 $ | -23,387 $ | -23,624 $ | -23,846 $ |
| wait 0.5 s / taker | +5,134 $ | +4,571 $ | +4,219 $ | +3,854 $ |
| wait 0.5 s / maker | +4,120 $ | +3,983 $ | +3,623 $ | +3,138 $ |
| wait 1 s / taker | +4,847 $ | +4,504 $ | +4,186 $ | +3,831 $ |
| wait 1 s / maker | +4,404 $ | +4,285 $ | +3,956 $ | +3,414 $ |

## 5. By depth of the level (uncapped lists of P: touches entered · line B a fill · B sum)

**rare**

| row | 4 – 6 % | 6 – 10 % | >= 10 % |
|---|---|---|---|
| resting limit (the stored fill) | 2325 · +1.88 $ · +4,361 $ | 839 · +5.61 $ · +4,706 $ | 231 · +24.97 $ · +5,768 $ |
| decay / taker | 2192 · +1.47 $ · +3,224 $ | 780 · +3.97 $ · +3,099 $ | 194 · +14.00 $ · +2,716 $ |
| decay / maker | 2154 · +1.45 $ · +3,129 $ | 762 · +3.90 $ · +2,974 $ | 184 · +13.55 $ · +2,493 $ |
| flip / taker | 2192 · +1.59 $ · +3,477 $ | 782 · +4.60 $ · +3,594 $ | 190 · +14.89 $ · +2,830 $ |
| flip / maker | 2147 · +1.55 $ · +3,329 $ | 764 · +4.50 $ · +3,435 $ | 180 · +14.93 $ · +2,687 $ |
| repeat / taker | 1415 · +1.75 $ · +2,476 $ | 512 · +4.45 $ · +2,276 $ | 110 · +10.83 $ · +1,191 $ |
| repeat / maker | 1374 · +2.07 $ · +2,850 $ | 501 · +5.60 $ · +2,805 $ | 104 · +12.74 $ · +1,325 $ |
| turn / taker | 2208 · +0.42 $ · +937 $ | 784 · +2.45 $ · +1,919 $ | 197 · +9.42 $ · +1,855 $ |
| turn / maker | 2184 · -2.36 $ · -5,145 $ | 777 · -1.06 $ · -820 $ | 194 · +5.68 $ · +1,102 $ |

**often**

| row | 4 – 6 % | 6 – 10 % | >= 10 % |
|---|---|---|---|
| resting limit (the stored fill) | 2331 · +0.24 $ · +562 $ | 827 · +0.89 $ · +733 $ | 191 · +3.23 $ · +617 $ |
| decay / taker | 2266 · +0.09 $ · +206 $ | 807 · +0.74 $ · +598 $ | 183 · +2.06 $ · +376 $ |
| decay / maker | 2241 · +0.03 $ · +78 $ | 792 · +0.51 $ · +401 $ | 179 · +2.10 $ · +377 $ |
| flip / taker | 2264 · -0.05 $ · -122 $ | 805 · +0.55 $ · +439 $ | 182 · +3.29 $ · +599 $ |
| flip / maker | 2241 · -0.11 $ · -236 $ | 796 · +0.46 $ · +362 $ | 179 · +3.01 $ · +540 $ |
| repeat / taker | 1500 · -0.39 $ · -590 $ | 518 · +1.06 $ · +552 $ | 123 · +3.89 $ · +478 $ |
| repeat / maker | 1471 · -0.51 $ · -743 $ | 511 · +1.18 $ · +605 $ | 121 · +4.32 $ · +522 $ |
| turn / taker | 2269 · -1.09 $ · -2,480 $ | 807 · -1.38 $ · -1,114 $ | 184 · -2.78 $ · -512 $ |
| turn / maker | 2251 · -4.08 $ · -9,181 $ | 803 · -4.57 $ · -3,672 $ | 182 · -7.88 $ · -1,434 $ |

## 6. What a reaction keeps and what it lets in (uncapped lists of P)

**rare**: the resting limit has 131 time-outs at net <= −10 % of the limit (-10,820 $) and 979 exits at the centre later than 10 s after the fill (+21,500 $).

| row | deep time-outs still entered · their B sum | slow wins kept · their B sum | entry price against the level, slow wins kept (bps: median · mean) | all entered · B sum |
|---|---|---|---|---|
| decay / taker | 128 · -10,153 $ | 968 · +19,589 $ | +40 · +58 | 3166 · +9,039 $ |
| decay / maker | 128 · -10,132 $ | 941 · +19,436 $ | +33 · +50 | 3100 · +8,596 $ |
| flip / taker | 128 · -9,576 $ | 967 · +19,529 $ | +51 · +58 | 3164 · +9,901 $ |
| flip / maker | 128 · -9,567 $ | 942 · +19,367 $ | +48 · +52 | 3091 · +9,451 $ |
| repeat / taker | 114 · -8,681 $ | 583 · +12,873 $ | +0 · +14 | 2037 · +5,944 $ |
| repeat / maker | 114 · -8,708 $ | 558 · +13,072 $ | -20 · -21 | 1979 · +6,979 $ |
| turn / taker | 125 · -9,517 $ | 968 · +18,204 $ | +71 · +83 | 3189 · +4,710 $ |
| turn / maker | 125 · -9,996 $ | 952 · +15,691 $ | +114 · +146 | 3155 · -4,863 $ |

**often**: the resting limit has 231 time-outs at net <= −10 % of the limit (-18,762 $) and 1110 exits at the centre later than 10 s after the fill (+24,073 $).

| row | deep time-outs still entered · their B sum | slow wins kept · their B sum | entry price against the level, slow wins kept (bps: median · mean) | all entered · B sum |
|---|---|---|---|---|
| decay / taker | 225 · -17,142 $ | 1097 · +22,108 $ | +40 · +40 | 3256 · +1,180 $ |
| decay / maker | 225 · -17,124 $ | 1068 · +21,725 $ | +40 · +38 | 3212 · +856 $ |
| flip / taker | 225 · -16,715 $ | 1097 · +21,882 $ | +52 · +48 | 3251 · +916 $ |
| flip / maker | 225 · -16,683 $ | 1076 · +21,550 $ | +51 · +48 | 3216 · +666 $ |
| repeat / taker | 204 · -14,841 $ | 653 · +15,521 $ | -20 · -22 | 2141 · +440 $ |
| repeat / maker | 204 · -14,749 $ | 631 · +15,188 $ | -24 · -28 | 2103 · +384 $ |
| turn / taker | 224 · -17,605 $ | 1097 · +21,070 $ | +70 · +60 | 3260 · -4,107 $ |
| turn / maker | 224 · -18,410 $ | 1082 · +18,254 $ | +113 · +120 | 3236 · -14,287 $ |

## 7. The shuffle nulls (2000 random thinnings of the class's touches to each row's entered size per sample, cap of 25)

**Null 1 — the class's RESTING touches thinned at random (the resting entry at the level): does the row beat a random sample of the same size of what the resting limit takes?**

| class | row | observed B a fill · P sum | null: B a fill mean · share at or above | null: P sum mean · share at or above | the null holds the rule (above the resting sum and zero in H1c, a, W) |
|---|---|---|---|---|---|
| rare | decay / taker | +1.65 $ · +4,677 $ | +2.60 $ · 100.0 % | +7,319 $ · 100.0 % | 2.4 % of the draws |
| rare | decay / maker | +1.50 $ · +4,183 $ | +2.60 $ · 100.0 % | +7,185 $ · 100.0 % | 1.7 % of the draws |
| rare | flip / taker | +1.81 $ · +5,141 $ | +2.59 $ · 100.0 % | +7,291 $ · 100.0 % | 2.8 % of the draws |
| rare | flip / maker | +1.72 $ · +4,777 $ | +2.61 $ · 100.0 % | +7,186 $ · 100.0 % | 1.7 % of the draws |
| rare | repeat / taker | +1.28 $ · +2,335 $ | +2.89 $ · 100.0 % | +5,346 $ · 100.0 % | 0.0 % of the draws |
| rare | repeat / maker | +1.32 $ · +2,345 $ | +2.89 $ · 100.0 % | +5,211 $ · 100.0 % | 0.0 % of the draws |
| rare | turn / taker | +0.26 $ · +752 $ | +2.59 $ · 100.0 % | +7,336 $ · 100.0 % | 2.2 % of the draws |
| rare | turn / maker | -2.89 $ · -8,120 $ | +2.59 $ · 100.0 % | +7,273 $ · 100.0 % | 1.8 % of the draws |
| rare | rows holding the rule's sum conditions: observed 0 of 8 | | | | the null holds 0.12 rows on average, 11.8 % of the draws hold at least 1 |
| often | decay / taker | +0.36 $ · +1,180 $ | +0.57 $ · 99.4 % | +1,841 $ · 99.4 % | 0.0 % of the draws |
| often | decay / maker | +0.27 $ · +856 $ | +0.56 $ · 99.9 % | +1,814 $ · 99.9 % | 0.0 % of the draws |
| often | flip / taker | +0.28 $ · +916 $ | +0.57 $ · 100.0 % | +1,846 $ · 100.0 % | 0.0 % of the draws |
| often | flip / maker | +0.21 $ · +666 $ | +0.57 $ · 100.0 % | +1,832 $ · 100.0 % | 0.0 % of the draws |
| often | repeat / taker | +0.21 $ · +440 $ | +0.55 $ · 80.0 % | +1,167 $ · 80.0 % | 0.0 % of the draws |
| often | repeat / maker | +0.18 $ · +384 $ | +0.51 $ · 77.8 % | +1,072 $ · 77.8 % | 0.0 % of the draws |
| often | turn / taker | -1.26 $ · -4,107 $ | +0.57 $ · 100.0 % | +1,861 $ · 100.0 % | 0.0 % of the draws |
| often | turn / maker | -4.42 $ · -14,287 $ | +0.57 $ · 100.0 % | +1,842 $ · 100.0 % | 0.0 % of the draws |
| often | rows holding the rule's sum conditions: observed 0 of 8 | | | | the null holds 0.00 rows on average, 0.0 % of the draws hold at least 1 |

**Null 2 — the row's wait-only twin (the same delay, no condition) thinned at random: does the reaction pick better touches than a random sample of the same size of the touches the wait takes?**

| class | row | observed B a fill · P sum | its wait twin, all its fills: B a fill · P sum | null: B a fill mean · share at or above | null: P sum mean · share at or above |
|---|---|---|---|---|---|
| rare | decay / taker | +1.65 $ · +4,677 $ | +1.64 $ · +4,658 $ | +1.64 $ · 31.4 % | +4,650 $ · 28.6 % |
| rare | decay / maker | +1.50 $ · +4,183 $ | +1.49 $ · +4,156 $ | +1.49 $ · 25.0 % | +4,153 $ · 21.2 % |
| rare | flip / taker | +1.81 $ · +5,141 $ | +1.63 $ · +4,606 $ | +1.63 $ · 0.0 % | +4,606 $ · 0.0 % |
| rare | flip / maker | +1.72 $ · +4,777 $ | +1.61 $ · +4,499 $ | +1.61 $ · 0.7 % | +4,494 $ · 0.8 % |
| rare | repeat / taker | +1.28 $ · +2,335 $ | +1.63 $ · +4,606 $ | +1.85 $ · 93.2 % | +3,462 $ · 94.7 % |
| rare | repeat / maker | +1.32 $ · +2,345 $ | +1.61 $ · +4,499 $ | +1.81 $ · 89.8 % | +3,304 $ · 91.0 % |
| rare | turn / taker | +0.26 $ · +752 $ | +1.64 $ · +4,658 $ | +1.64 $ · 100.0 % | +4,651 $ · 100.0 % |
| rare | turn / maker | -2.89 $ · -8,120 $ | +1.49 $ · +4,156 $ | +1.49 $ · 100.0 % | +4,156 $ · 100.0 % |
| often | decay / taker | +0.36 $ · +1,180 $ | +0.29 $ · +943 $ | +0.29 $ · 0.4 % | +940 $ · 0.4 % |
| often | decay / maker | +0.27 $ · +856 $ | +0.23 $ · +728 $ | +0.23 $ · 8.1 % | +725 $ · 8.1 % |
| often | flip / taker | +0.28 $ · +916 $ | +0.23 $ · +756 $ | +0.23 $ · 0.8 % | +754 $ · 0.8 % |
| often | flip / maker | +0.21 $ · +666 $ | +0.21 $ · +674 $ | +0.21 $ · 54.9 % | +690 $ · 54.2 % |
| often | repeat / taker | +0.21 $ · +440 $ | +0.29 $ · +943 $ | +0.25 $ · 53.3 % | +532 $ · 53.3 % |
| often | repeat / maker | +0.18 $ · +384 $ | +0.23 $ · +728 $ | +0.17 $ · 47.0 % | +348 $ · 47.0 % |
| often | turn / taker | -1.26 $ · -4,107 $ | +0.29 $ · +943 $ | +0.29 $ · 100.0 % | +951 $ · 100.0 % |
| often | turn / maker | -4.42 $ · -14,287 $ | +0.23 $ · +728 $ | +0.23 $ · 100.0 % | +731 $ · 100.0 % |

## 8. Per coin (P, cap 25, line B at 500 $; shared parameters, the baseline; **the per-coin fit in the moment is NOT in this count**)

**rare**: 375 coins with a resting fill; coins UP / DOWN / equal against the resting limit (the reaction row's B sum on the coin above / below / equal to the resting row's, over the coins with a resting fill), and the coins above zero:

| row | coins up | coins down | equal | coins above zero (resting: 246) | coins entered |
|---|---|---|---|---|---|
| decay / taker | 142 | 233 | 0 | 236 | 373 |
| decay / maker | 136 | 239 | 0 | 239 | 375 |
| flip / taker | 144 | 231 | 0 | 242 | 374 |
| flip / maker | 154 | 221 | 0 | 238 | 370 |
| repeat / taker | 138 | 237 | 0 | 210 | 347 |
| repeat / maker | 146 | 229 | 0 | 216 | 346 |
| turn / taker | 76 | 299 | 0 | 212 | 375 |
| turn / maker | 40 | 335 | 0 | 166 | 374 |

**often**: 137 coins with a resting fill; coins UP / DOWN / equal against the resting limit (the reaction row's B sum on the coin above / below / equal to the resting row's, over the coins with a resting fill), and the coins above zero:

| row | coins up | coins down | equal | coins above zero (resting: 86) | coins entered |
|---|---|---|---|---|---|
| decay / taker | 51 | 86 | 0 | 81 | 137 |
| decay / maker | 52 | 85 | 0 | 79 | 136 |
| flip / taker | 50 | 87 | 0 | 81 | 137 |
| flip / maker | 53 | 84 | 0 | 81 | 137 |
| repeat / taker | 55 | 82 | 0 | 69 | 128 |
| repeat / maker | 56 | 81 | 0 | 70 | 127 |
| turn / taker | 23 | 114 | 0 | 66 | 137 |
| turn / maker | 8 | 128 | 1 | 44 | 137 |

**all**: 374 coins with a resting fill; coins UP / DOWN / equal against the resting limit (the reaction row's B sum on the coin above / below / equal to the resting row's, over the coins with a resting fill), and the coins above zero:

| row | coins up | coins down | equal | coins above zero (resting: 246) | coins entered |
|---|---|---|---|---|---|
| decay / taker | 140 | 234 | 0 | 236 | 372 |
| decay / maker | 134 | 240 | 0 | 237 | 373 |
| flip / taker | 137 | 237 | 0 | 242 | 372 |
| flip / maker | 144 | 230 | 0 | 236 | 369 |
| repeat / taker | 136 | 238 | 0 | 207 | 347 |
| repeat / maker | 141 | 233 | 0 | 205 | 344 |
| turn / taker | 72 | 302 | 0 | 210 | 375 |
| turn / maker | 36 | 338 | 0 | 159 | 373 |

The 25 coins with the most resting fills (all fills; the class of a coin changes from day to day): fills · resting B sum | decay / taker | flip / taker | flip / taker against resting

| coin | resting fills · B sum | decay / taker fills · B sum | flip / taker fills · B sum | flip / taker vs resting |
|---|---|---|---|---|
| ESPORTSUSDT | 197 · +47 $ | 194 · +480 $ | 194 · +419 $ | up (+372 $) |
| AKEUSDT | 188 · +471 $ | 186 · +313 $ | 186 · +278 $ | down (-193 $) |
| BULLAUSDT | 175 · -1,150 $ | 171 · -965 $ | 171 · -975 $ | up (+175 $) |
| AIOTUSDT | 137 · +65 $ | 135 · +164 $ | 135 · +114 $ | up (+49 $) |
| AGTUSDT | 133 · -122 $ | 119 · -39 $ | 119 · -28 $ | up (+94 $) |
| SIRENUSDT | 131 · +167 $ | 131 · +145 $ | 132 · +99 $ | down (-67 $) |
| LABUSDT | 129 · -412 $ | 129 · -411 $ | 129 · -384 $ | up (+29 $) |
| EVAAUSDT | 128 · +387 $ | 128 · +262 $ | 128 · +226 $ | down (-161 $) |
| RAVEUSDT | 114 · +115 $ | 111 · +15 $ | 114 · +115 $ | up (+1 $) |
| 龙虾USDT | 110 · +345 $ | 110 · +163 $ | 110 · +108 $ | down (-237 $) |
| BTWUSDT | 110 · +490 $ | 101 · +327 $ | 101 · +256 $ | down (-234 $) |
| BSBUSDT | 102 · +9 $ | 102 · -239 $ | 102 · -183 $ | down (-192 $) |
| QUSDT | 97 · -59 $ | 95 · -60 $ | 95 · +56 $ | up (+115 $) |
| VELVETUSDT | 96 · -168 $ | 95 · -86 $ | 95 · -195 $ | down (-27 $) |
| BLESSUSDT | 96 · -524 $ | 96 · -457 $ | 96 · -467 $ | up (+57 $) |
| UAIUSDT | 95 · -897 $ | 84 · -894 $ | 84 · -863 $ | up (+34 $) |
| AINUSDT | 91 · -239 $ | 90 · -196 $ | 89 · -184 $ | up (+55 $) |
| GUAUSDT | 88 · +425 $ | 82 · +658 $ | 82 · +604 $ | up (+178 $) |
| MITOUSDT | 88 · +422 $ | 6 · +52 $ | 5 · +44 $ | down (-378 $) |
| JCTUSDT | 75 · +332 $ | 75 · +299 $ | 75 · +301 $ | down (-32 $) |
| BRUSDT | 71 · -252 $ | 67 · -354 $ | 67 · -338 $ | down (-86 $) |
| LYNUSDT | 67 · -473 $ | 67 · -450 $ | 67 · -492 $ | down (-18 $) |
| ARIAUSDT | 66 · +179 $ | 66 · +251 $ | 65 · +245 $ | up (+66 $) |
| HFTUSDT | 65 · +2,275 $ | 36 · +577 $ | 31 · +178 $ | down (-2,097 $) |
| TAKEUSDT | 64 · -315 $ | 62 · -171 $ | 62 · -78 $ | up (+237 $) |

## 9. The whole wait-only grid (every touch still open at touch + w, no condition; P, cap 25, B sum · fills · B a fill)

| class | delay | taker | maker |
|---|---|---|---|
| rare | 0.5 s | +4,658 $ · 2841 · +1.64 $ | +4,156 $ · 2796 · +1.49 $ |
| rare | 1 s | +4,606 $ · 2833 · +1.63 $ | +4,499 $ · 2791 · +1.61 $ |
| rare | 2 s | +4,535 $ · 2824 · +1.61 $ | +4,239 $ · 2778 · +1.53 $ |
| rare | 5 s | +2,835 $ · 2799 · +1.01 $ | +2,602 $ · 2753 · +0.95 $ |
| rare | 10 s | +3,069 $ · 2788 · +1.10 $ | +3,032 $ · 2747 · +1.10 $ |
| rare | 30 s | +2,083 $ · 2721 · +0.77 $ | +2,060 $ · 2692 · +0.77 $ |
| rare | 60 s | +1,566 $ · 2630 · +0.60 $ | +1,272 $ · 2595 · +0.49 $ |
| rare | 120 s | +1,614 $ · 2499 · +0.65 $ | +1,588 $ · 2479 · +0.64 $ |
| rare | 300 s | +136 $ · 2241 · +0.06 $ | +11 $ · 2210 · +0.00 $ |
| often | 0.5 s | +943 $ · 3259 · +0.29 $ | +728 $ · 3221 · +0.23 $ |
| often | 1 s | +756 $ · 3254 · +0.23 $ | +674 $ · 3219 · +0.21 $ |
| often | 2 s | +469 $ · 3249 · +0.14 $ | +297 $ · 3209 · +0.09 $ |
| often | 5 s | -78 $ · 3235 · -0.02 $ | -226 $ · 3198 · -0.07 $ |
| often | 10 s | -502 $ · 3221 · -0.16 $ | -899 $ · 3186 · -0.28 $ |
| often | 30 s | -748 $ · 3140 · -0.24 $ | -980 $ · 3099 · -0.32 $ |
| often | 60 s | -1,788 $ · 2994 · -0.60 $ | -2,039 $ · 2960 · -0.69 $ |
| often | 120 s | -3,493 $ · 2785 · -1.25 $ | -3,663 $ · 2749 · -1.33 $ |
| often | 300 s | -848 $ · 2435 · -0.35 $ | -1,057 $ · 2405 · -0.44 $ |
| all | 0.5 s | +5,134 $ · 6029 · +0.85 $ | +4,120 $ · 5945 · +0.69 $ |
| all | 1 s | +4,847 $ · 6017 · +0.81 $ | +4,404 $ · 5940 · +0.74 $ |
| all | 2 s | +4,255 $ · 6007 · +0.71 $ | +3,698 $ · 5923 · +0.62 $ |
| all | 5 s | +1,820 $ · 5971 · +0.30 $ | +1,348 $ · 5890 · +0.23 $ |
| all | 10 s | +1,282 $ · 5945 · +0.22 $ | +677 $ · 5867 · +0.12 $ |
| all | 30 s | -80 $ · 5799 · -0.01 $ | -200 $ · 5732 · -0.03 $ |
| all | 60 s | -1,338 $ · 5568 · -0.24 $ | -1,824 $ · 5501 · -0.33 $ |
| all | 120 s | -2,518 $ · 5240 · -0.48 $ | -2,589 $ · 5188 · -0.50 $ |
| all | 300 s | -605 $ · 4636 · -0.13 $ | -990 $ · 4577 · -0.22 $ |


Wall of this aggregation 126 s.
