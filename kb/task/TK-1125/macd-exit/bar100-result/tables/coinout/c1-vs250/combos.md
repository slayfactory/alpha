# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 19 (19 distinct identities), cells = 19 x 4 phases = 76; distinct books (the 4 phase hashes) 19; combo + stop rows 12: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 12 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 19 | OFF | 124.27 | 39.52 | 2.37 | 3.00 / 83.33 | 47.50 / 165.50 | 67.50 | 6.00 / 13.00 / 48.50 / 172.50 | 0.00 | 0.00 | - / - / - |
| 20 | C1 default no stop | 14.40 | 7.57 | 1.72 | 3.00 / 66.67 | 28.00 / 456.93 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / - |
| 21 | C1 default + stop mw100 | 16.33 | 6.03 | 2.53 | 3.00 / 83.33 | 37.50 / 310.12 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 23 | C2 default no stop | 9.20 | 11.72 | 0.73 | 2.00 / 58.33 | 19.50 / 792.38 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / - |
| 24 | C2 default + stop mw100 | 7.06 | 8.35 | 0.83 | 2.00 / 75.00 | 19.50 / 685.57 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 26 | C3 default no stop | 17.95 | 6.42 | 2.29 | 2.50 / 75.00 | 31.50 / 378.73 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 27 | C3 default + stop mw100 | 19.90 | 4.12 | 4.28 | 3.00 / 87.50 | 42.50 / 284.18 | 0.00 | 0.00 / 0.00 / 0.00 / 1.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 29 | C4 default no stop | 11.67 | 9.66 | 1.04 | 2.00 / 58.33 | 20.00 / 646.57 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 30 | C4 default + stop mw100 | 12.40 | 5.33 | 2.12 | 3.00 / 79.16 | 30.50 / 454.52 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |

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
| OFF (no stop) | - | 0.00 | 0.00 / 0.00 / 0.00 | 145.27 / 217.90 / 363.16 / 726.33 | 126.31 / 189.47 / 315.79 / 631.57 | !5x | 124.27 | 39.52 | 2.37 |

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
| 27 | C3 default + stop mw100 | 19.90 | 4.12 | 4.28 | 3.00 / 87.50 | 42.50 / 284.18 | 0.00 | 0.00 / 0.00 / 0.00 / 1.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 37 | C4T default + stop mw100x2.5 | 24.22 | 8.45 | 2.91 | 3.00 / 66.67 | 28.50 / 491.05 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 0.00 | dd-lower / - / not |
| 35 | C4T default no stop | 24.53 | 7.50 | 2.89 | 3.00 / 83.33 | 25.50 / 465.51 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 34 | C2T default + stop mw100x2.5 | 23.34 | 8.30 | 2.57 | 3.00 / 70.84 | 29.00 / 660.44 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / not |
| 21 | C1 default + stop mw100 | 16.33 | 6.03 | 2.53 | 3.00 / 83.33 | 37.50 / 310.12 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 19 | OFF | 124.27 | 39.52 | 2.37 | 3.00 / 83.33 | 47.50 / 165.50 | 67.50 | 6.00 / 13.00 / 48.50 / 172.50 | 0.00 | 0.00 | - / - / - |
| 26 | C3 default no stop | 17.95 | 6.42 | 2.29 | 2.50 / 75.00 | 31.50 / 378.73 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 32 | C2T default no stop | 21.36 | 7.84 | 2.16 | 3.00 / 79.16 | 25.00 / 539.09 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / - |
| 30 | C4 default + stop mw100 | 12.40 | 5.33 | 2.12 | 3.00 / 79.16 | 30.50 / 454.52 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 28 | C3 default + stop mw100x2.5 | 17.05 | 6.84 | 2.04 | 2.50 / 70.84 | 30.50 / 472.46 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 0.00 | dd-lower / - / not |
| 20 | C1 default no stop | 14.40 | 7.57 | 1.72 | 3.00 / 66.67 | 28.00 / 456.93 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / - |
| 22 | C1 default + stop mw100x2.5 | 13.36 | 7.45 | 1.64 | 2.50 / 70.84 | 28.50 / 507.85 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / not |
| 36 | C4T default + stop mw100 | 12.00 | 9.06 | 1.43 | 2.00 / 70.84 | 21.00 / 1046.35 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / not |
| 29 | C4 default no stop | 11.67 | 9.66 | 1.04 | 2.00 / 58.33 | 20.00 / 646.57 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 31 | C4 default + stop mw100x2.5 | 10.15 | 9.97 | 0.92 | 2.00 / 62.50 | 17.50 / 640.69 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 24 | C2 default + stop mw100 | 7.06 | 8.35 | 0.83 | 2.00 / 75.00 | 19.50 / 685.57 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 23 | C2 default no stop | 9.20 | 11.72 | 0.73 | 2.00 / 58.33 | 19.50 / 792.38 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / - |
| 25 | C2 default + stop mw100x2.5 | 7.40 | 10.76 | 0.68 | 2.00 / 58.33 | 16.50 / 836.78 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / not |
| 33 | C2T default + stop mw100 | 8.05 | 14.04 | 0.65 | 1.50 / 70.84 | 12.50 / 1308.94 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / not |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| dd-lower | 18 | 0 | 0 |
| not | 0 | 0 | 7 |
| partly | 0 | 0 | 5 |

