# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 19 (19 distinct identities), cells = 19 x 4 phases = 76; distinct books (the 4 phase hashes) 19; combo + stop rows 12: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 12 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | OFF | 134.33 | 38.51 | 2.60 | 3.00 / 91.67 | 46.50 / 187.84 | 73.00 | 6.00 / 13.00 / 54.00 / 194.50 | 0.00 | 0.00 | - / - / - |
| 1 | C1 default no stop | 25.17 | 7.96 | 2.67 | 2.50 / 79.16 | 35.50 / 474.63 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 0.00 | dd-lower / - / - |
| 2 | C1 default + stop mw100 | 29.34 | 5.97 | 4.35 | 3.00 / 83.33 | 45.50 / 328.68 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 4 | C2 default no stop | 12.85 | 10.43 | 1.18 | 2.00 / 70.84 | 19.50 / 692.94 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 0.00 | dd-lower / - / - |
| 5 | C2 default + stop mw100 | 18.87 | 7.43 | 2.29 | 3.00 / 83.33 | 27.50 / 482.01 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 7 | C3 default no stop | 25.37 | 7.81 | 2.74 | 2.50 / 83.33 | 38.00 / 482.06 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / - |
| 8 | C3 default + stop mw100 | 30.29 | 5.53 | 4.75 | 3.00 / 91.67 | 48.50 / 328.59 | 0.00 | 0.00 / 0.00 / 0.00 / 1.00 | 0.00 | 0.00 | partly / - / partly |
| 10 | C4 default no stop | 13.12 | 10.08 | 1.23 | 2.00 / 70.84 | 19.00 / 583.59 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / - |
| 11 | C4 default + stop mw100 | 19.68 | 6.36 | 2.77 | 3.00 / 83.33 | 36.00 / 367.57 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |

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
| OFF (no stop) | - | 0.00 | 0.00 / 0.00 / 0.00 | 145.27 / 217.90 / 363.16 / 726.33 | 126.31 / 189.47 / 315.79 / 631.57 | !5x | 134.33 | 38.51 | 2.60 |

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
| 8 | C3 default + stop mw100 | 30.29 | 5.53 | 4.75 | 3.00 / 91.67 | 48.50 / 328.59 | 0.00 | 0.00 / 0.00 / 0.00 / 1.00 | 0.00 | 0.00 | partly / - / partly |
| 2 | C1 default + stop mw100 | 29.34 | 5.97 | 4.35 | 3.00 / 83.33 | 45.50 / 328.68 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 11 | C4 default + stop mw100 | 19.68 | 6.36 | 2.77 | 3.00 / 83.33 | 36.00 / 367.57 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 7 | C3 default no stop | 25.37 | 7.81 | 2.74 | 2.50 / 83.33 | 38.00 / 482.06 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / - |
| 15 | C2T default + stop mw100x2.5 | 32.45 | 10.00 | 2.72 | 3.00 / 70.84 | 27.50 / 418.44 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 9 | C3 default + stop mw100x2.5 | 25.44 | 8.34 | 2.69 | 2.50 / 83.33 | 36.50 / 456.57 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 3 | C1 default + stop mw100x2.5 | 24.45 | 8.35 | 2.68 | 3.00 / 83.33 | 34.50 / 480.17 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 0.00 | dd-lower / - / not |
| 1 | C1 default no stop | 25.17 | 7.96 | 2.67 | 2.50 / 79.16 | 35.50 / 474.63 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 0.00 | dd-lower / - / - |
| 13 | C2T default no stop | 28.63 | 10.29 | 2.64 | 3.00 / 70.84 | 23.50 / 433.48 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 0.00 | dd-lower / - / - |
| 0 | OFF | 134.33 | 38.51 | 2.60 | 3.00 / 91.67 | 46.50 / 187.84 | 73.00 | 6.00 / 13.00 / 54.00 / 194.50 | 0.00 | 0.00 | - / - / - |
| 18 | C4T default + stop mw100x2.5 | 31.96 | 10.30 | 2.54 | 2.50 / 70.84 | 29.00 / 477.15 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / not |
| 17 | C4T default + stop mw100 | 17.80 | 7.59 | 2.38 | 2.50 / 66.67 | 22.50 / 555.98 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / not |
| 5 | C2 default + stop mw100 | 18.87 | 7.43 | 2.29 | 3.00 / 83.33 | 27.50 / 482.01 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 16 | C4T default no stop | 28.15 | 10.26 | 2.20 | 2.50 / 75.00 | 27.00 / 434.95 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 0.00 | dd-lower / - / - |
| 12 | C4 default + stop mw100x2.5 | 20.43 | 9.59 | 1.80 | 2.00 / 70.84 | 27.00 / 547.62 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 6 | C2 default + stop mw100x2.5 | 20.55 | 9.86 | 1.74 | 2.00 / 75.00 | 26.50 / 557.38 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 14 | C2T default + stop mw100 | 15.38 | 10.14 | 1.48 | 2.00 / 70.84 | 18.00 / 1126.87 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / not |
| 10 | C4 default no stop | 13.12 | 10.08 | 1.23 | 2.00 / 70.84 | 19.00 / 583.59 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / - |
| 4 | C2 default no stop | 12.85 | 10.43 | 1.18 | 2.00 / 70.84 | 19.50 / 692.94 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 0.00 | dd-lower / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| dd-lower | 17 | 0 | 0 |
| not | 0 | 0 | 4 |
| partly | 1 | 0 | 8 |

