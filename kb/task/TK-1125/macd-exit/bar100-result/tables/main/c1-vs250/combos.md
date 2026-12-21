# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 19 (19 distinct identities), cells = 19 x 4 phases = 76; distinct books (the 4 phase hashes) 19; combo + stop rows 12: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 12 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 19 | OFF | 134.17 | 38.52 | 2.59 | 3.00 / 91.67 | 46.50 / 187.84 | 73.00 | 6.00 / 13.00 / 54.00 / 194.50 | 0.00 | 0.00 | - / - / - |
| 20 | C1 default no stop | 12.23 | 9.93 | 1.23 | 2.00 / 75.00 | 25.50 / 545.50 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 0.00 | dd-lower / - / - |
| 21 | C1 default + stop mw100 | 15.40 | 7.96 | 1.82 | 3.00 / 79.16 | 29.50 / 498.14 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 23 | C2 default no stop | 4.61 | 13.99 | 0.33 | 1.50 / 54.16 | 15.00 / 950.40 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 0.00 | not / - / - |
| 24 | C2 default + stop mw100 | 4.30 | 10.55 | 0.39 | 1.50 / 62.50 | 10.50 / 769.65 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 26 | C3 default no stop | 12.31 | 9.74 | 1.25 | 2.00 / 75.00 | 25.50 / 556.53 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / - |
| 27 | C3 default + stop mw100 | 15.49 | 7.09 | 1.94 | 3.00 / 79.16 | 34.00 / 437.03 | 0.00 | 0.00 / 0.00 / 0.00 / 1.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 29 | C4 default no stop | 3.87 | 12.07 | 0.28 | 2.00 / 58.33 | 16.50 / 803.89 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 0.00 | not / - / - |
| 30 | C4 default + stop mw100 | 6.06 | 8.39 | 0.58 | 2.00 / 66.67 | 20.50 / 607.09 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |

Stop binding on the combos (a combo + stop row byte-equal to its no-stop twin is not a separate cell):

- C1 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C1 default: 2 of 2 stop tails change the book (best by return / max drawdown shown above).
- C2 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C2 default: 2 of 2 stop tails change the book (best by return / max drawdown shown above).
- C3 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C3 default: 2 of 2 stop tails change the book (best by return / max drawdown shown above).
- C4 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C4 default: 2 of 2 stop tails change the book (best by return / max drawdown shown above).

### Stop tails: OFF + stop (median of 4 phases; worst = the worst of the 4 phases)

Loss to the stop = the adverse move from the lot's entry price to its exit price on the lots stopped out (`how` 4), % of the entry price. Worst lot / position loss in % of the margin at leverage L (margin = notional / L; a position = the coin's lots of one side in one job; above 100 % the margin is gone). Flag: the worst position loss exceeds the margin at 5x (`!5x`) or at 10x (`!10x`).

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | stop exits | loss to stop % median / p90 / max | worst lot % of margin 2x / 3x / 5x / 10x | worst position % of margin 2x / 3x / 5x / 10x | flag | return % | max DD % | return / max DD |
|---|---|---|---|---|---|---|---|---|---|
| OFF (no stop) | - | 0.00 | 0.00 / 0.00 / 0.00 | 145.27 / 217.90 / 363.16 / 726.33 | 126.31 / 189.47 / 315.79 / 631.57 | !5x | 134.17 | 38.52 | 2.59 |

### At the same stop level, setting best: return / max drawdown; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|

### At the same stop level, setting best: stop exits (median of 4 phases); `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|

### At the same stop level, setting best: worst position loss, % of the margin at 5x; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|

### At the same stop level, setting default: return / max drawdown; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|

### At the same stop level, setting default: stop exits (median of 4 phases); `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|

### At the same stop level, setting default: worst position loss, % of the margin at 5x; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|


