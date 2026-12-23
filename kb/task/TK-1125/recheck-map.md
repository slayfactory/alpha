# TK-1125: the re-check map (PS-1508) - 29 one-change cells around the live entry

Seen days 1 Oct - 18 Dec 2026, every contract (LYNUSDT out), four grids = one sample (sum / 4), R = 5 $, our own side's price, bands = 3-day blocks, 4 000 draws. Fine step = step of the day under 0.01 % of the price. No verdict and no cell chosen. Owner: «перепроверить заново весь пул чем у нас есть по этой страте». The one 500 $ deposit is in the books only: MAIN 1, the peaks, P01 - P06, the waits, 3a and the labels take every lot.
## Results
1. **The peak rule fires (said first by the protocol).** Fine step: 2 of 4 live numbers stand above the mean of their neighbours by the band - stop 0.25 (+39 R [5..79]) and exit 12/104/42 (+23 [3..51]); blow 5 % (+42 [-13..108]) and bounce 2 % (+25 [-9..65]) do not. Every contract: also 2 of 4, bounce (+71 [3..148]) and exit (+70 [18..144]). By the letter of PS-1508 «the live number is a fit». The rule is weak: a real hump fires it too, and in R a wide stop loses by its smaller lot. At an equal SD of the daily $ it fires in 0 of 4 on the fine step and in 2 of 4 (stop, exit) on every contract. The fit is about 17 - 29 % of the sum on the fine step, 31 - 53 % on every contract (model). On the fine step the stop's peak rests on the 500 $ cap of P19 (234 of 408 lots a grid risk 4.10 - 5 $, so R = 5 $ is not true there): at a full 5 $ P19 makes 190 R, not 178, and the stop's peak is 32.7 [-0.7..71.9], so 1 of 4, the exit alone (22.6 [3.2..48.9]; with the step of the day before 22.1 [2.7..48.3]). On every contract the bounce passes by a hair: [0.7..145] on 200 000 draws.
2. **MAIN 1, fine step** (base 214 R on 408 lots): «carries» P20, P21 (wider stop), P23, P24 (MACD exit out); «can go» P09 (quiet 15 s), P22 (stop 1 %) - all six «only there»; «candidate» none (Holm passes none of 29); the other 23 not told apart. 2.8 SE of D is 17 - 140 R, 8 - 65 % of the base. The words for the stop measure the lot, not the rule: at an equal daily SD 0.25, 0.35, 0.5 and 1 % make 1 039 / 994 / 995 / 1 008 $. P22 is no replacement: at the worst price every contract keeps 98 $ of 1 239. P09: its +38 R are one coin on one block, at equal risk 746 against 1 039 $. For the owner neither «can go» is a word to act on. P23 and P24 have a clock: without the MACD exit 11 and 43 lots a grid end with the stored tape (held 36 min at the median, 44 at most; fine step 3 lots, +2 R, and 15, +18 of 150 R); without them D is -62 [-125..-2] and -65 [-126..-14], «carries» stays.
3. **P13** (one MACD for the order and the exit): D -3 R [-24..29], not below the base, so the owner's replacement is not refused. On the coarser steps it loses 35 R [-69..-6]: one MACD is free on the fine step only.
4. **Below the base by the band, with no word** (a word goes only to a cell that takes a rule out): P03, P04, P05, P08, P14, P15, P16, P18, P25, P27, P29. No cell is above the base by its band.
5. **Books:** base fine step 1 039 $ (208 %), drawdown 42, mean/SD of a day 0.52, Sharpe 10.0; every contract 1 360 $ (272 %), 156, 0.47, 9.0. No cell beats the base at an equal SD in either book. Worst of three prices: 839 $ / 57 and 836 $ / 209. Without the top coin (BTWUSDT): 840 and 1 133 $. A fair reader should expect about 500 $ of 79 new days on the fine step and 550 $ on every contract, one SD 226 and 296 (model: less the fit, at the rate of November - December).
6. **MAIN 3a: «the step carries»** - on 798 lots read before only as a mean by size, R -0.27 a tenfold of the step [-0.54..-0.01], beside the volume; 2.8 SE 0.38, so the effect is below what the test sees reliably. **3c:** listing age takes 2 % of the slope [-8..21], price 23 % [-10..145]: neither is named the reason. By coins the band touches zero, with the month in it too (-0.18 [-0.52..0.13]). The order of the three classes is the same on both sets; the size and the reason are not shown. The step of the day also counts prints after the blow: with the step of the day before the word is «not told apart» (-0.267 [-0.545..+0.008]; base there 413 lots, 212 R, 1 000 $, drawdown 52).
7. **One millisecond matters.** P28 (entry 1 ms later), meant to hardly differ: -34 R [-80..18] of 214 on the fine step, -0.11 [-0.21..-0.03] on mean/SD.

