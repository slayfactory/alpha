# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 19 (19 distinct identities), cells = 19 x 4 phases = 76; distinct books (the 4 phase hashes) 19; combo + stop rows 12: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 12 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | OFF | 124.42 | 39.51 | 2.37 | 3.00 / 83.33 | 47.50 / 165.49 | 67.50 | 6.00 / 13.00 / 48.50 / 172.50 | 0.00 | 0.00 | - / - / - |
| 1 | C1 default no stop | 24.60 | 6.31 | 3.30 | 3.00 / 83.33 | 39.00 / 336.39 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / - |
| 2 | C1 default + stop mw100 | 27.72 | 4.44 | 5.70 | 3.00 / 91.67 | 51.00 / 202.11 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | partly / - / partly |
| 4 | C2 default no stop | 12.88 | 9.69 | 1.12 | 2.50 / 70.84 | 22.50 / 730.27 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / - |
| 5 | C2 default + stop mw100 | 17.99 | 6.80 | 2.36 | 3.00 / 87.50 | 35.00 / 354.64 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 7 | C3 default no stop | 27.58 | 5.95 | 3.73 | 3.00 / 83.33 | 43.50 / 316.46 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 8 | C3 default + stop mw100 | 30.81 | 3.57 | 6.94 | 3.00 / 95.84 | 56.00 / 188.09 | 0.00 | 0.00 / 0.00 / 0.00 / 1.00 | 0.00 | 0.00 | partly / - / partly |
| 10 | C4 default no stop | 15.73 | 8.64 | 1.55 | 2.00 / 75.00 | 21.50 / 572.25 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 11 | C4 default + stop mw100 | 22.39 | 4.86 | 3.98 | 3.00 / 91.67 | 46.00 / 262.26 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |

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
| OFF (no stop) | - | 0.00 | 0.00 / 0.00 / 0.00 | 145.27 / 217.90 / 363.16 / 726.33 | 126.31 / 189.47 / 315.79 / 631.57 | !5x | 124.42 | 39.51 | 2.37 |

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
| 8 | C3 default + stop mw100 | 30.81 | 3.57 | 6.94 | 3.00 / 95.84 | 56.00 / 188.09 | 0.00 | 0.00 / 0.00 / 0.00 / 1.00 | 0.00 | 0.00 | partly / - / partly |
| 2 | C1 default + stop mw100 | 27.72 | 4.44 | 5.70 | 3.00 / 91.67 | 51.00 / 202.11 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | partly / - / partly |
| 18 | C4T default + stop mw100x2.5 | 32.41 | 6.32 | 4.38 | 3.00 / 79.16 | 35.50 / 434.31 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 15 | C2T default + stop mw100x2.5 | 31.57 | 6.71 | 4.13 | 3.00 / 79.16 | 36.50 / 344.89 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / supports |
| 11 | C4 default + stop mw100 | 22.39 | 4.86 | 3.98 | 3.00 / 91.67 | 46.00 / 262.26 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 7 | C3 default no stop | 27.58 | 5.95 | 3.73 | 3.00 / 83.33 | 43.50 / 316.46 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 9 | C3 default + stop mw100x2.5 | 27.30 | 5.86 | 3.67 | 3.00 / 83.33 | 42.00 / 340.74 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 0.00 | dd-lower / - / not |
| 16 | C4T default no stop | 29.43 | 7.10 | 3.40 | 3.00 / 83.33 | 30.50 / 434.57 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 1 | C1 default no stop | 24.60 | 6.31 | 3.30 | 3.00 / 83.33 | 39.00 / 336.39 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / - |
| 3 | C1 default + stop mw100x2.5 | 24.07 | 6.46 | 3.25 | 3.00 / 83.33 | 37.50 / 363.13 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / not |
| 13 | C2T default no stop | 26.62 | 7.04 | 3.18 | 3.00 / 70.84 | 28.50 / 520.68 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / - |
| 17 | C4T default + stop mw100 | 19.68 | 6.39 | 3.02 | 3.00 / 75.00 | 29.50 / 542.13 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / not |
| 12 | C4 default + stop mw100x2.5 | 23.15 | 7.00 | 2.62 | 3.00 / 75.00 | 32.00 / 412.07 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 0 | OFF | 124.42 | 39.51 | 2.37 | 3.00 / 83.33 | 47.50 / 165.49 | 67.50 | 6.00 / 13.00 / 48.50 / 172.50 | 0.00 | 0.00 | - / - / - |
| 5 | C2 default + stop mw100 | 17.99 | 6.80 | 2.36 | 3.00 / 87.50 | 35.00 / 354.64 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 6 | C2 default + stop mw100x2.5 | 19.91 | 7.63 | 2.24 | 3.00 / 75.00 | 29.50 / 449.69 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 14 | C2T default + stop mw100 | 16.70 | 9.84 | 1.62 | 2.00 / 79.16 | 23.50 / 843.88 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / not |
| 10 | C4 default no stop | 15.73 | 8.64 | 1.55 | 2.00 / 75.00 | 21.50 / 572.25 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 4 | C2 default no stop | 12.88 | 9.69 | 1.12 | 2.50 / 70.84 | 22.50 / 730.27 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| dd-lower | 16 | 0 | 0 |
| not | 0 | 0 | 4 |
| partly | 2 | 0 | 7 |
| supports | 0 | 0 | 1 |

