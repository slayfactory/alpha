# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 19 (19 distinct identities), cells = 19 x 4 phases = 76; distinct books (the 4 phase hashes) 19; combo + stop rows 12: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 12 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 38 | OFF | 124.27 | 39.52 | 2.37 | 3.00 / 83.33 | 47.50 / 165.50 | 67.50 | 6.00 / 13.00 / 48.50 / 172.50 | 0.00 | 0.00 | - / - / - |
| 39 | C1 default no stop | 10.73 | 8.78 | 1.16 | 2.50 / 66.67 | 26.50 / 427.79 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / - |
| 40 | C1 default + stop mw100 | 9.12 | 7.41 | 1.18 | 3.00 / 70.84 | 23.50 / 568.29 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / not |
| 42 | C2 default no stop | 16.33 | 9.53 | 1.52 | 2.50 / 66.67 | 26.00 / 648.06 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / - |
| 44 | C2 default + stop mw100x2.5 | 12.90 | 9.94 | 1.26 | 2.00 / 58.33 | 22.50 / 741.63 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / not |
| 45 | C3 default no stop | 14.26 | 7.13 | 1.74 | 2.50 / 75.00 | 28.50 / 427.79 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 46 | C3 default + stop mw100 | 13.57 | 5.04 | 2.45 | 3.00 / 75.00 | 36.00 / 342.61 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 48 | C4 default no stop | 18.21 | 8.26 | 1.79 | 2.50 / 70.84 | 24.50 / 625.93 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 49 | C4 default + stop mw100 | 16.37 | 5.73 | 2.69 | 3.00 / 83.33 | 34.50 / 446.39 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |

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
| 54 | C4T default no stop | 30.57 | 6.36 | 3.82 | 3.00 / 83.33 | 29.50 / 397.94 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 56 | C4T default + stop mw100x2.5 | 30.30 | 7.61 | 3.75 | 3.00 / 75.00 | 34.50 / 449.15 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 0.00 | dd-lower / - / not |
| 53 | C2T default + stop mw100x2.5 | 29.49 | 7.31 | 3.71 | 3.00 / 79.16 | 31.50 / 432.43 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 51 | C2T default no stop | 27.43 | 7.12 | 3.33 | 3.00 / 79.16 | 31.50 / 386.75 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / - |
| 55 | C4T default + stop mw100 | 20.31 | 6.31 | 3.06 | 3.00 / 87.50 | 33.50 / 310.87 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 49 | C4 default + stop mw100 | 16.37 | 5.73 | 2.69 | 3.00 / 83.33 | 34.50 / 446.39 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 46 | C3 default + stop mw100 | 13.57 | 5.04 | 2.45 | 3.00 / 75.00 | 36.00 / 342.61 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 38 | OFF | 124.27 | 39.52 | 2.37 | 3.00 / 83.33 | 47.50 / 165.50 | 67.50 | 6.00 / 13.00 / 48.50 / 172.50 | 0.00 | 0.00 | - / - / - |
| 48 | C4 default no stop | 18.21 | 8.26 | 1.79 | 2.50 / 70.84 | 24.50 / 625.93 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 45 | C3 default no stop | 14.26 | 7.13 | 1.74 | 2.50 / 75.00 | 28.50 / 427.79 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 47 | C3 default + stop mw100x2.5 | 14.91 | 7.95 | 1.55 | 2.00 / 70.84 | 27.00 / 507.09 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 0.00 | dd-lower / - / not |
| 42 | C2 default no stop | 16.33 | 9.53 | 1.52 | 2.50 / 66.67 | 26.00 / 648.06 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / - |
| 50 | C4 default + stop mw100x2.5 | 14.98 | 8.72 | 1.50 | 2.00 / 66.67 | 22.00 / 640.21 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 0.00 | dd-lower / - / not |
| 52 | C2T default + stop mw100 | 16.00 | 10.75 | 1.42 | 2.50 / 83.33 | 27.00 / 668.62 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / not |
| 44 | C2 default + stop mw100x2.5 | 12.90 | 9.94 | 1.26 | 2.00 / 58.33 | 22.50 / 741.63 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / not |
| 43 | C2 default + stop mw100 | 10.93 | 8.38 | 1.24 | 3.00 / 75.00 | 26.50 / 628.07 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 40 | C1 default + stop mw100 | 9.12 | 7.41 | 1.18 | 3.00 / 70.84 | 23.50 / 568.29 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / not |
| 41 | C1 default + stop mw100x2.5 | 11.04 | 8.36 | 1.17 | 2.50 / 62.50 | 25.00 / 507.09 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / not |
| 39 | C1 default no stop | 10.73 | 8.78 | 1.16 | 2.50 / 66.67 | 26.50 / 427.79 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| dd-lower | 18 | 0 | 0 |
| not | 0 | 0 | 7 |
| partly | 0 | 0 | 5 |