### Ranking by return / max drawdown (top 25 distinct books; a combo + stop row equal to its no-stop twin is left out)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 19 | OFF | 134.17 | 38.52 | 2.59 | 3.00 / 91.67 | 46.50 / 187.84 | 73.00 | 6.00 / 13.00 / 54.00 / 194.50 | 0.00 | 0.00 | - / - / - |
| 27 | C3 default + stop mw100 | 15.49 | 7.09 | 1.94 | 3.00 / 79.16 | 34.00 / 437.03 | 0.00 | 0.00 / 0.00 / 0.00 / 1.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 21 | C1 default + stop mw100 | 15.40 | 7.96 | 1.82 | 3.00 / 79.16 | 29.50 / 498.14 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 34 | C2T default + stop mw100x2.5 | 21.21 | 10.55 | 1.75 | 2.50 / 58.33 | 21.50 / 589.77 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 0.00 | dd-lower / - / not |
| 35 | C4T default no stop | 18.12 | 10.23 | 1.70 | 2.00 / 75.00 | 18.50 / 584.86 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 0.00 | dd-lower / - / - |
| 32 | C2T default no stop | 17.92 | 10.15 | 1.64 | 2.50 / 66.67 | 20.50 / 472.63 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 0.00 | dd-lower / - / - |
| 37 | C4T default + stop mw100x2.5 | 20.89 | 11.23 | 1.60 | 2.00 / 58.33 | 21.50 / 520.80 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 26 | C3 default no stop | 12.31 | 9.74 | 1.25 | 2.00 / 75.00 | 25.50 / 556.53 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / - |
| 20 | C1 default no stop | 12.23 | 9.93 | 1.23 | 2.00 / 75.00 | 25.50 / 545.50 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 0.00 | dd-lower / - / - |
| 28 | C3 default + stop mw100x2.5 | 10.84 | 10.03 | 1.05 | 2.00 / 75.00 | 27.00 / 529.07 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 22 | C1 default + stop mw100x2.5 | 9.63 | 10.69 | 0.86 | 2.00 / 70.84 | 23.00 / 587.28 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 0.00 | dd-lower / - / not |
| 36 | C4T default + stop mw100 | 7.43 | 10.32 | 0.77 | 1.50 / 50.00 | 11.00 / 1264.07 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / not |
| 30 | C4 default + stop mw100 | 6.06 | 8.39 | 0.58 | 2.00 / 66.67 | 20.50 / 607.09 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 24 | C2 default + stop mw100 | 4.30 | 10.55 | 0.39 | 1.50 / 62.50 | 10.50 / 769.65 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 23 | C2 default no stop | 4.61 | 13.99 | 0.33 | 1.50 / 54.16 | 15.00 / 950.40 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 0.00 | not / - / - |
| 33 | C2T default + stop mw100 | 4.04 | 14.02 | 0.29 | 1.00 / 50.00 | 7.50 / 1709.49 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / not |
| 29 | C4 default no stop | 3.87 | 12.07 | 0.28 | 2.00 / 58.33 | 16.50 / 803.89 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 0.00 | not / - / - |
| 25 | C2 default + stop mw100x2.5 | 3.20 | 13.85 | 0.23 | 1.50 / 54.16 | 11.50 / 939.12 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 0.00 | not / - / partly |
| 31 | C4 default + stop mw100x2.5 | 2.89 | 12.85 | 0.20 | 2.00 / 58.33 | 13.00 / 767.45 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | not / - / partly |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| dd-lower | 14 | 0 | 0 |
| not | 4 | 0 | 4 |
| partly | 0 | 0 | 8 |

