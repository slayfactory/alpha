# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 62.06 | 8.10 | 6.85 | 3.00 / 95.84 | 40.50 / 211.59 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 1884.00 | - / - / - |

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
| OFF (no stop) | - | 1884.00 | 1.21 / 3.84 / 14.70 | 29.49 / 44.24 / 73.73 / 147.46 | 27.47 / 41.20 / 68.67 / 137.35 | !10x | 62.06 | 8.10 | 6.85 |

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
| 119 | OFF | 62.06 | 8.10 | 6.85 | 3.00 / 95.84 | 40.50 / 211.59 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 1884.00 | - / - / - |
| 147 | C4P best + stop ihs=0.3;sg=5 | 19.05 | 8.34 | 2.01 | 2.00 / 70.84 | 22.50 / 447.27 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 168.00 | not / - / - |
| 145 | C2P best + stop ihs=0.3;sg=5 | 16.73 | 8.42 | 1.86 | 2.50 / 62.50 | 26.00 / 501.48 | 0.00 | 0.00 / 0.00 / 0.00 / 6.50 | 0.00 | 188.50 | not / - / - |
| 146 | C4P best + stop ihs=0.1;sg=5 | 17.59 | 8.62 | 1.82 | 2.00 / 62.50 | 20.50 / 466.58 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 214.00 | not / - / - |
| 144 | C2P best + stop ihs=0.1;sg=5 | 14.87 | 8.53 | 1.65 | 2.00 / 58.34 | 22.00 / 654.22 | 0.00 | 0.00 / 0.00 / 0.00 / 6.50 | 0.00 | 234.50 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 1.78 (1.57 - 1.92) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 5.38 (5.27 - 5.57); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 9 days (the longest of the 4 phases: [8, 9, 5, 2]) against the bootstrap block of 5 days - **the block is shorter than the episode: a draw cuts it**.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 906.86 | - | - | 62.06 | - | 6.85 | 7.46 | - |
| 147 | C4P best + stop ihs=0.3;sg=5 | 943.70 | 77.30 | -482.74 .. 253.87 | 18.31 (62.06) | -54.93 .. -10.17 | 2.01 | 3.80 (7.46) | not |
| 145 | C2P best + stop ihs=0.3;sg=5 | 903.04 | 70.90 | -394.52 .. 328.97 | 16.81 (62.06) | -58.84 .. -17.17 | 1.86 | 2.29 (7.46) | not |
| 146 | C4P best + stop ihs=0.1;sg=5 | 975.81 | 71.40 | -451.74 .. 369.86 | 16.35 (62.06) | -57.90 .. -12.96 | 1.82 | 3.50 (7.46) | not |
| 144 | C2P best + stop ihs=0.1;sg=5 | 905.40 | 61.40 | -361.36 .. 447.32 | 14.90 (62.06) | -60.96 .. -19.99 | 1.65 | 2.09 (7.46) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 60.05 | 111.72 | 51.03 | 89.96 / 65.39 / 52.78 | 14.50 / -913.32 / -72.46 | 1884.00 / -17283.39 | 62.06 (7000.00) |
| 147 | C4P best + stop ihs=0.3;sg=5 | 91.06 | 115.41 | 14.13 | 0.51 / 0.03 / 0.00 | 7.00 / -459.06 / -74.69 | 168.00 / -2474.22 | 18.31 (7207.18) |
| 145 | C2P best + stop ihs=0.3;sg=5 | 95.72 | 114.62 | 12.55 | 0.53 / 0.03 / 0.00 | 12.00 / -805.58 / -81.64 | 188.50 / -2871.03 | 16.81 (7531.73) |
| 146 | C4P best + stop ihs=0.1;sg=5 | 99.91 | 113.94 | 12.67 | 0.46 / 0.03 / 0.00 | 8.50 / -537.44 / -74.69 | 214.00 / -2811.13 | 16.35 (6970.02) |
| 144 | C2P best + stop ihs=0.1;sg=5 | 106.11 | 113.52 | 10.69 | 0.48 / 0.03 / 0.00 | 13.50 / -883.95 / -81.64 | 234.50 / -3264.63 | 14.90 (7512.05) |

