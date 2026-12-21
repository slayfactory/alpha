# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 71.01 | 8.11 | 7.04 | 3.00 / 100.00 | 41.50 / 228.06 | 0.00 | 0.00 / 0.00 / 0.00 / 7.50 | 0.00 | 2040.50 | - / - / - |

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
| OFF (no stop) | - | 2040.50 | 1.24 / 3.93 / 16.25 | 32.60 / 48.90 / 81.50 / 162.99 | 29.72 / 44.57 / 74.29 / 148.58 | !10x | 71.01 | 8.11 | 7.04 |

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
| 119 | OFF | 71.01 | 8.11 | 7.04 | 3.00 / 100.00 | 41.50 / 228.06 | 0.00 | 0.00 / 0.00 / 0.00 / 7.50 | 0.00 | 2040.50 | - / - / - |
| 147 | C4P best + stop ihs=0.3;sg=5 | 11.26 | 10.56 | 0.96 | 2.00 / 66.67 | 17.50 / 638.76 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 184.50 | not / - / - |
| 146 | C4P best + stop ihs=0.1;sg=5 | 10.61 | 10.93 | 0.88 | 2.00 / 62.50 | 15.00 / 650.07 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 241.00 | not / - / - |
| 145 | C2P best + stop ihs=0.3;sg=5 | 8.57 | 10.20 | 0.79 | 2.00 / 58.33 | 17.50 / 512.51 | 0.00 | 0.00 / 0.00 / 0.00 / 8.50 | 0.00 | 206.00 | not / - / - |
| 144 | C2P best + stop ihs=0.1;sg=5 | 7.49 | 10.72 | 0.66 | 2.00 / 54.16 | 17.00 / 512.51 | 0.00 | 0.00 / 0.00 / 0.00 / 8.50 | 0.00 | 262.00 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 2.26 (2.12 - 2.34) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 5.51 (5.39 - 5.59); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 8 days (the longest of the 4 phases: [8, 1, 5, 1]) against the bootstrap block of 5 days - **the block is shorter than the episode: a draw cuts it**.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 1010.09 | - | - | 71.01 | - | 7.04 | 8.03 | - |
| 147 | C4P best + stop ihs=0.3;sg=5 | 1182.40 | 27.60 | -303.74 .. 884.78 | 9.62 (71.01) | -80.39 .. -33.58 | 0.96 | 2.02 (8.03) | not |
| 146 | C4P best + stop ihs=0.1;sg=5 | 1209.61 | 24.80 | -272.30 .. 967.85 | 8.86 (71.01) | -81.46 .. -34.93 | 0.88 | 1.93 (8.03) | not |
| 145 | C2P best + stop ihs=0.3;sg=5 | 1093.62 | 25.30 | -230.14 .. 967.69 | 7.91 (71.01) | -80.19 .. -36.78 | 0.79 | 1.78 (8.03) | not |
| 144 | C2P best + stop ihs=0.1;sg=5 | 1137.56 | 21.60 | -198.53 .. 1075.76 | 6.65 (71.01) | -81.07 .. -38.82 | 0.66 | 1.57 (8.03) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 56.11 | 110.38 | 59.83 | 89.91 / 64.68 / 52.02 | 18.00 / -1115.15 / -72.46 | 2040.50 / -19134.34 | 71.01 (7000.00) |
| 147 | C4P best + stop ihs=0.3;sg=5 | 136.49 | 119.53 | 6.31 | 0.83 / 0.08 / 0.01 | 11.50 / -713.70 / -74.69 | 184.50 / -2729.54 | 9.62 (6407.01) |
| 146 | C4P best + stop ihs=0.1;sg=5 | 145.80 | 118.41 | 5.66 | 0.79 / 0.08 / 0.01 | 13.00 / -792.08 / -74.69 | 241.00 / -3165.38 | 8.86 (6262.93) |
| 145 | C2P best + stop ihs=0.3;sg=5 | 178.80 | 124.12 | 4.26 | 0.90 / 0.08 / 0.01 | 16.50 / -1060.22 / -81.64 | 206.00 / -3130.45 | 7.91 (6927.15) |
| 144 | C2P best + stop ihs=0.1;sg=5 | 201.28 | 114.86 | 3.19 | 0.86 / 0.08 / 0.01 | 18.00 / -1138.59 / -81.64 | 262.00 / -3611.06 | 6.65 (6659.58) |