### Power of B1 and the drawdown axis, vs OFF (18 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 7.15 (6.42 - 7.74) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 9.42 (7.68 - 10.81); books called better 0 of 18, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 14 / 4 / 0 of 18 books.
- OFF's max-drawdown episode: 1 days (the longest of the 4 phases: [1, 1, 1, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 19 | OFF | 5244.41 | - | - | 134.17 | - | 2.59 | 6.58 | - |
| 27 | C3 default + stop mw100 | 857.38 | 99.70 | -4870.55 .. -654.41 | 94.74 (134.17) | -156.53 .. 128.03 | 1.94 | 3.14 (6.58) | dd-lower |
| 21 | C1 default + stop mw100 | 926.42 | 99.70 | -4644.34 .. -609.42 | 87.20 (134.17) | -149.93 .. 51.03 | 1.82 | 2.98 (6.58) | dd-lower |
| 34 | C2T default + stop mw100x2.5 | 1189.93 | 97.90 | -4536.99 .. -217.55 | 93.48 (134.17) | -155.42 .. 82.80 | 1.75 | 3.59 (6.58) | dd-lower |
| 35 | C4T default no stop | 1186.03 | 97.60 | -4658.43 .. -222.85 | 80.11 (134.17) | -162.37 .. 124.46 | 1.70 | 4.01 (6.58) | dd-lower |
| 32 | C2T default no stop | 1108.53 | 98.20 | -4468.54 .. -274.13 | 84.77 (134.17) | -157.07 .. 71.18 | 1.64 | 3.36 (6.58) | dd-lower |
| 37 | C4T default + stop mw100x2.5 | 1279.65 | 96.80 | -4656.09 .. -130.52 | 85.60 (134.17) | -164.26 .. 133.55 | 1.60 | 3.70 (6.58) | dd-lower |
| 26 | C3 default no stop | 1135.00 | 97.30 | -4726.95 .. -290.55 | 56.88 (134.17) | -174.93 .. 76.40 | 1.25 | 2.50 (6.58) | dd-lower |
| 20 | C1 default no stop | 1128.01 | 96.90 | -4525.89 .. -235.61 | 56.86 (134.17) | -170.98 .. 29.91 | 1.23 | 2.29 (6.58) | dd-lower |
| 28 | C3 default + stop mw100x2.5 | 1172.25 | 96.50 | -4720.03 .. -202.10 | 48.49 (134.17) | -179.22 .. 62.28 | 1.05 | 2.26 (6.58) | dd-lower |
| 22 | C1 default + stop mw100x2.5 | 1196.84 | 96.20 | -4510.53 .. -124.39 | 42.20 (134.17) | -176.57 .. 11.19 | 0.86 | 1.96 (6.58) | dd-lower |
| 36 | C4T default + stop mw100 | 1057.43 | 98.70 | -4563.07 .. -430.63 | 36.87 (134.17) | -185.61 .. -10.35 | 0.77 | 1.54 (6.58) | dd-lower |
| 30 | C4 default + stop mw100 | 903.75 | 98.90 | -4742.62 .. -556.24 | 35.16 (134.17) | -185.13 .. 10.56 | 0.58 | 1.63 (6.58) | dd-lower |
| 24 | C2 default + stop mw100 | 1114.03 | 98.50 | -4471.54 .. -470.96 | 20.25 (134.17) | -181.73 .. -37.85 | 0.39 | 1.16 (6.58) | dd-lower |
| 23 | C2 default no stop | 1471.83 | 92.10 | -4393.47 .. 295.74 | 16.44 (134.17) | -191.61 .. -24.43 | 0.33 | 1.34 (6.58) | not |
| 33 | C2T default + stop mw100 | 1414.40 | 98.30 | -4255.66 .. -403.66 | 14.98 (134.17) | -191.53 .. -46.32 | 0.29 | 0.76 (6.58) | dd-lower |
| 29 | C4 default no stop | 1260.73 | 91.30 | -4592.85 .. 190.35 | 16.11 (134.17) | -196.19 .. 0.21 | 0.28 | 1.38 (6.58) | not |
| 25 | C2 default + stop mw100x2.5 | 1473.61 | 91.50 | -4454.89 .. 306.90 | 11.39 (134.17) | -195.33 .. -27.71 | 0.23 | 1.29 (6.58) | not |
| 31 | C4 default + stop mw100x2.5 | 1341.47 | 91.50 | -4628.41 .. 205.49 | 11.31 (134.17) | -199.70 .. 4.24 | 0.20 | 1.42 (6.58) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 19 | OFF | 53.62 | 100.99 | 116.03 | 89.60 / 86.82 / 83.06 | 158.50 / -15135.18 / -338.01 | 0.00 / 0.00 | 134.17 (7750.00) |
| 20 | C1 default no stop | 118.20 | 105.72 | 8.07 | 0.12 / 0.02 / 0.01 | 4.50 / -262.50 / -59.27 | 0.00 / 0.00 | 56.86 (23246.40) |
| 23 | C2 default no stop | 161.99 | 121.78 | 1.33 | 0.30 / 0.02 / 0.01 | 12.50 / -789.14 / -79.87 | 0.00 / 0.00 | 16.44 (18706.81) |
| 26 | C3 default no stop | 104.01 | 104.77 | 8.06 | 0.12 / 0.02 / 0.01 | 1.00 / -51.83 / -51.38 | 0.00 / 0.00 | 56.88 (23103.23) |
| 29 | C4 default no stop | 183.98 | 100.10 | 0.53 | 0.31 / 0.02 / 0.01 | 8.50 / -527.62 / -79.87 | 0.00 / 0.00 | 16.11 (21839.06) |
| 32 | C2T default no stop | 115.08 | 106.70 | 11.81 | 24.58 / 0.12 / 0.01 | 19.50 / -1225.24 / -81.93 | 0.00 / 0.00 | 84.77 (26020.39) |
| 35 | C4T default no stop | 103.50 | 109.10 | 13.20 | 22.39 / 0.10 / 0.01 | 14.50 / -864.98 / -80.93 | 0.00 / 0.00 | 80.11 (24320.00) |
| 27 | C3 default + stop mw100 | 94.75 | 117.57 | 8.16 | 0.04 / 0.02 / 0.01 | 2.00 / -101.06 / -50.79 | 0.00 / 0.00 | 94.74 (30583.75) |
| 21 | C1 default + stop mw100 | 104.58 | 133.62 | 8.52 | 0.04 / 0.02 / 0.01 | 5.00 / -276.03 / -59.65 | 0.00 / 0.00 | 87.20 (28304.56) |
| 34 | C2T default + stop mw100x2.5 | 104.41 | 103.07 | 14.12 | 26.48 / 0.12 / 0.01 | 20.50 / -1210.79 / -73.01 | 0.00 / 0.00 | 93.48 (24240.40) |
| 37 | C4T default + stop mw100x2.5 | 91.64 | 102.79 | 15.56 | 24.38 / 0.10 / 0.01 | 16.50 / -959.75 / -69.29 | 0.00 / 0.00 | 85.60 (22540.65) |
| 28 | C3 default + stop mw100x2.5 | 113.17 | 122.84 | 7.01 | 0.07 / 0.02 / 0.01 | 1.50 / -76.50 / -51.03 | 0.00 / 0.00 | 48.49 (22368.99) |