**The table for the owner** (fine step unless said; risk = mean/SD of the daily $):

| # | rule | state | the count behind it |
|---|---|---|---|
| 1 | coins «Список» | can be replaced: price step under 0.01 % | inside the fine step listed coins +0.57 R, others +0.49; not a cell of the map, the step waits for new days |
| 2 | blow 5 % | carries against 3 % on every contract; the number 5 itself not decided | 3 %: 385 $ with drawdown 693. Fine: 3 / 4 / 6 % the same at equal risk |
| 3 | quiet 60 s | not decided | 300 s: -8 R [-24..6]; 15 s: one coin |
| 4 | bounce 2 % | not decided | 1 %: -1 R [-59..47]; 3 %: -50 R, at equal risk -0.08 [-0.18..0.03] |
| 5 | end of the millisecond | measurement, keep | not in the map |
| 6 | 4 ms | fact, the most sensitive number | 1 ms later at the entry: 868 $ instead of 1 039 |
| 7 | limit exactly at the extreme | carries on every contract; fine step not decided | 0.1 % beyond: -90 R [-173..-24]; fine -20 [-45..3]. Post-only was not moved |
| 8 | fill beyond our price | fact, keep | - |
| 9 | life by MACD 6/52/21 | can be replaced by the MACD of the exit | -3 R [-24..29]; not on the coarser steps |
| 10 | stop a quarter of the blow | not decided from 0.25 to 0.5; narrower is worse at the worst price | table above; a trade without a stop was not run |
| 11 | exit by the MACD colour | **carries** | stop or target instead: -61 and -64 R; bent forms -57 and -71. Periods 8/70/28 - 18/156/63 within 0.03 of risk; his 2/39/15 -86 R [-132..-44] |
| 12 | 5 $ at the stop, 500 $ | his | - |
| 13 | exit price | fact | worst reading 839 $ of 1 039 |
| 14 | fees | his | - |

Carries 3 (2, 7, 11), can be replaced 2 (1, 9), not decided 3 (3, 4, 10), facts and his own 6. Row 10's «table above» is the stop table of § 2 in `docs/research/reviews/tk1125-critic-2026-12-23-recheck-map.md`.
## The 29 cells
D, its band and 2.8 SE in R; books as $ · drawdown · mean/SD (· Sharpe); «(below)» = below by the band, no word. All columns: `macd-exit/recheck-*.tsv`.