### Power of B1 and the drawdown axis, vs OFF (18 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 7.02 (5.68 - 7.38) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 9.50 (7.11 - 11.77); books called better 0 of 18, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 18 / 0 / 0 of 18 books.
- OFF's max-drawdown episode: 1 days (the longest of the 4 phases: [1, 1, 1, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 0 | OFF | 5244.34 | - | - | 124.42 | - | 2.37 | 6.13 | - |
| 8 | C3 default + stop mw100 | 444.01 | 100.00 | -5093.41 .. -1022.56 | 363.95 (124.42) | -46.05 .. 466.25 | 6.94 | 9.96 (6.13) | partly |
| 2 | C1 default + stop mw100 | 486.07 | 100.00 | -4963.51 .. -1002.99 | 299.12 (124.42) | -56.55 .. 276.56 | 5.70 | 6.26 (6.13) | partly |
| 18 | C4T default + stop mw100x2.5 | 754.39 | 100.00 | -4786.49 .. -723.32 | 225.31 (124.42) | -98.14 .. 270.07 | 4.38 | 5.58 (6.13) | dd-lower |
| 15 | C2T default + stop mw100x2.5 | 747.16 | 100.00 | -4669.38 .. -741.48 | 221.56 (124.42) | -89.80 .. 190.93 | 4.13 | 4.95 (6.13) | dd-lower |
| 11 | C4 default + stop mw100 | 563.08 | 100.00 | -4973.87 .. -920.36 | 208.50 (124.42) | -98.60 .. 198.94 | 3.98 | 4.49 (6.13) | dd-lower |
| 7 | C3 default no stop | 739.15 | 99.70 | -4876.11 .. -757.97 | 195.68 (124.42) | -114.41 .. 282.26 | 3.73 | 5.24 (6.13) | dd-lower |
| 9 | C3 default + stop mw100x2.5 | 713.32 | 99.70 | -4862.49 .. -748.90 | 200.73 (124.42) | -110.04 .. 262.09 | 3.67 | 5.30 (6.13) | dd-lower |
| 16 | C4T default no stop | 821.32 | 100.00 | -4760.49 .. -668.39 | 187.90 (124.42) | -109.79 .. 225.17 | 3.40 | 5.73 (6.13) | dd-lower |
| 1 | C1 default no stop | 751.80 | 99.70 | -4753.68 .. -724.71 | 171.59 (124.42) | -125.73 .. 166.64 | 3.30 | 4.28 (6.13) | dd-lower |
| 3 | C1 default + stop mw100x2.5 | 735.59 | 99.70 | -4722.09 .. -729.50 | 171.57 (124.42) | -122.80 .. 155.51 | 3.25 | 3.99 (6.13) | dd-lower |
| 13 | C2T default no stop | 833.67 | 100.00 | -4551.14 .. -668.42 | 167.44 (124.42) | -111.73 .. 148.29 | 3.18 | 4.71 (6.13) | dd-lower |
| 17 | C4T default + stop mw100 | 675.39 | 100.00 | -4763.43 .. -855.05 | 152.82 (124.42) | -121.38 .. 105.58 | 3.02 | 3.69 (6.13) | dd-lower |
| 12 | C4 default + stop mw100x2.5 | 806.45 | 99.20 | -4794.24 .. -584.02 | 150.54 (124.42) | -137.20 .. 193.34 | 2.62 | 4.16 (6.13) | dd-lower |
| 5 | C2 default + stop mw100 | 709.65 | 100.00 | -4783.08 .. -900.95 | 132.96 (124.42) | -117.76 .. 74.04 | 2.36 | 3.24 (6.13) | dd-lower |
| 6 | C2 default + stop mw100x2.5 | 889.80 | 98.70 | -4631.38 .. -527.50 | 117.35 (124.42) | -144.18 .. 100.05 | 2.24 | 3.42 (6.13) | dd-lower |
| 14 | C2T default + stop mw100 | 1035.63 | 100.00 | -4545.49 .. -826.59 | 84.59 (124.42) | -138.82 .. 25.48 | 1.62 | 2.61 (6.13) | dd-lower |
| 10 | C4 default no stop | 972.83 | 98.40 | -4666.36 .. -427.20 | 84.81 (124.42) | -153.70 .. 128.61 | 1.55 | 2.99 (6.13) | dd-lower |
| 4 | C2 default no stop | 1042.66 | 98.20 | -4460.11 .. -352.29 | 64.81 (124.42) | -159.38 .. 51.59 | 1.12 | 2.17 (6.13) | dd-lower |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 0 | OFF | 56.81 | 100.99 | 106.00 | 89.62 / 86.90 / 83.06 | 137.00 / -13428.06 / -338.01 | 0.00 / 0.00 | 124.42 (7750.00) |
| 1 | C1 default no stop | 64.24 | 107.07 | 20.03 | 0.00 / 0.00 / 0.00 | 4.50 / -249.76 / -56.88 | 0.00 / 0.00 | 171.59 (34878.56) |
| 4 | C2 default no stop | 111.37 | 119.08 | 9.11 | 0.26 / 0.00 / 0.00 | 8.00 / -513.93 / -75.79 | 0.00 / 0.00 | 64.81 (26406.17) |
| 7 | C3 default no stop | 59.21 | 102.22 | 23.33 | 0.00 / 0.00 / 0.00 | 0.00 / 0.00 / -47.92 | 0.00 / 0.00 | 195.68 (35475.24) |
| 10 | C4 default no stop | 86.05 | 103.16 | 11.91 | 0.26 / 0.00 / 0.00 | 5.00 / -333.68 / -75.79 | 0.00 / 0.00 | 84.81 (28301.89) |
| 13 | C2T default no stop | 82.27 | 115.81 | 20.07 | 24.25 / 0.00 / 0.00 | 11.00 / -695.05 / -76.43 | 0.00 / 0.00 | 167.44 (34598.46) |
| 16 | C4T default no stop | 67.42 | 107.25 | 24.56 | 22.14 / 0.00 / 0.00 | 6.50 / -378.97 / -76.43 | 0.00 / 0.00 | 187.90 (35119.13) |
| 8 | C3 default + stop mw100 | 57.90 | 104.57 | 23.98 | 0.00 / 0.00 / 0.00 | 0.00 / 0.00 / -46.94 | 0.00 / 0.00 | 363.95 (59055.89) |
| 2 | C1 default + stop mw100 | 62.45 | 111.31 | 20.51 | 0.00 / 0.00 / 0.00 | 4.00 / -218.74 / -58.05 | 0.00 / 0.00 | 299.12 (53946.35) |
| 18 | C4T default + stop mw100x2.5 | 62.19 | 110.00 | 26.48 | 23.75 / 0.00 / 0.00 | 3.50 / -190.05 / -55.77 | 0.00 / 0.00 | 225.31 (38234.69) |
| 15 | C2T default + stop mw100x2.5 | 67.67 | 114.80 | 24.24 | 25.84 / 0.00 / 0.00 | 9.00 / -528.82 / -68.42 | 0.00 / 0.00 | 221.56 (38604.42) |
| 11 | C4 default + stop mw100 | 67.48 | 101.56 | 16.86 | 0.00 / 0.00 / 0.00 | 0.00 / 0.00 / -45.69 | 0.00 / 0.00 | 208.50 (46568.75) |
| 9 | C3 default + stop mw100x2.5 | 58.55 | 103.02 | 23.41 | 0.00 / 0.00 / 0.00 | 0.00 / 0.00 / -47.22 | 0.00 / 0.00 | 200.73 (36760.08) |
| 3 | C1 default + stop mw100x2.5 | 64.41 | 104.08 | 19.84 | 0.00 / 0.00 / 0.00 | 3.00 / -169.94 / -58.21 | 0.00 / 0.00 | 171.57 (35647.41) |