## Host H-H

Rows a pass 19 (19 distinct identities), cells = 19 x 4 phases = 76; distinct books (the 4 phase hashes) 19; combo + stop rows 12: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 12 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 19 | OFF | 98.44 | 18.32 | 4.14 | 3.00 / 95.84 | 52.50 / 208.67 | 41.50 | 4.00 / 8.00 / 29.50 / 109.00 | 0.00 | 0.00 | - / - / - |
| 20 | C1 default no stop | 18.55 | 5.72 | 2.83 | 3.00 / 83.33 | 40.50 / 425.11 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 21 | C1 default + stop mw100 | 18.34 | 4.37 | 3.72 | 3.00 / 79.16 | 44.50 / 423.63 | 0.00 | 0.00 / 0.00 / 0.00 / 1.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 23 | C2 default no stop | 13.47 | 5.82 | 1.67 | 3.00 / 79.16 | 35.00 / 496.91 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 0.00 | not / - / - |
| 24 | C2 default + stop mw100 | 13.59 | 4.79 | 2.70 | 3.00 / 83.33 | 38.00 / 407.44 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 26 | C3 default no stop | 21.16 | 5.57 | 3.11 | 3.00 / 91.67 | 45.50 / 430.01 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / - |
| 27 | C3 default + stop mw100 | 21.39 | 4.33 | 4.13 | 3.00 / 87.50 | 49.00 / 423.63 | 0.00 | 0.00 / 0.00 / 0.00 / 0.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 29 | C4 default no stop | 15.73 | 5.68 | 2.25 | 2.50 / 83.33 | 36.00 / 420.88 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 0.00 | not / - / - |
| 30 | C4 default + stop mw100 | 17.12 | 4.67 | 3.34 | 3.00 / 91.67 | 43.00 / 398.64 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | dd-lower / - / partly |

Stop binding on the combos (a combo + stop row byte-equal to its no-stop twin is not a separate cell):

- C1 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C1 default: 2 of 2 stop tails change the book (best by return / max drawdown shown above).
- C2 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C2 default: 2 of 2 stop tails change the book (best by return / max drawdown shown above).
- C3 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C3 default: 2 of 2 stop tails change the book (best by return / max drawdown shown above).
- C4 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C4 default: 2 of 2 stop tails change the book (best by return / max drawdown shown above).

