# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 78.87 | 7.79 | 7.87 | 3.00 / 100.00 | 44.50 / 219.34 | 0.00 | 0.00 / 0.00 / 0.00 / 7.50 | 0.00 | 2040.50 | - / - / - |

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
| OFF (no stop) | - | 2040.50 | 1.18 / 3.83 / 14.69 | 29.48 / 44.22 / 73.70 / 147.41 | 27.41 / 41.12 / 68.53 / 137.06 | !10x | 78.87 | 7.79 | 7.87 |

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
| 45 | OFF | 78.87 | 7.79 | 7.87 | 3.00 / 100.00 | 44.50 / 219.34 | 0.00 | 0.00 / 0.00 / 0.00 / 7.50 | 0.00 | 2040.50 | - / - / - |
| 73 | C4P best + stop ihs=0.3;sg=5 | 28.01 | 8.07 | 3.18 | 2.50 / 75.00 | 31.50 / 411.97 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 184.50 | not / - / - |
| 72 | C4P best + stop ihs=0.1;sg=5 | 27.25 | 8.07 | 2.96 | 2.00 / 75.00 | 29.00 / 431.08 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 241.00 | not / - / - |
| 71 | C2P best + stop ihs=0.3;sg=5 | 25.74 | 8.26 | 2.87 | 3.00 / 70.84 | 30.00 / 369.33 | 0.00 | 0.00 / 0.00 / 0.00 / 8.50 | 0.00 | 206.00 | not / - / - |
| 70 | C2P best + stop ihs=0.1;sg=5 | 24.56 | 8.12 | 2.64 | 3.00 / 66.67 | 28.50 / 371.74 | 0.00 | 0.00 / 0.00 / 0.00 / 8.50 | 0.00 | 262.00 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 2.12 (1.94 - 2.30) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 5.41 (5.14 - 5.67); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 5 days (the longest of the 4 phases: [2, 1, 5, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 1002.75 | - | - | 78.87 | - | 7.87 | 8.90 | - |
| 73 | C4P best + stop ihs=0.3;sg=5 | 938.76 | 67.10 | -434.53 .. 381.60 | 29.92 (78.87) | -68.16 .. -14.72 | 3.18 | 5.34 (8.90) | not |
| 72 | C4P best + stop ihs=0.1;sg=5 | 950.22 | 62.60 | -413.28 .. 443.56 | 28.76 (78.87) | -70.00 .. -15.97 | 2.96 | 5.03 (8.90) | not |
| 71 | C2P best + stop ihs=0.3;sg=5 | 906.15 | 69.50 | -355.18 .. 348.11 | 28.49 (78.87) | -68.29 .. -19.71 | 2.87 | 4.13 (8.90) | not |
| 70 | C2P best + stop ihs=0.1;sg=5 | 936.36 | 63.50 | -343.04 .. 432.86 | 26.30 (78.87) | -69.77 .. -21.62 | 2.64 | 3.96 (8.90) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 54.46 | 107.61 | 67.48 | 89.91 / 64.68 / 52.02 | 15.00 / -934.85 / -72.18 | 2040.50 / -18388.33 | 78.87 (7000.00) |
| 73 | C4P best + stop ihs=0.3;sg=5 | 66.71 | 105.12 | 22.90 | 0.83 / 0.08 / 0.01 | 10.00 / -631.56 / -74.58 | 184.50 / -2641.14 | 29.92 (8011.32) |
| 72 | C4P best + stop ihs=0.1;sg=5 | 70.80 | 110.29 | 22.14 | 0.79 / 0.08 / 0.01 | 11.50 / -709.90 / -74.58 | 241.00 / -3063.24 | 28.76 (7914.65) |
| 71 | C2P best + stop ihs=0.3;sg=5 | 67.69 | 103.73 | 21.19 | 0.90 / 0.08 / 0.01 | 15.00 / -976.91 / -81.42 | 206.00 / -3040.69 | 28.49 (8299.53) |
| 70 | C2P best + stop ihs=0.1;sg=5 | 71.07 | 105.11 | 20.08 | 0.86 / 0.08 / 0.01 | 16.50 / -1055.25 / -81.42 | 262.00 / -3506.99 | 26.30 (8031.81) |

## Host H-H

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 52.13 | 5.58 | 7.01 | 3.00 / 100.00 | 48.50 / 238.94 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 866.50 | - / - / - |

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
| OFF (no stop) | - | 866.50 | 1.22 / 4.43 / 14.19 | 28.47 / 42.71 / 71.18 / 142.35 | 26.30 / 39.44 / 65.74 / 131.48 | !10x | 52.13 | 5.58 | 7.01 |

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
| 45 | OFF | 52.13 | 5.58 | 7.01 | 3.00 / 100.00 | 48.50 / 238.94 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 866.50 | - / - / - |
| 73 | C4P best + stop ihs=0.3;sg=5 | 23.89 | 5.37 | 3.75 | 3.00 / 87.50 | 43.00 / 348.53 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 81.50 | not / - / - |
| 72 | C4P best + stop ihs=0.1;sg=5 | 22.64 | 5.64 | 3.50 | 3.00 / 83.34 | 42.50 / 356.91 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 101.00 | not / - / - |
| 71 | C2P best + stop ihs=0.3;sg=5 | 20.64 | 5.66 | 3.12 | 3.00 / 83.33 | 37.50 / 398.72 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 88.50 | not / - / - |
| 70 | C2P best + stop ihs=0.1;sg=5 | 19.44 | 6.02 | 2.75 | 3.00 / 79.16 | 36.00 / 415.15 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 109.50 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 2.19 (2.02 - 2.28) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 4.91 (4.88 - 5.01); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 5 days (the longest of the 4 phases: [2, 2, 5, 2]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 756.31 | - | - | 52.13 | - | 7.01 | 7.39 | - |
| 73 | C4P best + stop ihs=0.3;sg=5 | 652.43 | 93.70 | -272.97 .. 35.58 | 27.69 (52.13) | -38.56 .. -2.63 | 3.75 | 5.99 (7.39) | not |
| 72 | C4P best + stop ihs=0.1;sg=5 | 661.03 | 90.90 | -258.94 .. 61.74 | 25.91 (52.13) | -40.43 .. -4.20 | 3.50 | 5.17 (7.39) | not |
| 71 | C2P best + stop ihs=0.3;sg=5 | 619.82 | 89.70 | -253.12 .. 70.21 | 25.18 (52.13) | -43.20 .. -9.90 | 3.12 | 5.09 (7.39) | not |
| 70 | C2P best + stop ihs=0.1;sg=5 | 659.33 | 85.40 | -241.15 .. 99.07 | 22.30 (52.13) | -45.25 .. -11.57 | 2.75 | 4.61 (7.39) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 54.58 | 103.98 | 44.06 | 91.82 / 69.30 / 55.97 | 7.50 / -439.27 / -64.78 | 866.50 / -8192.14 | 52.13 (5000.00) |
| 73 | C4P best + stop ihs=0.3;sg=5 | 55.47 | 102.58 | 20.20 | 0.59 / 0.05 / 0.00 | 4.00 / -227.99 / -61.17 | 81.50 / -1226.08 | 27.69 (5216.45) |
| 72 | C4P best + stop ihs=0.1;sg=5 | 57.23 | 101.88 | 18.97 | 0.51 / 0.05 / 0.00 | 4.50 / -253.66 / -61.17 | 101.00 / -1361.66 | 25.91 (5148.59) |
| 71 | C2P best + stop ihs=0.3;sg=5 | 59.25 | 118.44 | 16.98 | 0.65 / 0.05 / 0.00 | 7.00 / -442.83 / -73.96 | 88.50 / -1473.67 | 25.18 (5490.94) |
| 70 | C2P best + stop ihs=0.1;sg=5 | 60.66 | 117.05 | 15.84 | 0.57 / 0.05 / 0.00 | 7.50 / -468.50 / -73.96 | 109.50 / -1654.72 | 22.30 (5161.90) |

