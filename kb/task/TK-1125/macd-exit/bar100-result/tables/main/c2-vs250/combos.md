# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 19 (19 distinct identities), cells = 19 x 4 phases = 76; distinct books (the 4 phase hashes) 19; combo + stop rows 12: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 12 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 38 | OFF | 134.17 | 38.52 | 2.59 | 3.00 / 91.67 | 46.50 / 187.84 | 73.00 | 6.00 / 13.00 / 54.00 / 194.50 | 0.00 | 0.00 | - / - / - |
| 39 | C1 default no stop | 7.09 | 11.43 | 0.53 | 2.00 / 75.00 | 21.00 / 544.61 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 0.00 | not / - / - |
| 40 | C1 default + stop mw100 | 7.04 | 10.11 | 0.63 | 2.50 / 66.67 | 17.00 / 594.93 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / not |
| 42 | C2 default no stop | 10.11 | 9.49 | 0.99 | 2.00 / 70.84 | 21.00 / 674.19 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 0.00 | dd-lower / - / - |
| 43 | C2 default + stop mw100 | 7.74 | 10.22 | 0.70 | 2.50 / 66.67 | 18.00 / 675.40 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / not |
| 45 | C3 default no stop | 7.12 | 9.95 | 0.64 | 2.00 / 75.00 | 25.00 / 556.41 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / - |
| 47 | C3 default + stop mw100x2.5 | 8.27 | 10.62 | 0.79 | 2.00 / 75.00 | 24.50 / 519.25 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 48 | C4 default no stop | 8.54 | 9.37 | 0.79 | 2.00 / 66.67 | 20.00 / 625.99 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 0.00 | dd-lower / - / - |
| 49 | C4 default + stop mw100 | 9.61 | 8.27 | 0.96 | 2.50 / 66.67 | 25.00 / 557.29 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |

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
| 51 | C2T default no stop | 25.71 | 8.97 | 2.65 | 3.00 / 66.67 | 24.50 / 436.58 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 0.00 | dd-lower / - / - |
| 38 | OFF | 134.17 | 38.52 | 2.59 | 3.00 / 91.67 | 46.50 / 187.84 | 73.00 | 6.00 / 13.00 / 54.00 / 194.50 | 0.00 | 0.00 | - / - / - |
| 53 | C2T default + stop mw100x2.5 | 27.22 | 9.19 | 2.58 | 3.00 / 70.84 | 25.50 / 477.02 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 54 | C4T default no stop | 25.87 | 9.16 | 2.48 | 3.00 / 75.00 | 24.00 / 470.08 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 0.00 | dd-lower / - / - |
| 56 | C4T default + stop mw100x2.5 | 26.48 | 9.91 | 2.20 | 3.00 / 66.67 | 28.00 / 510.08 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / not |
| 55 | C4T default + stop mw100 | 13.82 | 7.89 | 1.64 | 2.50 / 75.00 | 23.50 / 415.73 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / not |
| 42 | C2 default no stop | 10.11 | 9.49 | 0.99 | 2.00 / 70.84 | 21.00 / 674.19 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 0.00 | dd-lower / - / - |
| 49 | C4 default + stop mw100 | 9.61 | 8.27 | 0.96 | 2.50 / 66.67 | 25.00 / 557.29 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 52 | C2T default + stop mw100 | 10.08 | 10.80 | 0.89 | 2.00 / 75.00 | 15.00 / 804.23 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / not |
| 48 | C4 default no stop | 8.54 | 9.37 | 0.79 | 2.00 / 66.67 | 20.00 / 625.99 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 0.00 | dd-lower / - / - |
| 47 | C3 default + stop mw100x2.5 | 8.27 | 10.62 | 0.79 | 2.00 / 75.00 | 24.50 / 519.25 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 46 | C3 default + stop mw100 | 7.86 | 7.73 | 0.77 | 2.50 / 66.67 | 25.00 / 473.00 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 43 | C2 default + stop mw100 | 7.74 | 10.22 | 0.70 | 2.50 / 66.67 | 18.00 / 675.40 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / not |
| 45 | C3 default no stop | 7.12 | 9.95 | 0.64 | 2.00 / 75.00 | 25.00 / 556.41 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / - |
| 40 | C1 default + stop mw100 | 7.04 | 10.11 | 0.63 | 2.50 / 66.67 | 17.00 / 594.93 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / not |
| 44 | C2 default + stop mw100x2.5 | 8.12 | 11.93 | 0.62 | 2.00 / 54.16 | 17.00 / 747.11 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 0.00 | dd-lower / - / not |
| 41 | C1 default + stop mw100x2.5 | 7.33 | 11.32 | 0.61 | 2.00 / 62.50 | 21.00 / 554.56 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 0.00 | dd-lower / - / not |
| 50 | C4 default + stop mw100x2.5 | 7.18 | 11.18 | 0.54 | 2.00 / 62.50 | 16.00 / 761.13 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / not |
| 39 | C1 default no stop | 7.09 | 11.43 | 0.53 | 2.00 / 75.00 | 21.00 / 544.61 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 0.00 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| dd-lower | 17 | 0 | 0 |
| not | 1 | 0 | 8 |
| partly | 0 | 0 | 4 |

