# TK-1125, the coin's own fill history as the mode switch: a count on the stored events (17.12.2026)

Owner words: «как критик вернется - бери в разработку» · «вообще я думаю что надо поискать и те монеты где можно будет заранее выставляться на возврат. а где виртуальными лимитками».

Read-only arithmetic on the stored events (`/data/tk1125/out-win`, `out-p5`, `out-p4`), the cache of `coin_mode.py build`; no tape, no new fill, no date after 13.12.2026, nothing registered. Every row is a description of seen data or of the window already read (L-1010), a lead, not a trial of a registered protocol. Labels: fills and net % — измерено (stored events); $ at a 500 $ limit (lines A / B) — модель; intervals — измерено (90 % percentile bootstrap, 4 000 resamples, over [coin-days] [dates]).

## 0. What is counted, and the reading rule (written before the numbers; the rule is evaluated by code in § 3)

- **The fills:** the D1 fills of the registered row (buy under, level >= 4 % from the centre, one position per rung, L 4 ms, no stop, maker 1.4 / taker 3.5 inside), the uncapped list of the three samples, 7,904 fills on 367 dates (12.12.2025 – 13.12.2026; H1 3,274, a 3,741, W 889). Line B at a 500 $ limit, the first-come cap of 25 positions open at once (`critic_pass5.cap_admit`, knowledge and cancel 8 ms late), applied to the list of the row inside each of the three sets.
- **The column the bot knows at a fill, two definitions (the first is the headline, the second is printed beside it, § A):** **count** = the coin's own D1 fills in the L days before the fill (ending 8 ms before it; the uncapped list of the stored events), L = 30 / 60 / 90; **rate** = the same count divided by the exposure (the coin's coin-days that the stored samples hold inside the same span, in days) × L, read where the exposure is at least 3 days (a number fixed after the exposure table, before any money by class; the other fills are «unclassified» and are in no row X). Why two: the stored sets are not one frame. H1 and a hold coin-days with at least one in-state minute (trailing 60-min range >= 10 %) that passes 2 – 3 had not opened — set a all of them, set i the never-opened ones, set b a draw of 2 000 — while the window holds every coin-day. Order of work: the rate (the record's spec) was run first; its exposure table and the scale difference below led to adding the raw count; both are printed in full, none dropped. **fills a stored coin-day 0.382 (H1), 0.494 (a), 0.057 (W); fills a date 19.1 / 22.5 / 29.6** (измерено). So the rate column of H1 and a is on a scale 6.7 and 8.6 times higher than the exact count of the window (per stored coin-day), while the raw count of H1 and a leaves out the fills of the coin-days outside the frame (the window has 1.5 and 1.3 times the fills a date of H1 and a, so the frame may leave out a quarter to a third of the fills of a date: догадка, not measured per coin). Neither is the bot's own number in the seen samples; the count is closer in scale, the rate is the one the record named. A lead that holds in both is less likely to be an effect of the scale.
- **The rows:** a resting limit is placed only where the column is under X, X = 5 / 10 / 20 / 30 / 50 (fills in L days), plus «none» = every classified fill (the baseline of the same fills; for the count it is the registered row). The coin with the column at or above X gets no resting order (virtual or skipped; the opposite side is § 6). The registered row «all fills» is beside every table.
- **Samples:** pooled P = H1c + a + W: 12.03 – 13.12.2026, 277 dates, full 90-day history; seen = H1c + a: 12.03 – 13.11.2026 (seen months); H1c = sets i + b, 12.03 – 31.05.2026 (81 dates, seen); a = 01.06 – 13.11.2026 (166 dates, seen); W = the window 14.11 – 13.12.2026 (30 dates, read as reported, L-1010); H1w = sets i + b, 12.12.2025 – 11.03.2026 (90 dates, seen; history shorter than 90 days). Fills before 12.03.2026 do not have the full 90-day history (the store begins 12.12.2025), so the headline samples start at 12.03.2026 and the first 90 dates are printed apart (§ 5). Months with a history shorter than L are marked † in § 4.
- **The reading rule (by code, § 3):** a lead (L, X) *holds* when line B a fill under the cap of the row X is above the row «none» of the same L (same classified fills, same cap) in each of H1c, a and W, and the neighbouring thresholds of the ladder 5 / 10 / 20 / 30 / 50 (one on each side where it exists) read the same sign in each of the three; otherwise *not held*. It is a rule of reading seen data, not a verdict and not a registration.
- **Number of rows tried (multiple comparisons):** 5 thresholds × 3 lookbacks × 2 definitions of the column = 30 candidate rows against their baselines, each read on 5 samples and 13 months; the turbo-critic's earlier class families on the same fills (5 families, 14 rows; the earlier-fills count of 50 among them) are the same family: **44 rows in all, none corrected** (the Chronicle trial counter of P-TK1125 stays 5: nothing is registered here). Turbo-critic's count (17.12.2026): rows tried in the family 44 + 15 (the ladder before the day) + 3 (the first 1 / 2 / 5 fills of a coin-day) = 62; corrected inside each family of 15 by the coin-day permutation, not across the definitions. A plus of one cell in 44 is one that luck gives in a few of them; the cells of one row are not independent (the lower thresholds nest in the higher ones).

### Distribution of the column (count, raw: the coin's D1 fills in the L days before the fill)

| L | sample | fills | median count | share under 5 / 10 / 20 / 30 / 50 | zero earlier fills |
|---|---|---|---|---|---|
| 30 | H1c | 2114 | 9 | 34 % / 51 % / 71 % / 81 % / 91 % | 10 % |
| 30 | a | 3741 | 6 | 43 % / 62 % / 78 % / 86 % / 96 % | 14 % |
| 30 | W | 889 | 4 | 52 % / 65 % / 75 % / 79 % / 92 % | 22 % |
| 30 | H1w | 1160 | 4 | 54 % / 72 % / 86 % / 91 % / 96 % | 21 % |
| 60 | H1c | 2114 | 12 | 28 % / 43 % / 64 % / 75 % / 86 % | 7 % |
| 60 | a | 3741 | 10 | 31 % / 49 % / 68 % / 78 % / 89 % | 9 % |
| 60 | W | 889 | 6 | 44 % / 59 % / 70 % / 75 % / 81 % | 13 % |
| 60 | H1w | 1160 | 5 | 48 % / 67 % / 82 % / 90 % / 95 % | 18 % |
| 90 | H1c | 2114 | 14 | 24 % / 39 % / 59 % / 72 % / 86 % | 6 % |
| 90 | a | 3741 | 13 | 25 % / 40 % / 62 % / 72 % / 84 % | 7 % |
| 90 | W | 889 | 8 | 35 % / 53 % / 67 % / 71 % / 75 % | 8 % |
| 90 | H1w | 1160 | 5 | 46 % / 65 % / 82 % / 89 % / 95 % | 18 % |

### Distribution of the column (rate: count ÷ exposure × L, exposure at least 3 days)

| L | sample | fills | classified | median exposure, days | median column | share of classified under 5 / 10 / 20 / 30 / 50 |
|---|---|---|---|---|---|---|
| 30 | H1c | 2114 | 1790 (85 %) | 10.6 | 30.0 | 9 % / 18 % / 34 % / 49 % / 69 % |
| 30 | a | 3741 | 3003 (80 %) | 7.7 | 24.0 | 10 % / 22 % / 43 % / 58 % / 77 % |
| 30 | W | 889 | 879 (99 %) | 21.9 | 6.6 | 45 % / 57 % / 68 % / 75 % / 84 % |
| 30 | H1w | 1160 | 879 (76 %) | 6.6 | 16.8 | 18 % / 33 % / 56 % / 67 % / 79 % |
| 60 | H1c | 2114 | 1964 (93 %) | 17.4 | 48.0 | 6 % / 11 % / 22 % / 33 % / 52 % |
| 60 | a | 3741 | 3422 (91 %) | 14.5 | 43.2 | 6 % / 10 % / 23 % / 35 % / 56 % |
| 60 | W | 889 | 882 (99 %) | 26.0 | 15.8 | 26 % / 40 % / 55 % / 63 % / 71 % |
| 60 | H1w | 1160 | 916 (79 %) | 8.7 | 32.1 | 12 % / 17 % / 33 % / 47 % / 66 % |
| 90 | H1c | 2114 | 2046 (97 %) | 22.1 | 61.5 | 5 % / 8 % / 17 % / 26 % / 41 % |
| 90 | a | 3741 | 3571 (95 %) | 21.0 | 60.9 | 5 % / 7 % / 14 % / 23 % / 41 % |
| 90 | W | 889 | 885 (100 %) | 31.0 | 26.5 | 15 % / 25 % / 42 % / 52 % / 62 % |
| 90 | H1w | 1160 | 916 (79 %) | 8.8 | 48.1 | 11 % / 13 % / 21 % / 33 % / 52 % |

## 1. The row of thresholds, pooled P (12.03 – 13.12.2026; seen months and the window), cap 25, line B at 500 $, column = count

### L = 30 days

| row | fills (cap 25) | net % of the limit a fill [coin-days] [dates] | line B at 500 $ a fill [coin-days] [dates] | line A a fill | B sum | months with B sum > 0 | peak open = capital at 500 $ | label |
|---|---|---|---|---|---|---|---|---|
| all fills (registered row, every fill) | 6273 | +0.721 % [+0.466, +1.010] [+0.445, +1.011] | +1.36 $ [+0.49, +2.33] [+0.36, +2.34] | +2.92 $ | +8,501 $ | 7 of 10 | 26 = 13,000 $ | 1 |
| column none (every classified fill) | 6273 | +0.721 % [+0.466, +1.010] [+0.445, +1.011] | +1.36 $ [+0.49, +2.33] [+0.36, +2.34] | +2.92 $ | +8,501 $ | 7 of 10 | 26 = 13,000 $ | 1 |
| column < 50 | 5857 | +0.619 % [+0.414, +0.842] [+0.390, +0.841] | +1.12 $ [+0.28, +1.99] [+0.18, +2.02] | +2.58 $ | +6,570 $ | 7 of 10 | 26 = 13,000 $ | 1 |
| column < 30 | 5159 | +0.585 % [+0.410, +0.764] [+0.377, +0.776] | +0.99 $ [+0.20, +1.78] [+0.04, +1.85] | +2.46 $ | +5,128 $ | 6 of 10 | 26 = 13,000 $ | 1 |
| column < 20 | 4640 | +0.577 % [+0.397, +0.759] [+0.366, +0.770] | +0.97 $ [+0.12, +1.81] [-0.01, +1.85] | +2.39 $ | +4,487 $ | 7 of 10 | 26 = 13,000 $ | 2 |
| column < 10 | 3568 | +0.592 % [+0.405, +0.775] [+0.371, +0.798] | +1.27 $ [+0.38, +2.13] [+0.24, +2.26] | +2.58 $ | +4,534 $ | 7 of 10 | 26 = 13,000 $ | 1 |
| column < 5 | 2473 | +0.745 % [+0.528, +0.954] [+0.495, +0.985] | +1.98 $ [+0.95, +2.95] [+0.83, +3.11] | +3.36 $ | +4,908 $ | 8 of 10 | 26 = 13,000 $ | 1 |

Concentration and the list before the cap:

| row | fills | best coin-day share of the B sum | best date share | worst coin | worst date | no cap: fills · B a fill · B sum · peak |
|---|---|---|---|---|---|---|
| all fills | 6273 | 27 % | 28 % | BULLAUSDT -1,150 $ | -805 $ | 6744 · +2.48 $ · +16,749 $ · 144 |
| column none | 6273 | 27 % | 28 % | BULLAUSDT -1,150 $ | -805 $ | 6744 · +2.48 $ · +16,749 $ · 144 |
| column < 50 | 5857 | 22 % | 23 % | BULLAUSDT -1,185 $ | -805 $ | 6326 · +2.35 $ · +14,876 $ · 144 |
| column < 30 | 5159 | 9 % | 12 % | UAIUSDT -887 $ | -805 $ | 5622 · +2.37 $ · +13,337 $ · 142 |
| column < 20 | 4640 | 6 % | 13 % | UAIUSDT -982 $ | -783 $ | 5096 · +2.47 $ · +12,576 $ · 139 |
| column < 10 | 3568 | 5 % | 11 % | HUSDT -631 $ | -745 $ | 3955 · +2.83 $ · +11,208 $ · 124 |
| column < 5 | 2473 | 4 % | 9 % | HUSDT -530 $ | -665 $ | 2794 · +3.82 $ · +10,667 $ · 115 |

### L = 60 days

| row | fills (cap 25) | net % of the limit a fill [coin-days] [dates] | line B at 500 $ a fill [coin-days] [dates] | line A a fill | B sum | months with B sum > 0 | peak open = capital at 500 $ | label |
|---|---|---|---|---|---|---|---|---|
| all fills (registered row, every fill) | 6273 | +0.721 % [+0.466, +1.010] [+0.445, +1.011] | +1.36 $ [+0.49, +2.33] [+0.36, +2.34] | +2.92 $ | +8,501 $ | 7 of 10 | 26 = 13,000 $ | 1 |
| column none (every classified fill) | 6273 | +0.721 % [+0.466, +1.010] [+0.445, +1.011] | +1.36 $ [+0.49, +2.33] [+0.36, +2.34] | +2.92 $ | +8,501 $ | 7 of 10 | 26 = 13,000 $ | 1 |
| column < 50 | 5424 | +0.644 % [+0.431, +0.881] [+0.403, +0.880] | +1.18 $ [+0.28, +2.09] [+0.18, +2.12] | +2.64 $ | +6,397 $ | 6 of 10 | 26 = 13,000 $ | 1 |
| column < 30 | 4710 | +0.676 % [+0.503, +0.842] [+0.474, +0.867] | +1.46 $ [+0.68, +2.21] [+0.56, +2.31] | +2.88 $ | +6,866 $ | 7 of 10 | 26 = 13,000 $ | 1 |
| column < 20 | 4099 | +0.667 % [+0.490, +0.844] [+0.458, +0.866] | +1.45 $ [+0.63, +2.25] [+0.48, +2.38] | +2.85 $ | +5,926 $ | 7 of 10 | 26 = 13,000 $ | 1 |
| column < 10 | 2932 | +0.650 % [+0.445, +0.862] [+0.397, +0.887] | +1.60 $ [+0.60, +2.59] [+0.37, +2.73] | +2.87 $ | +4,682 $ | 6 of 10 | 26 = 13,000 $ | 1 |
| column < 5 | 1894 | +0.885 % [+0.644, +1.121] [+0.584, +1.181] | +2.80 $ [+1.68, +3.90] [+1.39, +4.18] | +4.16 $ | +5,296 $ | 7 of 10 | 26 = 13,000 $ | 1 |

Concentration and the list before the cap:

| row | fills | best coin-day share of the B sum | best date share | worst coin | worst date | no cap: fills · B a fill · B sum · peak |
|---|---|---|---|---|---|---|
| all fills | 6273 | 27 % | 28 % | BULLAUSDT -1,150 $ | -805 $ | 6744 · +2.48 $ · +16,749 $ · 144 |
| column none | 6273 | 27 % | 28 % | BULLAUSDT -1,150 $ | -805 $ | 6744 · +2.48 $ · +16,749 $ · 144 |
| column < 50 | 5424 | 22 % | 24 % | BULLAUSDT -988 $ | -887 $ | 5890 · +2.49 $ · +14,668 $ · 144 |
| column < 30 | 4710 | 7 % | 9 % | UAIUSDT -734 $ | -783 $ | 5162 · +2.85 $ · +14,697 $ · 140 |
| column < 20 | 4099 | 5 % | 9 % | HUSDT -585 $ | -804 $ | 4528 · +2.94 $ · +13,329 $ · 134 |
| column < 10 | 2932 | 4 % | 14 % | HUSDT -642 $ | -765 $ | 3272 · +3.25 $ · +10,618 $ · 120 |
| column < 5 | 1894 | 3 % | 12 % | HUSDT -542 $ | -651 $ | 2140 · +4.64 $ · +9,924 $ · 109 |

### L = 90 days

| row | fills (cap 25) | net % of the limit a fill [coin-days] [dates] | line B at 500 $ a fill [coin-days] [dates] | line A a fill | B sum | months with B sum > 0 | peak open = capital at 500 $ | label |
|---|---|---|---|---|---|---|---|---|
| all fills (registered row, every fill) | 6273 | +0.721 % [+0.466, +1.010] [+0.445, +1.011] | +1.36 $ [+0.49, +2.33] [+0.36, +2.34] | +2.92 $ | +8,501 $ | 7 of 10 | 26 = 13,000 $ | 1 |
| column none (every classified fill) | 6273 | +0.721 % [+0.466, +1.010] [+0.445, +1.011] | +1.36 $ [+0.49, +2.33] [+0.36, +2.34] | +2.92 $ | +8,501 $ | 7 of 10 | 26 = 13,000 $ | 1 |
| column < 50 | 5187 | +0.735 % [+0.528, +0.957] [+0.498, +0.969] | +1.59 $ [+0.75, +2.46] [+0.63, +2.52] | +3.05 $ | +8,273 $ | 7 of 10 | 26 = 13,000 $ | 1 |
| column < 30 | 4428 | +0.690 % [+0.515, +0.867] [+0.489, +0.885] | +1.50 $ [+0.69, +2.28] [+0.60, +2.36] | +2.94 $ | +6,630 $ | 7 of 10 | 26 = 13,000 $ | 1 |
| column < 20 | 3739 | +0.681 % [+0.496, +0.863] [+0.466, +0.891] | +1.50 $ [+0.63, +2.34] [+0.51, +2.45] | +2.94 $ | +5,593 $ | 6 of 10 | 26 = 13,000 $ | 1 |
| column < 10 | 2510 | +0.718 % [+0.486, +0.946] [+0.442, +0.975] | +1.97 $ [+0.85, +3.05] [+0.66, +3.23] | +3.28 $ | +4,955 $ | 6 of 10 | 26 = 13,000 $ | 1 |
| column < 5 | 1568 | +0.897 % [+0.629, +1.155] [+0.575, +1.200] | +2.98 $ [+1.76, +4.16] [+1.48, +4.42] | +4.29 $ | +4,670 $ | 8 of 10 | 25 = 12,500 $ | 1 |

Concentration and the list before the cap:

| row | fills | best coin-day share of the B sum | best date share | worst coin | worst date | no cap: fills · B a fill · B sum · peak |
|---|---|---|---|---|---|---|
| all fills | 6273 | 27 % | 28 % | BULLAUSDT -1,150 $ | -805 $ | 6744 · +2.48 $ · +16,749 $ · 144 |
| column none | 6273 | 27 % | 28 % | BULLAUSDT -1,150 $ | -805 $ | 6744 · +2.48 $ · +16,749 $ · 144 |
| column < 50 | 5187 | 17 % | 19 % | UAIUSDT -887 $ | -774 $ | 5641 · +2.89 $ · +16,308 $ · 143 |
| column < 30 | 4428 | 7 % | 9 % | UAIUSDT -628 $ | -783 $ | 4866 · +2.97 $ · +14,437 $ · 137 |
| column < 20 | 3739 | 5 % | 8 % | HUSDT -597 $ | -809 $ | 4150 · +3.10 $ · +12,859 $ · 131 |
| column < 10 | 2510 | 4 % | 13 % | HUSDT -642 $ | -751 $ | 2806 · +3.56 $ · +9,993 $ · 113 |
| column < 5 | 1568 | 3 % | 14 % | HUSDT -542 $ | -658 $ | 1759 · +4.73 $ · +8,327 $ · 100 |

## 2. The same rows by sample: seen months (H1c, a) and the window W (cap 25, line B at 500 $), column = count

### L = 30 days

| row | H1c: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label | a: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label | W: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label | seen: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label |
|---|---|---|---|---|
| all fills | 2114 · +1.48 $ [+0.24, +2.73] [-0.03, +2.92] · +3,137 $ · 2 of 3 · 2 · no cap 2114 · +1.48 $ | 3455 · +1.61 $ [+0.29, +3.05] [+0.16, +3.13] · +5,545 $ · 5 of 6 · 1 · no cap 3741 · +3.37 $ | 704 · -0.26 $ [-2.65, +1.98] [-2.96, +2.67] · -182 $ · 1 of 2 · 3 · no cap 889 · +1.13 $ | 5569 · +1.56 $ [+0.59, +2.56] [+0.50, +2.67] · +8,683 $ · 7 of 9 · 1 · no cap 5855 · +2.69 $ |
| column none | 2114 · +1.48 $ [+0.24, +2.73] [-0.03, +2.92] · +3,137 $ · 2 of 3 · 2 · no cap 2114 · +1.48 $ | 3455 · +1.61 $ [+0.29, +3.05] [+0.16, +3.13] · +5,545 $ · 5 of 6 · 1 · no cap 3741 · +3.37 $ | 704 · -0.26 $ [-2.65, +1.98] [-2.96, +2.67] · -182 $ · 1 of 2 · 3 · no cap 889 · +1.13 $ | 5569 · +1.56 $ [+0.59, +2.56] [+0.50, +2.67] · +8,683 $ · 7 of 9 · 1 · no cap 5855 · +2.69 $ |
| column < 50 | 1921 · +1.27 $ [-0.06, +2.62] [-0.26, +2.73] · +2,446 $ · 2 of 3 · 2 · no cap 1921 · +1.27 $ | 3305 · +1.30 $ [+0.13, +2.47] [-0.01, +2.61] · +4,295 $ · 5 of 6 · 2 · no cap 3591 · +3.16 $ | 631 · -0.27 $ [-2.93, +2.17] [-3.19, +2.75] · -170 $ · 1 of 2 · 3 · no cap 814 · +1.32 $ | 5226 · +1.29 $ [+0.39, +2.20] [+0.30, +2.28] · +6,741 $ · 7 of 9 · 1 · no cap 5512 · +2.50 $ |
| column < 30 | 1702 · +1.49 $ [+0.10, +2.91] [-0.17, +3.06] · +2,542 $ · 2 of 3 · 2 · no cap 1702 · +1.49 $ | 2936 · +0.68 $ [-0.40, +1.75] [-0.64, +1.92] · +2,003 $ · 4 of 6 · 2 · no cap 3219 · +2.80 $ | 521 · +1.12 $ [-1.16, +3.26] [-1.71, +4.03] · +584 $ · 1 of 2 · 2 · no cap 701 · +2.56 $ | 4638 · +0.98 $ [+0.09, +1.83] [-0.01, +1.93] · +4,544 $ · 6 of 9 · 2 · no cap 4921 · +2.35 $ |
| column < 20 | 1507 · +1.75 $ [+0.26, +3.25] [+0.03, +3.34] · +2,640 $ · 2 of 3 · 1 · no cap 1507 · +1.75 $ | 2644 · +0.54 $ [-0.58, +1.63] [-0.82, +1.78] · +1,419 $ · 5 of 6 · 2 · no cap 2923 · +2.86 $ | 489 · +0.87 $ [-1.54, +3.10] [-2.01, +3.91] · +427 $ · 1 of 2 · 2 · no cap 666 · +2.36 $ | 4151 · +0.98 $ [+0.04, +1.87] [-0.06, +1.95] · +4,059 $ · 7 of 9 · 2 · no cap 4430 · +2.48 $ |
| column < 10 | 1068 · +2.11 $ [+0.36, +3.77] [+0.10, +3.81] · +2,254 $ · 2 of 3 · 1 · no cap 1068 · +2.11 $ | 2092 · +0.90 $ [-0.23, +1.94] [-0.47, +2.17] · +1,873 $ · 5 of 6 · 2 · no cap 2313 · +3.26 $ | 408 · +1.00 $ [-1.67, +3.48] [-2.00, +4.31] · +407 $ · 1 of 2 · 2 · no cap 574 · +2.47 $ | 3160 · +1.31 $ [+0.34, +2.23] [+0.22, +2.33] · +4,127 $ · 7 of 9 · 1 · no cap 3381 · +2.90 $ |
| column < 5 | 720 · +1.88 $ [-0.13, +3.83] [-0.24, +3.84] · +1,354 $ · 2 of 3 · 2 · no cap 720 · +1.88 $ | 1440 · +1.73 $ [+0.41, +2.96] [+0.08, +3.20] · +2,495 $ · 5 of 6 · 1 · no cap 1612 · +4.40 $ | 313 · +3.38 $ [+0.90, +5.70] [+0.41, +6.89] · +1,059 $ · 2 of 2 · 1 · no cap 462 · +4.81 $ | 2160 · +1.78 $ [+0.67, +2.85] [+0.48, +2.92] · +3,850 $ · 7 of 9 · 1 · no cap 2332 · +3.62 $ |

The window and the seen months by their worst coin and worst date (cap 25):

| row | H1c: worst coin · worst date · best coin-day share · best date share | a: worst coin · worst date · best coin-day share · best date share | W: worst coin · worst date · best coin-day share · best date share |
|---|---|---|---|
| all fills | LYNUSDT -554 $ · -485 $ · 10 % · 21 % | UAIUSDT -655 $ · -805 $ · 41 % · 43 % | BULLAUSDT -766 $ · -595 $ · – · – |
| column none | LYNUSDT -554 $ · -485 $ · 10 % · 21 % | UAIUSDT -655 $ · -805 $ · 41 % · 43 % | BULLAUSDT -766 $ · -595 $ · – · – |
| column < 50 | LYNUSDT -554 $ · -493 $ · 13 % · 26 % | UAIUSDT -655 $ · -805 $ · 33 % · 36 % | BULLAUSDT -800 $ · -584 $ · – · – |
| column < 30 | LYNUSDT -554 $ · -493 $ · 12 % · 25 % | UAIUSDT -777 $ · -805 $ · 22 % · 28 % | LYNUSDT -171 $ · -563 $ · 24 % · 54 % |
| column < 20 | LYNUSDT -544 $ · -493 $ · 10 % · 22 % | UAIUSDT -871 $ · -783 $ · 14 % · 33 % | LYNUSDT -171 $ · -563 $ · 33 % · 58 % |
| column < 10 | ESPORTSUSDT -450 $ · -519 $ · 10 % · 15 % | HUSDT -610 $ · -745 $ · 8 % · 26 % | AVAAIUSDT -153 $ · -451 $ · 34 % · 66 % |
| column < 5 | BANUSDT -323 $ · -383 $ · 14 % · 21 % | HUSDT -509 $ · -665 $ · 6 % · 18 % | AIAUSDT -102 $ · -275 $ · 13 % · 15 % |

### L = 60 days

| row | H1c: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label | a: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label | W: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label | seen: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label |
|---|---|---|---|---|
| all fills | 2114 · +1.48 $ [+0.24, +2.73] [-0.03, +2.92] · +3,137 $ · 2 of 3 · 2 · no cap 2114 · +1.48 $ | 3455 · +1.61 $ [+0.29, +3.05] [+0.16, +3.13] · +5,545 $ · 5 of 6 · 1 · no cap 3741 · +3.37 $ | 704 · -0.26 $ [-2.65, +1.98] [-2.96, +2.67] · -182 $ · 1 of 2 · 3 · no cap 889 · +1.13 $ | 5569 · +1.56 $ [+0.59, +2.56] [+0.50, +2.67] · +8,683 $ · 7 of 9 · 1 · no cap 5855 · +2.69 $ |
| column none | 2114 · +1.48 $ [+0.24, +2.73] [-0.03, +2.92] · +3,137 $ · 2 of 3 · 2 · no cap 2114 · +1.48 $ | 3455 · +1.61 $ [+0.29, +3.05] [+0.16, +3.13] · +5,545 $ · 5 of 6 · 1 · no cap 3741 · +3.37 $ | 704 · -0.26 $ [-2.65, +1.98] [-2.96, +2.67] · -182 $ · 1 of 2 · 3 · no cap 889 · +1.13 $ | 5569 · +1.56 $ [+0.59, +2.56] [+0.50, +2.67] · +8,683 $ · 7 of 9 · 1 · no cap 5855 · +2.69 $ |
| column < 50 | 1820 · +1.20 $ [-0.17, +2.59] [-0.40, +2.75] · +2,191 $ · 2 of 3 · 2 · no cap 1820 · +1.20 $ | 3061 · +1.30 $ [+0.04, +2.56] [-0.14, +2.65] · +3,967 $ · 4 of 6 · 2 · no cap 3347 · +3.30 $ | 543 · +0.44 $ [-2.07, +2.77] [-2.52, +3.44] · +239 $ · 1 of 2 · 2 · no cap 723 · +2.00 $ | 4881 · +1.26 $ [+0.28, +2.22] [+0.20, +2.31] · +6,158 $ · 6 of 9 · 1 · no cap 5167 · +2.56 $ |
| column < 30 | 1595 · +1.60 $ [+0.11, +3.08] [-0.08, +3.18] · +2,551 $ · 2 of 3 · 2 · no cap 1595 · +1.60 $ | 2626 · +1.50 $ [+0.53, +2.46] [+0.30, +2.64] · +3,941 $ · 5 of 6 · 1 · no cap 2902 · +3.66 $ | 489 · +0.77 $ [-1.65, +2.99] [-2.10, +3.75] · +375 $ · 1 of 2 · 2 · no cap 665 · +2.31 $ | 4221 · +1.54 $ [+0.71, +2.34] [+0.58, +2.43] · +6,491 $ · 7 of 9 · 1 · no cap 4497 · +2.93 $ |
| column < 20 | 1355 · +1.83 $ [+0.19, +3.41] [-0.01, +3.53] · +2,482 $ · 2 of 3 · 2 · no cap 1355 · +1.83 $ | 2291 · +1.49 $ [+0.44, +2.44] [+0.22, +2.67] · +3,406 $ · 5 of 6 · 1 · no cap 2547 · +3.78 $ | 453 · +0.08 $ [-2.43, +2.41] [-2.89, +3.22] · +38 $ · 1 of 2 · 2 · no cap 626 · +1.93 $ | 3646 · +1.61 $ [+0.73, +2.48] [+0.57, +2.55] · +5,888 $ · 7 of 9 · 1 · no cap 3902 · +3.11 $ |
| column < 10 | 902 · +1.93 $ [-0.10, +3.83] [-0.30, +3.87] · +1,742 $ · 2 of 3 · 2 · no cap 902 · +1.93 $ | 1655 · +1.60 $ [+0.34, +2.80] [-0.05, +3.12] · +2,653 $ · 4 of 6 · 2 · no cap 1844 · +3.98 $ | 375 · +0.77 $ [-1.93, +3.25] [-2.27, +3.99] · +287 $ · 1 of 2 · 2 · no cap 526 · +2.93 $ | 2557 · +1.72 $ [+0.60, +2.77] [+0.42, +2.90] · +4,395 $ · 6 of 9 · 1 · no cap 2746 · +3.31 $ |
| column < 5 | 586 · +3.17 $ [+1.11, +5.13] [+1.09, +5.16] · +1,860 $ · 2 of 3 · 1 · no cap 586 · +3.17 $ | 1036 · +2.44 $ [+0.84, +3.94] [+0.28, +4.32] · +2,526 $ · 4 of 6 · 1 · no cap 1163 · +5.20 $ | 272 · +3.35 $ [+0.66, +5.78] [+0.14, +7.28] · +910 $ · 2 of 2 · 1 · no cap 391 · +5.17 $ | 1622 · +2.70 $ [+1.47, +3.92] [+1.17, +4.09] · +4,385 $ · 6 of 9 · 1 · no cap 1749 · +4.52 $ |

The window and the seen months by their worst coin and worst date (cap 25):

| row | H1c: worst coin · worst date · best coin-day share · best date share | a: worst coin · worst date · best coin-day share · best date share | W: worst coin · worst date · best coin-day share · best date share |
|---|---|---|---|
| all fills | LYNUSDT -554 $ · -485 $ · 10 % · 21 % | UAIUSDT -655 $ · -805 $ · 41 % · 43 % | BULLAUSDT -766 $ · -595 $ · – · – |
| column none | LYNUSDT -554 $ · -485 $ · 10 % · 21 % | UAIUSDT -655 $ · -805 $ · 41 % · 43 % | BULLAUSDT -766 $ · -595 $ · – · – |
| column < 50 | LYNUSDT -554 $ · -493 $ · 14 % · 29 % | UAIUSDT -722 $ · -887 $ · 36 % · 39 % | BULLAUSDT -422 $ · -516 $ · 58 % · 154 % |
| column < 30 | LYNUSDT -554 $ · -493 $ · 12 % · 24 % | UAIUSDT -623 $ · -783 $ · 11 % · 14 % | LYNUSDT -171 $ · -563 $ · 37 % · 66 % |
| column < 20 | LYNUSDT -505 $ · -493 $ · 11 % · 21 % | HUSDT -564 $ · -804 $ · 6 % · 13 % | LYNUSDT -209 $ · -579 $ · 369 % · 651 % |
| column < 10 | ESPORTSUSDT -473 $ · -514 $ · 11 % · 17 % | HUSDT -622 $ · -765 $ · 6 % · 25 % | AVAAIUSDT -184 $ · -420 $ · 49 % · 80 % |
| column < 5 | BANUSDT -323 $ · -384 $ · 10 % · 13 % | HUSDT -521 $ · -651 $ · 5 % · 25 % | XPLUSDT -106 $ · -239 $ · 15 % · 21 % |

### L = 90 days

| row | H1c: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label | a: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label | W: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label | seen: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label |
|---|---|---|---|---|
| all fills | 2114 · +1.48 $ [+0.24, +2.73] [-0.03, +2.92] · +3,137 $ · 2 of 3 · 2 · no cap 2114 · +1.48 $ | 3455 · +1.61 $ [+0.29, +3.05] [+0.16, +3.13] · +5,545 $ · 5 of 6 · 1 · no cap 3741 · +3.37 $ | 704 · -0.26 $ [-2.65, +1.98] [-2.96, +2.67] · -182 $ · 1 of 2 · 3 · no cap 889 · +1.13 $ | 5569 · +1.56 $ [+0.59, +2.56] [+0.50, +2.67] · +8,683 $ · 7 of 9 · 1 · no cap 5855 · +2.69 $ |
| column none | 2114 · +1.48 $ [+0.24, +2.73] [-0.03, +2.92] · +3,137 $ · 2 of 3 · 2 · no cap 2114 · +1.48 $ | 3455 · +1.61 $ [+0.29, +3.05] [+0.16, +3.13] · +5,545 $ · 5 of 6 · 1 · no cap 3741 · +3.37 $ | 704 · -0.26 $ [-2.65, +1.98] [-2.96, +2.67] · -182 $ · 1 of 2 · 3 · no cap 889 · +1.13 $ | 5569 · +1.56 $ [+0.59, +2.56] [+0.50, +2.67] · +8,683 $ · 7 of 9 · 1 · no cap 5855 · +2.69 $ |
| column < 50 | 1813 · +1.16 $ [-0.22, +2.56] [-0.42, +2.71] · +2,106 $ · 2 of 3 · 2 · no cap 1813 · +1.16 $ | 2877 · +1.94 $ [+0.80, +3.16] [+0.65, +3.26] · +5,578 $ · 5 of 6 · 1 · no cap 3157 · +3.90 $ | 497 · +1.18 $ [-1.19, +3.34] [-1.60, +4.05] · +589 $ · 1 of 2 · 2 · no cap 671 · +2.79 $ | 4690 · +1.64 $ [+0.73, +2.55] [+0.64, +2.63] · +7,684 $ · 7 of 9 · 1 · no cap 4970 · +2.90 $ |
| column < 30 | 1530 · +1.57 $ [+0.04, +3.11] [-0.17, +3.20] · +2,402 $ · 2 of 3 · 2 · no cap 1530 · +1.57 $ | 2434 · +1.55 $ [+0.51, +2.56] [+0.33, +2.71] · +3,771 $ · 5 of 6 · 1 · no cap 2705 · +3.83 $ | 464 · +0.98 $ [-1.35, +3.10] [-1.33, +3.49] · +457 $ · 1 of 2 · 2 · no cap 631 · +2.64 $ | 3964 · +1.56 $ [+0.67, +2.41] [+0.58, +2.46] · +6,173 $ · 7 of 9 · 1 · no cap 4235 · +3.02 $ |
| column < 20 | 1255 · +1.78 $ [+0.05, +3.43] [-0.14, +3.52] · +2,234 $ · 1 of 3 · 2 · no cap 1255 · +1.78 $ | 2057 · +1.56 $ [+0.45, +2.60] [+0.20, +2.82] · +3,210 $ · 5 of 6 · 1 · no cap 2303 · +3.98 $ | 427 · +0.35 $ [-2.15, +2.68] [-2.32, +3.23] · +148 $ · 1 of 2 · 2 · no cap 592 · +2.48 $ | 3312 · +1.64 $ [+0.68, +2.56] [+0.56, +2.62] · +5,444 $ · 6 of 9 · 1 · no cap 3558 · +3.20 $ |
| column < 10 | 830 · +2.21 $ [+0.13, +4.13] [+0.01, +4.15] · +1,835 $ · 1 of 3 · 1 · no cap 830 · +2.21 $ | 1344 · +1.90 $ [+0.41, +3.28] [+0.00, +3.59] · +2,558 $ · 4 of 6 · 1 · no cap 1506 · +4.28 $ | 336 · +1.67 $ [-1.08, +4.25] [-1.53, +5.24] · +562 $ · 2 of 2 · 2 · no cap 470 · +3.64 $ | 2174 · +2.02 $ [+0.78, +3.18] [+0.60, +3.29] · +4,393 $ · 5 of 9 · 1 · no cap 2336 · +3.55 $ |
| column < 5 | 510 · +4.26 $ [+2.46, +6.04] [+2.64, +6.05] · +2,174 $ · 3 of 3 · 1 · no cap 510 · +4.26 $ | 837 · +2.22 $ [+0.39, +3.93] [-0.32, +4.43] · +1,861 $ · 4 of 6 · 2 · no cap 941 · +5.07 $ | 221 · +2.88 $ [-0.13, +5.68] [-0.17, +6.44] · +636 $ · 2 of 2 · 2 · no cap 308 · +4.49 $ | 1347 · +2.99 $ [+1.64, +4.28] [+1.36, +4.50] · +4,034 $ · 7 of 9 · 1 · no cap 1451 · +4.78 $ |

The window and the seen months by their worst coin and worst date (cap 25):

| row | H1c: worst coin · worst date · best coin-day share · best date share | a: worst coin · worst date · best coin-day share · best date share | W: worst coin · worst date · best coin-day share · best date share |
|---|---|---|---|
| all fills | LYNUSDT -554 $ · -485 $ · 10 % · 21 % | UAIUSDT -655 $ · -805 $ · 41 % · 43 % | BULLAUSDT -766 $ · -595 $ · – · – |
| column none | LYNUSDT -554 $ · -485 $ · 10 % · 21 % | UAIUSDT -655 $ · -805 $ · 41 % · 43 % | BULLAUSDT -766 $ · -595 $ · – · – |
| column < 50 | LYNUSDT -554 $ · -493 $ · 15 % · 30 % | UAIUSDT -777 $ · -774 $ · 26 % · 28 % | LYNUSDT -171 $ · -500 $ · 24 % · 63 % |
| column < 30 | LYNUSDT -554 $ · -493 $ · 13 % · 23 % | UAIUSDT -518 $ · -783 $ · 12 % · 15 % | AVAAIUSDT -141 $ · -311 $ · 31 % · 53 % |
| column < 20 | BANUSDT -414 $ · -493 $ · 12 % · 21 % | HUSDT -576 $ · -809 $ · 5 % · 14 % | PORTALUSDT -158 $ · -389 $ · 94 % · 162 % |
| column < 10 | ESPORTSUSDT -473 $ · -514 $ · 11 % · 17 % | HUSDT -622 $ · -751 $ · 6 % · 26 % | XPLUSDT -106 $ · -408 $ · 25 % · 40 % |
| column < 5 | XPLUSDT -139 $ · -120 $ · 7 % · 10 % | HUSDT -521 $ · -658 $ · 6 % · 35 % | XPLUSDT -106 $ · -153 $ · 19 % · 30 % |

## 3. The reading rule evaluated (line B a fill under the cap: row X minus the row «none» of the same L, in H1c / a / W), column = count

| L | X | Δ H1c | Δ a | Δ W | above in all three | neighbours (5 / 10 / 20 / 30 / 50) above in all three | rule |
|---|---|---|---|---|---|---|---|
| 30 | 5 | +0.40 $ | +0.13 $ | +3.64 $ | yes | no (10) | **not held** |
| 30 | 10 | +0.63 $ | -0.71 $ | +1.26 $ | no | no (5, 20) | **not held** |
| 30 | 20 | +0.27 $ | -1.07 $ | +1.13 $ | no | no (10, 30) | **not held** |
| 30 | 30 | +0.01 $ | -0.92 $ | +1.38 $ | no | no (20, 50) | **not held** |
| 30 | 50 | -0.21 $ | -0.31 $ | -0.01 $ | no | no (30) | **not held** |
| 60 | 5 | +1.69 $ | +0.83 $ | +3.60 $ | yes | no (10) | **not held** |
| 60 | 10 | +0.45 $ | -0.00 $ | +1.02 $ | no | no (5, 20) | **not held** |
| 60 | 20 | +0.35 $ | -0.12 $ | +0.34 $ | no | no (10, 30) | **not held** |
| 60 | 30 | +0.12 $ | -0.10 $ | +1.02 $ | no | no (20, 50) | **not held** |
| 60 | 50 | -0.28 $ | -0.31 $ | +0.70 $ | no | no (30) | **not held** |
| 90 | 5 | +2.78 $ | +0.62 $ | +3.14 $ | yes | yes (10) | **held** |
| 90 | 10 | +0.73 $ | +0.30 $ | +1.93 $ | yes | no (5, 20) | **not held** |
| 90 | 20 | +0.30 $ | -0.04 $ | +0.61 $ | no | no (10, 30) | **not held** |
| 90 | 30 | +0.09 $ | -0.06 $ | +1.24 $ | no | no (20, 50) | **not held** |
| 90 | 50 | -0.32 $ | +0.33 $ | +1.44 $ | no | no (30) | **not held** |

Rows held: 1 of 15 (every threshold and lookback printed; none picked).

**A null for the rule** (column = count): 500 shuffles of the column among the fills of the same date (so the class carries no information; the dates, the fills and the cap stay); the rule is read on each. Check: the unshuffled run reproduces the table above exactly. Rows held out of 15: observed 1; under the shuffle mean 0.76, 95th percentile 5, share of shuffles with at least the observed number 24.8 %; rows above the baseline in all three samples: observed 4, shuffle mean 2.39, share with at least that 27.4 %.

| L | X | observed: held | shuffled: share held | observed: above in all three | shuffled: share above in all three |
|---|---|---|---|---|---|
| 30 | 5 | no | 8.4 % | yes | 26.0 % |
| 30 | 10 | no | 3.0 % | no | 13.0 % |
| 30 | 20 | no | 0.6 % | no | 11.4 % |
| 30 | 30 | no | 0.0 % | no | 2.4 % |
| 30 | 50 | no | 0.2 % | no | 0.8 % |
| 60 | 5 | no | 12.0 % | yes | 28.6 % |
| 60 | 10 | no | 6.6 % | no | 20.2 % |
| 60 | 20 | no | 5.8 % | no | 21.2 % |
| 60 | 30 | no | 1.6 % | no | 14.0 % |
| 60 | 50 | no | 1.8 % | no | 2.8 % |
| 90 | 5 | yes | 16.6 % | yes | 30.2 % |
| 90 | 10 | no | 8.2 % | yes | 28.6 % |
| 90 | 20 | no | 5.8 % | no | 20.6 % |
| 90 | 30 | no | 2.2 % | no | 13.8 % |
| 90 | 50 | no | 3.2 % | no | 5.2 % |

The window W with its two tail events left out (the fall of 04.12.2026 and the coin BULLAUSDT, both named by the turbo-critic's reading; cap 25 applied before the leave-out; fills · line B a fill · B sum), column = count:

| L | row | W as read | without 04.12 | without BULLAUSDT | without both |
|---|---|---|---|---|---|
| 30 | all fills | 704 · -0.26 $ · -182 $ | 609 · +0.68 $ · +413 $ | 653 · +0.89 $ · +584 $ | 563 · +2.02 $ · +1,137 $ |
| 30 | column none | 704 · -0.26 $ · -182 $ | 609 · +0.68 $ · +413 $ | 653 · +0.89 $ · +584 $ | 563 · +2.02 $ · +1,137 $ |
| 30 | column < 50 | 631 · -0.27 $ · -170 $ | 543 · +0.76 $ · +414 $ | 586 · +1.07 $ · +630 $ | 503 · +2.33 $ · +1,172 $ |
| 30 | column < 30 | 521 · +1.12 $ · +584 $ | 453 · +2.53 $ · +1,147 $ | 521 · +1.12 $ · +584 $ | 453 · +2.53 $ · +1,147 $ |
| 30 | column < 20 | 489 · +0.87 $ · +427 $ | 421 · +2.35 $ · +990 $ | 489 · +0.87 $ · +427 $ | 421 · +2.35 $ · +990 $ |
| 30 | column < 10 | 408 · +1.00 $ · +407 $ | 344 · +2.49 $ · +858 $ | 408 · +1.00 $ · +407 $ | 344 · +2.49 $ · +858 $ |
| 30 | column < 5 | 313 · +3.38 $ · +1,059 $ | 250 · +5.33 $ · +1,333 $ | 313 · +3.38 $ · +1,059 $ | 250 · +5.33 $ · +1,333 $ |
| 60 | all fills | 704 · -0.26 $ · -182 $ | 609 · +0.68 $ · +413 $ | 653 · +0.89 $ · +584 $ | 563 · +2.02 $ · +1,137 $ |
| 60 | column none | 704 · -0.26 $ · -182 $ | 609 · +0.68 $ · +413 $ | 653 · +0.89 $ · +584 $ | 563 · +2.02 $ · +1,137 $ |
| 60 | column < 50 | 543 · +0.44 $ · +239 $ | 468 · +1.61 $ · +755 $ | 526 · +1.26 $ · +661 $ | 451 · +2.61 $ · +1,177 $ |
| 60 | column < 30 | 489 · +0.77 $ · +375 $ | 421 · +2.23 $ · +937 $ | 489 · +0.77 $ · +375 $ | 421 · +2.23 $ · +937 $ |
| 60 | column < 20 | 453 · +0.08 $ · +38 $ | 388 · +1.59 $ · +617 $ | 453 · +0.08 $ · +38 $ | 388 · +1.59 $ · +617 $ |
| 60 | column < 10 | 375 · +0.77 $ · +287 $ | 314 · +2.25 $ · +707 $ | 375 · +0.77 $ · +287 $ | 314 · +2.25 $ · +707 $ |
| 60 | column < 5 | 272 · +3.35 $ · +910 $ | 214 · +5.37 $ · +1,149 $ | 272 · +3.35 $ · +910 $ | 214 · +5.37 $ · +1,149 $ |
| 90 | all fills | 704 · -0.26 $ · -182 $ | 609 · +0.68 $ · +413 $ | 653 · +0.89 $ · +584 $ | 563 · +2.02 $ · +1,137 $ |
| 90 | column none | 704 · -0.26 $ · -182 $ | 609 · +0.68 $ · +413 $ | 653 · +0.89 $ · +584 $ | 563 · +2.02 $ · +1,137 $ |
| 90 | column < 50 | 497 · +1.18 $ · +589 $ | 432 · +2.52 $ · +1,089 $ | 497 · +1.18 $ · +589 $ | 432 · +2.52 $ · +1,089 $ |
| 90 | column < 30 | 464 · +0.98 $ · +457 $ | 399 · +1.92 $ · +768 $ | 464 · +0.98 $ · +457 $ | 399 · +1.92 $ · +768 $ |
| 90 | column < 20 | 427 · +0.35 $ · +148 $ | 362 · +1.48 $ · +537 $ | 427 · +0.35 $ · +148 $ | 362 · +1.48 $ · +537 $ |
| 90 | column < 10 | 336 · +1.67 $ · +562 $ | 275 · +3.53 $ · +970 $ | 336 · +1.67 $ · +562 $ | 275 · +3.53 $ · +970 $ |
| 90 | column < 5 | 221 · +2.88 $ · +636 $ | 166 · +4.25 $ · +705 $ | 221 · +2.88 $ · +636 $ | 166 · +4.25 $ · +705 $ |

## 4. Month by month (13 calendar months 12.2025 – 12.2026, all stored sets; cap 25; line B at 500 $; † = the history of the month is shorter than L days), column = count

Cell: fills · B sum · B a fill · label of the registered rule on that month (the 90 % intervals of the month's coin-days and dates). 12.2025 = 12 – 31.12, 12.2026 = 1 – 13.12.

### L = 30 days

| month | all fills | none | column < 5 | column < 10 | column < 20 | column < 30 | column < 50 |
|---|---|---|---|---|---|---|---|
| 2025-12† | 307 · +126 $ · +0.41 $ a fill · 2 | 307 · +126 $ · +0.41 $ a fill · 2 | 189 · +65 $ · +0.34 $ a fill · 2 | 244 · +54 $ · +0.22 $ a fill · 2 | 283 · +70 $ · +0.25 $ a fill · 2 | 303 · +89 $ · +0.29 $ a fill · 2 | 307 · +126 $ · +0.41 $ a fill · 2 |
| 2026-01† | 350 · +1,341 $ · +3.83 $ a fill · 2 | 350 · +1,341 $ · +3.83 $ a fill · 2 | 231 · +1,040 $ · +4.50 $ a fill · 2 | 303 · +1,128 $ · +3.72 $ a fill · 1 | 338 · +1,606 $ · +4.75 $ a fill · 1 | 340 · +1,627 $ · +4.79 $ a fill · 1 | 350 · +1,341 $ · +3.83 $ a fill · 2 |
| 2026-02 | 402 · +1,844 $ · +4.59 $ a fill · 1 | 402 · +1,844 $ · +4.59 $ a fill · 1 | 164 · +541 $ · +3.30 $ a fill · 2 | 220 · +1,009 $ · +4.59 $ a fill · 1 | 302 · +1,256 $ · +4.16 $ a fill · 1 | 331 · +1,432 $ · +4.33 $ a fill · 1 | 356 · +1,709 $ · +4.80 $ a fill · 1 |
| 2026-03 | 358 · -1,513 $ · -4.23 $ a fill · 3 | 358 · -1,513 $ · -4.23 $ a fill · 3 | 145 · -1,173 $ · -8.09 $ a fill · 3 | 223 · -1,124 $ · -5.04 $ a fill · 3 | 279 · -1,584 $ · -5.68 $ a fill · 3 | 310 · -1,442 $ · -4.65 $ a fill · 3 | 357 · -1,523 $ · -4.27 $ a fill · 3 |
| 2026-04 | 1346 · +4,105 $ · +3.05 $ a fill · 1 | 1346 · +4,105 $ · +3.05 $ a fill · 1 | 423 · +2,045 $ · +4.84 $ a fill · 1 | 621 · +2,994 $ · +4.82 $ a fill · 1 | 912 · +3,798 $ · +4.16 $ a fill · 1 | 1038 · +3,608 $ · +3.48 $ a fill · 1 | 1181 · +3,551 $ · +3.01 $ a fill · 1 |
| 2026-05 | 497 · +270 $ · +0.54 $ a fill · 2 | 497 · +270 $ · +0.54 $ a fill · 2 | 189 · +137 $ · +0.72 $ a fill · 2 | 275 · +43 $ · +0.16 $ a fill · 2 | 374 · +62 $ · +0.17 $ a fill · 2 | 416 · +74 $ · +0.18 $ a fill · 2 | 469 · +132 $ · +0.28 $ a fill · 2 |
| 2026-06 | 715 · +1,377 $ · +1.93 $ a fill · 2 | 715 · +1,377 $ · +1.93 $ a fill · 2 | 271 · +129 $ · +0.48 $ a fill · 2 | 412 · +150 $ · +0.36 $ a fill · 2 | 518 · +430 $ · +0.83 $ a fill · 2 | 566 · +766 $ · +1.35 $ a fill · 2 | 643 · +1,131 $ · +1.76 $ a fill · 2 |
| 2026-07 | 530 · -505 $ · -0.95 $ a fill · 3 | 530 · -505 $ · -0.95 $ a fill · 3 | 175 · -827 $ · -4.73 $ a fill · 3 | 273 · -1,009 $ · -3.70 $ a fill · 3 | 353 · -894 $ · -2.53 $ a fill · 3 | 395 · -738 $ · -1.87 $ a fill · 3 | 505 · -372 $ · -0.74 $ a fill · 3 |
| 2026-08 | 706 · +2,299 $ · +3.26 $ a fill · 2 | 706 · +2,299 $ · +3.26 $ a fill · 2 | 369 · +403 $ · +1.09 $ a fill · 2 | 513 · +350 $ · +0.68 $ a fill · 2 | 628 · +145 $ · +0.23 $ a fill · 2 | 662 · +392 $ · +0.59 $ a fill · 2 | 689 · +1,431 $ · +2.08 $ a fill · 2 |
| 2026-09 | 575 · +1,502 $ · +2.61 $ a fill · 1 | 575 · +1,502 $ · +2.61 $ a fill · 1 | 256 · +1,226 $ · +4.79 $ a fill · 1 | 401 · +1,199 $ · +2.99 $ a fill · 1 | 526 · +1,330 $ · +2.53 $ a fill · 1 | 562 · +1,407 $ · +2.50 $ a fill · 1 | 575 · +1,502 $ · +2.61 $ a fill · 1 |
| 2026-10 | 704 · +345 $ · +0.49 $ a fill · 2 | 704 · +345 $ · +0.49 $ a fill · 2 | 314 · +1,135 $ · +3.62 $ a fill · 1 | 404 · +483 $ · +1.20 $ a fill · 2 | 485 · +167 $ · +0.35 $ a fill · 2 | 576 · -179 $ · -0.31 $ a fill · 3 | 668 · +77 $ · +0.12 $ a fill · 2 |
| 2026-11 | 538 · +810 $ · +1.50 $ a fill · 2 | 538 · +810 $ · +1.50 $ a fill · 2 | 194 · +1,088 $ · +5.61 $ a fill · 1 | 270 · +1,249 $ · +4.63 $ a fill · 1 | 351 · +856 $ · +2.44 $ a fill · 2 | 409 · +1,060 $ · +2.59 $ a fill · 2 | 513 · +934 $ · +1.82 $ a fill · 2 |
| 2026-12 | 391 · -464 $ · -1.19 $ a fill · 3 | 391 · -464 $ · -1.19 $ a fill · 3 | 174 · +401 $ · +2.30 $ a fill · 2 | 227 · -142 $ · -0.62 $ a fill · 3 | 272 · -188 $ · -0.69 $ a fill · 3 | 287 · -121 $ · -0.42 $ a fill · 3 | 343 · -577 $ · -1.68 $ a fill · 3 |

Months with B sum > 0 of 13 (12.2025 and 12.2026 are partial months), and among the 11 months whose whole history is in the store:

| | all fills | none | column < 5 | column < 10 | column < 20 | column < 30 | column < 50 |
|---|---|---|---|---|---|---|---|
| of 13 | 10 | 10 | 11 | 10 | 10 | 9 | 10 |
| of 11 | 8 | 8 | 9 | 8 | 8 | 7 | 8 |

Months each X moves against the registered row «all fills» and against «none» — B sum under the cap (money, shrinks with the fills left out), B a fill, and the label of the registered rule (better = a lower number):

| X | vs all fills: B sum higher / lower | B a fill higher / lower | label better / worse | vs none: B sum higher / lower | B a fill higher / lower | label better / worse |
|---|---|---|---|---|---|---|
| < 5 | 4 / 9 | 7 / 6 | 3 / 1 | 4 / 9 | 7 / 6 | 3 / 1 |
| < 10 | 4 / 9 | 6 / 7 | 2 / 0 | 4 / 9 | 6 / 7 | 2 / 0 |
| < 20 | 3 / 10 | 4 / 9 | 1 / 0 | 3 / 10 | 4 / 9 | 1 / 0 |
| < 30 | 4 / 9 | 4 / 9 | 1 / 1 | 4 / 9 | 4 / 9 | 1 / 1 |
| < 50 | 2 / 8 | 3 / 7 | 0 / 0 | 2 / 8 | 3 / 7 | 0 / 0 |

### L = 60 days

| month | all fills | none | column < 5 | column < 10 | column < 20 | column < 30 | column < 50 |
|---|---|---|---|---|---|---|---|
| 2025-12† | 307 · +126 $ · +0.41 $ a fill · 2 | 307 · +126 $ · +0.41 $ a fill · 2 | 189 · +65 $ · +0.34 $ a fill · 2 | 244 · +54 $ · +0.22 $ a fill · 2 | 283 · +70 $ · +0.25 $ a fill · 2 | 303 · +89 $ · +0.29 $ a fill · 2 | 307 · +126 $ · +0.41 $ a fill · 2 |
| 2026-01† | 350 · +1,341 $ · +3.83 $ a fill · 2 | 350 · +1,341 $ · +3.83 $ a fill · 2 | 214 · +1,003 $ · +4.69 $ a fill · 2 | 292 · +1,199 $ · +4.10 $ a fill · 1 | 330 · +1,625 $ · +4.92 $ a fill · 1 | 338 · +1,610 $ · +4.76 $ a fill · 1 | 350 · +1,341 $ · +3.83 $ a fill · 2 |
| 2026-02† | 402 · +1,844 $ · +4.59 $ a fill · 1 | 402 · +1,844 $ · +4.59 $ a fill · 1 | 118 · +423 $ · +3.58 $ a fill · 2 | 183 · +759 $ · +4.15 $ a fill · 2 | 280 · +981 $ · +3.50 $ a fill · 2 | 327 · +1,393 $ · +4.26 $ a fill · 1 | 354 · +1,725 $ · +4.87 $ a fill · 1 |
| 2026-03 | 358 · -1,513 $ · -4.23 $ a fill · 3 | 358 · -1,513 $ · -4.23 $ a fill · 3 | 102 · -523 $ · -5.12 $ a fill · 3 | 163 · -1,227 $ · -7.53 $ a fill · 3 | 256 · -1,273 $ · -4.97 $ a fill · 3 | 287 · -1,574 $ · -5.48 $ a fill · 3 | 324 · -1,659 $ · -5.12 $ a fill · 3 |
| 2026-04 | 1346 · +4,105 $ · +3.05 $ a fill · 1 | 1346 · +4,105 $ · +3.05 $ a fill · 1 | 376 · +1,789 $ · +4.76 $ a fill · 1 | 556 · +2,623 $ · +4.72 $ a fill · 1 | 825 · +3,414 $ · +4.14 $ a fill · 1 | 983 · +3,683 $ · +3.75 $ a fill · 1 | 1121 · +3,409 $ · +3.04 $ a fill · 1 |
| 2026-05 | 497 · +270 $ · +0.54 $ a fill · 2 | 497 · +270 $ · +0.54 $ a fill · 2 | 138 · +573 $ · +4.15 $ a fill · 1 | 228 · +20 $ · +0.09 $ a fill · 2 | 326 · +31 $ · +0.09 $ a fill · 2 | 386 · +128 $ · +0.33 $ a fill · 2 | 456 · +89 $ · +0.19 $ a fill · 2 |
| 2026-06 | 715 · +1,377 $ · +1.93 $ a fill · 2 | 715 · +1,377 $ · +1.93 $ a fill · 2 | 173 · -184 $ · -1.06 $ a fill · 3 | 311 · -25 $ · -0.08 $ a fill · 3 | 442 · +597 $ · +1.35 $ a fill · 2 | 533 · +877 $ · +1.65 $ a fill · 2 | 611 · +1,124 $ · +1.84 $ a fill · 2 |
| 2026-07 | 530 · -505 $ · -0.95 $ a fill · 3 | 530 · -505 $ · -0.95 $ a fill · 3 | 122 · -344 $ · -2.82 $ a fill · 3 | 227 · -805 $ · -3.55 $ a fill · 3 | 323 · -691 $ · -2.14 $ a fill · 3 | 366 · -628 $ · -1.72 $ a fill · 3 | 430 · -345 $ · -0.80 $ a fill · 3 |
| 2026-08 | 706 · +2,299 $ · +3.26 $ a fill · 2 | 706 · +2,299 $ · +3.26 $ a fill · 2 | 272 · +578 $ · +2.12 $ a fill · 2 | 415 · +557 $ · +1.34 $ a fill · 2 | 546 · +532 $ · +0.98 $ a fill · 2 | 608 · +997 $ · +1.64 $ a fill · 2 | 678 · +1,371 $ · +2.02 $ a fill · 2 |
| 2026-09 | 575 · +1,502 $ · +2.61 $ a fill · 1 | 575 · +1,502 $ · +2.61 $ a fill · 1 | 192 · +1,160 $ · +6.04 $ a fill · 1 | 319 · +1,384 $ · +4.34 $ a fill · 1 | 465 · +1,379 $ · +2.97 $ a fill · 1 | 526 · +1,350 $ · +2.57 $ a fill · 1 | 548 · +1,356 $ · +2.47 $ a fill · 1 |
| 2026-10 | 704 · +345 $ · +0.49 $ a fill · 2 | 704 · +345 $ · +0.49 $ a fill · 2 | 239 · +932 $ · +3.90 $ a fill · 1 | 324 · +950 $ · +2.93 $ a fill · 2 | 436 · +863 $ · +1.98 $ a fill · 2 | 483 · +603 $ · +1.25 $ a fill · 2 | 627 · -272 $ · -0.43 $ a fill · 3 |
| 2026-11 | 538 · +810 $ · +1.50 $ a fill · 2 | 538 · +810 $ · +1.50 $ a fill · 2 | 159 · +1,062 $ · +6.68 $ a fill · 1 | 222 · +1,061 $ · +4.78 $ a fill · 1 | 276 · +1,106 $ · +4.01 $ a fill · 1 | 322 · +1,318 $ · +4.09 $ a fill · 1 | 417 · +1,036 $ · +2.48 $ a fill · 2 |
| 2026-12 | 391 · -464 $ · -1.19 $ a fill · 3 | 391 · -464 $ · -1.19 $ a fill · 3 | 151 · +233 $ · +1.54 $ a fill · 2 | 212 · -182 $ · -0.86 $ a fill · 3 | 256 · -342 $ · -1.34 $ a fill · 3 | 277 · -200 $ · -0.72 $ a fill · 3 | 293 · -63 $ · -0.22 $ a fill · 3 |

Months with B sum > 0 of 13 (12.2025 and 12.2026 are partial months), and among the 10 months whose whole history is in the store:

| | all fills | none | column < 5 | column < 10 | column < 20 | column < 30 | column < 50 |
|---|---|---|---|---|---|---|---|
| of 13 | 10 | 10 | 10 | 9 | 10 | 10 | 9 |
| of 10 | 7 | 7 | 7 | 6 | 7 | 7 | 6 |

Months each X moves against the registered row «all fills» and against «none» — B sum under the cap (money, shrinks with the fills left out), B a fill, and the label of the registered rule (better = a lower number):

| X | vs all fills: B sum higher / lower | B a fill higher / lower | label better / worse | vs none: B sum higher / lower | B a fill higher / lower | label better / worse |
|---|---|---|---|---|---|---|
| < 5 | 6 / 7 | 7 / 6 | 4 / 2 | 6 / 7 | 7 / 6 | 4 / 2 |
| < 10 | 4 / 9 | 6 / 7 | 2 / 2 | 4 / 9 | 6 / 7 | 2 / 2 |
| < 20 | 5 / 8 | 5 / 8 | 2 / 1 | 5 / 8 | 5 / 8 | 2 / 1 |
| < 30 | 4 / 9 | 5 / 8 | 2 / 0 | 4 / 9 | 5 / 8 | 2 / 0 |
| < 50 | 3 / 8 | 4 / 7 | 0 / 1 | 3 / 8 | 4 / 7 | 0 / 1 |

### L = 90 days

| month | all fills | none | column < 5 | column < 10 | column < 20 | column < 30 | column < 50 |
|---|---|---|---|---|---|---|---|
| 2025-12† | 307 · +126 $ · +0.41 $ a fill · 2 | 307 · +126 $ · +0.41 $ a fill · 2 | 189 · +65 $ · +0.34 $ a fill · 2 | 244 · +54 $ · +0.22 $ a fill · 2 | 283 · +70 $ · +0.25 $ a fill · 2 | 303 · +89 $ · +0.29 $ a fill · 2 | 307 · +126 $ · +0.41 $ a fill · 2 |
| 2026-01† | 350 · +1,341 $ · +3.83 $ a fill · 2 | 350 · +1,341 $ · +3.83 $ a fill · 2 | 214 · +1,003 $ · +4.69 $ a fill · 2 | 292 · +1,199 $ · +4.10 $ a fill · 1 | 330 · +1,625 $ · +4.92 $ a fill · 1 | 338 · +1,610 $ · +4.76 $ a fill · 1 | 350 · +1,341 $ · +3.83 $ a fill · 2 |
| 2026-02† | 402 · +1,844 $ · +4.59 $ a fill · 1 | 402 · +1,844 $ · +4.59 $ a fill · 1 | 109 · +411 $ · +3.77 $ a fill · 2 | 169 · +714 $ · +4.22 $ a fill · 2 | 275 · +884 $ · +3.21 $ a fill · 2 | 322 · +1,377 $ · +4.28 $ a fill · 1 | 354 · +1,725 $ · +4.87 $ a fill · 1 |
| 2026-03† | 358 · -1,513 $ · -4.23 $ a fill · 3 | 358 · -1,513 $ · -4.23 $ a fill · 3 | 82 · +36 $ · +0.44 $ a fill · 2 | 133 · -562 $ · -4.23 $ a fill · 3 | 228 · -1,191 $ · -5.23 $ a fill · 3 | 276 · -1,620 $ · -5.87 $ a fill · 3 | 322 · -1,694 $ · -5.26 $ a fill · 3 |
| 2026-04 | 1346 · +4,105 $ · +3.05 $ a fill · 1 | 1346 · +4,105 $ · +3.05 $ a fill · 1 | 323 · +1,519 $ · +4.70 $ a fill · 1 | 519 · +2,452 $ · +4.72 $ a fill · 1 | 755 · +3,157 $ · +4.18 $ a fill · 1 | 942 · +3,562 $ · +3.78 $ a fill · 1 | 1115 · +3,325 $ · +2.98 $ a fill · 1 |
| 2026-05 | 497 · +270 $ · +0.54 $ a fill · 2 | 497 · +270 $ · +0.54 $ a fill · 2 | 130 · +593 $ · +4.56 $ a fill · 1 | 215 · -64 $ · -0.30 $ a fill · 3 | 320 · -22 $ · -0.07 $ a fill · 3 | 368 · +147 $ · +0.40 $ a fill · 2 | 455 · +88 $ · +0.19 $ a fill · 2 |
| 2026-06 | 715 · +1,377 $ · +1.93 $ a fill · 2 | 715 · +1,377 $ · +1.93 $ a fill · 2 | 129 · -380 $ · -2.94 $ a fill · 3 | 225 · -21 $ · -0.09 $ a fill · 3 | 369 · +450 $ · +1.22 $ a fill · 2 | 466 · +691 $ · +1.48 $ a fill · 2 | 574 · +1,127 $ · +1.96 $ a fill · 2 |
| 2026-07 | 530 · -505 $ · -0.95 $ a fill · 3 | 530 · -505 $ · -0.95 $ a fill · 3 | 95 · -182 $ · -1.92 $ a fill · 3 | 165 · -401 $ · -2.43 $ a fill · 3 | 273 · -537 $ · -1.97 $ a fill · 3 | 337 · -327 $ · -0.97 $ a fill · 3 | 391 · -26 $ · -0.07 $ a fill · 3 |
| 2026-08 | 706 · +2,299 $ · +3.26 $ a fill · 2 | 706 · +2,299 $ · +3.26 $ a fill · 2 | 236 · +571 $ · +2.42 $ a fill · 2 | 353 · +295 $ · +0.84 $ a fill · 2 | 521 · +423 $ · +0.81 $ a fill · 2 | 572 · +828 $ · +1.45 $ a fill · 2 | 642 · +2,216 $ · +3.45 $ a fill · 2 |
| 2026-09 | 575 · +1,502 $ · +2.61 $ a fill · 1 | 575 · +1,502 $ · +2.61 $ a fill · 1 | 162 · +909 $ · +5.61 $ a fill · 1 | 271 · +1,200 $ · +4.43 $ a fill · 1 | 434 · +1,285 $ · +2.96 $ a fill · 1 | 502 · +1,153 $ · +2.30 $ a fill · 1 | 534 · +1,471 $ · +2.75 $ a fill · 1 |
| 2026-10 | 704 · +345 $ · +0.49 $ a fill · 2 | 704 · +345 $ · +0.49 $ a fill · 2 | 193 · +698 $ · +3.62 $ a fill · 2 | 286 · +1,067 $ · +3.73 $ a fill · 1 | 389 · +892 $ · +2.29 $ a fill · 2 | 457 · +696 $ · +1.52 $ a fill · 2 | 598 · +232 $ · +0.39 $ a fill · 2 |
| 2026-11 | 538 · +810 $ · +1.50 $ a fill · 2 | 538 · +810 $ · +1.50 $ a fill · 2 | 124 · +691 $ · +5.57 $ a fill · 1 | 190 · +896 $ · +4.71 $ a fill · 1 | 253 · +1,010 $ · +3.99 $ a fill · 1 | 301 · +1,226 $ · +4.07 $ a fill · 1 | 364 · +1,265 $ · +3.47 $ a fill · 1 |
| 2026-12 | 391 · -464 $ · -1.19 $ a fill · 3 | 391 · -464 $ · -1.19 $ a fill · 3 | 119 · +190 $ · +1.60 $ a fill · 2 | 190 · +85 $ · +0.45 $ a fill · 2 | 245 · -165 $ · -0.67 $ a fill · 3 | 263 · -39 $ · -0.15 $ a fill · 3 | 271 · -118 $ · -0.43 $ a fill · 3 |

Months with B sum > 0 of 13 (12.2025 and 12.2026 are partial months), and among the 9 months whose whole history is in the store:

| | all fills | none | column < 5 | column < 10 | column < 20 | column < 30 | column < 50 |
|---|---|---|---|---|---|---|---|
| of 13 | 10 | 10 | 11 | 9 | 9 | 10 | 10 |
| of 9 | 7 | 7 | 7 | 6 | 6 | 7 | 7 |

Months each X moves against the registered row «all fills» and against «none» — B sum under the cap (money, shrinks with the fills left out), B a fill, and the label of the registered rule (better = a lower number):

| X | vs all fills: B sum higher / lower | B a fill higher / lower | label better / worse | vs none: B sum higher / lower | B a fill higher / lower | label better / worse |
|---|---|---|---|---|---|---|
| < 5 | 5 / 8 | 8 / 5 | 4 / 2 | 5 / 8 | 8 / 5 | 4 / 2 |
| < 10 | 5 / 8 | 6 / 7 | 4 / 3 | 5 / 8 | 6 / 7 | 4 / 3 |
| < 20 | 5 / 8 | 6 / 7 | 2 / 2 | 5 / 8 | 6 / 7 | 2 / 2 |
| < 30 | 5 / 8 | 5 / 8 | 2 / 0 | 5 / 8 | 5 / 8 | 2 / 0 |
| < 50 | 3 / 8 | 7 / 4 | 1 / 0 | 3 / 8 | 7 / 4 | 1 / 0 |

## 5. The first 90 dates of the store (12.12.2025 – 11.03.2026), printed apart: the history is shorter than L days (the count is cut by the start of the store), column = count

### L = 30 days

| row | fills (cap 25) | net % of the limit a fill [coin-days] [dates] | line B at 500 $ a fill [coin-days] [dates] | line A a fill | B sum | months with B sum > 0 | peak open = capital at 500 $ | label |
|---|---|---|---|---|---|---|---|---|
| all fills | 1146 | +0.867 % [+0.519, +1.235] [+0.380, +1.316] | +2.65 $ [+1.01, +4.34] [+0.60, +4.43] | +3.95 $ | +3,034 $ | 3 of 4 | 25 = 12,500 $ | 1 |
| column none | 1146 | +0.867 % [+0.519, +1.235] [+0.380, +1.316] | +2.65 $ [+1.01, +4.34] [+0.60, +4.43] | +3.95 $ | +3,034 $ | 3 of 4 | 25 = 12,500 $ | 1 |
| column < 50 | 1099 | +0.876 % [+0.514, +1.257] [+0.360, +1.355] | +2.63 $ [+0.95, +4.42] [+0.50, +4.52] | +3.94 $ | +2,890 $ | 3 of 4 | 25 = 12,500 $ | 1 |
| column < 30 | 1036 | +0.933 % [+0.561, +1.321] [+0.437, +1.405] | +2.75 $ [+0.99, +4.59] [+0.73, +4.62] | +4.12 $ | +2,846 $ | 3 of 4 | 25 = 12,500 $ | 1 |
| column < 20 | 981 | +0.915 % [+0.524, +1.315] [+0.387, +1.415] | +2.62 $ [+0.79, +4.48] [+0.48, +4.58] | +4.02 $ | +2,568 $ | 3 of 4 | 25 = 12,500 $ | 1 |
| column < 10 | 818 | +0.889 % [+0.462, +1.316] [+0.291, +1.434] | +2.26 $ [+0.26, +4.30] [-0.18, +4.39] | +3.85 $ | +1,850 $ | 3 of 4 | 25 = 12,500 $ | 2 |
| column < 5 | 621 | +0.870 % [+0.378, +1.363] [+0.106, +1.502] | +2.09 $ [-0.25, +4.46] [-1.00, +4.56] | +3.68 $ | +1,300 $ | 3 of 4 | 25 = 12,500 $ | 2 |

### L = 60 days

| row | fills (cap 25) | net % of the limit a fill [coin-days] [dates] | line B at 500 $ a fill [coin-days] [dates] | line A a fill | B sum | months with B sum > 0 | peak open = capital at 500 $ | label |
|---|---|---|---|---|---|---|---|---|
| all fills | 1146 | +0.867 % [+0.519, +1.235] [+0.380, +1.316] | +2.65 $ [+1.01, +4.34] [+0.60, +4.43] | +3.95 $ | +3,034 $ | 3 of 4 | 25 = 12,500 $ | 1 |
| column none | 1146 | +0.867 % [+0.519, +1.235] [+0.380, +1.316] | +2.65 $ [+1.01, +4.34] [+0.60, +4.43] | +3.95 $ | +3,034 $ | 3 of 4 | 25 = 12,500 $ | 1 |
| column < 50 | 1092 | +0.872 % [+0.509, +1.257] [+0.353, +1.354] | +2.60 $ [+0.90, +4.38] [+0.45, +4.51] | +3.92 $ | +2,840 $ | 3 of 4 | 25 = 12,500 $ | 1 |
| column < 30 | 1029 | +0.917 % [+0.539, +1.308] [+0.417, +1.391] | +2.70 $ [+0.95, +4.55] [+0.66, +4.58] | +4.05 $ | +2,777 $ | 3 of 4 | 25 = 12,500 $ | 1 |
| column < 20 | 945 | +0.893 % [+0.492, +1.308] [+0.345, +1.406] | +2.50 $ [+0.59, +4.43] [+0.30, +4.55] | +3.86 $ | +2,365 $ | 3 of 4 | 25 = 12,500 $ | 1 |
| column < 10 | 764 | +0.885 % [+0.430, +1.342] [+0.251, +1.465] | +2.21 $ [+0.07, +4.36] [-0.41, +4.51] | +3.79 $ | +1,685 $ | 3 of 4 | 25 = 12,500 $ | 2 |
| column < 5 | 551 | +0.986 % [+0.480, +1.496] [+0.191, +1.645] | +2.67 $ [+0.27, +5.17] [-0.47, +5.25] | +4.08 $ | +1,470 $ | 3 of 4 | 25 = 12,500 $ | 2 |

### L = 90 days

| row | fills (cap 25) | net % of the limit a fill [coin-days] [dates] | line B at 500 $ a fill [coin-days] [dates] | line A a fill | B sum | months with B sum > 0 | peak open = capital at 500 $ | label |
|---|---|---|---|---|---|---|---|---|
| all fills | 1146 | +0.867 % [+0.519, +1.235] [+0.380, +1.316] | +2.65 $ [+1.01, +4.34] [+0.60, +4.43] | +3.95 $ | +3,034 $ | 3 of 4 | 25 = 12,500 $ | 1 |
| column none | 1146 | +0.867 % [+0.519, +1.235] [+0.380, +1.316] | +2.65 $ [+1.01, +4.34] [+0.60, +4.43] | +3.95 $ | +3,034 $ | 3 of 4 | 25 = 12,500 $ | 1 |
| column < 50 | 1090 | +0.867 % [+0.503, +1.253] [+0.345, +1.350] | +2.57 $ [+0.87, +4.34] [+0.41, +4.50] | +3.90 $ | +2,804 $ | 3 of 4 | 25 = 12,500 $ | 1 |
| column < 30 | 1019 | +0.923 % [+0.541, +1.319] [+0.417, +1.401] | +2.71 $ [+0.93, +4.58] [+0.66, +4.62] | +4.07 $ | +2,762 $ | 3 of 4 | 25 = 12,500 $ | 1 |
| column < 20 | 936 | +0.877 % [+0.480, +1.287] [+0.323, +1.394] | +2.44 $ [+0.56, +4.33] [+0.25, +4.49] | +3.79 $ | +2,287 $ | 3 of 4 | 25 = 12,500 $ | 1 |
| column < 10 | 742 | +0.966 % [+0.530, +1.413] [+0.322, +1.532] | +2.64 $ [+0.59, +4.78] [+0.08, +4.82] | +4.19 $ | +1,957 $ | 3 of 4 | 25 = 12,500 $ | 1 |
| column < 5 | 537 | +0.991 % [+0.473, +1.505] [+0.176, +1.666] | +2.70 $ [+0.25, +5.21] [-0.56, +5.38] | +4.10 $ | +1,453 $ | 3 of 4 | 25 = 12,500 $ | 2 |

## 6. The opposite side: the often-filled coins alone (column at or above X), no resting order — the material for «virtual». Pooled P and the window W, column = count

Rows: the class's D1 fills before the cap (n · net % · line B a fill [coin-days] · sum), under the cap of 25 on their own fills (n · B a fill · sum), by depth of the level (4 – 6 / 6 – 10 / >= 10 %: n · B a fill) and the skipped refills of a busy rung of the stacked machine (`rearm = 0`, description columns `R0`; the refill is a fill the one-position line does not take; n · net % · line B a fill; no cap, no interval: description).

### L = 30 days

**P**

| X (class at or above) | fills before the cap | net % | B a fill [coin-days] | B sum | cap 25: fills · B a fill · B sum | depth 4–6 % | depth 6–10 % | depth >= 10 % |
|---|---|---|---|---|---|---|---|---|
| 5 | 3950 | +0.909 % | +1.54 $ | +6,082 $ | 3933 · +1.48 $ [+0.18, +2.89] · +5,812 $ | 2685 · +0.43 $ | 990 · +1.97 $ | 275 · +10.86 $ |
| 10 | 2789 | +1.076 % | +1.99 $ | +5,541 $ | 2789 · +1.99 $ [+0.27, +3.91] · +5,541 $ | 1876 · +0.89 $ | 700 · +1.93 $ | 213 · +11.85 $ |
| 20 | 1648 | +1.151 % | +2.53 $ | +4,173 $ | 1648 · +2.53 $ [+0.31, +5.25] · +4,173 $ | 1114 · +1.02 $ | 414 · +2.30 $ | 120 · +17.35 $ |
| 30 | 1122 | +1.352 % | +3.04 $ | +3,412 $ | 1122 · +3.04 $ [+0.31, +6.34] · +3,412 $ | 755 · +1.37 $ | 268 · +1.92 $ | 99 · +18.81 $ |
| 50 | 418 | +2.117 % | +4.48 $ | +1,873 $ | 418 · +4.48 $ [+0.93, +8.32] · +1,873 $ | 274 · +2.73 $ | 96 · -3.08 $ | 48 · +29.60 $ |

**W**

| X (class at or above) | fills before the cap | net % | B a fill [coin-days] | B sum | cap 25: fills · B a fill · B sum | depth 4–6 % | depth 6–10 % | depth >= 10 % |
|---|---|---|---|---|---|---|---|---|
| 5 | 427 | -0.417 % | -2.85 $ | -1,218 $ | 427 · -2.85 $ [-6.49, +0.47] · -1,218 $ | 303 · -0.22 $ | 106 · -5.60 $ | 18 · -31.09 $ |
| 10 | 315 | -0.152 % | -1.32 $ | -416 $ | 315 · -1.32 $ [-5.54, +2.31] · -416 $ | 225 · +1.91 $ | 78 · -6.09 $ | 12 · -30.86 $ |
| 20 | 223 | -0.592 % | -2.55 $ | -568 $ | 223 · -2.55 $ [-8.71, +2.44] · -568 $ | 160 · +1.56 $ | 55 · -7.42 $ | 8 · -51.22 $ |
| 30 | 188 | -1.050 % | -4.20 $ | -789 $ | 188 · -4.20 $ [-11.54, +1.57] · -789 $ | 138 · +0.43 $ | 44 · -7.90 $ | 6 · -83.60 $ |
| 50 | 75 | +0.076 % | -0.92 $ | -69 $ | 75 · -0.92 $ [-6.80, +4.47] · -69 $ | 56 · -2.14 $ | 18 · +1.69 $ | 1 · +20.41 $ |

Skipped refills of a busy rung by the coin's class:

| sample | X | cut | often-filled (column >= X) | rarely-filled (column < X) |
|---|---|---|---|---|
| P | 5 | all skipped refills | 685 · -3.790 % · -17.87 $ | 117 · -0.275 % · -5.17 $ |
| P | 5 | turn (retrace >= 25 %) | 355 · -4.013 % · -15.74 $ | 38 · +0.873 % · +1.06 $ |
| P | 5 | no turn | 330 · -3.550 % · -20.16 $ | 79 · -0.828 % · -8.17 $ |
| P | 10 | all skipped refills | 480 · -4.037 % · -20.11 $ | 322 · -2.145 % · -9.92 $ |
| P | 10 | turn (retrace >= 25 %) | 254 · -5.416 % · -20.81 $ | 139 · -0.114 % · -1.90 $ |
| P | 10 | no turn | 226 · -2.487 % · -19.33 $ | 183 · -3.687 % · -16.01 $ |
| P | 20 | all skipped refills | 170 · +3.038 % · +0.83 $ | 632 · -4.976 % · -20.55 $ |
| P | 20 | turn (retrace >= 25 %) | 86 · +2.339 % · -0.93 $ | 307 · -5.187 % · -17.81 $ |
| P | 20 | no turn | 84 · +3.754 % · +2.63 $ | 325 · -4.776 % · -23.14 $ |
| P | 30 | all skipped refills | 76 · +7.079 % · +10.47 $ | 726 · -4.361 % · -18.79 $ |
| P | 30 | turn (retrace >= 25 %) | 34 · +7.267 % · +12.94 $ | 359 · -4.564 % · -16.68 $ |
| P | 30 | no turn | 42 · +6.927 % · +8.47 $ | 367 · -4.163 % · -20.86 $ |
| P | 50 | all skipped refills | 11 · +12.492 % · +22.14 $ | 791 · -3.496 % · -16.55 $ |
| P | 50 | turn (retrace >= 25 %) | 7 · +10.154 % · +18.16 $ | 386 · -3.789 % · -14.71 $ |
| P | 50 | no turn | 4 · +16.584 % · +29.11 $ | 405 · -3.218 % · -18.31 $ |
| W | 5 | all skipped refills | 19 · +4.063 % · +7.42 $ | 25 · +2.838 % · +8.74 $ |
| W | 5 | turn (retrace >= 25 %) | 11 · +3.279 % · +11.62 $ | 15 · +5.377 % · +17.83 $ |
| W | 5 | no turn | 8 · +5.141 % · +1.64 $ | 10 · -0.970 % · -4.89 $ |
| W | 10 | all skipped refills | 19 · +4.063 % · +7.42 $ | 25 · +2.838 % · +8.74 $ |
| W | 10 | turn (retrace >= 25 %) | 11 · +3.279 % · +11.62 $ | 15 · +5.377 % · +17.83 $ |
| W | 10 | no turn | 8 · +5.141 % · +1.64 $ | 10 · -0.970 % · -4.89 $ |
| W | 20 | all skipped refills | 14 · +3.416 % · +2.94 $ | 30 · +3.344 % · +10.61 $ |
| W | 20 | turn (retrace >= 25 %) | 6 · +1.116 % · +4.68 $ | 20 · +5.501 % · +18.36 $ |
| W | 20 | no turn | 8 · +5.141 % · +1.64 $ | 10 · -0.970 % · -4.89 $ |
| W | 30 | all skipped refills | 14 · +3.416 % · +2.94 $ | 30 · +3.344 % · +10.61 $ |
| W | 30 | turn (retrace >= 25 %) | 6 · +1.116 % · +4.68 $ | 20 · +5.501 % · +18.36 $ |
| W | 30 | no turn | 8 · +5.141 % · +1.64 $ | 10 · -0.970 % · -4.89 $ |
| W | 50 | all skipped refills | 0 | 44 · +3.367 % · +8.17 $ |
| W | 50 | turn (retrace >= 25 %) | 0 | 26 · +4.489 % · +15.20 $ |
| W | 50 | no turn | 0 | 18 · +1.746 % · -1.99 $ |

### L = 60 days

**P**

| X (class at or above) | fills before the cap | net % | B a fill [coin-days] | B sum | cap 25: fills · B a fill · B sum | depth 4–6 % | depth 6–10 % | depth >= 10 % |
|---|---|---|---|---|---|---|---|---|
| 5 | 4604 | +0.888 % | +1.48 $ | +6,825 $ | 4557 · +1.29 $ [+0.14, +2.54] · +5,869 $ | 3147 · +0.47 $ | 1148 · +1.66 $ | 309 · +11.12 $ |
| 10 | 3472 | +0.977 % | +1.77 $ | +6,131 $ | 3472 · +1.77 $ [+0.29, +3.39] · +6,131 $ | 2359 · +0.57 $ | 856 · +1.43 $ | 257 · +13.87 $ |
| 20 | 2216 | +0.927 % | +1.54 $ | +3,419 $ | 2216 · +1.54 $ [-0.47, +3.74] · +3,419 $ | 1482 · +0.49 $ | 563 · +0.95 $ | 171 · +12.58 $ |
| 30 | 1582 | +0.916 % | +1.30 $ | +2,052 $ | 1582 · +1.30 $ [-1.17, +3.98] · +2,052 $ | 1050 · +0.42 $ | 390 · -0.36 $ | 142 · +12.31 $ |
| 50 | 854 | +1.204 % | +2.44 $ | +2,081 $ | 854 · +2.44 $ [-0.05, +4.89] · +2,081 $ | 582 · +1.37 $ | 203 · -0.10 $ | 69 · +18.88 $ |

**W**

| X (class at or above) | fills before the cap | net % | B a fill [coin-days] | B sum | cap 25: fills · B a fill · B sum | depth 4–6 % | depth 6–10 % | depth >= 10 % |
|---|---|---|---|---|---|---|---|---|
| 5 | 498 | -0.140 % | -2.04 $ | -1,018 $ | 495 · -1.99 $ [-5.15, +0.89] · -987 $ | 343 · -0.17 $ | 131 · -3.88 $ | 24 · -18.76 $ |
| 10 | 363 | -0.102 % | -1.48 $ | -536 $ | 363 · -1.48 $ [-5.33, +1.99] · -536 $ | 252 · +0.61 $ | 97 · -3.10 $ | 14 · -27.75 $ |
| 20 | 263 | -0.075 % | -0.79 $ | -208 $ | 263 · -0.79 $ [-5.81, +3.50] · -208 $ | 182 · +2.53 $ | 72 · -3.66 $ | 9 · -44.97 $ |
| 30 | 224 | -0.543 % | -2.37 $ | -531 $ | 224 · -2.37 $ [-8.57, +2.62] · -531 $ | 157 · +0.90 $ | 59 · -4.45 $ | 8 · -51.22 $ |
| 50 | 166 | -0.776 % | -2.68 $ | -444 $ | 166 · -2.68 $ [-9.55, +2.52] · -444 $ | 118 · +0.22 $ | 42 · -4.53 $ | 6 · -46.57 $ |

Skipped refills of a busy rung by the coin's class:

| sample | X | cut | often-filled (column >= X) | rarely-filled (column < X) |
|---|---|---|---|---|
| P | 5 | all skipped refills | 735 · -3.541 % · -16.76 $ | 67 · -0.388 % · -7.86 $ |
| P | 5 | turn (retrace >= 25 %) | 366 · -3.835 % · -15.00 $ | 27 · +0.447 % · -2.16 $ |
| P | 5 | no turn | 369 · -3.249 % · -18.51 $ | 40 · -0.952 % · -11.70 $ |
| P | 10 | all skipped refills | 564 · -4.714 % · -22.31 $ | 238 · +0.128 % · -1.11 $ |
| P | 10 | turn (retrace >= 25 %) | 279 · -5.340 % · -20.71 $ | 114 · +0.865 % · +2.01 $ |
| P | 10 | no turn | 285 · -4.101 % · -23.88 $ | 124 · -0.549 % · -3.98 $ |
| P | 20 | all skipped refills | 304 · -3.965 % · -21.64 $ | 498 · -2.857 % · -12.59 $ |
| P | 20 | turn (retrace >= 25 %) | 139 · -3.850 % · -20.20 $ | 254 · -3.371 % · -10.79 $ |
| P | 20 | no turn | 165 · -4.061 % · -22.86 $ | 244 · -2.323 % · -14.45 $ |
| P | 30 | all skipped refills | 178 · +1.253 % · -2.19 $ | 624 · -4.569 % · -19.96 $ |
| P | 30 | turn (retrace >= 25 %) | 81 · +1.403 % · -2.98 $ | 312 · -4.824 % · -17.01 $ |
| P | 30 | no turn | 97 · +1.128 % · -1.53 $ | 312 · -4.315 % · -22.92 $ |
| P | 50 | all skipped refills | 46 · +5.836 % · +7.69 $ | 756 · -3.832 % · -17.46 $ |
| P | 50 | turn (retrace >= 25 %) | 19 · +5.476 % · +8.88 $ | 374 · -3.999 % · -15.29 $ |
| P | 50 | no turn | 27 · +6.089 % · +6.86 $ | 382 · -3.668 % · -19.59 $ |
| W | 5 | all skipped refills | 20 · +4.119 % · +8.34 $ | 24 · +2.740 % · +8.03 $ |
| W | 5 | turn (retrace >= 25 %) | 12 · +3.437 % · +12.81 $ | 14 · +5.391 % · +17.25 $ |
| W | 5 | no turn | 8 · +5.141 % · +1.64 $ | 10 · -0.970 % · -4.89 $ |
| W | 10 | all skipped refills | 19 · +4.063 % · +7.42 $ | 25 · +2.838 % · +8.74 $ |
| W | 10 | turn (retrace >= 25 %) | 11 · +3.279 % · +11.62 $ | 15 · +5.377 % · +17.83 $ |
| W | 10 | no turn | 8 · +5.141 % · +1.64 $ | 10 · -0.970 % · -4.89 $ |
| W | 20 | all skipped refills | 14 · +3.416 % · +2.94 $ | 30 · +3.344 % · +10.61 $ |
| W | 20 | turn (retrace >= 25 %) | 6 · +1.116 % · +4.68 $ | 20 · +5.501 % · +18.36 $ |
| W | 20 | no turn | 8 · +5.141 % · +1.64 $ | 10 · -0.970 % · -4.89 $ |
| W | 30 | all skipped refills | 14 · +3.416 % · +2.94 $ | 30 · +3.344 % · +10.61 $ |
| W | 30 | turn (retrace >= 25 %) | 6 · +1.116 % · +4.68 $ | 20 · +5.501 % · +18.36 $ |
| W | 30 | no turn | 8 · +5.141 % · +1.64 $ | 10 · -0.970 % · -4.89 $ |
| W | 50 | all skipped refills | 14 · +3.416 % · +2.94 $ | 30 · +3.344 % · +10.61 $ |
| W | 50 | turn (retrace >= 25 %) | 6 · +1.116 % · +4.68 $ | 20 · +5.501 % · +18.36 $ |
| W | 50 | no turn | 8 · +5.141 % · +1.64 $ | 10 · -0.970 % · -4.89 $ |

### L = 90 days

**P**

| X (class at or above) | fills before the cap | net % | B a fill [coin-days] | B sum | cap 25: fills · B a fill · B sum | depth 4–6 % | depth 6–10 % | depth >= 10 % |
|---|---|---|---|---|---|---|---|---|
| 5 | 4985 | +0.932 % | +1.69 $ | +8,422 $ | 4858 · +1.22 $ [+0.12, +2.42] · +5,947 $ | 3422 · +0.62 $ | 1239 · +1.87 $ | 324 · +12.23 $ |
| 10 | 3938 | +0.942 % | +1.72 $ | +6,756 $ | 3922 · +1.59 $ [+0.28, +3.05] · +6,230 $ | 2703 · +0.53 $ | 960 · +1.53 $ | 275 · +13.99 $ |
| 20 | 2594 | +0.882 % | +1.50 $ | +3,890 $ | 2594 · +1.50 $ [-0.26, +3.41] · +3,890 $ | 1769 · +0.77 $ | 641 · +0.53 $ | 184 · +11.86 $ |
| 30 | 1878 | +0.850 % | +1.23 $ | +2,311 $ | 1878 · +1.23 $ [-0.91, +3.51] · +2,311 $ | 1258 · +0.45 $ | 467 · -0.16 $ | 153 · +11.91 $ |
| 50 | 1103 | +0.698 % | +0.40 $ | +441 $ | 1103 · +0.40 $ [-2.09, +2.86] · +441 $ | 747 · +0.30 $ | 264 · -1.59 $ | 92 · +6.93 $ |

**W**

| X (class at or above) | fills before the cap | net % | B a fill [coin-days] | B sum | cap 25: fills · B a fill · B sum | depth 4–6 % | depth 6–10 % | depth >= 10 % |
|---|---|---|---|---|---|---|---|---|
| 5 | 581 | +0.210 % | -0.66 $ | -381 $ | 546 · -1.13 $ [-4.06, +1.56] · -617 $ | 392 · +0.62 $ | 160 · -2.14 $ | 29 · -9.70 $ |
| 10 | 419 | -0.151 % | -1.69 $ | -708 $ | 419 · -1.69 $ [-5.25, +1.54] · -708 $ | 287 · -0.53 $ | 114 · -1.00 $ | 18 · -24.58 $ |
| 20 | 297 | -0.222 % | -1.56 $ | -463 $ | 297 · -1.56 $ [-6.20, +2.55] · -463 $ | 205 · +1.67 $ | 80 · -4.98 $ | 12 · -33.95 $ |
| 30 | 258 | -0.424 % | -2.56 $ | -660 $ | 258 · -2.56 $ [-8.05, +2.03] · -660 $ | 177 · +0.60 $ | 70 · -5.14 $ | 11 · -37.03 $ |
| 50 | 218 | -0.863 % | -4.00 $ | -872 $ | 218 · -4.00 $ [-10.38, +1.11] · -872 $ | 150 · -0.77 $ | 59 · -5.13 $ | 9 · -50.38 $ |

Skipped refills of a busy rung by the coin's class:

| sample | X | cut | often-filled (column >= X) | rarely-filled (column < X) |
|---|---|---|---|---|
| P | 5 | all skipped refills | 766 · -3.404 % · -16.17 $ | 36 · -0.583 % · -12.91 $ |
| P | 5 | turn (retrace >= 25 %) | 384 · -3.565 % · -14.00 $ | 9 · -2.498 % · -19.31 $ |
| P | 5 | no turn | 382 · -3.242 % · -18.34 $ | 27 · +0.055 % · -10.78 $ |
| P | 10 | all skipped refills | 623 · -3.937 % · -18.96 $ | 179 · -0.982 % · -5.80 $ |
| P | 10 | turn (retrace >= 25 %) | 298 · -4.670 % · -18.34 $ | 95 · +0.003 % · -0.87 $ |
| P | 10 | no turn | 325 · -3.264 % · -19.52 $ | 84 · -2.095 % · -11.38 $ |
| P | 20 | all skipped refills | 332 · -4.205 % · -22.79 $ | 470 · -2.622 % · -11.24 $ |
| P | 20 | turn (retrace >= 25 %) | 147 · -4.220 % · -21.80 $ | 246 · -3.135 % · -9.53 $ |
| P | 20 | no turn | 185 · -4.194 % · -23.58 $ | 224 · -2.058 % · -13.11 $ |
| P | 30 | all skipped refills | 187 · +1.245 % · -1.80 $ | 615 · -4.652 % · -20.34 $ |
| P | 30 | turn (retrace >= 25 %) | 87 · +1.408 % · -2.20 $ | 306 · -4.948 % · -17.51 $ |
| P | 30 | no turn | 100 · +1.104 % · -1.45 $ | 309 · -4.360 % · -23.15 $ |
| P | 50 | all skipped refills | 60 · +1.888 % · -0.76 $ | 742 · -3.695 % · -17.25 $ |
| P | 50 | turn (retrace >= 25 %) | 23 · +4.620 % · +7.22 $ | 370 · -4.048 % · -15.45 $ |
| P | 50 | no turn | 37 · +0.191 % · -5.73 $ | 372 · -3.344 % · -19.05 $ |
| W | 5 | all skipped refills | 33 · +4.638 % · +11.78 $ | 11 · -0.447 % · -2.65 $ |
| W | 5 | turn (retrace >= 25 %) | 25 · +4.477 % · +15.02 $ | 1 · +4.791 % · +19.76 $ |
| W | 5 | no turn | 8 · +5.141 % · +1.64 $ | 10 · -0.970 % · -4.89 $ |
| W | 10 | all skipped refills | 19 · +4.063 % · +7.42 $ | 25 · +2.838 % · +8.74 $ |
| W | 10 | turn (retrace >= 25 %) | 11 · +3.279 % · +11.62 $ | 15 · +5.377 % · +17.83 $ |
| W | 10 | no turn | 8 · +5.141 % · +1.64 $ | 10 · -0.970 % · -4.89 $ |
| W | 20 | all skipped refills | 14 · +3.416 % · +2.94 $ | 30 · +3.344 % · +10.61 $ |
| W | 20 | turn (retrace >= 25 %) | 6 · +1.116 % · +4.68 $ | 20 · +5.501 % · +18.36 $ |
| W | 20 | no turn | 8 · +5.141 % · +1.64 $ | 10 · -0.970 % · -4.89 $ |
| W | 30 | all skipped refills | 14 · +3.416 % · +2.94 $ | 30 · +3.344 % · +10.61 $ |
| W | 30 | turn (retrace >= 25 %) | 6 · +1.116 % · +4.68 $ | 20 · +5.501 % · +18.36 $ |
| W | 30 | no turn | 8 · +5.141 % · +1.64 $ | 10 · -0.970 % · -4.89 $ |
| W | 50 | all skipped refills | 14 · +3.416 % · +2.94 $ | 30 · +3.344 % · +10.61 $ |
| W | 50 | turn (retrace >= 25 %) | 6 · +1.116 % · +4.68 $ | 20 · +5.501 % · +18.36 $ |
| W | 50 | no turn | 8 · +5.141 % · +1.64 $ | 10 · -0.970 % · -4.89 $ |

## A1. The row of thresholds, pooled P (12.03 – 13.12.2026; seen months and the window), cap 25, line B at 500 $, column = rate — column as a RATE (appendix; the headline is the count)

### L = 30 days

| row | fills (cap 25) | net % of the limit a fill [coin-days] [dates] | line B at 500 $ a fill [coin-days] [dates] | line A a fill | B sum | months with B sum > 0 | peak open = capital at 500 $ | label |
|---|---|---|---|---|---|---|---|---|
| all fills (registered row, every fill) | 6273 | +0.721 % [+0.466, +1.010] [+0.445, +1.011] | +1.36 $ [+0.49, +2.33] [+0.36, +2.34] | +2.92 $ | +8,501 $ | 7 of 10 | 26 = 13,000 $ | 1 |
| column none (every classified fill) | 5374 | +0.614 % [+0.385, +0.862] [+0.359, +0.875] | +0.82 $ [+0.01, +1.64] [-0.11, +1.72] | +2.43 $ | +4,395 $ | 6 of 10 | 25 = 12,500 $ | 2 |
| column < 50 | 4017 | +0.588 % [+0.401, +0.771] [+0.359, +0.802] | +0.95 $ [+0.09, +1.79] [-0.05, +1.92] | +2.49 $ | +3,814 $ | 6 of 10 | 25 = 12,500 $ | 2 |
| column < 30 | 3049 | +0.608 % [+0.395, +0.819] [+0.328, +0.876] | +1.05 $ [+0.05, +2.02] [-0.21, +2.27] | +2.51 $ | +3,204 $ | 5 of 10 | 25 = 12,500 $ | 2 |
| column < 20 | 2278 | +0.697 % [+0.445, +0.939] [+0.354, +1.035] | +1.34 $ [+0.13, +2.49] [-0.21, +2.85] | +2.94 $ | +3,049 $ | 5 of 10 | 25 = 12,500 $ | 2 |
| column < 10 | 1327 | +0.930 % [+0.650, +1.199] [+0.501, +1.371] | +2.72 $ [+1.42, +3.96] [+0.75, +4.75] | +4.29 $ | +3,605 $ | 5 of 10 | 25 = 12,500 $ | 1 |
| column < 5 | 709 | +1.288 % [+0.973, +1.593] [+0.860, +1.759] | +4.19 $ [+2.74, +5.61] [+2.14, +6.41] | +5.86 $ | +2,970 $ | 8 of 10 | 25 = 12,500 $ | 1 |

Concentration and the list before the cap:

| row | fills | best coin-day share of the B sum | best date share | worst coin | worst date | no cap: fills · B a fill · B sum · peak |
|---|---|---|---|---|---|---|
| all fills | 6273 | 27 % | 28 % | BULLAUSDT -1,150 $ | -805 $ | 6744 · +2.48 $ · +16,749 $ · 144 |
| column none | 5374 | 8 % | 21 % | BULLAUSDT -1,150 $ | -805 $ | 5672 · +1.47 $ · +8,359 $ · 116 |
| column < 50 | 4017 | 8 % | 23 % | UAIUSDT -852 $ | -803 $ | 4276 · +1.60 $ · +6,860 $ · 114 |
| column < 30 | 3049 | 10 % | 31 % | HUSDT -647 $ | -761 $ | 3275 · +1.70 $ · +5,580 $ · 113 |
| column < 20 | 2278 | 8 % | 37 % | HUSDT -684 $ | -798 $ | 2476 · +1.96 $ · +4,846 $ · 111 |
| column < 10 | 1327 | 4 % | 33 % | TAKEUSDT -334 $ | -451 $ | 1499 · +3.28 $ · +4,911 $ · 108 |
| column < 5 | 709 | 3 % | 22 % | TAKEUSDT -182 $ | -248 $ | 850 · +4.77 $ · +4,056 $ · 97 |

### L = 60 days

| row | fills (cap 25) | net % of the limit a fill [coin-days] [dates] | line B at 500 $ a fill [coin-days] [dates] | line A a fill | B sum | months with B sum > 0 | peak open = capital at 500 $ | label |
|---|---|---|---|---|---|---|---|---|
| all fills (registered row, every fill) | 6273 | +0.721 % [+0.466, +1.010] [+0.445, +1.011] | +1.36 $ [+0.49, +2.33] [+0.36, +2.34] | +2.92 $ | +8,501 $ | 7 of 10 | 26 = 13,000 $ | 1 |
| column none (every classified fill) | 5889 | +0.722 % [+0.448, +1.034] [+0.429, +1.029] | +1.31 $ [+0.38, +2.33] [+0.25, +2.36] | +2.91 $ | +7,704 $ | 7 of 10 | 26 = 13,000 $ | 1 |
| column < 50 | 3281 | +0.530 % [+0.320, +0.732] [+0.274, +0.782] | +0.89 $ [-0.08, +1.82] [-0.29, +2.04] | +2.30 $ | +2,922 $ | 6 of 10 | 25 = 12,500 $ | 2 |
| column < 30 | 2179 | +0.678 % [+0.422, +0.921] [+0.335, +1.019] | +1.54 $ [+0.32, +2.69] [-0.09, +3.13] | +2.96 $ | +3,356 $ | 5 of 10 | 25 = 12,500 $ | 2 |
| column < 20 | 1512 | +0.831 % [+0.537, +1.111] [+0.440, +1.221] | +2.31 $ [+0.88, +3.62] [+0.48, +4.11] | +3.75 $ | +3,487 $ | 5 of 10 | 25 = 12,500 $ | 1 |
| column < 10 | 753 | +1.000 % [+0.652, +1.338] [+0.536, +1.469] | +3.40 $ [+1.77, +4.96] [+1.20, +5.61] | +4.62 $ | +2,558 $ | 8 of 10 | 26 = 13,000 $ | 1 |
| column < 5 | 470 | +1.449 % [+1.056, +1.836] [+0.798, +2.206] | +4.85 $ [+3.04, +6.66] [+2.10, +7.91] | +6.63 $ | +2,280 $ | 9 of 10 | 25 = 12,500 $ | 1 |

Concentration and the list before the cap:

| row | fills | best coin-day share of the B sum | best date share | worst coin | worst date | no cap: fills · B a fill · B sum · peak |
|---|---|---|---|---|---|---|
| all fills | 6273 | 27 % | 28 % | BULLAUSDT -1,150 $ | -805 $ | 6744 · +2.48 $ · +16,749 $ · 144 |
| column none | 5889 | 29 % | 31 % | BULLAUSDT -1,150 $ | -805 $ | 6268 · +2.19 $ · +13,705 $ · 116 |
| column < 50 | 3281 | 11 % | 26 % | LYNUSDT -700 $ | -783 $ | 3571 · +1.95 $ · +6,969 $ · 112 |
| column < 30 | 2179 | 7 % | 32 % | HUSDT -642 $ | -763 $ | 2413 · +2.53 $ · +6,093 $ · 109 |
| column < 20 | 1512 | 4 % | 27 % | HUSDT -720 $ | -826 $ | 1704 · +3.45 $ · +5,883 $ · 102 |
| column < 10 | 753 | 5 % | 27 % | HUSDT -308 $ | -315 $ | 887 · +4.66 $ · +4,137 $ · 89 |
| column < 5 | 470 | 4 % | 36 % | ONEUSDT -137 $ | -137 $ | 545 · +5.38 $ · +2,932 $ · 73 |

### L = 90 days

| row | fills (cap 25) | net % of the limit a fill [coin-days] [dates] | line B at 500 $ a fill [coin-days] [dates] | line A a fill | B sum | months with B sum > 0 | peak open = capital at 500 $ | label |
|---|---|---|---|---|---|---|---|---|
| all fills (registered row, every fill) | 6273 | +0.721 % [+0.466, +1.010] [+0.445, +1.011] | +1.36 $ [+0.49, +2.33] [+0.36, +2.34] | +2.92 $ | +8,501 $ | 7 of 10 | 26 = 13,000 $ | 1 |
| column none (every classified fill) | 6073 | +0.722 % [+0.458, +1.023] [+0.433, +1.024] | +1.32 $ [+0.41, +2.33] [+0.28, +2.34] | +2.92 $ | +8,036 $ | 7 of 10 | 26 = 13,000 $ | 1 |
| column < 50 | 2607 | +0.599 % [+0.365, +0.832] [+0.295, +0.902] | +1.17 $ [+0.08, +2.25] [-0.25, +2.58] | +2.62 $ | +3,046 $ | 5 of 10 | 25 = 12,500 $ | 2 |
| column < 30 | 1618 | +0.667 % [+0.359, +0.961] [+0.284, +1.028] | +1.68 $ [+0.16, +3.09] [-0.17, +3.43] | +3.02 $ | +2,718 $ | 5 of 10 | 25 = 12,500 $ | 2 |
| column < 20 | 1052 | +0.906 % [+0.562, +1.224] [+0.514, +1.267] | +2.91 $ [+1.36, +4.33] [+1.08, +4.64] | +4.15 $ | +3,065 $ | 7 of 10 | 25 = 12,500 $ | 1 |
| column < 10 | 542 | +1.148 % [+0.777, +1.526] [+0.582, +1.778] | +3.84 $ [+2.16, +5.54] [+1.37, +6.46] | +5.20 $ | +2,083 $ | 9 of 10 | 25 = 12,500 $ | 1 |
| column < 5 | 378 | +1.439 % [+0.995, +1.874] [+0.690, +2.247] | +4.41 $ [+2.36, +6.40] [+1.37, +7.63] | +6.16 $ | +1,666 $ | 9 of 10 | 25 = 12,500 $ | 1 |

Concentration and the list before the cap:

| row | fills | best coin-day share of the B sum | best date share | worst coin | worst date | no cap: fills · B a fill · B sum · peak |
|---|---|---|---|---|---|---|
| all fills | 6273 | 27 % | 28 % | BULLAUSDT -1,150 $ | -805 $ | 6744 · +2.48 $ · +16,749 $ · 144 |
| column none | 6073 | 28 % | 29 % | BULLAUSDT -1,150 $ | -805 $ | 6502 · +2.31 $ · +14,993 $ · 123 |
| column < 50 | 2607 | 9 % | 37 % | HUSDT -657 $ | -785 $ | 2876 · +2.35 $ · +6,767 $ · 106 |
| column < 30 | 1618 | 5 % | 31 % | HUSDT -720 $ | -807 $ | 1836 · +3.20 $ · +5,877 $ · 99 |
| column < 20 | 1052 | 5 % | 17 % | HUSDT -542 $ | -616 $ | 1203 · +4.27 $ · +5,140 $ · 87 |
| column < 10 | 542 | 5 % | 36 % | ICNTUSDT -145 $ | -137 $ | 616 · +4.40 $ · +2,709 $ · 68 |
| column < 5 | 378 | 5 % | 41 % | XPLUSDT -192 $ | -137 $ | 408 · +4.86 $ · +1,982 $ · 47 |

## A2. The same rows by sample: seen months (H1c, a) and the window W (cap 25, line B at 500 $), column = rate

### L = 30 days

| row | H1c: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label | a: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label | W: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label | seen: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label |
|---|---|---|---|---|
| all fills | 2114 · +1.48 $ [+0.24, +2.73] [-0.03, +2.92] · +3,137 $ · 2 of 3 · 2 · no cap 2114 · +1.48 $ | 3455 · +1.61 $ [+0.29, +3.05] [+0.16, +3.13] · +5,545 $ · 5 of 6 · 1 · no cap 3741 · +3.37 $ | 704 · -0.26 $ [-2.65, +1.98] [-2.96, +2.67] · -182 $ · 1 of 2 · 3 · no cap 889 · +1.13 $ | 5569 · +1.56 $ [+0.59, +2.56] [+0.50, +2.67] · +8,683 $ · 7 of 9 · 1 · no cap 5855 · +2.69 $ |
| column none | 1790 · +1.13 $ [-0.23, +2.50] [-0.46, +2.62] · +2,016 $ · 1 of 3 · 2 · no cap 1790 · +1.13 $ | 2890 · +0.87 $ [-0.24, +1.95] [-0.51, +2.17] · +2,526 $ · 5 of 6 · 2 · no cap 3003 · +1.77 $ | 694 · -0.21 $ [-2.63, +2.02] [-2.95, +2.73] · -146 $ · 1 of 2 · 3 · no cap 879 · +1.18 $ | 4680 · +0.97 $ [+0.09, +1.80] [-0.03, +1.93] · +4,542 $ · 6 of 9 · 2 · no cap 4793 · +1.53 $ |
| column < 50 | 1228 · +0.71 $ [-1.04, +2.47] [-1.17, +2.41] · +868 $ · 1 of 3 · 2 · no cap 1228 · +0.71 $ | 2231 · +1.00 $ [-0.08, +2.04] [-0.46, +2.37] · +2,226 $ · 5 of 6 · 2 · no cap 2307 · +1.75 $ | 558 · +1.29 $ [-0.97, +3.36] [-1.33, +3.97] · +719 $ · 1 of 2 · 2 · no cap 741 · +2.65 $ | 3459 · +0.89 $ [-0.05, +1.82] [-0.22, +1.95] · +3,095 $ · 6 of 9 · 2 · no cap 3535 · +1.39 $ |
| column < 30 | 886 · +0.66 $ [-1.42, +2.70] [-1.74, +2.83] · +585 $ · 1 of 3 · 2 · no cap 886 · +0.66 $ | 1681 · +1.13 $ [-0.16, +2.35] [-0.69, +2.81] · +1,906 $ · 4 of 6 · 2 · no cap 1729 · +1.80 $ | 482 · +1.48 $ [-0.99, +3.73] [-1.61, +4.66] · +713 $ · 1 of 2 · 2 · no cap 660 · +2.85 $ | 2567 · +0.97 $ [-0.16, +2.03] [-0.40, +2.31] · +2,492 $ · 5 of 9 · 2 · no cap 2615 · +1.42 $ |
| column < 20 | 601 · +1.24 $ [-1.38, +3.74] [-1.78, +3.78] · +747 $ · 1 of 3 · 2 · no cap 601 · +1.24 $ | 1253 · +1.47 $ [-0.08, +2.91] [-0.78, +3.62] · +1,844 $ · 4 of 6 · 2 · no cap 1277 · +1.95 $ | 424 · +1.08 $ [-1.65, +3.58] [-2.04, +4.47] · +458 $ · 1 of 2 · 2 · no cap 598 · +2.68 $ | 1854 · +1.40 $ [+0.02, +2.71] [-0.38, +3.08] · +2,591 $ · 5 of 9 · 2 · no cap 1878 · +1.73 $ |
| column < 10 | 328 · +2.43 $ [-0.08, +4.91] [-0.09, +4.90] · +798 $ · 1 of 3 · 2 · no cap 328 · +2.43 $ | 658 · +3.52 $ [+1.62, +5.26] [+0.31, +6.72] · +2,314 $ · 4 of 6 · 1 · no cap 666 · +3.79 $ | 341 · +1.45 $ [-1.32, +4.02] [-1.72, +5.06] · +494 $ · 1 of 2 · 2 · no cap 505 · +3.15 $ | 986 · +3.16 $ [+1.61, +4.59] [+0.95, +5.52] · +3,112 $ · 5 of 9 · 1 · no cap 994 · +3.34 $ |
| column < 5 | 155 · +5.08 $ [+2.14, +7.82] [+2.02, +8.00] · +787 $ · 2 of 3 · 1 · no cap 155 · +5.08 $ | 297 · +4.88 $ [+2.49, +7.16] [+1.36, +8.51] · +1,451 $ · 4 of 6 · 1 · no cap 297 · +4.88 $ | 257 · +2.85 $ [+0.30, +5.26] [-0.05, +6.64] · +732 $ · 2 of 2 · 2 · no cap 398 · +4.57 $ | 452 · +4.95 $ [+3.13, +6.69] [+2.44, +7.53] · +2,238 $ · 6 of 9 · 1 · no cap 452 · +4.95 $ |

The window and the seen months by their worst coin and worst date (cap 25):

| row | H1c: worst coin · worst date · best coin-day share · best date share | a: worst coin · worst date · best coin-day share · best date share | W: worst coin · worst date · best coin-day share · best date share |
|---|---|---|---|
| all fills | LYNUSDT -554 $ · -485 $ · 10 % · 21 % | UAIUSDT -655 $ · -805 $ · 41 % · 43 % | BULLAUSDT -766 $ · -595 $ · – · – |
| column none | LYNUSDT -554 $ · -489 $ · 15 % · 31 % | UAIUSDT -655 $ · -805 $ · 15 % · 36 % | BULLAUSDT -766 $ · -595 $ · – · – |
| column < 50 | LYNUSDT -554 $ · -501 $ · 36 % · 60 % | UAIUSDT -569 $ · -803 $ · 8 % · 40 % | UAIUSDT -172 $ · -516 $ · 19 % · 51 % |
| column < 30 | LYNUSDT -502 $ · -514 $ · 53 % · 89 % | HUSDT -626 $ · -761 $ · 9 % · 52 % | LYNUSDT -171 $ · -563 $ · 20 % · 39 % |
| column < 20 | ESPORTSUSDT -538 $ · -579 $ · 32 % · 48 % | HUSDT -663 $ · -798 $ · 6 % · 61 % | LYNUSDT -185 $ · -527 $ · 31 % · 54 % |
| column < 10 | BSBUSDT -214 $ · -136 $ · 9 % · 15 % | HUSDT -276 $ · -417 $ · 6 % · 51 % | AVAAIUSDT -190 $ · -451 $ · 28 % · 36 % |
| column < 5 | VICUSDT -90 $ · -81 $ · 8 % · 15 % | ICNTUSDT -145 $ · -147 $ · 7 % · 46 % | TAKEUSDT -93 $ · -248 $ · 14 % · 23 % |

### L = 60 days

| row | H1c: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label | a: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label | W: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label | seen: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label |
|---|---|---|---|---|
| all fills | 2114 · +1.48 $ [+0.24, +2.73] [-0.03, +2.92] · +3,137 $ · 2 of 3 · 2 · no cap 2114 · +1.48 $ | 3455 · +1.61 $ [+0.29, +3.05] [+0.16, +3.13] · +5,545 $ · 5 of 6 · 1 · no cap 3741 · +3.37 $ | 704 · -0.26 $ [-2.65, +1.98] [-2.96, +2.67] · -182 $ · 1 of 2 · 3 · no cap 889 · +1.13 $ | 5569 · +1.56 $ [+0.59, +2.56] [+0.50, +2.67] · +8,683 $ · 7 of 9 · 1 · no cap 5855 · +2.69 $ |
| column none | 1964 · +1.30 $ [+0.02, +2.61] [-0.25, +2.80] · +2,552 $ · 2 of 3 · 2 · no cap 1964 · +1.30 $ | 3228 · +1.65 $ [+0.25, +3.16] [+0.07, +3.30] · +5,339 $ · 5 of 6 · 1 · no cap 3422 · +2.97 $ | 697 · -0.27 $ [-2.66, +1.96] [-2.99, +2.65] · -187 $ · 1 of 2 · 3 · no cap 882 · +1.13 $ | 5192 · +1.52 $ [+0.49, +2.59] [+0.39, +2.68] · +7,891 $ · 7 of 9 · 1 · no cap 5386 · +2.36 $ |
| column < 50 | 1015 · +0.68 $ [-1.29, +2.67] [-1.66, +2.87] · +694 $ · 1 of 3 · 2 · no cap 1015 · +0.68 $ | 1814 · +1.02 $ [-0.16, +2.18] [-0.53, +2.48] · +1,859 $ · 5 of 6 · 2 · no cap 1928 · +2.46 $ | 452 · +0.82 $ [-1.75, +3.18] [-2.25, +4.12] · +369 $ · 1 of 2 · 2 · no cap 628 · +2.43 $ | 2829 · +0.90 $ [-0.20, +1.95] [-0.38, +2.11] · +2,553 $ · 6 of 9 · 2 · no cap 2943 · +1.85 $ |
| column < 30 | 640 · +1.05 $ [-1.53, +3.47] [-2.01, +3.72] · +672 $ · 1 of 3 · 2 · no cap 640 · +1.05 $ | 1148 · +1.86 $ [+0.18, +3.39] [-0.50, +4.09] · +2,134 $ · 4 of 6 · 2 · no cap 1213 · +3.05 $ | 391 · +1.41 $ [-1.19, +3.81] [-1.88, +4.97] · +549 $ · 1 of 2 · 2 · no cap 560 · +3.07 $ | 1788 · +1.57 $ [+0.14, +2.91] [-0.28, +3.34] · +2,806 $ · 5 of 9 · 2 · no cap 1853 · +2.36 $ |
| column < 20 | 440 · +2.93 $ [+0.82, +5.11] [+0.52, +5.12] · +1,289 $ · 1 of 3 · 1 · no cap 440 · +2.93 $ | 743 · +2.36 $ [-0.01, +4.40] [-0.83, +5.23] · +1,752 $ · 4 of 6 · 2 · no cap 783 · +3.66 $ | 329 · +1.36 $ [-1.32, +3.89] [-1.54, +4.66] · +446 $ · 1 of 2 · 2 · no cap 481 · +3.59 $ | 1183 · +2.57 $ [+0.85, +4.12] [+0.41, +4.57] · +3,041 $ · 5 of 9 · 1 · no cap 1223 · +3.40 $ |
| column < 10 | 209 · +4.31 $ [+1.78, +6.89] [+1.59, +7.10] · +900 $ · 2 of 3 · 1 · no cap 209 · +4.31 $ | 312 · +3.02 $ [+0.10, +5.72] [-1.19, +6.83] · +943 $ · 4 of 6 · 2 · no cap 326 · +4.46 $ | 232 · +3.08 $ [+0.24, +5.76] [-0.25, +7.49] · +715 $ · 2 of 2 · 2 · no cap 352 · +5.07 $ | 521 · +3.54 $ [+1.51, +5.53] [+0.91, +6.10] · +1,843 $ · 6 of 9 · 1 · no cap 535 · +4.40 $ |
| column < 5 | 121 · +5.30 $ [+1.96, +8.59] [+1.83, +8.96] · +642 $ · 3 of 3 · 1 · no cap 121 · +5.30 $ | 190 · +5.73 $ [+2.63, +8.77] [-0.34, +11.03] · +1,088 $ · 5 of 6 · 2 · no cap 191 · +5.96 $ | 159 · +3.46 $ [+0.24, +6.46] [+0.73, +7.59] · +550 $ · 2 of 2 · 1 · no cap 233 · +4.95 $ | 311 · +5.56 $ [+3.35, +7.88] [+1.64, +9.30] · +1,730 $ · 8 of 9 · 1 · no cap 312 · +5.70 $ |

The window and the seen months by their worst coin and worst date (cap 25):

| row | H1c: worst coin · worst date · best coin-day share · best date share | a: worst coin · worst date · best coin-day share · best date share | W: worst coin · worst date · best coin-day share · best date share |
|---|---|---|---|
| all fills | LYNUSDT -554 $ · -485 $ · 10 % · 21 % | UAIUSDT -655 $ · -805 $ · 41 % · 43 % | BULLAUSDT -766 $ · -595 $ · – · – |
| column none | LYNUSDT -554 $ · -489 $ · 12 % · 25 % | UAIUSDT -655 $ · -805 $ · 42 % · 44 % | BULLAUSDT -766 $ · -595 $ · – · – |
| column < 50 | LYNUSDT -543 $ · -501 $ · 45 % · 90 % | HUSDT -580 $ · -783 $ · 8 % · 41 % | LYNUSDT -185 $ · -563 $ · 38 % · 67 % |
| column < 30 | ESPORTSUSDT -505 $ · -546 $ · 33 % · 59 % | HUSDT -622 $ · -763 $ · 6 % · 51 % | LYNUSDT -209 $ · -543 $ · 25 % · 50 % |
| column < 20 | LYNUSDT -224 $ · -184 $ · 12 % · 21 % | HUSDT -699 $ · -826 $ · 6 % · 53 % | AVAAIUSDT -190 $ · -382 $ · 31 % · 44 % |
| column < 10 | FARTCOINUSDT -68 $ · -107 $ · 8 % · 14 % | HUSDT -287 $ · -315 $ · 8 % · 73 % | XPLUSDT -106 $ · -250 $ · 17 % · 27 % |
| column < 5 | FARTCOINUSDT -68 $ · -78 $ · 10 % · 19 % | ONEUSDT -137 $ · -137 $ · 9 % · 75 % | XPLUSDT -106 $ · -77 $ · 15 % · 26 % |

### L = 90 days

| row | H1c: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label | a: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label | W: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label | seen: fills · B a fill [coin-days] [dates] · B sum · months > 0 · label |
|---|---|---|---|---|
| all fills | 2114 · +1.48 $ [+0.24, +2.73] [-0.03, +2.92] · +3,137 $ · 2 of 3 · 2 · no cap 2114 · +1.48 $ | 3455 · +1.61 $ [+0.29, +3.05] [+0.16, +3.13] · +5,545 $ · 5 of 6 · 1 · no cap 3741 · +3.37 $ | 704 · -0.26 $ [-2.65, +1.98] [-2.96, +2.67] · -182 $ · 1 of 2 · 3 · no cap 889 · +1.13 $ | 5569 · +1.56 $ [+0.59, +2.56] [+0.50, +2.67] · +8,683 $ · 7 of 9 · 1 · no cap 5855 · +2.69 $ |
| column none | 2046 · +1.30 $ [+0.03, +2.57] [-0.24, +2.76] · +2,652 $ · 2 of 3 · 2 · no cap 2046 · +1.30 $ | 3327 · +1.66 $ [+0.28, +3.14] [+0.11, +3.27] · +5,517 $ · 5 of 6 · 1 · no cap 3571 · +3.16 $ | 700 · -0.19 $ [-2.59, +2.01] [-2.91, +2.71] · -133 $ · 1 of 2 · 3 · no cap 885 · +1.19 $ | 5373 · +1.52 $ [+0.52, +2.56] [+0.41, +2.68] · +8,169 $ · 7 of 9 · 1 · no cap 5617 · +2.48 $ |
| column < 50 | 845 · +1.26 $ [-0.89, +3.31] [-1.25, +3.49] · +1,064 $ · 1 of 3 · 2 · no cap 845 · +1.26 $ | 1374 · +1.20 $ [-0.27, +2.58] [-0.91, +3.27] · +1,645 $ · 4 of 6 · 2 · no cap 1479 · +2.81 $ | 388 · +0.87 $ [-1.90, +3.38] [-1.85, +3.82] · +337 $ · 1 of 2 · 2 · no cap 552 · +2.80 $ | 2219 · +1.22 $ [-0.06, +2.38] [-0.39, +2.71] · +2,709 $ · 5 of 9 · 2 · no cap 2324 · +2.25 $ |
| column < 30 | 539 · +1.89 $ [-0.86, +4.43] [-1.10, +4.43] · +1,016 $ · 1 of 3 · 2 · no cap 539 · +1.89 $ | 764 · +1.68 $ [-0.63, +3.73] [-1.46, +4.45] · +1,281 $ · 4 of 6 · 2 · no cap 833 · +3.72 $ | 315 · +1.34 $ [-1.24, +3.81] [-1.55, +4.60] · +421 $ · 1 of 2 · 2 · no cap 464 · +3.80 $ | 1303 · +1.76 $ [-0.05, +3.40] [-0.34, +3.73] · +2,297 $ · 5 of 9 · 2 · no cap 1372 · +3.00 $ |
| column < 20 | 345 · +3.94 $ [+1.77, +6.04] [+1.75, +6.08] · +1,359 $ · 2 of 3 · 1 · no cap 345 · +3.94 $ | 453 · +2.30 $ [-0.44, +4.83] [-1.32, +5.26] · +1,041 $ · 4 of 6 · 2 · no cap 490 · +4.31 $ | 254 · +2.62 $ [+0.09, +5.08] [-0.02, +5.96] · +666 $ · 2 of 2 · 2 · no cap 368 · +4.53 $ | 798 · +3.01 $ [+1.15, +4.69] [+0.83, +4.93] · +2,400 $ · 6 of 9 · 1 · no cap 835 · +4.16 $ |
| column < 10 | 162 · +4.54 $ [+1.63, +7.43] [+1.68, +7.73] · +735 $ · 3 of 3 · 1 · no cap 162 · +4.54 $ | 227 · +3.86 $ [+0.87, +6.69] [-1.54, +8.54] · +875 $ · 5 of 6 · 2 · no cap 233 · +4.41 $ | 153 · +3.09 $ [+0.07, +5.94] [+0.24, +6.72] · +473 $ · 2 of 2 · 1 · no cap 221 · +4.28 $ | 389 · +4.14 $ [+2.08, +6.18] [+0.90, +7.29] · +1,610 $ · 8 of 9 · 1 · no cap 395 · +4.46 $ |
| column < 5 | 107 · +3.18 $ [-0.58, +6.80] [-0.50, +7.25] · +341 $ · 3 of 3 · 2 · no cap 107 · +3.18 $ | 164 · +5.78 $ [+2.37, +9.01] [-0.85, +10.79] · +947 $ · 5 of 6 · 2 · no cap 169 · +6.50 $ | 107 · +3.53 $ [+0.27, +6.63] [+1.15, +8.88] · +378 $ · 2 of 2 · 1 · no cap 132 · +4.11 $ | 271 · +4.75 $ [+2.24, +7.21] [+0.52, +8.50] · +1,288 $ · 8 of 9 · 1 · no cap 276 · +5.21 $ |

The window and the seen months by their worst coin and worst date (cap 25):

| row | H1c: worst coin · worst date · best coin-day share · best date share | a: worst coin · worst date · best coin-day share · best date share | W: worst coin · worst date · best coin-day share · best date share |
|---|---|---|---|
| all fills | LYNUSDT -554 $ · -485 $ · 10 % · 21 % | UAIUSDT -655 $ · -805 $ · 41 % · 43 % | BULLAUSDT -766 $ · -595 $ · – · – |
| column none | LYNUSDT -554 $ · -489 $ · 12 % · 24 % | UAIUSDT -655 $ · -805 $ · 41 % · 43 % | BULLAUSDT -766 $ · -595 $ · – · – |
| column < 50 | ESPORTSUSDT -460 $ · -501 $ · 26 % · 49 % | HUSDT -636 $ · -785 $ · 7 % · 69 % | PORTALUSDT -161 $ · -301 $ · 41 % · 80 % |
| column < 30 | ESPORTSUSDT -538 $ · -578 $ · 12 % · 28 % | HUSDT -699 $ · -807 $ · 10 % · 67 % | TAKEUSDT -119 $ · -382 $ · 33 % · 45 % |
| column < 20 | XPLUSDT -139 $ · -104 $ · 5 % · 12 % | HUSDT -521 $ · -616 $ · 6 % · 50 % | AIAUSDT -102 $ · -204 $ · 21 % · 24 % |
| column < 10 | XPLUSDT -86 $ · -93 $ · 9 % · 15 % | ICNTUSDT -145 $ · -137 $ · 12 % · 86 % | THEUSDT -80 $ · -94 $ · 17 % · 31 % |
| column < 5 | XPLUSDT -86 $ · -78 $ · 18 % · 23 % | ONEUSDT -137 $ · -137 $ · 9 % · 72 % | XPLUSDT -106 $ · -67 $ · 12 % · 26 % |

## A3. The reading rule evaluated (line B a fill under the cap: row X minus the row «none» of the same L, in H1c / a / W), column = rate

| L | X | Δ H1c | Δ a | Δ W | above in all three | neighbours (5 / 10 / 20 / 30 / 50) above in all three | rule |
|---|---|---|---|---|---|---|---|
| 30 | 5 | +3.95 $ | +4.01 $ | +3.06 $ | yes | yes (10) | **held** |
| 30 | 10 | +1.31 $ | +2.64 $ | +1.66 $ | yes | yes (5, 20) | **held** |
| 30 | 20 | +0.12 $ | +0.60 $ | +1.29 $ | yes | no (10, 30) | **not held** |
| 30 | 30 | -0.47 $ | +0.26 $ | +1.69 $ | no | no (20, 50) | **not held** |
| 30 | 50 | -0.42 $ | +0.12 $ | +1.50 $ | no | no (30) | **not held** |
| 60 | 5 | +4.00 $ | +4.07 $ | +3.73 $ | yes | yes (10) | **held** |
| 60 | 10 | +3.01 $ | +1.37 $ | +3.35 $ | yes | yes (5, 20) | **held** |
| 60 | 20 | +1.63 $ | +0.70 $ | +1.62 $ | yes | no (10, 30) | **not held** |
| 60 | 30 | -0.25 $ | +0.21 $ | +1.67 $ | no | no (20, 50) | **not held** |
| 60 | 50 | -0.62 $ | -0.63 $ | +1.08 $ | no | no (30) | **not held** |
| 90 | 5 | +1.89 $ | +4.12 $ | +3.72 $ | yes | yes (10) | **held** |
| 90 | 10 | +3.24 $ | +2.20 $ | +3.28 $ | yes | yes (5, 20) | **held** |
| 90 | 20 | +2.64 $ | +0.64 $ | +2.81 $ | yes | yes (10, 30) | **held** |
| 90 | 30 | +0.59 $ | +0.02 $ | +1.52 $ | yes | no (20, 50) | **not held** |
| 90 | 50 | -0.04 $ | -0.46 $ | +1.06 $ | no | yes (30) | **not held** |

Rows held: 7 of 15 (every threshold and lookback printed; none picked).

**A null for the rule** (column = rate): 500 shuffles of the column among the fills of the same date (so the class carries no information; the dates, the fills and the cap stay); the rule is read on each. Check: the unshuffled run reproduces the table above exactly. Rows held out of 15: observed 7; under the shuffle mean 1.41, 95th percentile 7, share of shuffles with at least the observed number 6.2 %; rows above the baseline in all three samples: observed 10, shuffle mean 3.57, share with at least that 7.2 %.

| L | X | observed: held | shuffled: share held | observed: above in all three | shuffled: share above in all three |
|---|---|---|---|---|---|
| 30 | 5 | yes | 7.6 % | yes | 16.4 % |
| 30 | 10 | yes | 5.4 % | yes | 16.6 % |
| 30 | 20 | no | 8.0 % | yes | 24.8 % |
| 30 | 30 | no | 7.0 % | no | 28.4 % |
| 30 | 50 | no | 12.0 % | no | 20.0 % |
| 60 | 5 | yes | 10.8 % | yes | 22.6 % |
| 60 | 10 | yes | 7.4 % | yes | 19.0 % |
| 60 | 20 | no | 5.8 % | yes | 29.4 % |
| 60 | 30 | no | 6.2 % | no | 19.2 % |
| 60 | 50 | no | 8.6 % | no | 17.0 % |
| 90 | 5 | yes | 20.8 % | yes | 38.8 % |
| 90 | 10 | yes | 13.0 % | yes | 28.6 % |
| 90 | 20 | yes | 9.8 % | yes | 34.6 % |
| 90 | 30 | no | 7.8 % | yes | 23.4 % |
| 90 | 50 | no | 11.0 % | no | 17.8 % |

## A4. Month by month (13 calendar months 12.2025 – 12.2026, all stored sets; cap 25; line B at 500 $; † = the history of the month is shorter than L days), column = rate

Cell: fills · B sum · B a fill · label of the registered rule on that month (the 90 % intervals of the month's coin-days and dates). 12.2025 = 12 – 31.12, 12.2026 = 1 – 13.12.

### L = 30 days (directions only; the cells of the months for the count are in § 4)


Months with B sum > 0 of 13 (12.2025 and 12.2026 are partial months), and among the 11 months whose whole history is in the store:

| | all fills | none | column < 5 | column < 10 | column < 20 | column < 30 | column < 50 |
|---|---|---|---|---|---|---|---|
| of 13 | 10 | 8 | 10 | 8 | 7 | 7 | 8 |
| of 11 | 8 | 7 | 8 | 6 | 6 | 6 | 7 |

Months each X moves against the registered row «all fills» and against «none» — B sum under the cap (money, shrinks with the fills left out), B a fill, and the label of the registered rule (better = a lower number):

| X | vs all fills: B sum higher / lower | B a fill higher / lower | label better / worse | vs none: B sum higher / lower | B a fill higher / lower | label better / worse |
|---|---|---|---|---|---|---|
| < 5 | 4 / 9 | 8 / 5 | 2 / 2 | 6 / 7 | 8 / 5 | 4 / 1 |
| < 10 | 5 / 8 | 8 / 5 | 3 / 3 | 7 / 6 | 8 / 5 | 5 / 2 |
| < 20 | 4 / 9 | 8 / 5 | 2 / 4 | 7 / 6 | 8 / 5 | 3 / 2 |
| < 30 | 4 / 9 | 6 / 7 | 2 / 3 | 5 / 8 | 7 / 6 | 3 / 1 |
| < 50 | 4 / 9 | 6 / 7 | 2 / 2 | 5 / 8 | 7 / 6 | 3 / 0 |

### L = 60 days (directions only; the cells of the months for the count are in § 4)


Months with B sum > 0 of 13 (12.2025 and 12.2026 are partial months), and among the 10 months whose whole history is in the store:

| | all fills | none | column < 5 | column < 10 | column < 20 | column < 30 | column < 50 |
|---|---|---|---|---|---|---|---|
| of 13 | 10 | 9 | 12 | 10 | 8 | 8 | 8 |
| of 10 | 7 | 7 | 9 | 7 | 5 | 5 | 6 |

Months each X moves against the registered row «all fills» and against «none» — B sum under the cap (money, shrinks with the fills left out), B a fill, and the label of the registered rule (better = a lower number):

| X | vs all fills: B sum higher / lower | B a fill higher / lower | label better / worse | vs none: B sum higher / lower | B a fill higher / lower | label better / worse |
|---|---|---|---|---|---|---|
| < 5 | 3 / 10 | 10 / 3 | 3 / 2 | 4 / 9 | 10 / 3 | 4 / 2 |
| < 10 | 4 / 9 | 11 / 2 | 4 / 4 | 4 / 9 | 11 / 2 | 5 / 4 |
| < 20 | 5 / 8 | 9 / 4 | 2 / 3 | 6 / 7 | 9 / 4 | 3 / 3 |
| < 30 | 5 / 8 | 7 / 6 | 2 / 3 | 6 / 7 | 7 / 6 | 3 / 3 |
| < 50 | 3 / 10 | 6 / 7 | 2 / 2 | 4 / 9 | 6 / 7 | 2 / 1 |

### L = 90 days (directions only; the cells of the months for the count are in § 4)


Months with B sum > 0 of 13 (12.2025 and 12.2026 are partial months), and among the 9 months whose whole history is in the store:

| | all fills | none | column < 5 | column < 10 | column < 20 | column < 30 | column < 50 |
|---|---|---|---|---|---|---|---|
| of 13 | 10 | 9 | 12 | 11 | 10 | 8 | 8 |
| of 9 | 7 | 7 | 8 | 8 | 7 | 5 | 5 |

Months each X moves against the registered row «all fills» and against «none» — B sum under the cap (money, shrinks with the fills left out), B a fill, and the label of the registered rule (better = a lower number):

| X | vs all fills: B sum higher / lower | B a fill higher / lower | label better / worse | vs none: B sum higher / lower | B a fill higher / lower | label better / worse |
|---|---|---|---|---|---|---|
| < 5 | 3 / 10 | 11 / 2 | 3 / 3 | 4 / 9 | 11 / 2 | 4 / 3 |
| < 10 | 3 / 10 | 12 / 1 | 2 / 2 | 4 / 9 | 12 / 1 | 3 / 2 |
| < 20 | 4 / 9 | 10 / 3 | 3 / 2 | 4 / 9 | 10 / 3 | 4 / 2 |
| < 30 | 5 / 8 | 9 / 4 | 1 / 3 | 6 / 7 | 8 / 5 | 2 / 3 |
| < 50 | 4 / 9 | 8 / 5 | 1 / 2 | 5 / 8 | 8 / 5 | 2 / 2 |


Wall: load 1 s, the rows 115 s, the null of the rule 15 s, on 8 processes (niced); report 0 s.