### Power of B1 and the drawdown axis, vs OFF (18 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 6.75 (6.02 - 7.54) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 8.44 (7.13 - 9.94); books called better 0 of 18, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 18 / 0 / 0 of 18 books.
- OFF's max-drawdown episode: 1 days (the longest of the 4 phases: [1, 1, 1, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 19 | OFF | 5244.41 | - | - | 124.27 | - | 2.37 | 6.13 | - |
| 27 | C3 default + stop mw100 | 466.24 | 100.00 | -4960.04 .. -948.74 | 223.84 (124.27) | -98.67 .. 202.31 | 4.28 | 4.93 (6.13) | dd-lower |
| 37 | C4T default + stop mw100x2.5 | 933.77 | 99.80 | -4732.03 .. -623.67 | 136.04 (124.27) | -123.12 .. 167.74 | 2.91 | 3.44 (6.13) | dd-lower |
| 35 | C4T default no stop | 801.68 | 99.70 | -4733.15 .. -619.17 | 160.46 (124.27) | -127.44 .. 169.14 | 2.89 | 4.18 (6.13) | dd-lower |
| 34 | C2T default + stop mw100x2.5 | 854.64 | 100.00 | -4602.50 .. -665.72 | 143.24 (124.27) | -117.15 .. 111.18 | 2.57 | 2.99 (6.13) | dd-lower |
| 21 | C1 default + stop mw100 | 649.73 | 100.00 | -4829.55 .. -917.91 | 131.78 (124.27) | -115.59 .. 90.70 | 2.53 | 3.32 (6.13) | dd-lower |
| 26 | C3 default no stop | 730.83 | 99.60 | -4788.65 .. -696.29 | 128.78 (124.27) | -131.67 .. 148.92 | 2.29 | 3.49 (6.13) | dd-lower |
| 32 | C2T default no stop | 859.41 | 100.00 | -4565.77 .. -667.94 | 130.37 (124.27) | -127.24 .. 89.80 | 2.16 | 3.72 (6.13) | dd-lower |
| 30 | C4 default + stop mw100 | 584.61 | 100.00 | -4812.40 .. -852.69 | 111.27 (124.27) | -140.49 .. 60.51 | 2.12 | 2.73 (6.13) | dd-lower |
| 28 | C3 default + stop mw100x2.5 | 788.73 | 99.30 | -4770.01 .. -610.28 | 113.37 (124.27) | -140.23 .. 133.39 | 2.04 | 3.48 (6.13) | dd-lower |
| 20 | C1 default no stop | 800.11 | 99.50 | -4623.89 .. -623.19 | 94.37 (124.27) | -143.66 .. 51.85 | 1.72 | 2.19 (6.13) | dd-lower |
| 22 | C1 default + stop mw100x2.5 | 810.45 | 99.30 | -4604.82 .. -583.82 | 86.48 (124.27) | -153.22 .. 38.43 | 1.64 | 2.26 (6.13) | dd-lower |
| 36 | C4T default + stop mw100 | 917.36 | 100.00 | -4625.26 .. -798.35 | 68.61 (124.27) | -154.43 .. 23.51 | 1.43 | 2.44 (6.13) | dd-lower |
| 29 | C4 default no stop | 1020.22 | 97.60 | -4690.63 .. -291.29 | 59.98 (124.27) | -165.72 .. 66.49 | 1.04 | 1.59 (6.13) | dd-lower |
| 31 | C4 default + stop mw100x2.5 | 1113.80 | 97.80 | -4743.51 .. -276.64 | 47.80 (124.27) | -168.94 .. 66.91 | 0.92 | 2.20 (6.13) | dd-lower |
| 24 | C2 default + stop mw100 | 874.03 | 100.00 | -4554.64 .. -812.39 | 42.38 (124.27) | -161.73 .. -17.85 | 0.83 | 1.53 (6.13) | dd-lower |
| 23 | C2 default no stop | 1261.78 | 97.30 | -4470.52 .. -239.27 | 38.22 (124.27) | -169.66 .. 6.76 | 0.73 | 1.14 (6.13) | dd-lower |
| 25 | C2 default + stop mw100x2.5 | 1140.61 | 97.10 | -4559.62 .. -239.45 | 34.03 (124.27) | -173.51 .. 5.88 | 0.68 | 1.30 (6.13) | dd-lower |
| 33 | C2T default + stop mw100 | 1423.07 | 99.90 | -4320.42 .. -747.93 | 29.67 (124.27) | -169.89 .. -23.41 | 0.65 | 1.16 (6.13) | dd-lower |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 19 | OFF | 56.85 | 100.99 | 105.86 | 89.62 / 86.90 / 83.06 | 137.00 / -13428.06 / -338.01 | 0.00 / 0.00 | 124.27 (7750.00) |
| 20 | C1 default no stop | 92.71 | 118.07 | 10.12 | 0.06 / 0.00 / 0.00 | 4.50 / -262.50 / -59.27 | 0.00 / 0.00 | 94.37 (32773.06) |
| 23 | C2 default no stop | 101.44 | 120.12 | 5.91 | 0.26 / 0.00 / 0.00 | 11.50 / -733.32 / -79.87 | 0.00 / 0.00 | 38.22 (21820.80) |
| 26 | C3 default no stop | 77.11 | 102.09 | 14.03 | 0.06 / 0.00 / 0.00 | 0.00 / 0.00 / -46.85 | 0.00 / 0.00 | 128.78 (35879.82) |
| 29 | C4 default no stop | 113.81 | 110.03 | 8.32 | 0.26 / 0.00 / 0.00 | 7.50 / -475.25 / -79.87 | 0.00 / 0.00 | 59.98 (26987.33) |
| 32 | C2T default no stop | 93.13 | 120.25 | 14.47 | 24.84 / 0.00 / 0.00 | 11.00 / -749.00 / -81.93 | 0.00 / 0.00 | 130.37 (33562.66) |
| 35 | C4T default no stop | 76.16 | 105.65 | 18.82 | 22.70 / 0.00 / 0.00 | 6.50 / -414.76 / -80.93 | 0.00 / 0.00 | 160.46 (35979.54) |
| 27 | C3 default + stop mw100 | 78.84 | 104.43 | 13.37 | 0.00 / 0.00 / 0.00 | 0.00 / 0.00 / -45.18 | 0.00 / 0.00 | 223.84 (56242.13) |
| 37 | C4T default + stop mw100x2.5 | 78.35 | 105.95 | 18.09 | 24.41 / 0.00 / 0.00 | 6.00 / -344.54 / -65.50 | 0.00 / 0.00 | 136.04 (30890.11) |
| 34 | C2T default + stop mw100x2.5 | 85.51 | 124.54 | 15.73 | 26.59 / 0.00 / 0.00 | 10.00 / -628.00 / -73.01 | 0.00 / 0.00 | 143.24 (33749.98) |
| 21 | C1 default + stop mw100 | 96.28 | 113.37 | 9.49 | 0.00 / 0.00 / 0.00 | 4.00 / -224.30 / -59.65 | 0.00 / 0.00 | 131.78 (40358.38) |
| 30 | C4 default + stop mw100 | 99.44 | 102.62 | 8.53 | 0.00 / 0.00 / 0.00 | 0.00 / 0.00 / -45.44 | 0.00 / 0.00 | 111.27 (44853.92) |
| 28 | C3 default + stop mw100x2.5 | 82.20 | 101.91 | 13.75 | 0.00 / 0.00 / 0.00 | 0.00 / 0.00 / -48.55 | 0.00 / 0.00 | 113.37 (33245.91) |

