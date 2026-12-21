# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 82.41 | 7.29 | 8.48 | 3.00 / 100.00 | 46.00 / 213.93 | 0.00 | 0.00 / 0.00 / 0.00 / 7.50 | 0.00 | 2040.50 | - / - / - |

Stop binding on the combos (a combo + stop row byte-equal to its no-stop twin is not a separate cell):

- C1 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C1 default: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C2 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C2 default: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C3 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C3 default: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C4 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C4 default: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).

### Stop tails: OFF + stop (median of 4 phases; worst = the worst of the 4 phases)

Loss to the stop = the adverse move from the lot's entry price to its exit price on the lots stopped out (`how` 4), % of the entry price. Worst lot / position loss in % of the margin at leverage L (margin = notional / L; a position = the coin's lots of one side in one job; above 100 % the margin is gone). Flag: the worst position loss exceeds the margin at 5x (`!5x`) or at 10x (`!10x`).

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | stop exits | loss to stop % median / p90 / max | worst lot % of margin 2x / 3x / 5x / 10x | worst position % of margin 2x / 3x / 5x / 10x | flag | return % | max DD % | return / max DD |
|---|---|---|---|---|---|---|---|---|---|
| OFF (no stop) | - | 2040.50 | 1.15 / 3.88 / 14.63 | 29.35 / 44.03 / 73.38 / 146.75 | 27.26 / 40.88 / 68.14 / 136.28 | !10x | 82.41 | 7.29 | 8.48 |

### At the same stop level, setting best: return / max drawdown; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|
| 5.00 | 0.10 | - | - | - | - | - |
| 5.00 | 0.30 | - | - | - | - | - |
| 10.00 | 0.10 | - | - | - | - | - |

### At the same stop level, setting best: stop exits (median of 4 phases); `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|
| 5.00 | 0.10 | - | - | - | - | - |
| 5.00 | 0.30 | - | - | - | - | - |
| 10.00 | 0.10 | - | - | - | - | - |

### At the same stop level, setting best: worst position loss, % of the margin at 5x; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|
| 5.00 | 0.10 | - | - | - | - | - |
| 5.00 | 0.30 | - | - | - | - | - |
| 10.00 | 0.10 | - | - | - | - | - |

### At the same stop level, setting default: return / max drawdown; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|
| 5.00 | 0.10 | - | - | - | - | - |
| 5.00 | 0.30 | - | - | - | - | - |
| 10.00 | 0.10 | - | - | - | - | - |

### At the same stop level, setting default: stop exits (median of 4 phases); `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|
| 5.00 | 0.10 | - | - | - | - | - |
| 5.00 | 0.30 | - | - | - | - | - |
| 10.00 | 0.10 | - | - | - | - | - |

### At the same stop level, setting default: worst position loss, % of the margin at 5x; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|
| 5.00 | 0.10 | - | - | - | - | - |
| 5.00 | 0.30 | - | - | - | - | - |
| 10.00 | 0.10 | - | - | - | - | - |


