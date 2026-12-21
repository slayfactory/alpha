# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 13 (13 distinct identities), cells = 13 x 4 phases = 52; distinct books (the 4 phase hashes) 13; combo + stop rows 6: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 6 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | OFF | 134.33 | 38.51 | 2.60 | 3.00 / 91.67 | 46.50 / 187.84 | 73.00 | 6.00 / 13.00 / 54.00 / 194.50 | 0.00 | 0.00 | - / - / - |
| 3 | C1 default no stop | 24.45 | 8.35 | 2.68 | 3.00 / 83.33 | 34.50 / 480.17 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 0.00 | dd-lower / - / - |
| 2 | C1 default + stop mw100 | 29.34 | 5.97 | 4.35 | 3.00 / 83.33 | 45.50 / 328.68 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 6 | C2 default no stop | 20.55 | 9.86 | 1.74 | 2.00 / 75.00 | 26.50 / 557.38 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 0.00 | dd-lower / - / - |
| 5 | C2 default + stop mw100 | 18.87 | 7.43 | 2.29 | 3.00 / 83.33 | 27.50 / 482.01 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 9 | C3 default no stop | 25.44 | 8.34 | 2.69 | 2.50 / 83.33 | 36.50 / 456.57 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / - |
| 8 | C3 default + stop mw100 | 30.29 | 5.53 | 4.75 | 3.00 / 91.67 | 48.50 / 328.59 | 0.00 | 0.00 / 0.00 / 0.00 / 1.00 | 0.00 | 0.00 | partly / - / partly |
| 12 | C4 default no stop | 20.43 | 9.59 | 1.80 | 2.00 / 70.84 | 27.00 / 547.62 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / - |
| 11 | C4 default + stop mw100 | 19.68 | 6.36 | 2.77 | 3.00 / 83.33 | 36.00 / 367.57 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |

Stop binding on the combos (a combo + stop row byte-equal to its no-stop twin is not a separate cell):

- C1 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C1 default: 1 of 1 stop tails change the book (best by return / max drawdown shown above).
- C2 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C2 default: 1 of 1 stop tails change the book (best by return / max drawdown shown above).
- C3 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C3 default: 1 of 1 stop tails change the book (best by return / max drawdown shown above).
- C4 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C4 default: 1 of 1 stop tails change the book (best by return / max drawdown shown above).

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
| 15 | C2T default no stop | 32.45 | 10.00 | 2.72 | 3.00 / 70.84 | 27.50 / 418.44 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 0.00 | dd-lower / - / - |
| 9 | C3 default no stop | 25.44 | 8.34 | 2.69 | 2.50 / 83.33 | 36.50 / 456.57 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / - |
| 3 | C1 default no stop | 24.45 | 8.35 | 2.68 | 3.00 / 83.33 | 34.50 / 480.17 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 0.00 | dd-lower / - / - |
| 0 | OFF | 134.33 | 38.51 | 2.60 | 3.00 / 91.67 | 46.50 / 187.84 | 73.00 | 6.00 / 13.00 / 54.00 / 194.50 | 0.00 | 0.00 | - / - / - |
| 18 | C4T default no stop | 31.96 | 10.30 | 2.54 | 2.50 / 70.84 | 29.00 / 477.15 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / - |
| 17 | C4T default + stop mw100 | 17.80 | 7.59 | 2.38 | 2.50 / 66.67 | 22.50 / 555.98 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / not |
| 5 | C2 default + stop mw100 | 18.87 | 7.43 | 2.29 | 3.00 / 83.33 | 27.50 / 482.01 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 12 | C4 default no stop | 20.43 | 9.59 | 1.80 | 2.00 / 70.84 | 27.00 / 547.62 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / - |
| 6 | C2 default no stop | 20.55 | 9.86 | 1.74 | 2.00 / 75.00 | 26.50 / 557.38 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 0.00 | dd-lower / - / - |
| 14 | C2T default + stop mw100 | 15.38 | 10.14 | 1.48 | 2.00 / 70.84 | 18.00 / 1126.87 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / not |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| dd-lower | 11 | 0 | 0 |
| not | 0 | 0 | 2 |
| partly | 1 | 0 | 4 |