## Host H-H

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 38.97 | 5.68 | 6.35 | 3.00 / 91.67 | 45.00 / 238.12 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 807.00 | - / - / - |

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
| OFF (no stop) | - | 807.00 | 1.23 / 4.66 / 14.19 | 28.48 / 42.72 / 71.20 / 142.40 | 26.35 / 39.53 / 65.88 / 131.77 | !10x | 38.97 | 5.68 | 6.35 |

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
| 119 | OFF | 38.97 | 5.68 | 6.35 | 3.00 / 91.67 | 45.00 / 238.12 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 807.00 | - / - / - |
| 147 | C4P best + stop ihs=0.3;sg=5 | 19.47 | 4.84 | 3.37 | 3.00 / 83.33 | 38.00 / 328.97 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 74.00 | not / - / - |
| 145 | C2P best + stop ihs=0.3;sg=5 | 16.68 | 4.58 | 3.19 | 3.00 / 79.16 | 35.00 / 340.37 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 81.00 | not / - / - |
| 146 | C4P best + stop ihs=0.1;sg=5 | 18.65 | 5.09 | 3.16 | 3.00 / 79.16 | 37.50 / 355.25 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 91.50 | not / - / - |
| 144 | C2P best + stop ihs=0.1;sg=5 | 15.76 | 4.73 | 2.94 | 3.00 / 75.00 | 32.00 / 349.00 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 100.00 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 1.52 (0.92 - 2.02) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 4.76 (4.49 - 4.87); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 2 / 2 / 0 of 4 books.
- OFF's max-drawdown episode: 9 days (the longest of the 4 phases: [9, 2, 5, 2]) against the bootstrap block of 5 days - **the block is shorter than the episode: a draw cuts it**.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 687.95 | - | - | 38.97 | - | 6.35 | 8.12 | - |
| 147 | C4P best + stop ihs=0.3;sg=5 | 527.03 | 98.00 | -314.88 .. -59.51 | 25.42 (38.97) | -25.64 .. 3.90 | 3.37 | 4.55 (8.12) | not |
| 145 | C2P best + stop ihs=0.3;sg=5 | 520.87 | 91.90 | -269.35 .. 26.06 | 22.03 (38.97) | -33.44 .. -1.99 | 3.19 | 3.61 (8.12) | not |
| 146 | C4P best + stop ihs=0.1;sg=5 | 566.12 | 95.40 | -301.74 .. -11.35 | 22.66 (38.97) | -28.59 .. 2.21 | 3.16 | 4.17 (8.12) | not |
| 144 | C2P best + stop ihs=0.1;sg=5 | 534.22 | 87.70 | -258.10 .. 73.00 | 20.30 (38.97) | -35.46 .. -3.69 | 2.94 | 3.35 (8.12) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 62.22 | 107.38 | 32.48 | 91.90 / 69.71 / 56.37 | 7.50 / -441.21 / -64.87 | 807.00 / -7785.46 | 38.97 (5000.00) |
| 147 | C4P best + stop ihs=0.3;sg=5 | 56.64 | 103.11 | 16.26 | 0.35 / 0.03 / 0.00 | 3.00 / -174.75 / -61.76 | 74.00 / -1154.66 | 25.42 (5874.00) |
| 145 | C2P best + stop ihs=0.3;sg=5 | 61.99 | 122.65 | 13.77 | 0.35 / 0.03 / 0.00 | 6.00 / -390.28 / -74.18 | 81.00 / -1417.56 | 22.03 (5943.53) |
| 146 | C4P best + stop ihs=0.1;sg=5 | 58.73 | 102.18 | 15.49 | 0.27 / 0.03 / 0.00 | 3.50 / -200.43 / -61.76 | 91.50 / -1289.68 | 22.66 (5468.41) |
| 144 | C2P best + stop ihs=0.1;sg=5 | 64.03 | 119.34 | 12.96 | 0.27 / 0.03 / 0.00 | 6.50 / -415.96 / -74.18 | 100.00 / -1584.90 | 20.30 (5794.94) |