## Host H-H

Rows a pass 19 (19 distinct identities), cells = 19 x 4 phases = 76; distinct books (the 4 phase hashes) 19; combo + stop rows 12: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 12 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 19 | OFF | 87.92 | 18.62 | 3.68 | 3.00 / 95.84 | 52.00 / 215.95 | 38.00 | 4.00 / 8.00 / 26.00 / 95.50 | 0.00 | 0.00 | - / - / - |
| 20 | C1 default no stop | 18.80 | 3.80 | 4.48 | 3.00 / 83.33 | 43.50 / 255.43 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 21 | C1 default + stop mw100 | 19.48 | 2.99 | 5.77 | 3.00 / 87.50 | 51.50 / 188.15 | 0.00 | 0.00 / 0.00 / 0.00 / 1.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 23 | C2 default no stop | 16.00 | 4.83 | 2.77 | 3.00 / 79.16 | 37.00 / 370.26 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 24 | C2 default + stop mw100 | 16.23 | 3.58 | 4.46 | 3.00 / 83.33 | 47.50 / 214.92 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 26 | C3 default no stop | 22.06 | 3.63 | 5.61 | 3.00 / 91.67 | 48.00 / 257.08 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / - |
| 27 | C3 default + stop mw100 | 22.92 | 2.74 | 7.10 | 3.00 / 100.00 | 58.00 / 161.95 | 0.00 | 0.00 / 0.00 / 0.00 / 0.00 | 0.00 | 0.00 | partly / - / partly |
| 29 | C4 default no stop | 19.03 | 4.71 | 3.26 | 3.00 / 83.33 | 38.50 / 355.24 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / - |
| 30 | C4 default + stop mw100 | 20.20 | 3.18 | 5.62 | 3.00 / 95.84 | 53.50 / 183.02 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | partly / - / partly |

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
| OFF (no stop) | - | 0.00 | 0.00 / 0.00 / 0.00 | 130.89 / 196.34 / 327.23 / 654.46 | 119.53 / 179.30 / 298.83 / 597.67 | !5x | 87.92 | 18.62 | 3.68 |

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
| 27 | C3 default + stop mw100 | 22.92 | 2.74 | 7.10 | 3.00 / 100.00 | 58.00 / 161.95 | 0.00 | 0.00 / 0.00 / 0.00 / 0.00 | 0.00 | 0.00 | partly / - / partly |
| 21 | C1 default + stop mw100 | 19.48 | 2.99 | 5.77 | 3.00 / 87.50 | 51.50 / 188.15 | 0.00 | 0.00 / 0.00 / 0.00 / 1.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 30 | C4 default + stop mw100 | 20.20 | 3.18 | 5.62 | 3.00 / 95.84 | 53.50 / 183.02 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | partly / - / partly |
| 26 | C3 default no stop | 22.06 | 3.63 | 5.61 | 3.00 / 91.67 | 48.00 / 257.08 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / - |
| 28 | C3 default + stop mw100x2.5 | 21.49 | 3.67 | 5.20 | 3.00 / 87.50 | 45.50 / 280.94 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / not |
| 36 | C4T default + stop mw100 | 19.44 | 3.46 | 5.18 | 3.00 / 91.67 | 48.50 / 243.61 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 35 | C4T default no stop | 23.68 | 4.01 | 4.87 | 3.00 / 87.50 | 43.50 / 260.79 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / - |
| 37 | C4T default + stop mw100x2.5 | 22.56 | 4.09 | 4.66 | 3.00 / 87.50 | 44.50 / 266.45 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 20 | C1 default no stop | 18.80 | 3.80 | 4.48 | 3.00 / 83.33 | 43.50 / 255.43 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 24 | C2 default + stop mw100 | 16.23 | 3.58 | 4.46 | 3.00 / 83.33 | 47.50 / 214.92 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 22 | C1 default + stop mw100x2.5 | 18.13 | 3.88 | 4.24 | 3.00 / 79.16 | 43.00 / 283.97 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / not |
| 32 | C2T default no stop | 20.12 | 4.39 | 4.09 | 3.00 / 87.50 | 38.50 / 257.97 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 34 | C2T default + stop mw100x2.5 | 19.67 | 4.15 | 4.09 | 3.00 / 87.50 | 40.50 / 256.16 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 19 | OFF | 87.92 | 18.62 | 3.68 | 3.00 / 95.84 | 52.00 / 215.95 | 38.00 | 4.00 / 8.00 / 26.00 / 95.50 | 0.00 | 0.00 | - / - / - |
| 33 | C2T default + stop mw100 | 15.72 | 4.22 | 3.46 | 3.00 / 87.50 | 43.50 / 297.06 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 29 | C4 default no stop | 19.03 | 4.71 | 3.26 | 3.00 / 83.33 | 38.50 / 355.24 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / - |
| 31 | C4 default + stop mw100x2.5 | 17.96 | 4.94 | 3.05 | 3.00 / 83.33 | 35.50 / 400.58 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / not |
| 23 | C2 default no stop | 16.00 | 4.83 | 2.77 | 3.00 / 79.16 | 37.00 / 370.26 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 25 | C2 default + stop mw100x2.5 | 14.93 | 5.02 | 2.60 | 3.00 / 75.00 | 33.50 / 347.93 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / not |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| dd-lower | 16 | 0 | 0 |
| not | 0 | 0 | 4 |
| partly | 2 | 0 | 8 |