### Power of B1 and the drawdown axis, vs OFF (12 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 7.34 (6.57 - 8.07) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 10.71 (8.18 - 12.78); books called better 0 of 12, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 12 / 0 / 0 of 12 books.
- OFF's max-drawdown episode: 1 days (the longest of the 4 phases: [1, 1, 1, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 0 | OFF | 5244.34 | - | - | 134.33 | - | 2.60 | 6.58 | - |
| 8 | C3 default + stop mw100 | 621.20 | 100.00 | -4988.34 .. -882.33 | 255.68 (134.33) | -104.16 .. 366.27 | 4.75 | 7.55 (6.58) | partly |
| 2 | C1 default + stop mw100 | 669.09 | 100.00 | -4884.07 .. -835.75 | 229.99 (134.33) | -99.95 .. 234.68 | 4.35 | 5.43 (6.58) | dd-lower |
| 11 | C4 default + stop mw100 | 740.88 | 99.80 | -4908.83 .. -775.51 | 139.32 (134.33) | -138.69 .. 174.18 | 2.77 | 4.20 (6.58) | dd-lower |
| 15 | C2T default no stop | 1196.05 | 98.10 | -4616.68 .. -324.15 | 142.28 (134.33) | -135.32 .. 198.34 | 2.72 | 5.51 (6.58) | dd-lower |
| 9 | C3 default no stop | 1046.14 | 98.70 | -4808.94 .. -468.63 | 127.56 (134.33) | -145.56 .. 243.76 | 2.69 | 5.20 (6.58) | dd-lower |
| 3 | C1 default no stop | 1027.88 | 98.40 | -4674.59 .. -438.91 | 124.75 (134.33) | -144.26 .. 174.96 | 2.68 | 4.43 (6.58) | dd-lower |
| 18 | C4T default no stop | 1292.43 | 97.80 | -4697.84 .. -256.04 | 129.68 (134.33) | -143.33 .. 266.45 | 2.54 | 6.27 (6.58) | dd-lower |
| 17 | C4T default + stop mw100 | 828.47 | 99.40 | -4737.02 .. -700.73 | 112.67 (134.33) | -154.23 .. 94.63 | 2.38 | 3.44 (6.58) | dd-lower |
| 5 | C2 default + stop mw100 | 776.72 | 99.80 | -4700.09 .. -704.66 | 127.44 (134.33) | -141.05 .. 89.85 | 2.29 | 3.16 (6.58) | dd-lower |
| 12 | C4 default no stop | 1131.74 | 98.00 | -4766.28 .. -316.55 | 94.69 (134.33) | -164.10 .. 165.68 | 1.80 | 4.44 (6.58) | dd-lower |
| 6 | C2 default no stop | 1141.60 | 97.30 | -4603.65 .. -263.16 | 94.42 (134.33) | -161.01 .. 117.79 | 1.74 | 3.99 (6.58) | dd-lower |
| 14 | C2T default + stop mw100 | 1061.22 | 99.20 | -4467.62 .. -657.18 | 76.01 (134.33) | -163.19 .. 23.99 | 1.48 | 1.94 (6.58) | dd-lower |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 0 | OFF | 53.58 | 100.99 | 116.17 | 89.60 / 86.82 / 83.06 | 158.50 / -15135.18 / -338.01 | 0.00 / 0.00 | 134.33 (7750.00) |
| 3 | C1 default no stop | 72.66 | 101.57 | 18.80 | 0.04 / 0.02 / 0.01 | 3.00 / -169.94 / -58.21 | 0.00 / 0.00 | 124.75 (25510.47) |
| 6 | C2 default no stop | 82.28 | 100.10 | 16.56 | 0.30 / 0.02 / 0.01 | 8.00 / -476.75 / -64.37 | 0.00 / 0.00 | 94.42 (24117.72) |
| 9 | C3 default no stop | 64.70 | 101.31 | 20.32 | 0.04 / 0.02 / 0.01 | 0.00 / 0.00 / -49.24 | 0.00 / 0.00 | 127.56 (25065.19) |
| 12 | C4 default no stop | 74.79 | 98.86 | 16.96 | 0.31 / 0.02 / 0.01 | 4.50 / -270.79 / -59.08 | 0.00 / 0.00 | 94.69 (24327.94) |
| 15 | C2T default no stop | 76.97 | 107.04 | 23.77 | 25.85 / 0.12 / 0.01 | 18.00 / -1078.42 / -70.40 | 0.00 / 0.00 | 142.28 (24115.94) |
| 18 | C4T default no stop | 68.44 | 104.00 | 25.73 | 23.78 / 0.10 / 0.01 | 14.00 / -835.30 / -69.55 | 0.00 / 0.00 | 129.68 (22317.46) |
| 8 | C3 default + stop mw100 | 57.86 | 106.28 | 22.42 | 0.04 / 0.02 / 0.01 | 1.00 / -50.65 / -49.48 | 0.00 / 0.00 | 255.68 (42211.03) |
| 2 | C1 default + stop mw100 | 65.56 | 105.93 | 22.13 | 0.04 / 0.02 / 0.01 | 4.00 / -218.74 / -58.05 | 0.00 / 0.00 | 229.99 (39190.09) |
| 11 | C4 default + stop mw100 | 73.83 | 102.94 | 14.16 | 0.04 / 0.02 / 0.01 | 0.00 / 0.00 / -49.95 | 0.00 / 0.00 | 139.32 (35392.88) |
| 17 | C4T default + stop mw100 | 89.32 | 102.40 | 14.13 | 0.17 / 0.03 / 0.01 | 3.50 / -200.04 / -54.43 | 0.00 / 0.00 | 112.67 (31650.75) |
| 5 | C2 default + stop mw100 | 92.93 | 103.48 | 13.10 | 0.04 / 0.02 / 0.01 | 4.00 / -253.65 / -63.30 | 0.00 / 0.00 | 127.44 (33759.31) |