### Ranking by return / max drawdown (top 25 distinct books; a combo + stop row equal to its no-stop twin is left out)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 82.41 | 7.29 | 8.48 | 3.00 / 100.00 | 46.00 / 213.93 | 0.00 | 0.00 / 0.00 / 0.00 / 7.50 | 0.00 | 2040.50 | - / - / - |
| 109 | C4P best + stop ihs=0.1;sg=5 | 33.04 | 7.69 | 3.87 | 3.00 / 75.00 | 32.50 / 345.70 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 247.50 | not / - / - |
| 110 | C4P best + stop ihs=0.3;sg=5 | 33.29 | 7.90 | 3.80 | 3.00 / 79.16 | 34.00 / 345.48 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 191.00 | not / - / - |
| 107 | C2P best + stop ihs=0.1;sg=5 | 30.26 | 7.77 | 3.54 | 3.00 / 79.16 | 32.00 / 332.91 | 0.00 | 0.00 / 0.00 / 0.00 / 8.50 | 0.00 | 265.50 | not / - / - |
| 108 | C2P best + stop ihs=0.3;sg=5 | 31.15 | 8.06 | 3.48 | 3.00 / 79.16 | 34.00 / 332.37 | 0.00 | 0.00 / 0.00 / 0.00 / 8.50 | 0.00 | 209.00 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 1.88 (1.73 - 2.03) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 5.30 (5.12 - 5.49); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 5 days (the longest of the 4 phases: [2, 1, 5, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 972.87 | - | - | 82.41 | - | 8.48 | 9.58 | - |
| 109 | C4P best + stop ihs=0.1;sg=5 | 925.38 | 79.90 | -423.57 .. 245.10 | 34.74 (82.41) | -63.76 .. -11.68 | 3.87 | 6.58 (9.58) | not |
| 110 | C4P best + stop ihs=0.3;sg=5 | 925.47 | 80.70 | -422.14 .. 224.26 | 34.99 (82.41) | -63.16 .. -11.76 | 3.80 | 6.75 (9.58) | not |
| 107 | C2P best + stop ihs=0.1;sg=5 | 864.80 | 80.50 | -353.72 .. 200.53 | 34.05 (82.41) | -63.79 .. -16.98 | 3.54 | 5.08 (9.58) | not |
| 108 | C2P best + stop ihs=0.3;sg=5 | 894.50 | 82.20 | -351.69 .. 191.35 | 33.88 (82.41) | -63.80 .. -16.95 | 3.48 | 5.45 (9.58) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 52.90 | 107.82 | 70.71 | 89.91 / 64.69 / 52.07 | 13.00 / -817.39 / -73.38 | 2040.50 / -18033.90 | 82.41 (7000.00) |
| 109 | C4P best + stop ihs=0.1;sg=5 | 60.66 | 107.94 | 27.98 | 0.86 / 0.08 / 0.01 | 9.50 / -592.00 / -73.17 | 247.50 / -2811.10 | 34.74 (7884.90) |
| 110 | C4P best + stop ihs=0.3;sg=5 | 58.99 | 108.34 | 28.22 | 0.90 / 0.08 / 0.01 | 9.50 / -593.57 / -73.17 | 191.00 / -2435.68 | 34.99 (7884.09) |
| 107 | C2P best + stop ihs=0.1;sg=5 | 59.86 | 104.25 | 25.84 | 0.93 / 0.08 / 0.01 | 14.50 / -948.73 / -80.48 | 265.50 / -3245.09 | 34.05 (8437.20) |
| 108 | C2P best + stop ihs=0.3;sg=5 | 58.72 | 104.25 | 26.46 | 0.97 / 0.08 / 0.01 | 14.50 / -950.30 / -80.52 | 209.00 / -2827.43 | 33.88 (8157.10) |

## Host H-H

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 55.41 | 5.40 | 8.03 | 3.00 / 100.00 | 51.00 / 233.37 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 866.50 | - / - / - |

Stop binding on the combos (a combo + stop row byte-equal to its no-stop twin is not a separate cell):

- C1 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C1 default: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C2 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C2 default: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C3 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C3 default: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C4 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C4 default: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).

### Stop tails: OFF + stop (median of 4 phases; worst = the worst of the 4 phases)

Loss to the stop = the adverse move from the lot's entry price to its exit price on the lots stopped out (`how` 4), % of the entry price. Worst lot / position loss in % of the margin at leverage L (margin = notional / L; a position = the coin's lots of one side in one job; above 100 % the margin is gone). Flag: the worst position loss exceeds the margin at 5x (`!5x`) or at 10x (`!10x`).

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | stop exits | loss to stop % median / p90 / max | worst lot % of margin 2x / 3x / 5x / 10x | worst position % of margin 2x / 3x / 5x / 10x | flag | return % | max DD % | return / max DD |
|---|---|---|---|---|---|---|---|---|---|
| OFF (no stop) | - | 866.50 | 1.16 / 4.31 / 13.59 | 27.28 / 40.92 / 68.19 / 136.39 | 26.14 / 39.21 / 65.35 / 130.71 | !10x | 55.41 | 5.40 | 8.03 |

### At the same stop level, setting best: return / max drawdown; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|
| 5.00 | 0.10 | - | - | - | - | - |
| 5.00 | 0.30 | - | - | - | - | - |
| 10.00 | 0.10 | - | - | - | - | - |

### At the same stop level, setting best: stop exits (median of 4 phases); `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|
| 5.00 | 0.10 | - | - | - | - | - |
| 5.00 | 0.30 | - | - | - | - | - |
| 10.00 | 0.10 | - | - | - | - | - |

### At the same stop level, setting best: worst position loss, % of the margin at 5x; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|
| 5.00 | 0.10 | - | - | - | - | - |
| 5.00 | 0.30 | - | - | - | - | - |
| 10.00 | 0.10 | - | - | - | - | - |

