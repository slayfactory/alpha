# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 67.63 | 7.78 | 7.77 | 3.00 / 95.84 | 45.00 / 204.04 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 1884.00 | - / - / - |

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
| OFF (no stop) | - | 1884.00 | 1.15 / 3.80 / 14.69 | 29.48 / 44.22 / 73.70 / 147.41 | 27.41 / 41.12 / 68.53 / 137.06 | !10x | 67.63 | 7.78 | 7.77 |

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
| 45 | OFF | 67.63 | 7.78 | 7.77 | 3.00 / 95.84 | 45.00 / 204.04 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 1884.00 | - / - / - |
| 73 | C4P best + stop ihs=0.3;sg=5 | 30.72 | 6.39 | 3.97 | 3.00 / 79.16 | 33.50 / 332.20 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 168.00 | not / - / - |
| 72 | C4P best + stop ihs=0.1;sg=5 | 29.23 | 6.61 | 3.70 | 3.00 / 79.16 | 31.00 / 339.87 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 214.00 | not / - / - |
| 71 | C2P best + stop ihs=0.3;sg=5 | 28.74 | 7.22 | 3.65 | 3.00 / 75.00 | 32.00 / 326.37 | 0.00 | 0.00 / 0.00 / 0.00 / 6.50 | 0.00 | 188.50 | not / - / - |
| 70 | C2P best + stop ihs=0.1;sg=5 | 26.84 | 7.44 | 3.39 | 3.00 / 70.84 | 31.00 / 332.20 | 0.00 | 0.00 / 0.00 / 0.00 / 6.50 | 0.00 | 234.50 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 1.72 (1.60 - 1.85) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 5.90 (5.73 - 6.04); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 5 days (the longest of the 4 phases: [5, 2, 5, 2]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 874.23 | - | - | 67.63 | - | 7.77 | 8.12 | - |
| 73 | C4P best + stop ihs=0.3;sg=5 | 749.59 | 93.00 | -519.03 .. 30.94 | 35.83 (67.63) | -45.76 .. 7.06 | 3.97 | 5.76 (8.12) | not |
| 72 | C4P best + stop ihs=0.1;sg=5 | 778.34 | 87.40 | -501.31 .. 94.99 | 32.83 (67.63) | -49.47 .. 2.94 | 3.70 | 5.34 (8.12) | not |
| 71 | C2P best + stop ihs=0.3;sg=5 | 780.12 | 91.20 | -440.68 .. 80.80 | 32.21 (67.63) | -49.14 .. -0.29 | 3.65 | 4.10 (8.12) | not |
| 70 | C2P best + stop ihs=0.1;sg=5 | 790.89 | 84.70 | -422.94 .. 146.61 | 29.67 (67.63) | -52.77 .. -4.23 | 3.39 | 3.89 (8.12) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 56.75 | 112.81 | 56.37 | 89.96 / 65.39 / 52.78 | 14.50 / -909.09 / -72.18 | 1884.00 / -16767.58 | 67.63 (7000.00) |
| 73 | C4P best + stop ihs=0.3;sg=5 | 64.03 | 110.19 | 25.65 | 0.51 / 0.03 / 0.00 | 7.00 / -458.40 / -74.58 | 168.00 / -2436.26 | 35.83 (8747.08) |
| 72 | C4P best + stop ihs=0.1;sg=5 | 67.67 | 109.18 | 24.15 | 0.46 / 0.03 / 0.00 | 8.50 / -536.74 / -74.58 | 214.00 / -2764.41 | 32.83 (8424.04) |
| 71 | C2P best + stop ihs=0.3;sg=5 | 63.34 | 120.19 | 24.32 | 0.53 / 0.03 / 0.00 | 12.00 / -803.75 / -81.42 | 188.50 / -2831.76 | 32.21 (8404.76) |
| 70 | C2P best + stop ihs=0.1;sg=5 | 67.20 | 118.71 | 22.49 | 0.48 / 0.03 / 0.00 | 13.50 / -882.10 / -81.42 | 234.50 / -3212.33 | 29.67 (8290.31) |

## Host H-H

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 41.17 | 5.51 | 6.80 | 3.00 / 95.84 | 47.00 / 235.84 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 807.00 | - / - / - |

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
| OFF (no stop) | - | 807.00 | 1.18 / 4.55 / 14.19 | 28.47 / 42.71 / 71.18 / 142.35 | 26.30 / 39.44 / 65.74 / 131.48 | !10x | 41.17 | 5.51 | 6.80 |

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
| 45 | OFF | 41.17 | 5.51 | 6.80 | 3.00 / 95.84 | 47.00 / 235.84 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 807.00 | - / - / - |
| 73 | C4P best + stop ihs=0.3;sg=5 | 23.88 | 4.25 | 4.69 | 3.00 / 87.50 | 44.50 / 280.56 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 74.00 | not / - / - |
| 71 | C2P best + stop ihs=0.3;sg=5 | 21.18 | 4.21 | 4.44 | 3.00 / 83.33 | 41.50 / 289.00 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 81.00 | not / - / - |
| 72 | C4P best + stop ihs=0.1;sg=5 | 23.05 | 4.51 | 4.42 | 3.00 / 83.34 | 44.50 / 301.50 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 91.50 | not / - / - |
| 70 | C2P best + stop ihs=0.1;sg=5 | 20.26 | 4.47 | 4.08 | 3.00 / 79.16 | 38.00 / 297.99 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 100.00 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 1.85 (1.20 - 2.33) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 5.14 (4.85 - 5.28); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 3 / 1 / 0 of 4 books.
- OFF's max-drawdown episode: 9 days (the longest of the 4 phases: [9, 2, 5, 2]) against the bootstrap block of 5 days - **the block is shorter than the episode: a draw cuts it**.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 672.00 | - | - | 41.17 | - | 6.80 | 8.53 | - |
| 73 | C4P best + stop ihs=0.3;sg=5 | 482.65 | 99.40 | -319.09 .. -90.14 | 33.25 (41.17) | -21.60 .. 10.10 | 4.69 | 5.50 (8.53) | not |
| 71 | C2P best + stop ihs=0.3;sg=5 | 478.01 | 97.20 | -277.50 .. -26.58 | 29.78 (41.17) | -30.20 .. 4.11 | 4.44 | 4.96 (8.53) | not |
| 72 | C4P best + stop ihs=0.1;sg=5 | 521.76 | 98.30 | -299.98 .. -56.32 | 29.69 (41.17) | -25.22 .. 8.76 | 4.42 | 5.03 (8.53) | not |
| 70 | C2P best + stop ihs=0.1;sg=5 | 495.62 | 94.60 | -260.77 .. 8.04 | 27.47 (41.17) | -32.77 .. 0.90 | 4.08 | 4.50 (8.53) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 60.22 | 108.25 | 34.52 | 91.90 / 69.71 / 56.37 | 7.50 / -439.27 / -64.78 | 807.00 / -7575.23 | 41.17 (5000.00) |
| 73 | C4P best + stop ihs=0.3;sg=5 | 51.16 | 106.72 | 20.47 | 0.35 / 0.03 / 0.00 | 3.00 / -174.62 / -61.17 | 74.00 / -1139.05 | 33.25 (6265.39) |
| 71 | C2P best + stop ihs=0.3;sg=5 | 54.27 | 109.73 | 18.06 | 0.35 / 0.03 / 0.00 | 6.00 / -389.46 / -73.96 | 81.00 / -1400.18 | 29.78 (6326.27) |
| 72 | C4P best + stop ihs=0.1;sg=5 | 52.68 | 106.16 | 19.70 | 0.27 / 0.03 / 0.00 | 3.50 / -200.29 / -61.17 | 91.50 / -1271.32 | 29.69 (5795.76) |
| 70 | C2P best + stop ihs=0.1;sg=5 | 55.45 | 101.11 | 17.20 | 0.27 / 0.03 / 0.00 | 6.50 / -415.14 / -73.96 | 100.00 / -1564.38 | 27.47 (6101.43) |