### Power of B1 and the drawdown axis, vs OFF (18 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 6.71 (5.35 - 7.28) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 8.58 (6.68 - 10.42); books called better 0 of 18, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 18 / 0 / 0 of 18 books.
- OFF's max-drawdown episode: 1 days (the longest of the 4 phases: [1, 1, 1, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 38 | OFF | 5244.41 | - | - | 124.27 | - | 2.37 | 6.13 | - |
| 54 | C4T default no stop | 759.04 | 100.00 | -4779.03 .. -683.86 | 211.21 (124.27) | -108.54 .. 244.31 | 3.82 | 5.32 (6.13) | dd-lower |
| 56 | C4T default + stop mw100x2.5 | 845.11 | 100.00 | -4762.18 .. -653.41 | 188.04 (124.27) | -110.11 .. 237.43 | 3.75 | 4.95 (6.13) | dd-lower |
| 53 | C2T default + stop mw100x2.5 | 811.74 | 100.00 | -4673.85 .. -684.98 | 190.56 (124.27) | -106.31 .. 168.65 | 3.71 | 4.28 (6.13) | dd-lower |
| 51 | C2T default no stop | 777.71 | 100.00 | -4613.03 .. -730.50 | 184.95 (124.27) | -106.75 .. 148.20 | 3.33 | 4.46 (6.13) | dd-lower |
| 55 | C4T default + stop mw100 | 662.10 | 100.00 | -4783.98 .. -862.77 | 160.86 (124.27) | -114.51 .. 115.37 | 3.06 | 4.02 (6.13) | dd-lower |
| 49 | C4 default + stop mw100 | 596.45 | 100.00 | -4795.30 .. -864.68 | 143.97 (124.27) | -126.69 .. 80.54 | 2.69 | 3.67 (6.13) | dd-lower |
| 46 | C3 default + stop mw100 | 552.77 | 100.00 | -4821.24 .. -882.58 | 128.75 (124.27) | -133.30 .. 68.69 | 2.45 | 3.08 (6.13) | dd-lower |
| 48 | C4 default no stop | 890.95 | 99.20 | -4759.62 .. -512.39 | 107.22 (124.27) | -152.06 .. 153.16 | 1.79 | 3.26 (6.13) | dd-lower |
| 45 | C3 default no stop | 791.73 | 98.90 | -4754.60 .. -490.76 | 94.47 (124.27) | -148.53 .. 98.68 | 1.74 | 2.64 (6.13) | dd-lower |
| 47 | C3 default + stop mw100x2.5 | 864.68 | 99.40 | -4777.28 .. -585.17 | 90.41 (124.27) | -147.45 .. 110.15 | 1.55 | 2.82 (6.13) | dd-lower |
| 42 | C2 default no stop | 981.05 | 98.90 | -4602.01 .. -492.68 | 87.27 (124.27) | -153.21 .. 79.98 | 1.52 | 2.48 (6.13) | dd-lower |
| 50 | C4 default + stop mw100x2.5 | 998.21 | 99.00 | -4781.47 .. -507.43 | 78.70 (124.27) | -156.34 .. 119.04 | 1.50 | 2.72 (6.13) | dd-lower |
| 52 | C2T default + stop mw100 | 1127.88 | 100.00 | -4501.53 .. -827.35 | 74.39 (124.27) | -135.71 .. 18.57 | 1.42 | 2.18 (6.13) | dd-lower |
| 44 | C2 default + stop mw100x2.5 | 1026.47 | 98.70 | -4646.87 .. -474.12 | 65.90 (124.27) | -159.83 .. 61.20 | 1.26 | 1.81 (6.13) | dd-lower |
| 43 | C2 default + stop mw100 | 884.06 | 100.00 | -4598.44 .. -841.27 | 64.87 (124.27) | -146.88 .. -0.75 | 1.24 | 2.73 (6.13) | dd-lower |
| 40 | C1 default + stop mw100 | 771.02 | 100.00 | -4664.00 .. -864.20 | 62.06 (124.27) | -155.19 .. -4.68 | 1.18 | 1.97 (6.13) | dd-lower |
| 41 | C1 default + stop mw100x2.5 | 945.99 | 98.70 | -4566.57 .. -494.11 | 61.20 (124.27) | -157.66 .. 23.60 | 1.17 | 1.78 (6.13) | dd-lower |
| 39 | C1 default no stop | 902.62 | 98.20 | -4528.31 .. -444.29 | 62.33 (124.27) | -159.88 .. 11.80 | 1.16 | 1.99 (6.13) | dd-lower |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 38 | OFF | 56.85 | 100.99 | 105.86 | 89.62 / 86.90 / 83.06 | 137.00 / -13428.06 / -338.01 | 0.00 / 0.00 | 124.27 (7750.00) |
| 39 | C1 default no stop | 134.90 | 117.53 | 7.24 | 0.12 / 0.00 / 0.00 | 5.50 / -349.46 / -68.55 | 0.00 / 0.00 | 62.33 (30503.42) |
| 42 | C2 default no stop | 88.41 | 130.91 | 12.66 | 0.26 / 0.00 / 0.00 | 10.00 / -633.30 / -77.52 | 0.00 / 0.00 | 87.27 (28065.13) |
| 45 | C3 default no stop | 94.65 | 103.01 | 11.11 | 0.12 / 0.00 / 0.00 | 2.00 / -138.95 / -59.48 | 0.00 / 0.00 | 94.47 (34776.16) |
| 48 | C4 default no stop | 81.58 | 116.43 | 14.60 | 0.26 / 0.00 / 0.00 | 6.50 / -414.71 / -77.52 | 0.00 / 0.00 | 107.22 (30903.14) |
| 51 | C2T default no stop | 77.12 | 117.87 | 20.46 | 25.77 / 0.00 / 0.00 | 12.00 / -765.21 / -77.36 | 0.00 / 0.00 | 184.95 (37088.70) |
| 54 | C4T default no stop | 65.08 | 105.23 | 24.75 | 23.63 / 0.00 / 0.00 | 6.50 / -407.68 / -76.92 | 0.00 / 0.00 | 211.21 (38000.97) |
| 56 | C4T default + stop mw100x2.5 | 66.21 | 111.66 | 24.44 | 25.07 / 0.00 / 0.00 | 4.50 / -278.94 / -68.66 | 0.00 / 0.00 | 188.04 (34130.97) |
| 53 | C2T default + stop mw100x2.5 | 72.37 | 114.49 | 22.00 | 27.31 / 0.00 / 0.00 | 9.00 / -570.12 / -75.47 | 0.00 / 0.00 | 190.56 (35533.86) |
| 55 | C4T default + stop mw100 | 69.26 | 109.30 | 16.35 | 0.03 / 0.00 / 0.00 | 0.50 / -25.66 / -49.66 | 0.00 / 0.00 | 160.86 (39604.66) |
| 49 | C4 default + stop mw100 | 83.83 | 107.89 | 12.41 | 0.00 / 0.00 / 0.00 | 0.00 / 0.00 / -44.54 | 0.00 / 0.00 | 143.97 (43963.53) |
| 46 | C3 default + stop mw100 | 92.03 | 105.12 | 8.82 | 0.00 / 0.00 / 0.00 | 0.00 / 0.00 / -44.70 | 0.00 / 0.00 | 128.75 (47437.11) |