### Power of B1 and the drawdown axis, vs OFF (18 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 7.25 (6.57 - 8.07) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 10.71 (8.18 - 12.78); books called better 0 of 18, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 18 / 0 / 0 of 18 books.
- OFF's max-drawdown episode: 1 days (the longest of the 4 phases: [1, 1, 1, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 0 | OFF | 5244.34 | - | - | 134.33 | - | 2.60 | 6.58 | - |
| 8 | C3 default + stop mw100 | 621.20 | 100.00 | -4988.34 .. -882.33 | 255.68 (134.33) | -104.16 .. 366.27 | 4.75 | 7.55 (6.58) | partly |
| 2 | C1 default + stop mw100 | 669.09 | 100.00 | -4884.07 .. -835.75 | 229.99 (134.33) | -99.95 .. 234.68 | 4.35 | 5.43 (6.58) | dd-lower |
| 11 | C4 default + stop mw100 | 740.88 | 99.80 | -4908.83 .. -775.51 | 139.32 (134.33) | -138.69 .. 174.18 | 2.77 | 4.20 (6.58) | dd-lower |
| 7 | C3 default no stop | 992.42 | 98.60 | -4843.48 .. -485.91 | 134.06 (134.33) | -146.49 .. 247.07 | 2.74 | 4.78 (6.58) | dd-lower |
| 15 | C2T default + stop mw100x2.5 | 1196.05 | 98.10 | -4616.68 .. -324.15 | 142.28 (134.33) | -135.32 .. 198.34 | 2.72 | 5.51 (6.58) | dd-lower |
| 9 | C3 default + stop mw100x2.5 | 1046.14 | 98.70 | -4808.94 .. -468.63 | 127.56 (134.33) | -145.56 .. 243.76 | 2.69 | 5.20 (6.58) | dd-lower |
| 3 | C1 default + stop mw100x2.5 | 1027.88 | 98.40 | -4674.59 .. -438.91 | 124.75 (134.33) | -144.26 .. 174.96 | 2.68 | 4.43 (6.58) | dd-lower |
| 1 | C1 default no stop | 974.99 | 98.60 | -4689.03 .. -454.05 | 135.39 (134.33) | -144.40 .. 180.45 | 2.67 | 4.14 (6.58) | dd-lower |
| 13 | C2T default no stop | 1187.86 | 98.50 | -4498.34 .. -326.08 | 126.39 (134.33) | -136.86 .. 156.13 | 2.64 | 4.81 (6.58) | dd-lower |
| 18 | C4T default + stop mw100x2.5 | 1292.43 | 97.80 | -4697.84 .. -256.04 | 129.68 (134.33) | -143.33 .. 266.45 | 2.54 | 6.27 (6.58) | dd-lower |
| 17 | C4T default + stop mw100 | 828.47 | 99.40 | -4737.02 .. -700.73 | 112.67 (134.33) | -154.23 .. 94.63 | 2.38 | 3.44 (6.58) | dd-lower |
| 5 | C2 default + stop mw100 | 776.72 | 99.80 | -4700.09 .. -704.66 | 127.44 (134.33) | -141.05 .. 89.85 | 2.29 | 3.16 (6.58) | dd-lower |
| 16 | C4T default no stop | 1212.99 | 98.10 | -4649.20 .. -299.78 | 121.70 (134.33) | -144.26 .. 214.87 | 2.20 | 5.64 (6.58) | dd-lower |
| 12 | C4 default + stop mw100x2.5 | 1131.74 | 98.00 | -4766.28 .. -316.55 | 94.69 (134.33) | -164.10 .. 165.68 | 1.80 | 4.44 (6.58) | dd-lower |
| 6 | C2 default + stop mw100x2.5 | 1141.60 | 97.30 | -4603.65 .. -263.16 | 94.42 (134.33) | -161.01 .. 117.79 | 1.74 | 3.99 (6.58) | dd-lower |
| 14 | C2T default + stop mw100 | 1061.22 | 99.20 | -4467.62 .. -657.18 | 76.01 (134.33) | -163.19 .. 23.99 | 1.48 | 1.94 (6.58) | dd-lower |
| 10 | C4 default no stop | 1114.19 | 96.80 | -4634.56 .. -171.42 | 61.75 (134.33) | -175.38 .. 82.13 | 1.23 | 2.82 (6.58) | dd-lower |
| 4 | C2 default no stop | 1123.46 | 95.80 | -4406.01 .. -97.00 | 60.00 (134.33) | -172.20 .. 42.02 | 1.18 | 2.54 (6.58) | dd-lower |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 0 | OFF | 53.58 | 100.99 | 116.17 | 89.60 / 86.82 / 83.06 | 158.50 / -15135.18 / -338.01 | 0.00 / 0.00 | 134.33 (7750.00) |
| 1 | C1 default no stop | 71.35 | 101.68 | 19.45 | 0.07 / 0.02 / 0.01 | 5.50 / -291.61 / -56.88 | 0.00 / 0.00 | 135.39 (26894.19) |
| 4 | C2 default no stop | 109.47 | 101.42 | 8.81 | 0.30 / 0.02 / 0.01 | 9.00 / -569.62 / -75.79 | 0.00 / 0.00 | 60.00 (24507.13) |
| 7 | C3 default no stop | 65.43 | 100.62 | 20.93 | 0.07 / 0.02 / 0.01 | 1.50 / -76.24 / -50.81 | 0.00 / 0.00 | 134.06 (26421.98) |
| 10 | C4 default no stop | 96.73 | 100.12 | 9.83 | 0.31 / 0.02 / 0.01 | 6.00 / -389.37 / -75.79 | 0.00 / 0.00 | 61.75 (24710.92) |
| 13 | C2T default no stop | 92.66 | 109.40 | 20.58 | 23.97 / 0.12 / 0.01 | 21.00 / -1230.30 / -76.43 | 0.00 / 0.00 | 126.39 (24282.32) |
| 16 | C4T default no stop | 79.28 | 102.72 | 22.68 | 21.84 / 0.10 / 0.01 | 15.50 / -901.01 / -76.43 | 0.00 / 0.00 | 121.70 (23779.05) |
| 8 | C3 default + stop mw100 | 57.86 | 106.28 | 22.42 | 0.04 / 0.02 / 0.01 | 1.00 / -50.65 / -49.48 | 0.00 / 0.00 | 255.68 (42211.03) |
| 2 | C1 default + stop mw100 | 65.56 | 105.93 | 22.13 | 0.04 / 0.02 / 0.01 | 4.00 / -218.74 / -58.05 | 0.00 / 0.00 | 229.99 (39190.09) |
| 11 | C4 default + stop mw100 | 73.83 | 102.94 | 14.16 | 0.04 / 0.02 / 0.01 | 0.00 / 0.00 / -49.95 | 0.00 / 0.00 | 139.32 (35392.88) |
| 15 | C2T default + stop mw100x2.5 | 76.97 | 107.04 | 23.77 | 25.85 / 0.12 / 0.01 | 18.00 / -1078.42 / -70.40 | 0.00 / 0.00 | 142.28 (24115.94) |
| 9 | C3 default + stop mw100x2.5 | 64.70 | 101.31 | 20.32 | 0.04 / 0.02 / 0.01 | 0.00 / 0.00 / -49.24 | 0.00 / 0.00 | 127.56 (25065.19) |
| 3 | C1 default + stop mw100x2.5 | 72.66 | 101.57 | 18.80 | 0.04 / 0.02 / 0.01 | 3.00 / -169.94 / -58.21 | 0.00 / 0.00 | 124.75 (25510.47) |