### At the same stop level, setting default: return / max drawdown; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|
| 5.00 | 0.10 | - | - | - | - | - |
| 5.00 | 0.30 | - | - | - | - | - |
| 10.00 | 0.10 | - | - | - | - | - |

### At the same stop level, setting default: stop exits (median of 4 phases); `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|
| 5.00 | 0.10 | - | - | - | - | - |
| 5.00 | 0.30 | - | - | - | - | - |
| 10.00 | 0.10 | - | - | - | - | - |

### At the same stop level, setting default: worst position loss, % of the margin at 5x; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|
| 5.00 | 0.10 | - | - | - | - | - |
| 5.00 | 0.30 | - | - | - | - | - |
| 10.00 | 0.10 | - | - | - | - | - |


### Ranking by return / max drawdown (top 25 distinct books; a combo + stop row equal to its no-stop twin is left out)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 55.41 | 5.40 | 8.03 | 3.00 / 100.00 | 51.00 / 233.37 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 866.50 | - / - / - |
| 110 | C4P best + stop ihs=0.3;sg=5 | 27.23 | 4.81 | 4.50 | 3.00 / 87.50 | 47.00 / 294.53 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 84.00 | not / - / - |
| 109 | C4P best + stop ihs=0.1;sg=5 | 26.43 | 4.84 | 4.43 | 3.00 / 87.50 | 47.50 / 298.59 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 104.50 | not / - / - |
| 108 | C2P best + stop ihs=0.3;sg=5 | 24.02 | 4.93 | 4.10 | 3.00 / 87.50 | 41.50 / 337.41 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 91.00 | not / - / - |
| 107 | C2P best + stop ihs=0.1;sg=5 | 23.18 | 5.06 | 3.80 | 3.00 / 83.33 | 41.00 / 337.78 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 112.50 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 1.82 (1.42 - 2.33) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 4.87 (4.59 - 5.19); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 2 / 2 / 0 of 4 books.
- OFF's max-drawdown episode: 5 days (the longest of the 4 phases: [2, 2, 5, 2]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 716.66 | - | - | 55.41 | - | 8.03 | 8.41 | - |
| 110 | C4P best + stop ihs=0.3;sg=5 | 592.71 | 97.70 | -275.42 .. -59.67 | 32.92 (55.41) | -34.05 .. -2.28 | 4.50 | 7.72 (8.41) | not |
| 109 | C4P best + stop ihs=0.1;sg=5 | 595.73 | 97.50 | -272.33 .. -54.81 | 31.80 (55.41) | -34.98 .. -3.51 | 4.43 | 7.24 (8.41) | not |
| 108 | C2P best + stop ihs=0.3;sg=5 | 560.23 | 94.70 | -261.68 .. 3.31 | 30.73 (55.41) | -41.14 .. -7.36 | 4.10 | 6.65 (8.41) | not |
| 107 | C2P best + stop ihs=0.1;sg=5 | 568.93 | 94.60 | -255.99 .. 4.93 | 29.19 (55.41) | -42.19 .. -8.07 | 3.80 | 6.29 (8.41) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 52.78 | 104.08 | 46.61 | 91.82 / 69.30 / 55.97 | 5.50 / -330.92 / -65.30 | 866.50 / -7924.17 | 55.41 (5000.00) |
| 110 | C4P best + stop ihs=0.3;sg=5 | 48.16 | 103.31 | 23.67 | 0.65 / 0.05 / 0.00 | 3.50 / -198.21 / -60.55 | 84.00 / -1092.78 | 32.92 (5441.06) |
| 109 | C4P best + stop ihs=0.1;sg=5 | 48.83 | 101.87 | 22.91 | 0.57 / 0.05 / 0.00 | 3.50 / -198.21 / -60.55 | 104.50 / -1189.85 | 31.80 (5413.48) |
| 108 | C2P best + stop ihs=0.3;sg=5 | 52.58 | 105.80 | 20.40 | 0.71 / 0.05 / 0.00 | 6.50 / -423.34 / -77.37 | 91.00 / -1332.77 | 30.73 (5756.51) |
| 107 | C2P best + stop ihs=0.1;sg=5 | 52.01 | 105.39 | 19.69 | 0.63 / 0.05 / 0.00 | 6.50 / -423.34 / -77.37 | 112.50 / -1480.30 | 29.19 (5668.48) |