## Host H-H

Rows a pass 19 (19 distinct identities), cells = 19 x 4 phases = 76; distinct books (the 4 phase hashes) 19; combo + stop rows 12: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 12 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 38 | OFF | 87.92 | 18.62 | 3.68 | 3.00 / 95.84 | 52.00 / 215.95 | 38.00 | 4.00 / 8.00 / 26.00 / 95.50 | 0.00 | 0.00 | - / - / - |
| 39 | C1 default no stop | 17.60 | 4.28 | 3.51 | 3.00 / 75.00 | 39.00 / 272.39 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 40 | C1 default + stop mw100 | 16.55 | 3.43 | 4.58 | 3.00 / 87.50 | 48.00 / 181.58 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 42 | C2 default no stop | 18.69 | 4.50 | 3.52 | 3.00 / 75.00 | 39.00 / 257.58 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 43 | C2 default + stop mw100 | 18.98 | 3.42 | 5.20 | 3.00 / 87.50 | 49.50 / 205.67 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 45 | C3 default no stop | 20.90 | 4.08 | 4.11 | 3.00 / 83.33 | 45.50 / 245.13 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / - |
| 46 | C3 default + stop mw100 | 20.36 | 3.11 | 5.72 | 3.00 / 95.84 | 54.50 / 181.50 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | partly / - / partly |
| 48 | C4 default no stop | 21.58 | 4.18 | 4.10 | 3.00 / 83.33 | 43.00 / 267.11 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / - |
| 49 | C4 default + stop mw100 | 23.07 | 3.16 | 6.16 | 3.00 / 95.84 | 54.50 / 183.14 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | partly / - / partly |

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
| 55 | C4T default + stop mw100 | 23.49 | 3.38 | 6.22 | 3.00 / 100.00 | 52.50 / 197.42 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | partly / - / partly |
| 49 | C4 default + stop mw100 | 23.07 | 3.16 | 6.16 | 3.00 / 95.84 | 54.50 / 183.14 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | partly / - / partly |
| 54 | C4T default no stop | 26.81 | 3.94 | 5.96 | 3.00 / 91.67 | 47.50 / 209.17 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / - |
| 46 | C3 default + stop mw100 | 20.36 | 3.11 | 5.72 | 3.00 / 95.84 | 54.50 / 181.50 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | partly / - / partly |
| 56 | C4T default + stop mw100x2.5 | 25.89 | 3.95 | 5.42 | 3.00 / 91.67 | 47.50 / 289.68 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 51 | C2T default no stop | 23.51 | 4.26 | 5.26 | 3.00 / 87.50 | 43.50 / 242.52 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 43 | C2 default + stop mw100 | 18.98 | 3.42 | 5.20 | 3.00 / 87.50 | 49.50 / 205.67 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 47 | C3 default + stop mw100x2.5 | 20.90 | 3.85 | 4.93 | 3.00 / 83.33 | 44.00 / 279.95 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / not |
| 53 | C2T default + stop mw100x2.5 | 23.05 | 4.00 | 4.86 | 3.00 / 87.50 | 44.50 / 260.42 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 40 | C1 default + stop mw100 | 16.55 | 3.43 | 4.58 | 3.00 / 87.50 | 48.00 / 181.58 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 52 | C2T default + stop mw100 | 20.05 | 4.05 | 4.58 | 3.00 / 91.67 | 47.50 / 233.78 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 50 | C4 default + stop mw100x2.5 | 20.33 | 4.29 | 4.28 | 3.00 / 83.33 | 41.50 / 316.84 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / not |
| 45 | C3 default no stop | 20.90 | 4.08 | 4.11 | 3.00 / 83.33 | 45.50 / 245.13 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / - |
| 48 | C4 default no stop | 21.58 | 4.18 | 4.10 | 3.00 / 83.33 | 43.00 / 267.11 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / - |
| 41 | C1 default + stop mw100x2.5 | 17.44 | 4.04 | 3.73 | 3.00 / 75.00 | 40.00 / 289.83 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 38 | OFF | 87.92 | 18.62 | 3.68 | 3.00 / 95.84 | 52.00 / 215.95 | 38.00 | 4.00 / 8.00 / 26.00 / 95.50 | 0.00 | 0.00 | - / - / - |
| 44 | C2 default + stop mw100x2.5 | 16.93 | 4.29 | 3.52 | 3.00 / 75.00 | 39.50 / 351.14 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 42 | C2 default no stop | 18.69 | 4.50 | 3.52 | 3.00 / 75.00 | 39.00 / 257.58 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 39 | C1 default no stop | 17.60 | 4.28 | 3.51 | 3.00 / 75.00 | 39.00 / 272.39 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| dd-lower | 15 | 0 | 0 |
| not | 0 | 0 | 2 |
| partly | 3 | 0 | 10 |