### Power of B1 and the drawdown axis, vs OFF (18 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 7.27 (6.52 - 7.63) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 9.49 (7.85 - 11.69); books called better 0 of 18, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 17 / 1 / 0 of 18 books.
- OFF's max-drawdown episode: 1 days (the longest of the 4 phases: [1, 1, 1, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 38 | OFF | 5244.41 | - | - | 134.17 | - | 2.59 | 6.58 | - |
| 51 | C2T default no stop | 1004.43 | 98.90 | -4581.04 .. -432.47 | 134.21 (134.17) | -137.60 .. 130.97 | 2.65 | 4.29 (6.58) | dd-lower |
| 53 | C2T default + stop mw100x2.5 | 1102.27 | 98.70 | -4621.60 .. -383.85 | 129.52 (134.17) | -138.26 .. 139.33 | 2.58 | 4.71 (6.58) | dd-lower |
| 54 | C4T default no stop | 1113.44 | 98.70 | -4702.47 .. -368.47 | 121.85 (134.17) | -145.03 .. 194.39 | 2.48 | 4.88 (6.58) | dd-lower |
| 56 | C4T default + stop mw100x2.5 | 1196.15 | 98.20 | -4701.82 .. -316.79 | 116.09 (134.17) | -149.30 .. 202.02 | 2.20 | 5.08 (6.58) | dd-lower |
| 55 | C4T default + stop mw100 | 871.24 | 99.70 | -4698.61 .. -606.28 | 83.21 (134.17) | -167.66 .. 49.13 | 1.64 | 2.91 (6.58) | dd-lower |
| 42 | C2 default no stop | 1011.12 | 96.50 | -4523.55 .. -122.08 | 52.44 (134.17) | -175.49 .. 30.72 | 0.99 | 2.20 (6.58) | dd-lower |
| 49 | C4 default + stop mw100 | 915.45 | 98.80 | -4720.94 .. -509.19 | 55.03 (134.17) | -182.96 .. 24.94 | 0.96 | 1.93 (6.58) | dd-lower |
| 52 | C2T default + stop mw100 | 1127.88 | 99.20 | -4379.85 .. -576.54 | 46.87 (134.17) | -173.58 .. -14.85 | 0.89 | 1.38 (6.58) | dd-lower |
| 48 | C4 default no stop | 1034.86 | 96.20 | -4683.01 .. -115.25 | 43.28 (134.17) | -185.38 .. 54.46 | 0.79 | 2.13 (6.58) | dd-lower |
| 47 | C3 default + stop mw100x2.5 | 1213.50 | 96.40 | -4698.28 .. -174.62 | 35.72 (134.17) | -184.03 .. 37.08 | 0.79 | 1.88 (6.58) | dd-lower |
| 46 | C3 default + stop mw100 | 875.88 | 99.60 | -4752.04 .. -569.10 | 47.08 (134.17) | -180.07 .. 18.41 | 0.77 | 1.85 (6.58) | dd-lower |
| 43 | C2 default + stop mw100 | 1104.47 | 98.40 | -4498.59 .. -433.54 | 36.77 (134.17) | -179.92 .. -29.62 | 0.70 | 1.44 (6.58) | dd-lower |
| 45 | C3 default no stop | 1093.00 | 95.40 | -4679.01 .. -57.41 | 34.14 (134.17) | -188.96 .. 30.13 | 0.64 | 1.90 (6.58) | dd-lower |
| 40 | C1 default + stop mw100 | 1052.43 | 98.70 | -4549.77 .. -508.73 | 35.06 (134.17) | -175.73 .. -30.20 | 0.63 | 1.39 (6.58) | dd-lower |
| 44 | C2 default + stop mw100x2.5 | 1288.68 | 96.10 | -4543.06 .. -75.15 | 33.03 (134.17) | -183.07 .. 10.38 | 0.62 | 1.80 (6.58) | dd-lower |
| 41 | C1 default + stop mw100x2.5 | 1219.12 | 96.00 | -4462.79 .. -51.20 | 31.54 (134.17) | -178.79 .. -5.44 | 0.61 | 1.60 (6.58) | dd-lower |
| 50 | C4 default + stop mw100x2.5 | 1178.91 | 96.00 | -4683.13 .. -82.52 | 31.95 (134.17) | -188.52 .. 40.15 | 0.54 | 2.00 (6.58) | dd-lower |
| 39 | C1 default no stop | 1212.40 | 94.50 | -4465.62 .. 34.93 | 30.65 (134.17) | -184.28 .. -7.39 | 0.53 | 1.58 (6.58) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 38 | OFF | 53.62 | 100.99 | 116.03 | 89.60 / 86.82 / 83.06 | 158.50 / -15135.18 / -338.01 | 0.00 / 0.00 | 134.17 (7750.00) |
| 39 | C1 default no stop | 241.37 | 130.65 | 3.60 | 0.14 / 0.02 / 0.01 | 6.00 / -375.33 / -68.55 | 0.00 / 0.00 | 30.65 (22709.53) |
| 42 | C2 default no stop | 127.79 | 105.59 | 6.44 | 0.31 / 0.02 / 0.01 | 13.50 / -834.96 / -77.52 | 0.00 / 0.00 | 52.44 (27230.49) |
| 45 | C3 default no stop | 209.75 | 123.88 | 4.24 | 0.14 / 0.02 / 0.01 | 2.50 / -164.83 / -60.43 | 0.00 / 0.00 | 34.14 (25190.44) |
| 48 | C4 default no stop | 160.75 | 102.02 | 5.08 | 0.32 / 0.02 / 0.01 | 10.00 / -616.36 / -77.52 | 0.00 / 0.00 | 43.28 (26605.81) |
| 51 | C2T default no stop | 88.88 | 102.63 | 19.47 | 25.55 / 0.12 / 0.01 | 18.00 / -1102.34 / -77.36 | 0.00 / 0.00 | 134.21 (28716.90) |
| 54 | C4T default no stop | 80.06 | 102.39 | 20.53 | 23.29 / 0.10 / 0.01 | 12.00 / -714.35 / -76.92 | 0.00 / 0.00 | 121.85 (25905.53) |
| 53 | C2T default + stop mw100x2.5 | 81.58 | 103.63 | 21.15 | 27.24 / 0.12 / 0.01 | 18.00 / -1038.80 / -75.47 | 0.00 / 0.00 | 129.52 (26168.05) |
| 56 | C4T default + stop mw100x2.5 | 75.53 | 103.35 | 20.52 | 25.10 / 0.10 / 0.01 | 13.50 / -763.06 / -68.66 | 0.00 / 0.00 | 116.09 (24114.25) |
| 55 | C4T default + stop mw100 | 99.56 | 115.48 | 9.86 | 0.12 / 0.03 / 0.01 | 2.50 / -135.63 / -55.98 | 0.00 / 0.00 | 83.21 (30097.39) |
| 49 | C4 default + stop mw100 | 143.51 | 106.77 | 5.64 | 0.04 / 0.02 / 0.01 | 4.00 / -211.46 / -55.98 | 0.00 / 0.00 | 55.03 (28643.89) |
| 52 | C2T default + stop mw100 | 146.20 | 107.66 | 6.49 | 0.17 / 0.03 / 0.01 | 7.50 / -501.86 / -80.24 | 0.00 / 0.00 | 46.87 (23249.07) |

