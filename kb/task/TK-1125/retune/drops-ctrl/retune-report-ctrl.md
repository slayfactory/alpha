# TK-1125 retune report — reducer output

**не посчитано: no cell is admitted among 3 tune cells (the funnel below says which condition removes them).**

Inputs: cells `cells.tsv` (3 cells), book `book.tsv` (36 rows, 0 outside the spans), D0 = 10000 $ (no leverage), tune 2026-10-01..2026-12-18 (October 2026 / November 2026 / December 1–18 2026), check none yet; exposure guards (h), net $ per 1 000 $ of mean open notional pooled over the tune blocks: R3 guard 197350 = 0.9 × the median 219277 of the live control `0`'s 4 parts (0 181110 / 250 218431 / 500 279176 / 750 220124); R2 guard 189319 = 0.9 × the median 210354 of the live control `1`'s 4 parts (0 185411 / 250 234465 / 500 231184 / 750 189524).

## 1. Funnel (§ 6.1 admission, per cell; (a) – (e) in every phase of the cell, (h) on the median over its phases, (p) every part the book header lists is there)

| stage | cells | with book rows | admitted | fail (a) month ≥ 0 | fail (b) positions | fail (c) no top-3 coins | fail (d) end of tape | fail (e) peak ≤ D0 | fail (h) exposure | fail (p) a phase of the header missing | conditions n/a (cell × condition) | marked windows not joined (f) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ctrl | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

The exposure guard (h): net $ per 1 000 $ of mean open notional pooled over the tune blocks ≥ 197350 (R3), 189319 (R2) — 0.9 × the median over the parts of the same-base live control (computed here from the book, not read from a file).

## 2. Controls first (the live R3 / R2 and the R2 best, calendar months on D0)

### `0` — control live-r3 (live-r3, base r3:0.33:0:1:0:1440:1;np=1;kg=0.05;cl=4;nw=1800;sf=0.0002;taux=0;topn=20;rg=1.5;dmax=0;ls=1;lk=0;ln=10, stage ctrl)