## Host H-H

Rows a pass 13 (13 distinct identities), cells = 13 x 4 phases = 52; distinct books (the 4 phase hashes) 13; combo + stop rows 6: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 6 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | OFF | 98.53 | 18.32 | 4.15 | 3.00 / 95.84 | 52.50 / 208.66 | 41.50 | 4.00 / 8.00 / 29.50 / 109.00 | 0.00 | 0.00 | - / - / - |
| 3 | C1 default no stop | 22.75 | 5.02 | 3.77 | 3.00 / 83.33 | 44.00 / 411.59 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 2 | C1 default + stop mw100 | 23.26 | 3.69 | 5.84 | 3.00 / 83.33 | 49.50 / 276.04 | 0.00 | 0.00 / 0.00 / 0.00 / 1.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 6 | C2 default no stop | 19.57 | 5.83 | 3.14 | 3.00 / 79.16 | 37.50 / 430.55 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 5 | C2 default + stop mw100 | 19.04 | 4.30 | 3.81 | 3.00 / 83.33 | 45.50 / 277.62 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 9 | C3 default no stop | 25.58 | 5.06 | 4.01 | 3.00 / 87.50 | 47.00 / 420.31 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / - |
| 8 | C3 default + stop mw100 | 26.65 | 3.39 | 7.06 | 3.00 / 91.67 | 54.00 / 311.60 | 0.00 | 0.00 / 0.00 / 0.00 / 0.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 12 | C4 default no stop | 23.08 | 5.78 | 3.46 | 3.00 / 83.33 | 41.00 / 427.42 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / - |
| 11 | C4 default + stop mw100 | 21.89 | 4.04 | 4.63 | 3.00 / 91.67 | 51.00 / 274.97 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | dd-lower / - / partly |