## Host H-H

Rows a pass 19 (19 distinct identities), cells = 19 x 4 phases = 76; distinct books (the 4 phase hashes) 19; combo + stop rows 12: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 12 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 38 | OFF | 98.44 | 18.32 | 4.14 | 3.00 / 95.84 | 52.50 / 208.67 | 41.50 | 4.00 / 8.00 / 29.50 / 109.00 | 0.00 | 0.00 | - / - / - |
| 39 | C1 default no stop | 15.26 | 5.73 | 2.34 | 3.00 / 75.00 | 36.00 / 509.63 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | not / - / - |
| 40 | C1 default + stop mw100 | 14.55 | 4.36 | 2.85 | 3.00 / 75.00 | 39.00 / 430.09 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 42 | C2 default no stop | 16.22 | 5.06 | 2.57 | 3.00 / 75.00 | 34.50 / 434.03 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / - |
| 43 | C2 default + stop mw100 | 15.59 | 4.68 | 2.84 | 3.00 / 79.16 | 40.00 / 430.95 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 45 | C3 default no stop | 17.85 | 5.41 | 3.09 | 3.00 / 87.50 | 40.00 / 430.55 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / - |
| 46 | C3 default + stop mw100 | 17.58 | 4.35 | 3.56 | 3.00 / 83.33 | 43.50 / 430.09 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 48 | C4 default no stop | 18.37 | 4.98 | 3.11 | 3.00 / 83.33 | 38.00 / 420.55 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 49 | C4 default + stop mw100 | 19.77 | 4.36 | 3.84 | 3.00 / 87.50 | 43.50 / 346.47 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | dd-lower / - / partly |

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
| 55 | C4T default + stop mw100 | 21.38 | 4.23 | 4.22 | 3.00 / 91.67 | 46.00 / 316.27 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 38 | OFF | 98.44 | 18.32 | 4.14 | 3.00 / 95.84 | 52.50 / 208.67 | 41.50 | 4.00 / 8.00 / 29.50 / 109.00 | 0.00 | 0.00 | - / - / - |
| 49 | C4 default + stop mw100 | 19.77 | 4.36 | 3.84 | 3.00 / 87.50 | 43.50 / 346.47 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 52 | C2T default + stop mw100 | 18.17 | 4.41 | 3.58 | 3.00 / 83.33 | 41.00 / 379.14 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 46 | C3 default + stop mw100 | 17.58 | 4.35 | 3.56 | 3.00 / 83.33 | 43.50 / 430.09 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 54 | C4T default no stop | 25.24 | 5.89 | 3.26 | 3.00 / 91.67 | 45.00 / 391.84 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 51 | C2T default no stop | 21.50 | 5.89 | 3.12 | 3.00 / 83.33 | 38.50 / 412.18 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / - |
| 48 | C4 default no stop | 18.37 | 4.98 | 3.11 | 3.00 / 83.33 | 38.00 / 420.55 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 45 | C3 default no stop | 17.85 | 5.41 | 3.09 | 3.00 / 87.50 | 40.00 / 430.55 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / - |
| 56 | C4T default + stop mw100x2.5 | 24.49 | 6.52 | 2.98 | 3.00 / 91.67 | 43.00 / 419.85 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / not |
| 47 | C3 default + stop mw100x2.5 | 20.18 | 5.88 | 2.88 | 3.00 / 83.33 | 43.00 / 430.55 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 50 | C4 default + stop mw100x2.5 | 18.52 | 5.66 | 2.85 | 3.00 / 83.33 | 34.50 / 428.44 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 0.00 | dd-lower / - / not |
| 40 | C1 default + stop mw100 | 14.55 | 4.36 | 2.85 | 3.00 / 75.00 | 39.00 / 430.09 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 43 | C2 default + stop mw100 | 15.59 | 4.68 | 2.84 | 3.00 / 79.16 | 40.00 / 430.95 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 53 | C2T default + stop mw100x2.5 | 21.00 | 6.54 | 2.83 | 3.00 / 87.50 | 40.50 / 408.24 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 44 | C2 default + stop mw100x2.5 | 15.72 | 5.73 | 2.60 | 3.00 / 75.00 | 34.50 / 438.88 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 41 | C1 default + stop mw100x2.5 | 17.41 | 6.07 | 2.57 | 3.00 / 75.00 | 38.50 / 428.44 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 42 | C2 default no stop | 16.22 | 5.06 | 2.57 | 3.00 / 75.00 | 34.50 / 434.03 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / - |
| 39 | C1 default no stop | 15.26 | 5.73 | 2.34 | 3.00 / 75.00 | 36.00 / 509.63 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| dd-lower | 17 | 0 | 0 |
| not | 1 | 0 | 2 |
| partly | 0 | 0 | 10 |