| cell | fine: lots · sum R | fine: D [band] / 2.8 SE | word (fine) | fine book | fine: trades · won % · win/loss · worst $ | every contract book | every: R filled > 20 ms |
|---|---|---|---|---|---|---|---|
| base base | 408 · 214 | — | — | 1039 · 42 · 0.52 · 10.0 | 402 · 57 · 1.56 · -18 | 1360 · 156 · 0.47 | 104 |
| P01 blow 3 % | 844 · 245 | +31 [-69..127] / 140 | — | 1257 · 146 · 0.51 · 9.7 | 815 · 51 · 1.53 · -31 | 385 · 693 · 0.08 | -240 |
| P02 blow 4 % | 598 · 218 | +5 [-88..91] / 126 | — | 1074 · 112 · 0.49 · 9.3 | 590 · 53 · 1.51 · -21 | 1260 · 315 · 0.34 | 6 |
| P03 blow 6 % | 262 · 125 | -89 [-160..-27] / 95 | — (below by band) | 624 · 74 · 0.45 · 8.6 | 262 · 58 · 1.54 · -17 | 917 · 116 · 0.47 | 70 |
| P04 blow 8 % | 116 · 59 | -155 [-226..-90] / 98 | — (below by band) | 302 · 40 · 0.37 · 7.0 | 114 · 60 · 1.54 · -10 | 391 · 171 · 0.24 | -2 |
| P05 window 300 ms | 349 · 174 | -40 [-89..-2] / 63 | — (below by band) | 858 · 70 · 0.52 · 9.9 | 344 · 59 · 1.44 · -18 | 1227 · 109 · 0.50 | 60 |
| P06 window 3 s | 493 · 196 | -18 [-58..19] / 55 | — | 972 · 52 · 0.48 · 9.2 | 487 · 55 · 1.45 · -22 | 1036 · 286 · 0.37 | 21 |
| P07 bounce 1 % | 539 · 213 | -1 [-59..47] / 75 | — | 1021 · 58 · 0.53 · 10.2 | 530 · 53 · 1.56 · -18 | 1087 · 214 · 0.33 | 34 |
| P08 bounce 3 % | 273 · 164 | -50 [-95..-4] / 65 | — (below by band) | 806 · 44 · 0.44 · 8.5 | 269 · 60 · 1.58 · -18 | 911 · 146 · 0.43 | 66 |
| P09 quiet 15 s | 477 · 252 | +38 [-16..133] / 112 | can go, only there | 1227 · 53 · 0.38 · 7.2 | 462 · 55 · 1.69 · -18 | 1331 · 326 · 0.32 | 97 |
| P10 quiet 300 s | 356 · 206 | -8 [-24..6] / 22 | — | 997 · 41 · 0.53 · 10.2 | 351 · 59 · 1.59 · -17 | 1257 · 120 · 0.48 | 98 |
| P11 order 0.1 % beyond | 385 · 194 | -20 [-45..3] / 34 | — | 936 · 53 · 0.51 · 9.8 | 378 · 57 · 1.52 · -17 | 917 · 200 · 0.34 | 37 |
| P12 order 0.3 % beyond | 358 · 178 | -36 [-78..1] / 57 | — | 849 · 47 · 0.49 · 9.3 | 353 · 56 · 1.48 · -16 | 685 · 232 · 0.28 | -10 |
| P13 life 12/104/42 | 449 · 211 | -3 [-24..29] / 39 | — | 1029 · 47 · 0.51 · 9.7 | 442 · 56 · 1.55 · -18 | 1089 · 172 · 0.40 | 65 |
| P14 exit 2/39/15 | 408 · 128 | -86 [-132..-44] / 64 | — (below by band) | 624 · 51 · 0.45 · 8.5 | 405 · 57 · 1.36 · -18 | 624 · 176 · 0.30 | -12 |
| P15 exit 6/52/21 | 408 · 169 | -45 [-76..-20] / 39 | — (below by band) | 823 · 44 · 0.48 · 9.1 | 405 · 57 · 1.45 · -18 | 974 · 164 · 0.38 | 52 |
| P16 exit 8/70/28 | 408 · 190 | -24 [-43..-7] / 26 | — (below by band) | 922 · 53 · 0.50 · 9.5 | 403 · 57 · 1.49 · -18 | 1003 · 189 · 0.41 | 53 |
| P17 exit 18/156/63 | 408 · 192 | -21 [-61..8] / 50 | — | 919 · 63 · 0.53 · 10.2 | 400 · 54 · 1.59 · -18 | 1018 · 186 · 0.41 | 43 |
| P18 exit 24/208/84 | 408 · 161 | -53 [-115..-9] / 77 | — (below by band) | 789 · 76 · 0.45 · 8.5 | 400 · 52 · 1.60 · -18 | 962 · 235 · 0.38 | 22 |
| P19 stop 0.15 | 408 · 178 | -36 [-106..23] / 90 | — | 853 · 97 · 0.47 · 9.0 | 401 · 46 · 1.89 · -27 | 825 · 266 · 0.26 | -7 |
| P20 stop 0.35 | 408 · 172 | -42 [-68..-16] / 37 | carries, only there | 865 · 44 · 0.50 · 9.6 | 406 · 64 · 1.19 · -13 | 1141 · 136 · 0.46 | 105 |
| P21 stop 0.5 | 408 · 120 | -94 [-144..-52] / 67 | carries, only there | 599 · 34 · 0.50 · 9.6 | 408 · 67 · 0.98 · -9 | 762 · 122 · 0.44 | 74 |
| P22 stop 1 % | 408 · 258 | +45 [-3..94] / 68 | can go, only there | 1248 · 61 · 0.51 · 9.7 | 402 · 48 · 2.05 · -28 | 1239 · 267 · 0.37 | 20 |
| P23 target 2 R | 408 · 153 | -61 [-125..-3] / 88 | carries, only there | 727 · 76 · 0.39 · 7.4 | 402 · 52 · 1.50 · -18 | 1058 · 159 · 0.33 | 57 |
| P24 target 3 R | 408 · 150 | -64 [-128..-13] / 82 | carries, only there | 705 · 98 · 0.36 · 6.9 | 399 · 42 · 2.07 · -19 | 801 · 183 · 0.30 | 78 |
| P25 +1 R then entry | 408 · 157 | -57 [-96..-24] / 52 | — (below by band) | 792 · 55 · 0.48 · 9.3 | 404 · 49 · 2.18 · -18 | 620 · 148 · 0.24 | -15 |
| P26 life 3/26/10 | 363 · 214 | -0 [-11..12] / 17 | — | 1041 · 40 · 0.56 · 10.7 | 358 · 59 · 1.60 · -18 | 1354 · 105 · 0.52 | 117 |
| P27 led, rn3 | 408 · 143 | -71 [-108..-37] / 51 | — (below by band) | 701 · 52 · 0.43 · 8.1 | 406 · 43 · 2.65 · -18 | 530 · 186 · 0.22 | -22 |
| P28 entry 5 ms | 396 · 180 | -34 [-80..18] / 69 | — | 868 · 44 · 0.41 · 7.9 | 390 · 55 · 1.56 · -18 | 1134 · 175 · 0.38 | 120 |
| P29 entry 6 ms | 387 · 154 | -60 [-110..-13] / 70 | — (below by band) | 785 · 45 · 0.43 · 8.3 | 380 · 54 · 1.57 · -17 | 1117 · 158 · 0.40 | 99 |
## P01 - P06, fine step: lots · R (the same episodes in the base)
| lots | P01 | P02 | P03 | P04 | P05 | P06 |
|---|---|---|---|---|---|---|
| kept | 367 · 57 (202) | 386 · 83 (207) | 249 · 112 (91) | 108 · 56 (-4) | 330 · 163 (164) | 370 · 165 (212) |
| lost | 41 · 11 | 22 · 7 | 159 · 123 | 300 · 218 | 78 · 50 | 38 · 2 |
| new | 477 · 187 | 212 · 135 | 13 · 13 | 7 · 3 | 19 · 11 | 123 · 31 |