### Power of B1 and the drawdown axis, vs OFF (18 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 5.62 (4.67 - 6.24) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 9.52 (7.00 - 11.67); books called better 0 of 18, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 18 / 0 / 0 of 18 books.
- OFF's max-drawdown episode: 1 days (the longest of the 4 phases: [1, 1, 1, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 38 | OFF | 2354.53 | - | - | 87.92 | - | 3.68 | 4.54 | - |
| 55 | C4T default + stop mw100 | 367.93 | 100.00 | -2140.41 .. -554.86 | 150.33 (87.92) | -35.01 .. 168.72 | 6.22 | 9.48 (4.54) | partly |
| 49 | C4 default + stop mw100 | 335.29 | 100.00 | -2154.38 .. -579.14 | 162.01 (87.92) | -33.18 .. 198.21 | 6.16 | 9.84 (4.54) | partly |
| 54 | C4T default no stop | 452.60 | 100.00 | -2081.32 .. -501.62 | 139.48 (87.92) | -44.54 .. 151.04 | 5.96 | 6.65 (4.54) | dd-lower |
| 46 | C3 default + stop mw100 | 327.76 | 100.00 | -2160.42 .. -574.04 | 146.22 (87.92) | -37.84 .. 183.80 | 5.72 | 9.42 (4.54) | partly |
| 56 | C4T default + stop mw100x2.5 | 477.96 | 100.00 | -2076.04 .. -483.69 | 127.54 (87.92) | -44.84 .. 154.61 | 5.42 | 7.49 (4.54) | dd-lower |
| 51 | C2T default no stop | 451.12 | 100.00 | -1994.73 .. -488.94 | 122.69 (87.92) | -47.04 .. 83.22 | 5.26 | 5.81 (4.54) | dd-lower |
| 43 | C2 default + stop mw100 | 370.49 | 100.00 | -2060.81 .. -566.86 | 120.64 (87.92) | -45.62 .. 87.46 | 5.20 | 6.74 (4.54) | dd-lower |
| 47 | C3 default + stop mw100x2.5 | 446.08 | 100.00 | -2119.93 .. -498.44 | 110.33 (87.92) | -56.22 .. 154.87 | 4.93 | 5.66 (4.54) | dd-lower |
| 53 | C2T default + stop mw100x2.5 | 474.72 | 100.00 | -2002.19 .. -461.76 | 114.34 (87.92) | -49.30 .. 86.03 | 4.86 | 6.49 (4.54) | dd-lower |
| 40 | C1 default + stop mw100 | 358.52 | 100.00 | -2062.25 .. -555.11 | 108.68 (87.92) | -52.37 .. 79.61 | 4.58 | 6.82 (4.54) | dd-lower |
| 52 | C2T default + stop mw100 | 451.91 | 100.00 | -2006.16 .. -535.95 | 104.48 (87.92) | -52.22 .. 65.17 | 4.58 | 5.96 (4.54) | dd-lower |
| 50 | C4 default + stop mw100x2.5 | 493.39 | 99.90 | -2098.18 .. -470.46 | 97.00 (87.92) | -62.91 .. 135.89 | 4.28 | 6.33 (4.54) | dd-lower |
| 45 | C3 default no stop | 477.24 | 99.90 | -2139.24 .. -468.76 | 103.11 (87.92) | -63.07 .. 161.22 | 4.11 | 5.41 (4.54) | dd-lower |
| 48 | C4 default no stop | 463.94 | 99.90 | -2113.36 .. -471.11 | 109.52 (87.92) | -62.65 .. 143.25 | 4.10 | 4.74 (4.54) | dd-lower |
| 41 | C1 default + stop mw100x2.5 | 450.02 | 100.00 | -2046.74 .. -497.16 | 91.22 (87.92) | -64.94 .. 78.36 | 3.73 | 4.31 (4.54) | dd-lower |
| 44 | C2 default + stop mw100x2.5 | 487.10 | 99.90 | -2040.31 .. -466.09 | 81.83 (87.92) | -69.24 .. 73.50 | 3.52 | 4.09 (4.54) | dd-lower |
| 42 | C2 default no stop | 483.69 | 99.90 | -2023.16 .. -470.35 | 90.98 (87.92) | -69.99 .. 79.63 | 3.52 | 3.97 (4.54) | dd-lower |
| 39 | C1 default no stop | 475.50 | 99.90 | -2040.19 .. -469.95 | 87.15 (87.92) | -69.91 .. 81.64 | 3.51 | 4.80 (4.54) | dd-lower |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 38 | OFF | 61.62 | 100.67 | 73.07 | 91.73 / 89.14 / 84.65 | 53.00 / -4765.45 / -295.70 | 0.00 / 0.00 | 87.92 (5000.00) |
| 39 | C1 default no stop | 58.86 | 101.20 | 14.64 | 0.22 / 0.00 / 0.00 | 4.00 / -241.86 / -62.15 | 0.00 / 0.00 | 87.15 (21044.65) |
| 42 | C2 default no stop | 56.88 | 104.87 | 15.71 | 0.33 / 0.00 / 0.00 | 5.00 / -321.07 / -66.45 | 0.00 / 0.00 | 90.98 (20688.53) |
| 45 | C3 default no stop | 54.44 | 101.17 | 17.74 | 0.22 / 0.00 / 0.00 | 1.00 / -63.58 / -48.21 | 0.00 / 0.00 | 103.11 (20967.92) |
| 48 | C4 default no stop | 53.36 | 101.75 | 18.43 | 0.33 / 0.00 / 0.00 | 2.00 / -129.09 / -63.16 | 0.00 / 0.00 | 109.52 (21569.25) |
| 51 | C2T default no stop | 60.69 | 102.09 | 19.41 | 29.55 / 0.00 / 0.00 | 5.50 / -373.68 / -67.37 | 0.00 / 0.00 | 122.69 (22181.73) |
| 54 | C4T default no stop | 52.23 | 103.18 | 23.04 | 27.30 / 0.00 / 0.00 | 2.50 / -144.01 / -61.90 | 0.00 / 0.00 | 139.48 (22109.68) |
| 55 | C4T default + stop mw100 | 45.89 | 102.24 | 20.78 | 0.03 / 0.00 / 0.00 | 0.00 / 0.00 / -46.03 | 0.00 / 0.00 | 150.33 (27197.75) |
| 49 | C4 default + stop mw100 | 57.25 | 100.65 | 19.03 | 0.00 / 0.00 / 0.00 | 0.00 / 0.00 / -38.98 | 0.00 / 0.00 | 162.01 (29845.00) |
| 46 | C3 default + stop mw100 | 60.63 | 100.00 | 16.66 | 0.00 / 0.00 / 0.00 | 0.00 / 0.00 / -38.97 | 0.00 / 0.00 | 146.22 (30530.67) |
| 56 | C4T default + stop mw100x2.5 | 54.20 | 104.23 | 22.23 | 28.39 / 0.00 / 0.00 | 2.50 / -147.01 / -63.47 | 0.00 / 0.00 | 127.54 (20936.56) |
| 43 | C2 default + stop mw100 | 63.31 | 102.22 | 14.76 | 0.00 / 0.00 / 0.00 | 3.50 / -197.09 / -59.03 | 0.00 / 0.00 | 120.64 (27009.45) |
| 47 | C3 default + stop mw100x2.5 | 55.25 | 108.35 | 17.71 | 0.22 / 0.00 / 0.00 | 2.00 / -128.44 / -58.81 | 0.00 / 0.00 | 110.33 (22432.59) |
| 53 | C2T default + stop mw100x2.5 | 60.97 | 102.48 | 18.99 | 31.01 / 0.00 / 0.00 | 6.00 / -377.66 / -69.46 | 0.00 / 0.00 | 114.34 (21079.23) |
| 40 | C1 default + stop mw100 | 67.84 | 103.06 | 13.08 | 0.00 / 0.00 / 0.00 | 3.50 / -196.59 / -59.38 | 0.00 / 0.00 | 108.68 (27911.22) |