Stop binding on the combos (a combo + stop row byte-equal to its no-stop twin is not a separate cell):

- C1 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C1 default: 1 of 1 stop tails change the book (best by return / max drawdown shown above).
- C2 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C2 default: 1 of 1 stop tails change the book (best by return / max drawdown shown above).
- C3 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C3 default: 1 of 1 stop tails change the book (best by return / max drawdown shown above).
- C4 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C4 default: 1 of 1 stop tails change the book (best by return / max drawdown shown above).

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
| 9 | C3 default no stop | 25.58 | 5.06 | 4.01 | 3.00 / 87.50 | 47.00 / 420.31 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / - |
| 5 | C2 default + stop mw100 | 19.04 | 4.30 | 3.81 | 3.00 / 83.33 | 45.50 / 277.62 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 3 | C1 default no stop | 22.75 | 5.02 | 3.77 | 3.00 / 83.33 | 44.00 / 411.59 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 14 | C2T default + stop mw100 | 18.63 | 4.50 | 3.49 | 3.00 / 83.33 | 38.50 / 368.86 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 12 | C4 default no stop | 23.08 | 5.78 | 3.46 | 3.00 / 83.33 | 41.00 / 427.42 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / - |
| 6 | C2 default no stop | 19.57 | 5.83 | 3.14 | 3.00 / 79.16 | 37.50 / 430.55 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 18 | C4T default no stop | 25.44 | 7.16 | 2.84 | 3.00 / 87.50 | 41.00 / 432.02 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 15 | C2T default no stop | 21.50 | 7.21 | 2.61 | 3.00 / 87.50 | 38.00 / 431.24 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| dd-lower | 12 | 0 | 0 |
| partly | 0 | 0 | 6 |