### Stop tails: OFF + stop (median of 4 phases; worst = the worst of the 4 phases)

Loss to the stop = the adverse move from the lot's entry price to its exit price on the lots stopped out (`how` 4), % of the entry price. Worst lot / position loss in % of the margin at leverage L (margin = notional / L; a position = the coin's lots of one side in one job; above 100 % the margin is gone). Flag: the worst position loss exceeds the margin at 5x (`!5x`) or at 10x (`!10x`).

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | stop exits | loss to stop % median / p90 / max | worst lot % of margin 2x / 3x / 5x / 10x | worst position % of margin 2x / 3x / 5x / 10x | flag | return % | max DD % | return / max DD |
|---|---|---|---|---|---|---|---|---|---|
| OFF (no stop) | - | 0.00 | 0.00 / 0.00 / 0.00 | 130.89 / 196.34 / 327.23 / 654.46 | 119.53 / 179.30 / 298.83 / 597.67 | !5x | 98.44 | 18.32 | 4.14 |

### At the same stop level, setting best: return / max drawdown; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|

### At the same stop level, setting best: stop exits (median of 4 phases); `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|

### At the same stop level, setting best: worst position loss, % of the margin at 5x; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|

### At the same stop level, setting default: return / max drawdown; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|

### At the same stop level, setting default: stop exits (median of 4 phases); `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|

### At the same stop level, setting default: worst position loss, % of the margin at 5x; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|


### Ranking by return / max drawdown (top 25 distinct books; a combo + stop row equal to its no-stop twin is left out)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 19 | OFF | 98.44 | 18.32 | 4.14 | 3.00 / 95.84 | 52.50 / 208.67 | 41.50 | 4.00 / 8.00 / 29.50 / 109.00 | 0.00 | 0.00 | - / - / - |
| 27 | C3 default + stop mw100 | 21.39 | 4.33 | 4.13 | 3.00 / 87.50 | 49.00 / 423.63 | 0.00 | 0.00 / 0.00 / 0.00 / 0.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 21 | C1 default + stop mw100 | 18.34 | 4.37 | 3.72 | 3.00 / 79.16 | 44.50 / 423.63 | 0.00 | 0.00 / 0.00 / 0.00 / 1.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 30 | C4 default + stop mw100 | 17.12 | 4.67 | 3.34 | 3.00 / 91.67 | 43.00 / 398.64 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 36 | C4T default + stop mw100 | 17.96 | 4.45 | 3.16 | 3.00 / 83.33 | 41.00 / 317.31 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 26 | C3 default no stop | 21.16 | 5.57 | 3.11 | 3.00 / 91.67 | 45.50 / 430.01 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / - |
| 28 | C3 default + stop mw100x2.5 | 19.94 | 5.81 | 2.90 | 3.00 / 87.50 | 44.00 / 431.33 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / not |
| 20 | C1 default no stop | 18.55 | 5.72 | 2.83 | 3.00 / 83.33 | 40.50 / 425.11 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 24 | C2 default + stop mw100 | 13.59 | 4.79 | 2.70 | 3.00 / 83.33 | 38.00 / 407.44 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 33 | C2T default + stop mw100 | 14.35 | 5.06 | 2.70 | 3.00 / 79.16 | 35.50 / 487.13 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / not |
| 22 | C1 default + stop mw100x2.5 | 17.20 | 5.96 | 2.60 | 3.00 / 79.16 | 39.00 / 430.55 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / not |
| 37 | C4T default + stop mw100x2.5 | 21.54 | 7.06 | 2.54 | 3.00 / 87.50 | 38.50 / 432.02 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 35 | C4T default no stop | 21.14 | 6.55 | 2.52 | 3.00 / 87.50 | 38.50 / 422.28 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 32 | C2T default no stop | 17.38 | 6.56 | 2.31 | 3.00 / 83.33 | 35.50 / 420.59 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / - |
| 34 | C2T default + stop mw100x2.5 | 17.60 | 7.04 | 2.31 | 3.00 / 83.34 | 35.50 / 431.24 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 29 | C4 default no stop | 15.73 | 5.68 | 2.25 | 2.50 / 83.33 | 36.00 / 420.88 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 0.00 | not / - / - |
| 31 | C4 default + stop mw100x2.5 | 15.62 | 6.57 | 2.16 | 2.50 / 83.33 | 34.00 / 439.13 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | not / - / not |
| 25 | C2 default + stop mw100x2.5 | 13.17 | 6.67 | 1.86 | 2.50 / 75.00 | 33.00 / 439.13 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 0.00 | not / - / not |
| 23 | C2 default no stop | 13.47 | 5.82 | 1.67 | 3.00 / 79.16 | 35.00 / 496.91 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 0.00 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| dd-lower | 14 | 0 | 0 |
| not | 4 | 0 | 5 |
| partly | 0 | 0 | 7 |