## Host H-H

Rows a pass 19 (19 distinct identities), cells = 19 x 4 phases = 76; distinct books (the 4 phase hashes) 19; combo + stop rows 12: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 12 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | OFF | 98.53 | 18.32 | 4.15 | 3.00 / 95.84 | 52.50 / 208.66 | 41.50 | 4.00 / 8.00 / 29.50 / 109.00 | 0.00 | 0.00 | - / - / - |
| 1 | C1 default no stop | 22.70 | 5.01 | 3.79 | 3.00 / 83.33 | 45.00 / 417.43 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 2 | C1 default + stop mw100 | 23.26 | 3.69 | 5.84 | 3.00 / 83.33 | 49.50 / 276.04 | 0.00 | 0.00 / 0.00 / 0.00 / 1.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 4 | C2 default no stop | 16.67 | 5.63 | 2.43 | 3.00 / 83.33 | 36.00 / 448.74 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 0.00 | dd-lower / - / - |
| 5 | C2 default + stop mw100 | 19.04 | 4.30 | 3.81 | 3.00 / 83.33 | 45.50 / 277.62 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 7 | C3 default no stop | 25.03 | 4.96 | 4.09 | 3.00 / 91.67 | 47.50 / 419.78 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / - |
| 8 | C3 default + stop mw100 | 26.65 | 3.39 | 7.06 | 3.00 / 91.67 | 54.00 / 311.60 | 0.00 | 0.00 / 0.00 / 0.00 / 0.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 10 | C4 default no stop | 19.49 | 5.53 | 3.06 | 3.00 / 87.50 | 39.50 / 411.94 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 0.00 | dd-lower / - / - |
| 11 | C4 default + stop mw100 | 21.89 | 4.04 | 4.63 | 3.00 / 91.67 | 51.00 / 274.97 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | dd-lower / - / partly |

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
| OFF (no stop) | - | 0.00 | 0.00 / 0.00 / 0.00 | 130.89 / 196.34 / 327.23 / 654.46 | 119.53 / 179.30 / 298.83 / 597.67 | !5x | 98.53 | 18.32 | 4.15 |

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
| 8 | C3 default + stop mw100 | 26.65 | 3.39 | 7.06 | 3.00 / 91.67 | 54.00 / 311.60 | 0.00 | 0.00 / 0.00 / 0.00 / 0.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 2 | C1 default + stop mw100 | 23.26 | 3.69 | 5.84 | 3.00 / 83.33 | 49.50 / 276.04 | 0.00 | 0.00 / 0.00 / 0.00 / 1.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 11 | C4 default + stop mw100 | 21.89 | 4.04 | 4.63 | 3.00 / 91.67 | 51.00 / 274.97 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 17 | C4T default + stop mw100 | 21.35 | 4.08 | 4.27 | 3.00 / 87.50 | 45.00 / 293.99 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 0 | OFF | 98.53 | 18.32 | 4.15 | 3.00 / 95.84 | 52.50 / 208.66 | 41.50 | 4.00 / 8.00 / 29.50 / 109.00 | 0.00 | 0.00 | - / - / - |
| 7 | C3 default no stop | 25.03 | 4.96 | 4.09 | 3.00 / 91.67 | 47.50 / 419.78 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / - |
| 9 | C3 default + stop mw100x2.5 | 25.58 | 5.06 | 4.01 | 3.00 / 87.50 | 47.00 / 420.31 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / not |
| 5 | C2 default + stop mw100 | 19.04 | 4.30 | 3.81 | 3.00 / 83.33 | 45.50 / 277.62 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 1 | C1 default no stop | 22.70 | 5.01 | 3.79 | 3.00 / 83.33 | 45.00 / 417.43 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 3 | C1 default + stop mw100x2.5 | 22.75 | 5.02 | 3.77 | 3.00 / 83.33 | 44.00 / 411.59 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 14 | C2T default + stop mw100 | 18.63 | 4.50 | 3.49 | 3.00 / 83.33 | 38.50 / 368.86 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 12 | C4 default + stop mw100x2.5 | 23.08 | 5.78 | 3.46 | 3.00 / 83.33 | 41.00 / 427.42 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / not |
| 6 | C2 default + stop mw100x2.5 | 19.57 | 5.83 | 3.14 | 3.00 / 79.16 | 37.50 / 430.55 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 10 | C4 default no stop | 19.49 | 5.53 | 3.06 | 3.00 / 87.50 | 39.50 / 411.94 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 0.00 | dd-lower / - / - |
| 18 | C4T default + stop mw100x2.5 | 25.44 | 7.16 | 2.84 | 3.00 / 87.50 | 41.00 / 432.02 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / not |
| 16 | C4T default no stop | 23.60 | 6.84 | 2.65 | 3.00 / 87.50 | 41.50 / 420.47 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 15 | C2T default + stop mw100x2.5 | 21.50 | 7.21 | 2.61 | 3.00 / 87.50 | 38.00 / 431.24 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 13 | C2T default no stop | 21.56 | 6.86 | 2.54 | 3.00 / 87.50 | 37.00 / 412.69 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / - |
| 4 | C2 default no stop | 16.67 | 5.63 | 2.43 | 3.00 / 83.33 | 36.00 / 448.74 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 0.00 | dd-lower / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| dd-lower | 18 | 0 | 0 |
| not | 0 | 0 | 3 |
| partly | 0 | 0 | 9 |