### Power of B1 and the drawdown axis, vs OFF (12 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 6.29 (5.53 - 7.48) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 11.54 (8.11 - 14.19); books called better 0 of 12, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 12 / 0 / 0 of 12 books.
- OFF's max-drawdown episode: 1 days (the longest of the 4 phases: [1, 1, 1, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 0 | OFF | 2354.46 | - | - | 98.53 | - | 4.15 | 5.20 | - |
| 8 | C3 default + stop mw100 | 379.81 | 100.00 | -2125.99 .. -572.96 | 165.23 (98.53) | -51.19 .. 199.60 | 7.06 | 9.74 (5.20) | dd-lower |
| 2 | C1 default + stop mw100 | 406.05 | 100.00 | -2083.24 .. -553.82 | 134.88 (98.53) | -58.27 .. 140.26 | 5.84 | 8.19 (5.20) | dd-lower |
| 11 | C4 default + stop mw100 | 489.79 | 100.00 | -2104.36 .. -538.65 | 105.21 (98.53) | -67.81 .. 173.96 | 4.63 | 8.00 (5.20) | dd-lower |
| 17 | C4T default + stop mw100 | 479.40 | 100.00 | -2104.36 .. -517.70 | 104.88 (98.53) | -73.67 .. 123.88 | 4.27 | 6.06 (5.20) | dd-lower |
| 9 | C3 default no stop | 620.24 | 99.30 | -2085.62 .. -386.93 | 97.08 (98.53) | -77.90 .. 185.59 | 4.01 | 8.02 (5.20) | dd-lower |
| 5 | C2 default + stop mw100 | 482.21 | 100.00 | -2066.90 .. -508.96 | 92.98 (98.53) | -73.03 .. 91.31 | 3.81 | 7.00 (5.20) | dd-lower |
| 3 | C1 default no stop | 602.08 | 99.30 | -2060.59 .. -390.39 | 88.98 (98.53) | -82.35 .. 122.10 | 3.77 | 7.39 (5.20) | dd-lower |
| 14 | C2T default + stop mw100 | 483.02 | 100.00 | -1978.80 .. -497.78 | 90.82 (98.53) | -80.20 .. 45.93 | 3.49 | 4.00 (5.20) | dd-lower |
| 12 | C4 default no stop | 699.90 | 99.00 | -2073.31 .. -322.85 | 77.65 (98.53) | -85.22 .. 150.51 | 3.46 | 6.68 (5.20) | dd-lower |
| 6 | C2 default no stop | 692.38 | 99.00 | -2047.33 .. -311.29 | 66.55 (98.53) | -88.98 .. 94.54 | 3.14 | 5.63 (5.20) | dd-lower |
| 18 | C4T default no stop | 883.71 | 98.20 | -2001.33 .. -135.52 | 67.77 (98.53) | -93.17 .. 121.77 | 2.84 | 7.33 (5.20) | dd-lower |
| 15 | C2T default no stop | 872.79 | 98.10 | -1969.02 .. -137.99 | 58.00 (98.53) | -93.92 .. 75.40 | 2.61 | 6.57 (5.20) | dd-lower |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 0 | OFF | 56.16 | 100.67 | 83.24 | 91.66 / 89.01 / 84.68 | 61.50 / -5521.96 / -295.70 | 0.00 / 0.00 | 98.53 (5000.00) |
| 3 | C1 default no stop | 59.67 | 99.84 | 18.26 | 0.05 / 0.00 / 0.00 | 2.50 / -139.53 / -55.32 | 0.00 / 0.00 | 88.98 (16619.95) |
| 6 | C2 default no stop | 60.21 | 99.75 | 16.15 | 0.43 / 0.00 / 0.00 | 5.50 / -320.17 / -60.87 | 0.00 / 0.00 | 66.55 (14452.36) |
| 9 | C3 default no stop | 54.56 | 109.61 | 21.44 | 0.05 / 0.00 / 0.00 | 0.00 / 0.00 / -47.44 | 0.00 / 0.00 | 97.08 (16133.07) |
| 12 | C4 default no stop | 55.24 | 99.74 | 19.64 | 0.43 / 0.00 / 0.00 | 2.50 / -140.16 / -56.10 | 0.00 / 0.00 | 77.65 (14296.98) |
| 15 | C2T default no stop | 66.40 | 102.06 | 16.96 | 29.49 / 0.19 / 0.00 | 9.50 / -583.75 / -68.59 | 0.00 / 0.00 | 58.00 (11464.91) |
| 18 | C4T default no stop | 59.31 | 102.08 | 21.71 | 27.29 / 0.16 / 0.00 | 6.50 / -395.62 / -66.62 | 0.00 / 0.00 | 67.77 (11323.23) |
| 8 | C3 default + stop mw100 | 59.26 | 105.07 | 20.90 | 0.05 / 0.00 / 0.00 | 0.00 / 0.00 / -47.69 | 0.00 / 0.00 | 165.23 (24796.19) |
| 2 | C1 default + stop mw100 | 65.30 | 106.63 | 17.97 | 0.05 / 0.00 / 0.00 | 3.50 / -190.12 / -57.52 | 0.00 / 0.00 | 134.88 (23193.51) |
| 11 | C4 default + stop mw100 | 59.11 | 104.06 | 17.66 | 0.05 / 0.00 / 0.00 | 0.00 / 0.00 / -47.69 | 0.00 / 0.00 | 105.21 (20429.88) |
| 17 | C4T default + stop mw100 | 52.85 | 103.12 | 18.87 | 0.21 / 0.00 / 0.00 | 1.50 / -83.15 / -51.86 | 0.00 / 0.00 | 104.88 (20872.87) |
| 5 | C2 default + stop mw100 | 67.34 | 103.52 | 14.64 | 0.05 / 0.00 / 0.00 | 3.50 / -209.67 / -62.69 | 0.00 / 0.00 | 92.98 (20751.24) |
| 14 | C2T default + stop mw100 | 58.86 | 106.69 | 16.17 | 0.24 / 0.00 / 0.00 | 4.50 / -312.39 / -78.38 | 0.00 / 0.00 | 90.82 (20716.23) |