«The same» = a lot of one coin and side within 60 s, one to one (ours). P09: lots opened over an open one: 1 a grid on the fine step (+2 R), 5 on every contract (-15 R); the cell without them is in `recheck-kept.tsv`.
## The base by the wait from arrival to fill (lots · R; «1 ms» = the arrival's ms or the next one)
| set | 1 ms | 2 | 3 | 4 | 5 - 20 | 21 - 1 000 | later |
|---|---|---|---|---|---|---|---|
| fine | 120 · 104 | 36 · 21 | 15 · 14 | 10 · 12 | 27 · 16 | 102 · 22 | 98 · 24 |
| every | 254 · 111 | 66 · 3 | 43 · 15 | 23 · 19 | 84 · 42 | 470 · 122 | 378 · -18 |
## Labels on the base lots, mean R [band], no words
| label | fine step | every contract |
|---|---|---|
| rise, after a bounce (H-500) | 0.49 [0.28..0.73] n 211 | 0.27 [0.11..0.43] n 436 |
| rise, in one run | -0.22 [-0.49..0.03] n 41 | -0.03 [-0.24..0.27] n 220 |
| fall, after a bounce / in one run | 0.79 n 124 / 0.66 n 32 | 0.29 n 513 / 0.22 n 149 |
| return before the fill < 25 % of the blow (H-502) | -0.01 n 10 | -0.33 [-0.62..-0.04] n 68 |
| 25 - 50 / 50 - 75 / 75 % and more | 0.38 / 0.66 / 0.60 | 0.22 / 0.28 / 0.27 |
| list / outside | 0.57 / 0.49 | 0.34 / 0.18 |
| day volume <5 / 5-20 / 20-70 / 70-850 / 850+ M$ | 0.35 / 1.13 / 0.75 / 0.55 / -0.34 | 0.05 / 0.26 / 0.34 / 0.35 / -0.05 |
| first 3 min of a quarter hour / later | 0.79 / 0.42 | 0.33 / 0.17 |
| mean R by step <0.01 / 0.01-0.05 / 0.05 %+ | - | 0.52 / 0.15 / -0.07; unopened 3-4 % blows 0.44 / 0.08 / -0.16 |
| slope of R inside one coin, a tenfold | - | -0.09 [-0.33..0.15]; unopened blows -0.93 [-1.22..-0.55] |
| R before / after the step change (55 coins changed it) | - | 0.01 [-0.20..0.23] / 0.27 [0.03..0.55]; unopened blows 0.17 [-0.15..0.58] / 0.13 [-0.25..0.47] |