### Power of B1 and the drawdown axis, vs OFF (18 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 6.21 (5.53 - 7.48) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 11.83 (8.11 - 14.19); books called better 0 of 18, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 18 / 0 / 0 of 18 books.
- OFF's max-drawdown episode: 1 days (the longest of the 4 phases: [1, 1, 1, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 0 | OFF | 2354.46 | - | - | 98.53 | - | 4.15 | 5.20 | - |
| 8 | C3 default + stop mw100 | 379.81 | 100.00 | -2125.99 .. -572.96 | 165.23 (98.53) | -51.19 .. 199.60 | 7.06 | 9.74 (5.20) | dd-lower |
| 2 | C1 default + stop mw100 | 406.05 | 100.00 | -2083.24 .. -553.82 | 134.88 (98.53) | -58.27 .. 140.26 | 5.84 | 8.19 (5.20) | dd-lower |
| 11 | C4 default + stop mw100 | 489.79 | 100.00 | -2104.36 .. -538.65 | 105.21 (98.53) | -67.81 .. 173.96 | 4.63 | 8.00 (5.20) | dd-lower |
| 17 | C4T default + stop mw100 | 479.40 | 100.00 | -2104.36 .. -517.70 | 104.88 (98.53) | -73.67 .. 123.88 | 4.27 | 6.06 (5.20) | dd-lower |
| 7 | C3 default no stop | 614.68 | 99.30 | -2084.85 .. -403.82 | 95.87 (98.53) | -78.38 .. 181.41 | 4.09 | 7.81 (5.20) | dd-lower |
| 9 | C3 default + stop mw100x2.5 | 620.24 | 99.30 | -2085.62 .. -386.93 | 97.08 (98.53) | -77.90 .. 185.59 | 4.01 | 8.02 (5.20) | dd-lower |
| 5 | C2 default + stop mw100 | 482.21 | 100.00 | -2066.90 .. -508.96 | 92.98 (98.53) | -73.03 .. 91.31 | 3.81 | 7.00 (5.20) | dd-lower |
| 1 | C1 default no stop | 605.81 | 99.40 | -2060.56 .. -400.86 | 88.21 (98.53) | -81.88 .. 119.60 | 3.79 | 7.27 (5.20) | dd-lower |
| 3 | C1 default + stop mw100x2.5 | 602.08 | 99.30 | -2060.59 .. -390.39 | 88.98 (98.53) | -82.35 .. 122.10 | 3.77 | 7.39 (5.20) | dd-lower |
| 14 | C2T default + stop mw100 | 483.02 | 100.00 | -1978.80 .. -497.78 | 90.82 (98.53) | -80.20 .. 45.93 | 3.49 | 4.00 (5.20) | dd-lower |
| 12 | C4 default + stop mw100x2.5 | 699.90 | 99.00 | -2073.31 .. -322.85 | 77.65 (98.53) | -85.22 .. 150.51 | 3.46 | 6.68 (5.20) | dd-lower |
| 6 | C2 default + stop mw100x2.5 | 692.38 | 99.00 | -2047.33 .. -311.29 | 66.55 (98.53) | -88.98 .. 94.54 | 3.14 | 5.63 (5.20) | dd-lower |
| 10 | C4 default no stop | 658.08 | 99.00 | -2073.31 .. -299.90 | 69.73 (98.53) | -92.97 .. 121.67 | 3.06 | 5.03 (5.20) | dd-lower |
| 18 | C4T default + stop mw100x2.5 | 883.71 | 98.20 | -2001.33 .. -135.52 | 67.77 (98.53) | -93.17 .. 121.77 | 2.84 | 7.33 (5.20) | dd-lower |
| 16 | C4T default no stop | 813.49 | 98.60 | -2015.08 .. -179.98 | 68.30 (98.53) | -92.68 .. 116.03 | 2.65 | 6.34 (5.20) | dd-lower |
| 15 | C2T default + stop mw100x2.5 | 872.79 | 98.10 | -1969.02 .. -137.99 | 58.00 (98.53) | -93.92 .. 75.40 | 2.61 | 6.57 (5.20) | dd-lower |
| 13 | C2T default no stop | 797.36 | 98.60 | -1954.87 .. -175.59 | 63.66 (98.53) | -94.34 .. 65.03 | 2.54 | 5.73 (5.20) | dd-lower |
| 4 | C2 default no stop | 652.14 | 98.80 | -1985.97 .. -291.85 | 60.18 (98.53) | -96.77 .. 63.73 | 2.43 | 4.56 (5.20) | dd-lower |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 0 | OFF | 56.16 | 100.67 | 83.24 | 91.66 / 89.01 / 84.68 | 61.50 / -5521.96 / -295.70 | 0.00 / 0.00 | 98.53 (5000.00) |
| 1 | C1 default no stop | 60.07 | 100.02 | 17.90 | 0.08 / 0.00 / 0.00 | 3.50 / -186.70 / -56.04 | 0.00 / 0.00 | 88.21 (16517.48) |
| 4 | C2 default no stop | 67.97 | 100.13 | 12.89 | 0.34 / 0.00 / 0.00 | 5.00 / -306.57 / -66.57 | 0.00 / 0.00 | 60.18 (15344.03) |
| 7 | C3 default no stop | 55.55 | 101.72 | 20.73 | 0.08 / 0.00 / 0.00 | 0.00 / 0.00 / -47.93 | 0.00 / 0.00 | 95.87 (16279.00) |
| 10 | C4 default no stop | 59.97 | 100.12 | 15.61 | 0.34 / 0.00 / 0.00 | 2.00 / -126.32 / -59.89 | 0.00 / 0.00 | 69.73 (15205.65) |
| 13 | C2T default no stop | 72.41 | 100.87 | 17.09 | 27.51 / 0.19 / 0.00 | 10.50 / -645.32 / -69.50 | 0.00 / 0.00 | 63.66 (12549.48) |
| 16 | C4T default no stop | 61.11 | 100.87 | 19.74 | 25.36 / 0.16 / 0.00 | 7.50 / -428.19 / -64.39 | 0.00 / 0.00 | 68.30 (12300.65) |
| 8 | C3 default + stop mw100 | 59.26 | 105.07 | 20.90 | 0.05 / 0.00 / 0.00 | 0.00 / 0.00 / -47.69 | 0.00 / 0.00 | 165.23 (24796.19) |
| 2 | C1 default + stop mw100 | 65.30 | 106.63 | 17.97 | 0.05 / 0.00 / 0.00 | 3.50 / -190.12 / -57.52 | 0.00 / 0.00 | 134.88 (23193.51) |
| 11 | C4 default + stop mw100 | 59.11 | 104.06 | 17.66 | 0.05 / 0.00 / 0.00 | 0.00 / 0.00 / -47.69 | 0.00 / 0.00 | 105.21 (20429.88) |
| 17 | C4T default + stop mw100 | 52.85 | 103.12 | 18.87 | 0.21 / 0.00 / 0.00 | 1.50 / -83.15 / -51.86 | 0.00 / 0.00 | 104.88 (20872.87) |
| 9 | C3 default + stop mw100x2.5 | 54.56 | 109.61 | 21.44 | 0.05 / 0.00 / 0.00 | 0.00 / 0.00 / -47.44 | 0.00 / 0.00 | 97.08 (16133.07) |
| 5 | C2 default + stop mw100 | 67.34 | 103.52 | 14.64 | 0.05 / 0.00 / 0.00 | 3.50 / -209.67 / -62.69 | 0.00 / 0.00 | 92.98 (20751.24) |
| 3 | C1 default + stop mw100x2.5 | 59.67 | 99.84 | 18.26 | 0.05 / 0.00 / 0.00 | 2.50 / -139.53 / -55.32 | 0.00 / 0.00 | 88.98 (16619.95) |