### Power of B1 and the drawdown axis, vs OFF (18 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 6.20 (5.70 - 6.87) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 10.49 (7.53 - 12.58); books called better 0 of 18, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 18 / 0 / 0 of 18 books.
- OFF's max-drawdown episode: 1 days (the longest of the 4 phases: [1, 1, 1, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 19 | OFF | 2354.53 | - | - | 98.44 | - | 4.14 | 5.19 | - |
| 27 | C3 default + stop mw100 | 530.38 | 100.00 | -2092.29 .. -515.16 | 94.94 (98.44) | -74.64 .. 134.29 | 4.13 | 6.31 (5.19) | dd-lower |
| 21 | C1 default + stop mw100 | 524.59 | 100.00 | -2053.42 .. -464.31 | 82.30 (98.44) | -80.98 .. 76.24 | 3.72 | 4.77 (5.19) | dd-lower |
| 30 | C4 default + stop mw100 | 548.90 | 100.00 | -2091.82 .. -476.39 | 73.42 (98.44) | -85.13 .. 107.90 | 3.34 | 6.29 (5.19) | dd-lower |
| 36 | C4T default + stop mw100 | 510.16 | 100.00 | -2081.67 .. -492.61 | 82.88 (98.44) | -87.20 .. 78.79 | 3.16 | 4.87 (5.19) | dd-lower |
| 26 | C3 default no stop | 672.28 | 99.20 | -2073.37 .. -373.65 | 74.12 (98.44) | -89.26 .. 125.19 | 3.11 | 7.01 (5.19) | dd-lower |
| 28 | C3 default + stop mw100x2.5 | 701.59 | 99.00 | -2068.37 .. -341.16 | 66.91 (98.44) | -92.78 .. 118.52 | 2.90 | 6.62 (5.19) | dd-lower |
| 20 | C1 default no stop | 677.04 | 99.30 | -2007.81 .. -358.57 | 64.52 (98.44) | -91.60 .. 66.32 | 2.83 | 6.12 (5.19) | dd-lower |
| 24 | C2 default + stop mw100 | 552.91 | 100.00 | -2006.09 .. -462.86 | 57.86 (98.44) | -91.26 .. 31.67 | 2.70 | 4.57 (5.19) | dd-lower |
| 33 | C2T default + stop mw100 | 572.50 | 100.00 | -1924.00 .. -474.78 | 59.03 (98.44) | -96.24 .. 10.79 | 2.70 | 3.75 (5.19) | dd-lower |
| 22 | C1 default + stop mw100x2.5 | 702.13 | 99.10 | -2002.09 .. -326.68 | 57.69 (98.44) | -95.96 .. 60.71 | 2.60 | 5.55 (5.19) | dd-lower |
| 37 | C4T default + stop mw100x2.5 | 859.24 | 98.20 | -1980.21 .. -163.46 | 59.03 (98.44) | -100.04 .. 89.12 | 2.54 | 5.91 (5.19) | dd-lower |
| 35 | C4T default no stop | 776.91 | 98.70 | -2009.93 .. -222.55 | 64.07 (98.44) | -97.13 .. 97.67 | 2.52 | 5.90 (5.19) | dd-lower |
| 32 | C2T default no stop | 759.99 | 98.80 | -1941.42 .. -230.62 | 53.85 (98.44) | -99.56 .. 41.74 | 2.31 | 5.02 (5.19) | dd-lower |
| 34 | C2T default + stop mw100x2.5 | 849.44 | 98.30 | -1945.63 .. -158.97 | 48.77 (98.44) | -101.30 .. 39.19 | 2.31 | 5.03 (5.19) | dd-lower |
| 29 | C4 default no stop | 650.03 | 98.90 | -2054.22 .. -265.71 | 56.98 (98.44) | -105.03 .. 84.62 | 2.25 | 4.34 (5.19) | not |
| 31 | C4 default + stop mw100x2.5 | 765.64 | 98.40 | -2038.66 .. -235.83 | 48.05 (98.44) | -106.12 .. 86.41 | 2.16 | 4.38 (5.19) | not |
| 25 | C2 default + stop mw100x2.5 | 756.12 | 98.40 | -1999.68 .. -236.45 | 41.03 (98.44) | -108.08 .. 38.26 | 1.86 | 3.95 (5.19) | not |
| 23 | C2 default no stop | 640.44 | 98.80 | -1994.15 .. -264.90 | 49.53 (98.44) | -108.59 .. 32.86 | 1.67 | 3.89 (5.19) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 19 | OFF | 56.19 | 100.67 | 83.15 | 91.66 / 89.01 / 84.68 | 61.50 / -5521.96 / -295.70 | 0.00 / 0.00 | 98.44 (5000.00) |
| 20 | C1 default no stop | 70.37 | 110.30 | 14.62 | 0.15 / 0.00 / 0.00 | 4.00 / -230.57 / -58.36 | 0.00 / 0.00 | 64.52 (14780.12) |
| 23 | C2 default no stop | 73.62 | 100.23 | 10.66 | 0.34 / 0.00 / 0.00 | 6.50 / -402.46 / -69.46 | 0.00 / 0.00 | 49.53 (15624.65) |
| 26 | C3 default no stop | 61.68 | 105.88 | 17.13 | 0.15 / 0.00 / 0.00 | 0.00 / 0.00 / -48.51 | 0.00 / 0.00 | 74.12 (14884.88) |
| 29 | C4 default no stop | 67.14 | 100.22 | 12.62 | 0.34 / 0.00 / 0.00 | 3.50 / -207.28 / -64.93 | 0.00 / 0.00 | 56.98 (15394.26) |
| 32 | C2T default no stop | 79.11 | 100.66 | 13.22 | 28.21 / 0.19 / 0.00 | 10.50 / -611.25 / -71.45 | 0.00 / 0.00 | 53.85 (13167.01) |
| 35 | C4T default no stop | 65.38 | 100.66 | 17.37 | 26.06 / 0.16 / 0.00 | 7.00 / -400.28 / -66.54 | 0.00 / 0.00 | 64.07 (12880.17) |
| 27 | C3 default + stop mw100 | 69.49 | 128.27 | 16.14 | 0.05 / 0.00 / 0.00 | 0.00 / 0.00 / -49.18 | 0.00 / 0.00 | 94.94 (18867.10) |
| 21 | C1 default + stop mw100 | 74.99 | 128.74 | 13.31 | 0.05 / 0.00 / 0.00 | 3.50 / -195.20 / -59.12 | 0.00 / 0.00 | 82.30 (19075.34) |
| 30 | C4 default + stop mw100 | 67.89 | 108.00 | 13.80 | 0.05 / 0.00 / 0.00 | 0.00 / 0.00 / -49.24 | 0.00 / 0.00 | 73.42 (18230.35) |
| 36 | C4T default + stop mw100 | 55.70 | 102.30 | 15.67 | 0.21 / 0.00 / 0.00 | 0.00 / 0.00 / -46.04 | 0.00 / 0.00 | 82.88 (19614.70) |
| 28 | C3 default + stop mw100x2.5 | 63.83 | 105.83 | 16.17 | 0.08 / 0.00 / 0.00 | 0.00 / 0.00 / -49.24 | 0.00 / 0.00 | 66.91 (14262.93) |
| 24 | C2 default + stop mw100 | 77.03 | 111.37 | 10.20 | 0.05 / 0.00 / 0.00 | 4.00 / -254.42 / -63.33 | 0.00 / 0.00 | 57.86 (18098.14) |
| 33 | C2T default + stop mw100 | 65.05 | 105.38 | 11.88 | 0.24 / 0.00 / 0.00 | 4.00 / -300.43 / -78.53 | 0.00 / 0.00 | 59.03 (17479.01) |