### Power of B1 and the drawdown axis, vs OFF (18 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 5.78 (4.86 - 6.72) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 9.16 (6.55 - 12.27); books called better 0 of 18, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 18 / 0 / 0 of 18 books.
- OFF's max-drawdown episode: 1 days (the longest of the 4 phases: [1, 1, 1, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 19 | OFF | 2354.53 | - | - | 87.92 | - | 3.68 | 4.54 | - |
| 27 | C3 default + stop mw100 | 326.24 | 100.00 | -2169.37 .. -611.62 | 165.45 (87.92) | -27.63 .. 224.99 | 7.10 | 10.58 (4.54) | partly |
| 21 | C1 default + stop mw100 | 349.47 | 100.00 | -2090.55 .. -580.78 | 131.24 (87.92) | -40.88 .. 127.72 | 5.77 | 7.90 (4.54) | dd-lower |
| 30 | C4 default + stop mw100 | 336.20 | 100.00 | -2155.44 .. -572.67 | 141.49 (87.92) | -39.77 .. 169.55 | 5.62 | 9.08 (4.54) | partly |
| 26 | C3 default no stop | 410.39 | 100.00 | -2141.96 .. -531.93 | 126.58 (87.92) | -50.09 .. 177.95 | 5.61 | 6.27 (4.54) | dd-lower |
| 28 | C3 default + stop mw100x2.5 | 423.28 | 99.90 | -2140.64 .. -509.06 | 119.56 (87.92) | -55.45 .. 173.13 | 5.20 | 5.82 (4.54) | dd-lower |
| 36 | C4T default + stop mw100 | 370.62 | 100.00 | -2123.85 .. -531.18 | 123.52 (87.92) | -48.40 .. 105.59 | 5.18 | 7.19 (4.54) | dd-lower |
| 35 | C4T default no stop | 485.55 | 100.00 | -2055.34 .. -462.95 | 114.82 (87.92) | -56.83 .. 120.61 | 4.87 | 6.05 (4.54) | dd-lower |
| 37 | C4T default + stop mw100x2.5 | 480.65 | 100.00 | -2046.54 .. -465.06 | 110.52 (87.92) | -54.16 .. 118.13 | 4.66 | 6.04 (4.54) | dd-lower |
| 20 | C1 default no stop | 423.22 | 100.00 | -2052.49 .. -510.93 | 104.57 (87.92) | -57.69 .. 90.08 | 4.48 | 5.23 (4.54) | dd-lower |
| 24 | C2 default + stop mw100 | 378.16 | 100.00 | -2037.78 .. -563.71 | 101.03 (87.92) | -53.46 .. 63.98 | 4.46 | 6.11 (4.54) | dd-lower |
| 22 | C1 default + stop mw100x2.5 | 426.96 | 99.90 | -2052.91 .. -491.62 | 99.98 (87.92) | -62.97 .. 85.54 | 4.24 | 4.81 (4.54) | dd-lower |
| 32 | C2T default no stop | 495.68 | 100.00 | -1969.96 .. -460.14 | 95.57 (87.92) | -62.47 .. 53.60 | 4.09 | 5.27 (4.54) | dd-lower |
| 34 | C2T default + stop mw100x2.5 | 481.19 | 100.00 | -1973.84 .. -453.16 | 96.23 (87.92) | -61.58 .. 59.40 | 4.09 | 5.12 (4.54) | dd-lower |
| 33 | C2T default + stop mw100 | 457.69 | 100.00 | -1982.22 .. -513.11 | 80.89 (87.92) | -68.42 .. 29.69 | 3.46 | 4.62 (4.54) | dd-lower |
| 29 | C4 default no stop | 533.94 | 99.50 | -2101.94 .. -397.33 | 83.91 (87.92) | -76.86 .. 116.32 | 3.26 | 3.90 (4.54) | dd-lower |
| 31 | C4 default + stop mw100x2.5 | 574.95 | 99.30 | -2114.32 .. -382.56 | 73.53 (87.92) | -79.25 .. 124.51 | 3.05 | 3.72 (4.54) | dd-lower |
| 23 | C2 default no stop | 527.01 | 99.50 | -2008.74 .. -390.71 | 71.48 (87.92) | -82.87 .. 56.09 | 2.77 | 3.24 (4.54) | dd-lower |
| 25 | C2 default + stop mw100x2.5 | 565.43 | 99.30 | -2032.63 .. -380.26 | 62.16 (87.92) | -86.63 .. 59.54 | 2.60 | 3.19 (4.54) | dd-lower |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 19 | OFF | 61.62 | 100.67 | 73.07 | 91.73 / 89.14 / 84.65 | 53.00 / -4765.45 / -295.70 | 0.00 / 0.00 | 87.92 (5000.00) |
| 20 | C1 default no stop | 58.46 | 103.74 | 15.38 | 0.11 / 0.00 / 0.00 | 4.00 / -230.57 / -58.36 | 0.00 / 0.00 | 104.57 (23644.56) |
| 23 | C2 default no stop | 61.95 | 101.44 | 13.18 | 0.33 / 0.00 / 0.00 | 6.50 / -402.46 / -69.46 | 0.00 / 0.00 | 71.48 (18987.74) |
| 26 | C3 default no stop | 53.16 | 101.59 | 18.47 | 0.11 / 0.00 / 0.00 | 0.00 / 0.00 / -42.39 | 0.00 / 0.00 | 126.58 (24383.17) |
| 29 | C4 default no stop | 56.16 | 101.41 | 15.92 | 0.33 / 0.00 / 0.00 | 3.50 / -207.28 / -64.93 | 0.00 / 0.00 | 83.91 (18741.30) |
| 32 | C2T default no stop | 63.61 | 112.19 | 16.44 | 28.39 / 0.00 / 0.00 | 6.00 / -418.14 / -71.45 | 0.00 / 0.00 | 95.57 (20187.89) |
| 35 | C4T default no stop | 54.39 | 102.36 | 20.00 | 26.11 / 0.00 / 0.00 | 2.50 / -148.39 / -63.91 | 0.00 / 0.00 | 114.82 (20608.85) |
| 27 | C3 default + stop mw100 | 62.62 | 101.57 | 18.32 | 0.00 / 0.00 / 0.00 | 0.00 / 0.00 / -40.01 | 0.00 / 0.00 | 165.45 (30673.38) |
| 21 | C1 default + stop mw100 | 69.60 | 103.63 | 15.06 | 0.00 / 0.00 / 0.00 | 3.50 / -195.20 / -59.12 | 0.00 / 0.00 | 131.24 (28634.02) |
| 30 | C4 default + stop mw100 | 59.34 | 100.66 | 16.90 | 0.00 / 0.00 / 0.00 | 0.00 / 0.00 / -40.74 | 0.00 / 0.00 | 141.49 (29763.78) |
| 28 | C3 default + stop mw100x2.5 | 54.27 | 101.19 | 18.13 | 0.00 / 0.00 / 0.00 | 0.00 / 0.00 / -44.12 | 0.00 / 0.00 | 119.56 (23640.65) |
| 36 | C4T default + stop mw100 | 50.57 | 102.23 | 17.13 | 0.03 / 0.00 / 0.00 | 0.00 / 0.00 / -44.27 | 0.00 / 0.00 | 123.52 (26999.98) |
| 37 | C4T default + stop mw100x2.5 | 54.97 | 103.30 | 18.74 | 27.88 / 0.00 / 0.00 | 2.50 / -140.71 / -60.10 | 0.00 / 0.00 | 110.52 (20818.95) |
| 24 | C2 default + stop mw100 | 67.69 | 104.18 | 12.66 | 0.00 / 0.00 / 0.00 | 4.00 / -254.42 / -63.33 | 0.00 / 0.00 | 101.03 (26461.63) |