## Host H-H

Rows a pass 19 (19 distinct identities), cells = 19 x 4 phases = 76; distinct books (the 4 phase hashes) 19; combo + stop rows 12: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 12 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | OFF | 88.01 | 18.62 | 3.69 | 3.00 / 95.84 | 52.00 / 215.95 | 38.00 | 4.00 / 8.00 / 26.00 / 95.50 | 0.00 | 0.00 | - / - / - |
| 1 | C1 default no stop | 22.43 | 3.49 | 5.52 | 3.00 / 83.33 | 50.00 / 239.51 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 2 | C1 default + stop mw100 | 23.29 | 2.88 | 6.93 | 3.00 / 87.50 | 54.50 / 172.11 | 0.00 | 0.00 / 0.00 / 0.00 / 1.00 | 0.00 | 0.00 | partly / - / partly |
| 4 | C2 default no stop | 16.83 | 4.88 | 2.85 | 3.00 / 83.33 | 38.00 / 385.20 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 5 | C2 default + stop mw100 | 19.86 | 3.36 | 5.52 | 3.00 / 87.50 | 50.00 / 178.58 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 7 | C3 default no stop | 25.46 | 3.37 | 6.02 | 3.00 / 91.67 | 53.50 / 225.71 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / - |
| 8 | C3 default + stop mw100 | 26.54 | 2.70 | 8.17 | 3.00 / 100.00 | 60.00 / 149.22 | 0.00 | 0.00 / 0.00 / 0.00 / 0.00 | 0.00 | 0.00 | partly / - / partly |
| 10 | C4 default no stop | 20.22 | 4.78 | 3.57 | 3.00 / 87.50 | 41.50 / 366.67 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / - |
| 11 | C4 default + stop mw100 | 23.51 | 3.08 | 6.70 | 3.00 / 95.84 | 57.50 / 157.04 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | partly / - / partly |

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
| OFF (no stop) | - | 0.00 | 0.00 / 0.00 / 0.00 | 130.89 / 196.34 / 327.23 / 654.46 | 119.53 / 179.30 / 298.83 / 597.67 | !5x | 88.01 | 18.62 | 3.69 |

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
| 8 | C3 default + stop mw100 | 26.54 | 2.70 | 8.17 | 3.00 / 100.00 | 60.00 / 149.22 | 0.00 | 0.00 / 0.00 / 0.00 / 0.00 | 0.00 | 0.00 | partly / - / partly |
| 2 | C1 default + stop mw100 | 23.29 | 2.88 | 6.93 | 3.00 / 87.50 | 54.50 / 172.11 | 0.00 | 0.00 / 0.00 / 0.00 / 1.00 | 0.00 | 0.00 | partly / - / partly |
| 11 | C4 default + stop mw100 | 23.51 | 3.08 | 6.70 | 3.00 / 95.84 | 57.50 / 157.04 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | partly / - / partly |
| 9 | C3 default + stop mw100x2.5 | 25.07 | 3.55 | 6.19 | 3.00 / 87.50 | 53.00 / 224.47 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / not |
| 7 | C3 default no stop | 25.46 | 3.37 | 6.02 | 3.00 / 91.67 | 53.50 / 225.71 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / - |
| 17 | C4T default + stop mw100 | 21.93 | 3.44 | 5.66 | 3.00 / 95.84 | 51.50 / 236.42 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 5 | C2 default + stop mw100 | 19.86 | 3.36 | 5.52 | 3.00 / 87.50 | 50.00 / 178.58 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 1 | C1 default no stop | 22.43 | 3.49 | 5.52 | 3.00 / 83.33 | 50.00 / 239.51 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 16 | C4T default no stop | 25.48 | 3.95 | 5.33 | 3.00 / 91.67 | 45.00 / 249.86 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / - |
| 18 | C4T default + stop mw100x2.5 | 25.94 | 4.07 | 5.26 | 3.00 / 91.67 | 48.00 / 231.67 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 3 | C1 default + stop mw100x2.5 | 21.91 | 3.74 | 5.23 | 3.00 / 83.33 | 50.00 / 235.39 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 15 | C2T default + stop mw100x2.5 | 23.09 | 4.12 | 4.71 | 3.00 / 83.34 | 46.00 / 237.88 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / supports |
| 14 | C2T default + stop mw100 | 18.98 | 3.75 | 4.55 | 3.00 / 87.50 | 46.00 / 246.36 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 13 | C2T default no stop | 20.81 | 4.18 | 4.48 | 3.00 / 87.50 | 42.50 / 256.15 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 12 | C4 default + stop mw100x2.5 | 22.62 | 4.40 | 4.23 | 3.00 / 83.33 | 45.00 / 306.38 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 0 | OFF | 88.01 | 18.62 | 3.69 | 3.00 / 95.84 | 52.00 / 215.95 | 38.00 | 4.00 / 8.00 / 26.00 / 95.50 | 0.00 | 0.00 | - / - / - |
| 6 | C2 default + stop mw100x2.5 | 19.22 | 4.48 | 3.65 | 3.00 / 75.00 | 43.00 / 321.54 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 10 | C4 default no stop | 20.22 | 4.78 | 3.57 | 3.00 / 87.50 | 41.50 / 366.67 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / - |
| 4 | C2 default no stop | 16.83 | 4.88 | 2.85 | 3.00 / 83.33 | 38.00 / 385.20 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| dd-lower | 15 | 0 | 0 |
| not | 0 | 0 | 1 |
| partly | 3 | 0 | 10 |
| supports | 0 | 0 | 1 |

