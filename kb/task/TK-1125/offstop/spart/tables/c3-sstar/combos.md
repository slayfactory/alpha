# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 61.65 | 7.73 | 6.10 | 3.00 / 100.00 | 40.50 / 224.03 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 1922.50 | - / - / - |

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
| OFF (no stop) | - | 1922.50 | 1.24 / 3.86 / 14.70 | 29.49 / 44.24 / 73.73 / 147.46 | 27.47 / 41.20 / 68.67 / 137.35 | !10x | 61.65 | 7.73 | 6.10 |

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
| 119 | OFF | 61.65 | 7.73 | 6.10 | 3.00 / 100.00 | 40.50 / 224.03 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 1922.50 | - / - / - |
| 147 | C4P best + stop ihs=0.3;sg=5 | 12.22 | 10.42 | 1.09 | 2.00 / 62.50 | 16.00 / 637.70 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 174.50 | not / - / - |
| 146 | C4P best + stop ihs=0.1;sg=5 | 10.85 | 10.72 | 0.92 | 2.00 / 62.50 | 14.50 / 647.94 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 226.00 | not / - / - |
| 145 | C2P best + stop ihs=0.3;sg=5 | 9.56 | 9.91 | 0.87 | 2.00 / 62.50 | 18.50 / 582.89 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 190.50 | not / - / - |
| 144 | C2P best + stop ihs=0.1;sg=5 | 7.66 | 10.59 | 0.67 | 2.00 / 58.33 | 15.00 / 720.85 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 243.50 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 1.34 (1.29 - 1.39) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 4.65 (4.44 - 4.79); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 8 days (the longest of the 4 phases: [8, 1, 5, 1]) against the bootstrap block of 5 days - **the block is shorter than the episode: a draw cuts it**.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 1010.02 | - | - | 61.65 | - | 6.10 | 7.21 | - |
| 147 | C4P best + stop ihs=0.3;sg=5 | 1126.42 | 52.30 | -426.99 .. 652.11 | 10.95 (61.65) | -62.96 .. -17.92 | 1.09 | 3.12 (7.21) | not |
| 146 | C4P best + stop ihs=0.1;sg=5 | 1165.62 | 47.90 | -404.29 .. 740.59 | 9.40 (61.65) | -64.86 .. -21.14 | 0.92 | 2.89 (7.21) | not |
| 145 | C2P best + stop ihs=0.3;sg=5 | 1063.36 | 51.20 | -316.76 .. 697.99 | 9.08 (61.65) | -64.16 .. -24.71 | 0.87 | 1.95 (7.21) | not |
| 144 | C2P best + stop ihs=0.1;sg=5 | 1110.88 | 43.00 | -276.90 .. 832.54 | 6.96 (61.65) | -66.20 .. -27.60 | 0.67 | 1.69 (7.21) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 58.48 | 110.73 | 50.75 | 90.05 / 65.23 / 52.68 | 14.50 / -913.32 / -72.46 | 1922.50 / -17896.48 | 61.65 (7000.00) |
| 147 | C4P best + stop ihs=0.3;sg=5 | 127.49 | 107.81 | 7.73 | 0.53 / 0.03 / 0.00 | 7.00 / -459.06 / -74.69 | 174.50 / -2525.61 | 10.95 (6500.78) |
| 146 | C4P best + stop ihs=0.1;sg=5 | 147.47 | 112.35 | 6.36 | 0.48 / 0.03 / 0.00 | 8.50 / -537.44 / -74.69 | 226.00 / -2938.00 | 9.40 (6282.22) |
| 145 | C2P best + stop ihs=0.3;sg=5 | 164.80 | 103.33 | 5.61 | 0.55 / 0.03 / 0.00 | 12.00 / -805.58 / -81.64 | 190.50 / -2925.45 | 9.08 (6886.33) |
| 144 | C2P best + stop ihs=0.1;sg=5 | 205.38 | 106.97 | 3.77 | 0.50 / 0.03 / 0.00 | 13.50 / -883.95 / -81.64 | 243.50 / -3400.26 | 6.96 (6591.75) |