«A rise in one run» and the ten minutes are two marks (correlation 0.06 - 0.24); the ten minutes and «a repeated blow» are one (84 % the same). On the 3 - 4 % blows one run less after a bounce is -0.53 R [-0.97..-0.12]. A return under 25 % with a 2 % bounce means a blow over 8 %: that row is mixed with the size of the blow. Not computed: beyond the 24 h / 7 d high or low, spot market (no stored table). Return before the fill not counted on 33 lot-rows a grid (no print at the price before the fill; no lot had an incomplete tape).
## MAIN 3b: not run, its cost (model)
S = log10 of the $ within 2 % on the side the blow eats, in the last book at least 1 s before the blow, less log10 of the day's volume. The stored answers already hold the 2 % band. One pass over at most 3 200 moments of the 798 lots, no engine turn: at most the walk's 7 min on srv (25 824 moments, 401 s), about 5 GB of hours fetched into `/dev/shm`, and about 100 lines in `recheck.rs`. 3a carries, so by PS-1508 3b would be read; its cost is to be weighed with the day-before word (result 6).
## Gates and attacks
- Engine: cell 1700 = cell 1504 of the all-coins run in every column of `fills.tsv` but the id on four grids (1 322 / 1 314 / 1 320 / 1 315 lots); without the dead keys all columns but `centre` equal. The parser refused none of the strings.
- My error, caught by that gate: `--timeout-s` is the stored tape kept after a window, not a limit of the run; 3600 in place of 1800 let thin windows in (3 extra GUAUSDT lots), that turn was stopped and rerun. 1800, the stored base's, itself loses about 4 lots a grid of 1 322 (27 of 18 429 windows under 1 000 prints skipped): a look ahead that needs its own card. Walk of the base = the stored one (5 271 lots, 6 750.08 $, 53 without a book). Reader: 1 360 $ / 156, 293 R (critic's count 1 354, 292 R).
- Second path (`recount.py`, raw walk and day file): cells 1700, 1704, 1723, 1728 equal the reader to four digits. It found nothing in the reader; it did not merge parts itself at first.
- A cell that must differ, P23: 2 221 of 5 409 lot-rows leave at a resting target, D -61 R. P28, meant to hardly differ: see result 7. A lot under `rx=t` leaves in parts (two rows in the walk); the reader makes it one lot, its capital held until the last part.
## Drop basis and weak points
- Nothing is dropped beyond PS-1508 (LYNUSDT). Cell 1730 is the gate's only.
- **Ours, not the protocol's:** which cells «take a rule out or weaken it» (P01, P02, P06, P07, P09, P13, P20 - P24) - «carries» and «can go» hang on this list; the 60 s one-to-one match; the lots without a book (1 %) charged the worst quarter of model less walk of their volume band, from the base's lots.
- «can go» for P09 and P22 rests on a lower edge above -10 % of the base and on the fine step only; P09 is still a clock and lets two lots stand. Seen days; every number of the base was chosen on them. Targets and moved stops live 50 ms after their print (P23 - P25, P27). The queue at our price is not modelled. Listing dates: the stored answer of one public `exchangeInfo` request (`/data/tk1125/critic-recheck/onboard.json`).
## Where it can go
1. What holds: the exit by the MACD colour; on every contract the limit exactly at the extreme and a blow of more than 3 %. The stop from a quarter to a half of the blow is one and the same at equal risk.
2. To try next:
    1. **The honest look: a question to the owner** (В-358). Engine about 4 min a grid for 79 days, so about 40 min for 181, the walk of one cell a minute or two (model); for the past months only the list's coins are prepared (`retune-v3/ctx/old`, 59 in April), without the step of the day; the tables for every contract come first, their cost is not counted.
    2. **The true delay,** the smallest post-only orders on the real account. One millisecond at the entry costs 171 of 1 039 $ as a point (mean/SD -0.11 [-0.21..-0.03]), more than any rule not decided. Money and an order: his word.
    3. **`bq=600` as one cell,** with both labels beside it: about 16 min of engine, a few minutes of walk, no code.
    4. **MAIN 3b** with the point rule: 7 min of the server, about 100 lines and a review.
    5. **Stop 0.35 beside 0.25 at equal risk:** free, stored. At the worst price 869 against 839 $ (fine), 945 against 836 (every), and the worst lots are a quarter smaller: less hangs on the exit's price.

Reproduce: `tools/p42/tk1125/recheck/{cells,run,walk,read}.sh` (srv `/data/tk1125/recheck/`), binary of the engine and the walk `8d332bbe`, reader `book recheck` of this branch.