S = 2.38 · v2 mean score 11.21 · lowest block December 1–18 2026 (per-block m %/30 d: October 2026 26.97, November 2026 10.15, December 1–18 2026 8.86) · phases 4 · net per 1 000 $ mean open 219277 (guard 197350) · coins traded 95 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 5500 | 29.36% | 28.41% | 2936.03 | 372.29 | 3.72% | 74.3 | 10.66 | 4 | 596 | 50 | ×8 (PARTIUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 6.90% | 6.90% | 690.02 | 751.06 | 7.51% | 68.2 | 2.68 | 5 | 704 | 51 | ×9 (AKEUSDT) | 6 |
| December 1–18 2026 | 18 | 10000 | 6000 | 7.16% | 11.93% | 715.88 | 801.79 | 8.02% | 73.5 | 3.68 | 4 | 359 | 45 | ×9 (AVAAIUSDT) | 13 |
| all tune days | 79 | 10000 | 6000 | 43.42% | 16.49% | 4341.92 | 945.83 | 9.46% | 71.5 | 5.92 | 5 | 1659 | 96 | ×9 (AKEUSDT) | 20 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 118.29 | -180.14 | 443, 5803.56 | 153, -2867.54 | 13.10 | -18.74 | 0.70 | 2439.46 (24.39%) | 1627.09 (16.27%) | AGTUSDT |
| November 2026 | 130.42 | -346.80 | 480, 4318.60 | 224, -3628.58 | 9.00 | -16.20 | 0.56 | 494.20 (4.94%) | 203.01 (2.03%) | BULLAUSDT |
| December 1–18 2026 | 189.69 | -454.24 | 264, 3391.82 | 95, -2675.95 | 12.85 | -28.17 | 0.46 | 193.11 (1.93%) | -88.26 (-0.88%) | LYNUSDT |
| all tune days | 189.69 | -454.24 | 1187, 13513.98 | 472, -9172.07 | 11.38 | -19.43 | 0.59 | 3552.22 (35.52%) | 2440.56 (24.41%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 1109 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.55 | 0.05 | 40.0 | 161662 | 18.2 | 52.95 | 1 |
| November 2026 | 1239 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 34940 | 19.7 | 11.14 | 1 (open) |
| December 1–18 2026 | 684 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.60 | 0.10 | 45.0 | 31059 | 23.0 | 20.93 | 9 |
| all tune days | 3032 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.60 | 0.10 | 45.0 | 218431 | 19.9 | 28.64 | 9 |

Refusal counters, phase `250` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 11 (0.7 %) | 9 (0.6 %) | 8 (0.8 %) | 28 (0.7 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 5 (0.3 %) | 3 (0.2 %) | 4 (0.4 %) | 12 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 9389637 | 10164480 | 6181390 | 25735507 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 9041136 (96.3 %) | 9794173 (96.4 %) | 5991655 (96.9 %) | 24826964 (96.5 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · left armed — of all selector seconds | 348501 (3.7 %) | 370307 (3.6 %) | 189735 (3.1 %) | 908543 (3.5 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7004503 (74.6 %) | 7619890 (75.0 %) | 4536059 (73.4 %) | 19160452 (74.5 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 6686986 (95.5 %) | 7284548 (95.6 %) | 4365334 (96.2 %) | 18336868 (95.7 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · left armed — of selector seconds that hold a print | 317517 (4.5 %) | 335342 (4.4 %) | 170725 (3.8 %) | 823584 (4.3 %) |
| rung-seconds with a print (the lines below) | 5945599 | 6317838 | 3204546 | 15467983 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 3327067 (56.0 %) | 3479702 (55.1 %) | 1678079 (52.4 %) | 8484848 (54.9 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 90 (0.0 %) | 162 (0.0 %) | 89 (0.0 %) | 341 (0.0 %) |
| · no print reaches the level — of rung-seconds | 2616855 (44.0 %) | 2836204 (44.9 %) | 1525341 (47.6 %) | 6978400 (45.1 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 1587 (0.0 %) | 1770 (0.0 %) | 1037 (0.0 %) | 4394 (0.0 %) |
| fill attempts | 1587 | 1770 | 1037 | 4394 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 477 (30.1 %) | 537 (30.3 %) | 344 (33.2 %) | 1358 (30.9 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 3 (0.3 %) | 3 (0.1 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 1110 (69.9 %) | 1233 (69.7 %) | 690 (66.5 %) | 3033 (69.0 %) |
| rungs dead after a gate refusal (H2) | 477 | 537 | 344 | 1358 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 1684128 | 2080115 | 1419642 | 5183885 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 1110 (100.0 %) | 1233 (100.0 %) | 690 (100.0 %) | 3033 (100.0 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 26.06 / 27.87 / 29.36; November 2026 6.06 / 10.15 / 14.07; December 1–18 2026 3.28 / 5.32 / 13.37; 

### `1` — control live-r2 (live-r2, base r2:10:p15:a0.33@1:0:1:0:1440:1;np=1;kg=0.05;cl=4;nw=1800;sf=0.0002;taux=0;topn=20;rg=1.5;dmax=0;ls=1;lk=0;ln=10, stage ctrl)

S = 3.15 · v2 mean score 15.47 · lowest block November 2026 (per-block m %/30 d: October 2026 31.42, November 2026 6.03, December 1–18 2026 17.59) · phases 4 · net per 1 000 $ mean open 210354 (guard 189319) · coins traded 96 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 6000 | 29.33% | 28.39% | 2933.44 | 500.64 | 5.01% | 75.2 | 11.45 | 6 | 656 | 51 | ×10 (1000000BOBUSDT) | 9 |
| November 2026 | 30 | 10000 | 5000 | 7.80% | 7.80% | 779.78 | 776.18 | 7.76% | 69.6 | 3.15 | 5 | 753 | 53 | ×9 (PORTALUSDT) | 11 |
| December 1–18 2026 | 18 | 10000 | 6500 | 8.20% | 13.67% | 820.42 | 494.39 | 4.94% | 71.4 | 4.74 | 5 | 391 | 45 | ×10 (POWERUSDT) | 7 |
| all tune days | 79 | 10000 | 6500 | 45.34% | 17.22% | 4533.63 | 776.18 | 7.76% | 72.0 | 6.66 | 6 | 1800 | 99 | ×10 (1000000BOBUSDT) | 23 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 295.15 | -235.07 | 493, 6487.17 | 163, -3553.73 | 13.16 | -21.80 | 0.60 | 2483.55 (24.84%) | 1662.96 (16.63%) | AGTUSDT |
| November 2026 | 143.88 | -455.25 | 524, 5287.25 | 229, -4507.47 | 10.09 | -19.68 | 0.51 | 519.17 (5.19%) | 46.48 (0.46%) | BULLAUSDT |
| December 1–18 2026 | 166.16 | -243.39 | 279, 3637.36 | 112, -2816.95 | 13.04 | -25.15 | 0.52 | 567.79 (5.68%) | 235.86 (2.36%) | LYNUSDT |
| all tune days | 295.15 | -455.25 | 1296, 15411.78 | 504, -10878.15 | 11.89 | -21.58 | 0.55 | 3704.51 (37.05%) | 2629.91 (26.30%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 1245 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.60 | 0.10 | 50.0 | 132104 | 22.2 | 47.12 | 4 |
| November 2026 | 1366 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 31599 | 24.7 | 11.42 | 1 (open) |
| December 1–18 2026 | 754 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.65 | 0.10 | 50.0 | 32029 | 25.6 | 21.76 | 3 |
| all tune days | 3365 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.65 | 0.10 | 50.0 | 189524 | 23.9 | 26.95 | 18 |

Refusal counters, phase `750` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 11 (0.7 %) | 9 (0.6 %) | 8 (0.8 %) | 28 (0.7 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 4 (0.3 %) | 3 (0.2 %) | 5 (0.5 %) | 12 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 1 (0.1 %) | 0 (0.0 %) | 1 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 9389636 | 10164480 | 6181388 | 25735504 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 9041021 (96.3 %) | 9794192 (96.4 %) | 5991738 (96.9 %) | 24826951 (96.5 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 65380 (18.8 %) | 65458 (17.7 %) | 35294 (18.6 %) | 166132 (18.3 %) |
| · left armed — of all selector seconds | 283235 (3.0 %) | 304830 (3.0 %) | 154356 (2.5 %) | 742421 (2.9 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7001785 (74.6 %) | 7614056 (74.9 %) | 4532538 (73.3 %) | 19148379 (74.4 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 6684330 (95.5 %) | 7279158 (95.6 %) | 4361855 (96.2 %) | 18325343 (95.7 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 61608 (19.4 %) | 61757 (18.4 %) | 33127 (19.4 %) | 156492 (19.0 %) |
| · left armed — of selector seconds that hold a print | 255847 (3.7 %) | 273141 (3.6 %) | 137556 (3.0 %) | 666544 (3.5 %) |
| rung-seconds with a print (the lines below) | 4891333 | 5250119 | 2644993 | 12786445 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 2700996 (55.2 %) | 2857241 (54.4 %) | 1370015 (51.8 %) | 6928252 (54.2 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 67 (0.0 %) | 122 (0.0 %) | 70 (0.0 %) | 259 (0.0 %) |
| · no print reaches the level — of rung-seconds | 2189022 (44.8 %) | 2391394 (45.5 %) | 1274147 (48.2 %) | 5854563 (45.8 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 1248 (0.0 %) | 1362 (0.0 %) | 761 (0.0 %) | 3371 (0.0 %) |
| fill attempts | 1248 | 1362 | 761 | 3371 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 1 (0.1 %) | 2 (0.3 %) | 3 (0.1 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 1248 (100.0 %) | 1361 (99.9 %) | 759 (99.7 %) | 3368 (99.9 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 1248 (100.0 %) | 1361 (100.0 %) | 759 (100.0 %) | 3368 (100.0 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.33 / 32.47 / 35.78; November 2026 2.03 / 6.03 / 7.80; December 1–18 2026 6.89 / 10.55 / 17.50; 

### `2` — control live-r2 (live-r2, base r2:60:2:a0.33@0:0:1:0:1440:1;np=1;kg=0.05;cl=4;nw=1800;sf=0.0002;taux=0;topn=20;rg=1.5;dmax=0;ls=1;lk=0;ln=10, stage ctrl)

S = 13.33 · v2 mean score 18.63 · lowest block November 2026 (per-block m %/30 d: October 2026 24.96, November 2026 14.53, December 1–18 2026 18.19) · phases 4 · net per 1 000 $ mean open 271604 (guard 189319) · coins traded 101 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 5000 | 21.81% | 21.11% | 2180.88 | 625.25 | 6.25% | 73.3 | 9.41 | 7 | 744 | 51 | ×10 (1000000BOBUSDT) | 7 |
| November 2026 | 30 | 10000 | 4000 | 20.18% | 20.18% | 2018.39 | 608.29 | 6.08% | 72.5 | 7.73 | 5 | 661 | 50 | ×8 (AKEUSDT) | 6 |
| December 1–18 2026 | 18 | 10000 | 5000 | 9.22% | 15.37% | 922.39 | 334.91 | 3.35% | 71.1 | 7.18 | 5 | 415 | 48 | ×10 (POWERUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 51.22% | 19.45% | 5121.66 | 625.25 | 6.25% | 72.5 | 8.31 | 7 | 1820 | 100 | ×10 (1000000BOBUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 252.90 | -313.86 | 545, 8002.04 | 199, -5821.16 | 14.68 | -29.25 | 0.50 | 1582.77 (15.83%) | 942.21 (9.42%) | AGTUSDT |
| November 2026 | 160.30 | -349.90 | 479, 5943.21 | 182, -3924.82 | 12.41 | -21.56 | 0.58 | 1657.80 (16.58%) | 1089.34 (10.89%) | AGTUSDT |
| December 1–18 2026 | 202.50 | -269.09 | 295, 3923.12 | 120, -3000.74 | 13.30 | -25.01 | 0.53 | 719.62 (7.20%) | 371.42 (3.71%) | AGTUSDT |
| all tune days | 252.90 | -349.90 | 1319, 17868.37 | 501, -12746.71 | 13.55 | -25.44 | 0.53 | 3960.19 (39.60%) | 2843.06 (28.43%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 1281 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 50.0 | 110778 | 19.7 | 34.05 | 2 |
| November 2026 | 1081 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 108837 | 18.5 | 37.34 | 2 (open) |
| December 1–18 2026 | 728 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 50.0 | 43789 | 21.1 | 25.34 | 5 |
| all tune days | 3090 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 50.0 | 261747 | 19.6 | 33.15 | 6 |

Refusal counters, phase `750` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 11 (0.7 %) | 9 (0.6 %) | 8 (0.8 %) | 28 (0.7 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 4 (0.3 %) | 3 (0.2 %) | 5 (0.5 %) | 12 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 9389636 | 10164480 | 6181388 | 25735504 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 9041021 (96.3 %) | 9794192 (96.4 %) | 5991738 (96.9 %) | 24826951 (96.5 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 58059 (16.7 %) | 57539 (15.5 %) | 30498 (16.1 %) | 146096 (16.1 %) |
| · left armed — of all selector seconds | 290556 (3.1 %) | 312749 (3.1 %) | 159152 (2.6 %) | 762457 (3.0 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7001785 (74.6 %) | 7614056 (74.9 %) | 4532538 (73.3 %) | 19148379 (74.4 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 6684330 (95.5 %) | 7279158 (95.6 %) | 4361855 (96.2 %) | 18325343 (95.7 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 55907 (17.6 %) | 55445 (16.6 %) | 29217 (17.1 %) | 140569 (17.1 %) |
| · left armed — of selector seconds that hold a print | 261548 (3.7 %) | 279453 (3.7 %) | 141466 (3.1 %) | 682467 (3.6 %) |
| rung-seconds with a print (the lines below) | 4983815 | 5410635 | 2735886 | 13130336 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 2075907 (41.7 %) | 2400382 (44.4 %) | 1119303 (40.9 %) | 5595592 (42.6 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 34 (0.0 %) | 57 (0.0 %) | 61 (0.0 %) | 152 (0.0 %) |
| · no print reaches the level — of rung-seconds | 2906591 (58.3 %) | 3009119 (55.6 %) | 1615789 (59.1 %) | 7531499 (57.4 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 1283 (0.0 %) | 1077 (0.0 %) | 733 (0.0 %) | 3093 (0.0 %) |
| fill attempts | 1283 | 1077 | 733 | 3093 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 1 (0.1 %) | 1 (0.0 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 1283 (100.0 %) | 1077 (100.0 %) | 732 (99.9 %) | 3092 (100.0 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 1283 (100.0 %) | 1077 (100.0 %) | 732 (100.0 %) | 3092 (100.0 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 17.05 / 25.79 / 30.56; November 2026 12.97 / 14.53 / 20.18; December 1–18 2026 9.22 / 10.91 / 14.24; 


## 3. Sensitivity of S to every axis (one at a time AND all at once)

- all stage-1 points: rows 0 (all analysed axes active); linear R² singles 0.000 / with the 190 products 0.000; tree R² 0.000 (depth 4, leaf ≥ 30).
- R2 points only: rows 0 (all analysed axes active); linear R² singles 0.000 / with the 190 products 0.000; tree R² 0.000 (depth 4, leaf ≥ 30).
- R3 points only: rows 0 (all analysed axes active); linear R² singles 0.000 / with the 190 products 0.000; tree R² 0.000 (depth 4, leaf ≥ 30).

S is the score of § 6.2 (worst tune block, per 30 days of D0, ½ phase range). `eta2` = the share of the variance of S that the LEVELS of ONE axis explain (one-hot first-order effect, the primary view); `tree` = regression-tree importance; `beta` = standardised coefficient of the level index with ALL axes in the linear model at once; E1 / E2 / E4 are read on the R2 points only (inert on R3).

| axis | levels | eta2 all | eta2 R2 | eta2 R3 | tree (all) | beta (all) | level means of S (all points; R2 for inert axes) | best level → worst level |
|---|---|---|---|---|---|---|---|---|
| B0 | — | R2 only | — | inert | — | — |  |  |
| E1 | — | R2 only | — | inert | — | — |  |  |
| E2 | — | R2 only | — | inert | — | — |  |  |
| E3 | — | R2 only | — | inert | — | — |  |  |
| E4 | — | R2 only | — | inert | — | — |  |  |
| E5 | — | R2 only | — | inert | — | — |  |  |
| E6 | — | R2 only | — | inert | — | — |  |  |
| E7 | — | R2 only | — | inert | — | — |  |  |
| E8 | — | R2 only | — | inert | — | — |  |  |
| E9 | — | R2 only | — | inert | — | — |  |  |
| E11 | — | R2 only | — | inert | — | — |  |  |
| E12 | — | R2 only | — | inert | — | — |  |  |
| E13 | — | R2 only | — | inert | — | — |  |  |
| E14 | — | R2 only | — | inert | — | — |  |  |
| E16 | — | R2 only | — | inert | — | — |  |  |
| K1 | — | R2 only | — | inert | — | — |  |  |
| K2 | — | R2 only | — | inert | — | — |  |  |
| K3 | — | R2 only | — | inert | — | — |  |  |
| K4 | — | R2 only | — | inert | — | — |  |  |
| K5 | — | R2 only | — | inert | — | — |  |  |

The six axes of stage 2 (eta2 order, at most 2 filter axes — F5b): ****; skipped filter axes: none. R3 region (from the R3 points): . Tune blocks: October 2026, November 2026, December 1–18 2026.

The 20 largest two-way products of the joint linear model (standardised; the products are read beside, not instead of, the single axes):

| axis A | axis B | beta of A × B |
|---|---|---|

## 4. Stage 1: the seeds

Seed score = the median S over the filter points of ONE entry point (H2: a robustness-over-filters screen, NOT an entry-neighbourhood plateau); a seed is a candidate only if ≥ 25 of its filter points are admitted; stage-2 centres = the top ≤ 3 candidates ≥ 3 half-steps (L1) apart on the six axes; the centre is the entry point at its lower-median filter point.

| rank | entry | base | filter points | admitted | seed score S (median) | candidate | stage-2 centre | centre cell | centre S |
|---|---|---|---|---|---|---|---|---|---|

## 5. Stage 1b: one-axis-at-a-time profiles

No stage-1b cells in the book yet (`stage` = `s1b`, `parent`, `paxis`).

## 6. Stage 2: plateau, ring, carried centres

No stage-2 candidate with a full block (0 cells with an incomplete block; `stage` = `s2`, `region`).

## 7. Leave-one-month-out of the whole selection

The whole selection (S, admission, seeds, plateau) is redone on the other two blocks; the left-out block is then read for the picks and for the controls (median over phases, % of D0 per 30 days). `drop` = the picks' S on the remaining blocks minus their left-out value.

| left out | what | cell | base | S on the other blocks | left-out m %/30 d | drop |
|---|---|---|---|---|---|---|
| October 2026 | control live-r3 (R3) | 0 | R3 | 2.38 | 26.97 | -24.59 |
| October 2026 | control live-r2 (R2) | 1 | R2 | 3.15 | 31.42 | -28.27 |
| October 2026 | control live-r2 (R2) | 2 | R2 | 13.33 | 24.96 | -11.63 |
| November 2026 | control live-r3 (R3) | 0 | R3 | 0.45 | 10.15 | -9.69 |
| November 2026 | control live-r2 (R2) | 1 | R2 | 8.75 | 6.03 | 2.72 |
| November 2026 | control live-r2 (R2) | 2 | R2 | 14.96 | 14.53 | 0.43 |
| December 1–18 2026 | control live-r3 (R3) | 0 | R3 | 6.14 | 8.86 | -2.72 |
| December 1–18 2026 | control live-r2 (R2) | 1 | R2 | 3.15 | 17.59 | -14.44 |
| December 1–18 2026 | control live-r2 (R2) | 2 | R2 | 10.93 | 18.19 | -7.26 |

Bar before the check (G5 b, ours; the pipeline's first pick against the same-base live control, same block): the pick is ≤ the control on the left-out block in **0 of 0** blocks; label «no gain out of month» when ≥ 2 of 3.

H6: the lowest block is `December 1–18 2026` for 0 of the top 5 admitted cells and for 1 of 3 controls (the 18-day block has ≈ 1.29 × the noise of a 30-day block, so the minimum falls on it more often by chance).

## 8. Calendar-month tables of the finalists (tune months, and the check months when the book has them)


## 9. Robustness block (median phase)

- `0` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (6.90 %); worst 3-month stretch 43.42 % of D0; best month October 2026 (2936.03 $) and the sum without it 1405.89 $ (total 4341.92 $); net without the best day 3714.91 $; перехай carried across the months: 2026-10 6, 2026-11 6, 2026-12 17.
- `1` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (7.80 %); worst 3-month stretch 45.34 % of D0; best month October 2026 (2933.44 $) and the sum without it 1600.20 $ (total 4533.63 $); net without the best day 4105.45 $; перехай carried across the months: 2026-10 9, 2026-11 11, 2026-12 17.
- `2` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (9.22 %); worst 3-month stretch 51.22 % of D0; best month October 2026 (2180.88 $) and the sum without it 2940.78 $ (total 5121.66 $); net without the best day 4776.35 $; перехай carried across the months: 2026-10 7, 2026-11 6, 2026-12 6.

## 10. Trial count and the label

Trial count of the registration: 67941 (stage 1 16 384 + 1b 492 + 2 46 875 + stage 3 4 190, SPEC § 2). Realised in `cells.tsv`: 3 cells of the tune stages (s1, s1b, s2, ring, controls), 0 of stage 3; distinct fill sets (hash of the `fp_in` series) among the tune cells: 3; distinct `canon` strings (the same trial counted once): 3. Label: «best of ≤ 3 carried, selected from 3 tune cells (distinct fill sets: 3)».