## Host H-H

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 48.72 | 5.65 | 6.48 | 3.00 / 95.84 | 47.50 / 241.82 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 866.50 | - / - / - |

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
| OFF (no stop) | - | 866.50 | 1.27 / 4.68 / 15.19 | 30.48 / 45.72 / 76.19 / 152.39 | 28.27 / 42.41 / 70.69 / 141.37 | !10x | 48.72 | 5.65 | 6.48 |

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
| 119 | OFF | 48.72 | 5.65 | 6.48 | 3.00 / 95.84 | 47.50 / 241.82 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 866.50 | - / - / - |
| 147 | C4P best + stop ihs=0.3;sg=5 | 17.47 | 5.92 | 2.65 | 3.00 / 83.33 | 38.00 / 429.78 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 81.50 | not / - / - |
| 146 | C4P best + stop ihs=0.1;sg=5 | 16.24 | 6.14 | 2.37 | 3.00 / 79.16 | 36.50 / 429.78 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 101.00 | not / - / - |
| 145 | C2P best + stop ihs=0.3;sg=5 | 14.11 | 6.34 | 1.94 | 3.00 / 79.16 | 33.50 / 478.39 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 88.50 | not / - / - |
| 144 | C2P best + stop ihs=0.1;sg=5 | 12.92 | 6.74 | 1.67 | 3.00 / 75.00 | 30.50 / 509.17 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 109.50 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 2.87 (2.82 - 2.88) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 5.26 (5.20 - 5.32); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 5 days (the longest of the 4 phases: [2, 2, 5, 2]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 764.12 | - | - | 48.72 | - | 6.48 | 6.86 | - |
| 147 | C4P best + stop ihs=0.3;sg=5 | 700.38 | 82.50 | -247.28 .. 161.85 | 19.06 (48.72) | -45.66 .. -11.21 | 2.65 | 4.37 (6.86) | not |
| 146 | C4P best + stop ihs=0.1;sg=5 | 708.98 | 78.70 | -232.15 .. 192.83 | 17.50 (48.72) | -46.78 .. -12.94 | 2.37 | 3.88 (6.86) | not |
| 145 | C2P best + stop ihs=0.3;sg=5 | 683.83 | 69.80 | -218.92 .. 225.98 | 15.77 (48.72) | -49.22 .. -16.73 | 1.94 | 3.37 (6.86) | not |
| 144 | C2P best + stop ihs=0.1;sg=5 | 723.31 | 64.50 | -206.04 .. 273.72 | 13.65 (48.72) | -51.01 .. -18.02 | 1.67 | 3.22 (6.86) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 55.41 | 103.93 | 41.31 | 91.82 / 69.30 / 55.97 | 9.00 / -523.93 / -64.87 | 866.50 / -8499.75 | 48.72 (5000.00) |
| 147 | C4P best + stop ihs=0.3;sg=5 | 69.25 | 106.31 | 14.01 | 0.59 / 0.05 / 0.00 | 4.50 / -254.43 / -61.76 | 81.50 / -1268.26 | 19.06 (4909.60) |
| 146 | C4P best + stop ihs=0.1;sg=5 | 72.32 | 100.52 | 12.77 | 0.51 / 0.05 / 0.00 | 5.00 / -280.11 / -61.76 | 101.00 / -1406.09 | 17.50 (4850.05) |
| 145 | C2P best + stop ihs=0.3;sg=5 | 79.09 | 119.73 | 10.76 | 0.65 / 0.05 / 0.00 | 7.50 / -469.96 / -74.18 | 88.50 / -1512.27 | 15.77 (5028.39) |
| 144 | C2P best + stop ihs=0.1;sg=5 | 82.48 | 116.99 | 9.62 | 0.57 / 0.05 / 0.00 | 8.00 / -495.64 / -74.18 | 109.50 / -1696.92 | 13.65 (4753.93) |