### Power of B1 and the drawdown axis, vs OFF (18 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 5.75 (5.11 - 6.64) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 10.11 (7.27 - 12.97); books called better 0 of 18, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 18 / 0 / 0 of 18 books.
- OFF's max-drawdown episode: 1 days (the longest of the 4 phases: [1, 1, 1, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 0 | OFF | 2354.46 | - | - | 88.01 | - | 3.69 | 4.54 | - |
| 8 | C3 default + stop mw100 | 325.82 | 100.00 | -2197.87 .. -627.57 | 191.81 (88.01) | -11.22 .. 287.95 | 8.17 | 13.74 (4.54) | partly |
| 2 | C1 default + stop mw100 | 345.29 | 100.00 | -2113.00 .. -596.17 | 158.81 (88.01) | -25.29 .. 181.85 | 6.93 | 10.99 (4.54) | partly |
| 11 | C4 default + stop mw100 | 327.13 | 100.00 | -2160.36 .. -598.51 | 169.22 (88.01) | -26.24 .. 219.83 | 6.70 | 10.72 (4.54) | partly |
| 9 | C3 default + stop mw100x2.5 | 420.85 | 100.00 | -2143.58 .. -525.40 | 140.25 (88.01) | -43.64 .. 213.22 | 6.19 | 7.25 (4.54) | dd-lower |
| 7 | C3 default no stop | 404.42 | 100.00 | -2147.68 .. -528.90 | 148.25 (88.01) | -42.40 .. 213.33 | 6.02 | 6.57 (4.54) | dd-lower |
| 17 | C4T default + stop mw100 | 371.04 | 100.00 | -2141.12 .. -549.18 | 139.13 (88.01) | -39.26 .. 148.05 | 5.66 | 8.84 (4.54) | dd-lower |
| 5 | C2 default + stop mw100 | 368.39 | 100.00 | -2069.38 .. -579.75 | 126.92 (88.01) | -38.56 .. 115.64 | 5.52 | 7.82 (4.54) | dd-lower |
| 1 | C1 default no stop | 392.07 | 100.00 | -2074.62 .. -529.10 | 134.71 (88.01) | -49.64 .. 129.14 | 5.52 | 6.79 (4.54) | dd-lower |
| 16 | C4T default no stop | 475.94 | 100.00 | -2045.57 .. -455.15 | 126.07 (88.01) | -52.41 .. 135.32 | 5.33 | 6.42 (4.54) | dd-lower |
| 18 | C4T default + stop mw100x2.5 | 493.12 | 100.00 | -2062.05 .. -472.96 | 123.85 (88.01) | -45.99 .. 153.06 | 5.26 | 7.19 (4.54) | dd-lower |
| 3 | C1 default + stop mw100x2.5 | 413.39 | 100.00 | -2064.79 .. -524.05 | 124.80 (88.01) | -53.03 .. 120.98 | 5.23 | 5.77 (4.54) | dd-lower |
| 15 | C2T default + stop mw100x2.5 | 489.94 | 100.00 | -1989.60 .. -470.03 | 110.98 (88.01) | -52.63 .. 83.17 | 4.71 | 6.39 (4.54) | dd-lower |
| 14 | C2T default + stop mw100 | 427.56 | 100.00 | -2013.65 .. -531.74 | 104.51 (88.01) | -56.23 .. 57.09 | 4.55 | 5.32 (4.54) | dd-lower |
| 13 | C2T default no stop | 474.50 | 100.00 | -1970.68 .. -451.18 | 103.25 (88.01) | -56.87 .. 66.02 | 4.48 | 5.50 (4.54) | dd-lower |
| 12 | C4 default + stop mw100x2.5 | 512.66 | 99.90 | -2119.32 .. -445.54 | 103.88 (88.01) | -62.39 .. 167.16 | 4.23 | 5.99 (4.54) | dd-lower |
| 6 | C2 default + stop mw100x2.5 | 507.55 | 99.80 | -2052.45 .. -427.29 | 89.17 (88.01) | -69.11 .. 87.38 | 3.65 | 5.43 (4.54) | dd-lower |
| 10 | C4 default no stop | 553.08 | 99.40 | -2107.02 .. -408.97 | 86.09 (88.01) | -71.40 .. 149.23 | 3.57 | 5.25 (4.54) | dd-lower |
| 4 | C2 default no stop | 549.55 | 99.40 | -1988.07 .. -401.89 | 72.11 (88.01) | -79.77 .. 69.11 | 2.85 | 4.57 (4.54) | dd-lower |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 0 | OFF | 61.59 | 100.67 | 73.16 | 91.73 / 89.14 / 84.65 | 53.00 / -4765.45 / -295.70 | 0.00 / 0.00 | 88.01 (5000.00) |
| 1 | C1 default no stop | 54.59 | 101.69 | 18.88 | 0.00 / 0.00 / 0.00 | 3.50 / -186.70 / -56.04 | 0.00 / 0.00 | 134.71 (25522.11) |
| 4 | C2 default no stop | 62.78 | 101.63 | 13.63 | 0.33 / 0.00 / 0.00 | 5.00 / -306.57 / -66.57 | 0.00 / 0.00 | 72.11 (18208.45) |
| 7 | C3 default no stop | 51.40 | 101.62 | 21.65 | 0.00 / 0.00 / 0.00 | 0.00 / 0.00 / -43.48 | 0.00 / 0.00 | 148.25 (24742.73) |
| 10 | C4 default no stop | 56.87 | 101.59 | 16.52 | 0.33 / 0.00 / 0.00 | 2.00 / -126.32 / -59.89 | 0.00 / 0.00 | 86.09 (18092.40) |
| 13 | C2T default no stop | 63.27 | 105.15 | 17.02 | 27.84 / 0.00 / 0.00 | 5.50 / -361.30 / -69.50 | 0.00 / 0.00 | 103.25 (21088.64) |
| 16 | C4T default no stop | 52.76 | 102.59 | 21.66 | 25.56 / 0.00 / 0.00 | 2.50 / -144.79 / -60.86 | 0.00 / 0.00 | 126.07 (21024.61) |
| 8 | C3 default + stop mw100 | 56.80 | 100.28 | 21.78 | 0.00 / 0.00 / 0.00 | 0.00 / 0.00 / -40.29 | 0.00 / 0.00 | 191.81 (28905.04) |
| 2 | C1 default + stop mw100 | 61.64 | 102.69 | 18.67 | 0.00 / 0.00 / 0.00 | 3.50 / -190.12 / -57.52 | 0.00 / 0.00 | 158.81 (27275.16) |
| 11 | C4 default + stop mw100 | 56.88 | 100.03 | 19.28 | 0.00 / 0.00 / 0.00 | 0.00 / 0.00 / -40.31 | 0.00 / 0.00 | 169.22 (30588.62) |
| 9 | C3 default + stop mw100x2.5 | 50.84 | 101.34 | 21.46 | 0.00 / 0.00 / 0.00 | 0.00 / 0.00 / -42.77 | 0.00 / 0.00 | 140.25 (23777.06) |
| 17 | C4T default + stop mw100 | 49.31 | 101.29 | 19.44 | 0.00 / 0.00 / 0.00 | 1.50 / -83.15 / -49.63 | 0.00 / 0.00 | 139.13 (26968.67) |
| 5 | C2 default + stop mw100 | 62.97 | 101.47 | 15.88 | 0.00 / 0.00 / 0.00 | 3.50 / -209.67 / -62.69 | 0.00 / 0.00 | 126.92 (27162.30) |
| 18 | C4T default + stop mw100x2.5 | 51.09 | 103.16 | 22.17 | 27.08 / 0.00 / 0.00 | 0.50 / -25.19 / -49.29 | 0.00 / 0.00 | 123.85 (20292.13) |