### Power of B1 and the drawdown axis, vs OFF (18 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 6.29 (5.89 - 6.83) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 10.42 (7.86 - 12.17); books called better 0 of 18, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 18 / 0 / 0 of 18 books.
- OFF's max-drawdown episode: 1 days (the longest of the 4 phases: [1, 1, 1, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 38 | OFF | 2354.53 | - | - | 98.44 | - | 4.14 | 5.19 | - |
| 55 | C4T default + stop mw100 | 500.82 | 100.00 | -2064.42 .. -507.10 | 100.53 (98.44) | -71.49 .. 107.54 | 4.22 | 6.19 (5.19) | dd-lower |
| 49 | C4 default + stop mw100 | 522.62 | 99.90 | -2092.29 .. -481.87 | 89.07 (98.44) | -82.73 .. 113.62 | 3.84 | 5.69 (5.19) | dd-lower |
| 52 | C2T default + stop mw100 | 507.52 | 100.00 | -1937.24 .. -475.34 | 84.30 (98.44) | -83.12 .. 31.98 | 3.58 | 4.69 (5.19) | dd-lower |
| 46 | C3 default + stop mw100 | 519.65 | 100.00 | -2083.10 .. -470.87 | 79.66 (98.44) | -83.02 .. 100.14 | 3.56 | 5.29 (5.19) | dd-lower |
| 54 | C4T default no stop | 715.94 | 99.10 | -2034.55 .. -288.56 | 83.01 (98.44) | -83.62 .. 124.96 | 3.26 | 6.56 (5.19) | dd-lower |
| 51 | C2T default no stop | 700.64 | 99.30 | -1963.80 .. -297.48 | 72.26 (98.44) | -86.43 .. 66.86 | 3.12 | 5.87 (5.19) | dd-lower |
| 48 | C4 default no stop | 592.17 | 99.20 | -2045.12 .. -326.74 | 73.06 (98.44) | -94.57 .. 99.21 | 3.11 | 4.66 (5.19) | dd-lower |
| 45 | C3 default no stop | 654.97 | 99.10 | -2068.10 .. -320.77 | 64.15 (98.44) | -95.40 .. 108.41 | 3.09 | 5.21 (5.19) | dd-lower |
| 56 | C4T default + stop mw100x2.5 | 790.74 | 98.90 | -2011.31 .. -246.18 | 72.92 (98.44) | -87.83 .. 122.68 | 2.98 | 7.22 (5.19) | dd-lower |
| 47 | C3 default + stop mw100x2.5 | 703.19 | 99.10 | -2069.19 .. -349.29 | 67.56 (98.44) | -92.49 .. 109.10 | 2.88 | 6.17 (5.19) | dd-lower |
| 50 | C4 default + stop mw100x2.5 | 663.33 | 99.10 | -2043.99 .. -336.81 | 65.74 (98.44) | -95.29 .. 98.68 | 2.85 | 5.86 (5.19) | dd-lower |
| 40 | C1 default + stop mw100 | 508.34 | 100.00 | -2013.51 .. -452.99 | 67.41 (98.44) | -93.87 .. 40.12 | 2.85 | 4.21 (5.19) | dd-lower |
| 43 | C2 default + stop mw100 | 547.00 | 100.00 | -2013.87 .. -457.69 | 67.11 (98.44) | -90.98 .. 51.83 | 2.84 | 4.42 (5.19) | dd-lower |
| 53 | C2T default + stop mw100x2.5 | 779.71 | 99.10 | -1975.19 .. -249.71 | 63.42 (98.44) | -88.71 .. 67.64 | 2.83 | 6.50 (5.19) | dd-lower |
| 44 | C2 default + stop mw100x2.5 | 653.81 | 99.20 | -2012.63 .. -330.70 | 56.60 (98.44) | -98.65 .. 53.72 | 2.60 | 5.14 (5.19) | dd-lower |
| 41 | C1 default + stop mw100x2.5 | 713.28 | 99.10 | -1998.93 .. -325.62 | 57.47 (98.44) | -94.60 .. 53.65 | 2.57 | 5.40 (5.19) | dd-lower |
| 42 | C2 default no stop | 580.89 | 99.20 | -1991.19 .. -320.21 | 65.72 (98.44) | -95.63 .. 53.98 | 2.57 | 4.30 (5.19) | dd-lower |
| 39 | C1 default no stop | 673.84 | 98.80 | -2000.99 .. -306.49 | 53.31 (98.44) | -99.27 .. 55.29 | 2.34 | 4.55 (5.19) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 38 | OFF | 56.19 | 100.67 | 83.15 | 91.66 / 89.01 / 84.68 | 61.50 / -5521.96 / -295.70 | 0.00 / 0.00 | 98.44 (5000.00) |
| 39 | C1 default no stop | 70.16 | 102.89 | 12.29 | 0.23 / 0.00 / 0.00 | 4.00 / -241.86 / -62.15 | 0.00 / 0.00 | 53.31 (14850.31) |
| 42 | C2 default no stop | 71.93 | 100.68 | 12.51 | 0.34 / 0.00 / 0.00 | 6.00 / -374.44 / -66.45 | 0.00 / 0.00 | 65.72 (17226.40) |
| 45 | C3 default no stop | 63.66 | 102.28 | 14.65 | 0.23 / 0.00 / 0.00 | 1.00 / -63.58 / -51.05 | 0.00 / 0.00 | 64.15 (15278.15) |
| 48 | C4 default no stop | 64.75 | 100.37 | 14.35 | 0.34 / 0.00 / 0.00 | 3.00 / -182.45 / -63.16 | 0.00 / 0.00 | 73.06 (16898.27) |
| 51 | C2T default no stop | 70.38 | 101.31 | 17.38 | 29.32 / 0.19 / 0.00 | 8.50 / -536.70 / -67.37 | 0.00 / 0.00 | 72.26 (14282.27) |
| 54 | C4T default no stop | 60.19 | 101.30 | 21.18 | 27.08 / 0.16 / 0.00 | 4.50 / -251.74 / -62.12 | 0.00 / 0.00 | 83.01 (13977.05) |
| 55 | C4T default + stop mw100 | 50.10 | 102.88 | 18.67 | 0.16 / 0.00 / 0.00 | 0.00 / 0.00 / -49.97 | 0.00 / 0.00 | 100.53 (19980.69) |
| 49 | C4 default + stop mw100 | 67.26 | 105.32 | 15.55 | 0.05 / 0.00 / 0.00 | 0.50 / -25.35 / -50.34 | 0.00 / 0.00 | 89.07 (19147.42) |
| 52 | C2T default + stop mw100 | 60.06 | 111.22 | 15.06 | 0.18 / 0.00 / 0.00 | 4.00 / -310.22 / -80.24 | 0.00 / 0.00 | 84.30 (19716.73) |
| 46 | C3 default + stop mw100 | 70.13 | 129.46 | 13.89 | 0.05 / 0.00 / 0.00 | 0.00 / 0.00 / -47.05 | 0.00 / 0.00 | 79.66 (19256.68) |
| 56 | C4T default + stop mw100x2.5 | 60.78 | 102.77 | 20.96 | 28.61 / 0.16 / 0.00 | 6.00 / -332.30 / -63.47 | 0.00 / 0.00 | 72.92 (12654.89) |