## Host H-H

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 41.70 | 5.63 | 5.48 | 3.00 / 95.84 | 45.50 / 239.49 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 833.50 | - / - / - |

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
| OFF (no stop) | - | 833.50 | 1.27 / 4.56 / 14.19 | 28.48 / 42.72 / 71.20 / 142.40 | 26.35 / 39.53 / 65.88 / 131.77 | !10x | 41.70 | 5.63 | 5.48 |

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
| 119 | OFF | 41.70 | 5.63 | 5.48 | 3.00 / 95.84 | 45.50 / 239.49 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 833.50 | - / - / - |
| 147 | C4P best + stop ihs=0.3;sg=5 | 17.13 | 5.94 | 2.74 | 3.00 / 83.33 | 37.50 / 415.46 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 78.50 | not / - / - |
| 146 | C4P best + stop ihs=0.1;sg=5 | 16.37 | 6.03 | 2.39 | 3.00 / 79.16 | 36.50 / 422.05 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 96.50 | not / - / - |
| 145 | C2P best + stop ihs=0.3;sg=5 | 14.55 | 6.40 | 1.86 | 3.00 / 79.16 | 32.00 / 491.97 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 85.50 | not / - / - |
| 144 | C2P best + stop ihs=0.1;sg=5 | 13.70 | 6.77 | 1.72 | 3.00 / 75.00 | 30.00 / 495.46 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 105.00 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 1.60 (1.54 - 1.78) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 4.43 (4.28 - 4.61); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 5 days (the longest of the 4 phases: [2, 2, 5, 2]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 760.58 | - | - | 41.70 | - | 5.48 | 5.88 | - |
| 147 | C4P best + stop ihs=0.3;sg=5 | 702.16 | 89.30 | -290.01 .. 93.33 | 18.56 (41.70) | -32.14 .. 1.45 | 2.74 | 4.54 (5.88) | not |
| 146 | C4P best + stop ihs=0.1;sg=5 | 710.76 | 87.60 | -284.84 .. 133.96 | 17.52 (41.70) | -33.94 .. -0.13 | 2.39 | 4.34 (5.88) | not |
| 145 | C2P best + stop ihs=0.3;sg=5 | 688.71 | 81.50 | -248.61 .. 160.75 | 16.07 (41.70) | -37.19 .. -6.88 | 1.86 | 4.11 (5.88) | not |
| 144 | C2P best + stop ihs=0.1;sg=5 | 724.81 | 77.50 | -234.26 .. 201.90 | 14.37 (41.70) | -39.10 .. -8.70 | 1.72 | 3.79 (5.88) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 59.05 | 103.93 | 35.21 | 92.01 / 69.85 / 56.59 | 7.50 / -441.21 / -64.87 | 833.50 / -8041.71 | 41.70 (5000.00) |
| 147 | C4P best + stop ihs=0.3;sg=5 | 62.40 | 100.56 | 13.93 | 0.28 / 0.03 / 0.00 | 3.00 / -174.75 / -61.76 | 78.50 / -1183.22 | 18.56 (4874.40) |
| 146 | C4P best + stop ihs=0.1;sg=5 | 64.98 | 100.53 | 13.21 | 0.20 / 0.03 / 0.00 | 3.50 / -200.43 / -61.76 | 96.50 / -1323.81 | 17.52 (4815.42) |
| 145 | C2P best + stop ihs=0.3;sg=5 | 70.48 | 111.21 | 11.66 | 0.28 / 0.03 / 0.00 | 6.00 / -390.28 / -74.18 | 85.50 / -1446.12 | 16.07 (4969.63) |
| 144 | C2P best + stop ihs=0.1;sg=5 | 73.21 | 110.72 | 10.89 | 0.20 / 0.03 / 0.00 | 6.50 / -415.96 / -74.18 | 105.00 / -1619.02 | 14.37 (4722.08) |

