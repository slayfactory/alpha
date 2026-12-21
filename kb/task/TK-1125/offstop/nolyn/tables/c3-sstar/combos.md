# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 64.41 | 8.16 | 6.38 | 3.00 / 100.00 | 42.00 / 227.56 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 1981.50 | - / - / - |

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
| OFF (no stop) | - | 1981.50 | 1.22 / 3.81 / 14.70 | 29.49 / 44.24 / 73.73 / 147.46 | 27.47 / 41.20 / 68.67 / 137.35 | !10x | 64.41 | 8.16 | 6.38 |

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
| 119 | OFF | 64.41 | 8.16 | 6.38 | 3.00 / 100.00 | 42.00 / 227.56 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 1981.50 | - / - / - |
| 147 | C4P best + stop ihs=0.3;sg=5 | 14.65 | 10.17 | 1.26 | 2.00 / 66.67 | 18.00 / 504.63 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 181.50 | not / - / - |
| 146 | C4P best + stop ihs=0.1;sg=5 | 13.17 | 10.51 | 1.10 | 2.00 / 62.50 | 17.00 / 508.48 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 233.50 | not / - / - |
| 145 | C2P best + stop ihs=0.3;sg=5 | 12.18 | 9.76 | 1.06 | 2.00 / 62.50 | 21.50 / 575.04 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 201.00 | not / - / - |
| 144 | C2P best + stop ihs=0.1;sg=5 | 10.28 | 10.32 | 0.85 | 2.00 / 62.50 | 19.00 / 675.87 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 253.50 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 1.22 (1.17 - 1.26) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 4.67 (4.53 - 4.77); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 8 days (the longest of the 4 phases: [8, 1, 5, 1]) against the bootstrap block of 5 days - **the block is shorter than the episode: a draw cuts it**.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 1010.09 | - | - | 64.41 | - | 6.38 | 7.25 | - |
| 147 | C4P best + stop ihs=0.3;sg=5 | 1117.93 | 54.10 | -437.84 .. 620.82 | 13.24 (64.41) | -63.13 .. -17.01 | 1.26 | 3.73 (7.25) | not |
| 146 | C4P best + stop ihs=0.1;sg=5 | 1156.85 | 49.70 | -414.80 .. 701.61 | 11.50 (64.41) | -65.21 .. -19.81 | 1.10 | 3.43 (7.25) | not |
| 145 | C2P best + stop ihs=0.3;sg=5 | 1058.09 | 55.70 | -343.96 .. 642.79 | 11.63 (64.41) | -64.57 .. -23.12 | 1.06 | 2.39 (7.25) | not |
| 144 | C2P best + stop ihs=0.1;sg=5 | 1104.28 | 48.30 | -310.95 .. 782.32 | 9.40 (64.41) | -66.54 .. -26.47 | 0.85 | 2.10 (7.25) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 57.90 | 111.12 | 53.22 | 89.98 / 64.95 / 52.34 | 14.50 / -913.32 / -72.46 | 1981.50 / -18201.77 | 64.41 (7000.00) |
| 147 | C4P best + stop ihs=0.3;sg=5 | 115.44 | 116.32 | 9.73 | 0.58 / 0.03 / 0.00 | 7.00 / -459.06 / -74.69 | 181.50 / -2585.83 | 13.24 (6776.52) |
| 146 | C4P best + stop ihs=0.1;sg=5 | 131.24 | 112.20 | 8.24 | 0.53 / 0.03 / 0.00 | 8.50 / -537.44 / -74.69 | 233.50 / -3000.14 | 11.50 (6548.54) |
| 145 | C2P best + stop ihs=0.3;sg=5 | 132.16 | 103.10 | 7.99 | 0.60 / 0.03 / 0.00 | 12.00 / -805.58 / -81.64 | 201.00 / -2986.74 | 11.63 (7159.76) |
| 144 | C2P best + stop ihs=0.1;sg=5 | 155.13 | 102.41 | 6.09 | 0.55 / 0.03 / 0.00 | 13.50 / -883.95 / -81.64 | 253.50 / -3464.92 | 9.40 (6860.28) |

## Host H-H

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 42.64 | 5.68 | 5.61 | 3.00 / 95.84 | 47.00 / 241.82 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 845.50 | - / - / - |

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
| OFF (no stop) | - | 845.50 | 1.26 / 4.51 / 14.19 | 28.48 / 42.72 / 71.20 / 142.40 | 26.35 / 39.53 / 65.88 / 131.77 | !10x | 42.64 | 5.68 | 5.61 |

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
| 119 | OFF | 42.64 | 5.68 | 5.61 | 3.00 / 95.84 | 47.00 / 241.82 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 845.50 | - / - / - |
| 147 | C4P best + stop ihs=0.3;sg=5 | 17.98 | 5.92 | 2.79 | 3.00 / 83.33 | 37.50 / 409.52 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 80.50 | not / - / - |
| 146 | C4P best + stop ihs=0.1;sg=5 | 17.16 | 6.15 | 2.39 | 3.00 / 79.16 | 36.50 / 413.01 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 100.00 | not / - / - |
| 145 | C2P best + stop ihs=0.3;sg=5 | 15.18 | 6.34 | 1.96 | 3.00 / 79.16 | 33.00 / 477.27 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 87.50 | not / - / - |
| 144 | C2P best + stop ihs=0.1;sg=5 | 14.28 | 6.73 | 1.81 | 3.00 / 75.00 | 30.50 / 494.30 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 108.50 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 1.54 (1.39 - 1.72) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 4.38 (4.29 - 4.53); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 5 days (the longest of the 4 phases: [2, 2, 5, 2]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 764.12 | - | - | 42.64 | - | 5.61 | 6.01 | - |
| 147 | C4P best + stop ihs=0.3;sg=5 | 701.00 | 90.20 | -298.32 .. 91.18 | 19.60 (42.64) | -32.38 .. 1.31 | 2.79 | 4.78 (6.01) | not |
| 146 | C4P best + stop ihs=0.1;sg=5 | 709.60 | 87.50 | -282.31 .. 127.58 | 18.48 (42.64) | -34.41 .. -0.72 | 2.39 | 4.39 (6.01) | not |
| 145 | C2P best + stop ihs=0.3;sg=5 | 682.10 | 83.30 | -254.06 .. 148.25 | 17.01 (42.64) | -37.91 .. -6.87 | 1.96 | 4.20 (6.01) | not |
| 144 | C2P best + stop ihs=0.1;sg=5 | 721.58 | 79.00 | -241.97 .. 188.48 | 15.12 (42.64) | -39.67 .. -8.93 | 1.81 | 3.78 (6.01) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 119 | OFF | 58.43 | 103.93 | 36.16 | 91.94 / 69.69 / 56.34 | 7.50 / -441.21 / -64.87 | 845.50 / -8142.78 | 42.64 (5000.00) |
| 147 | C4P best + stop ihs=0.3;sg=5 | 61.36 | 100.55 | 14.76 | 0.33 / 0.03 / 0.00 | 3.00 / -174.75 / -61.76 | 80.50 / -1206.67 | 19.60 (4905.26) |
| 146 | C4P best + stop ihs=0.1;sg=5 | 63.81 | 100.52 | 14.01 | 0.25 / 0.03 / 0.00 | 3.50 / -200.43 / -61.76 | 100.00 / -1359.00 | 18.48 (4845.81) |
| 145 | C2P best + stop ihs=0.3;sg=5 | 68.16 | 111.65 | 12.27 | 0.34 / 0.03 / 0.00 | 6.00 / -390.28 / -74.18 | 87.50 / -1469.57 | 17.01 (5041.18) |
| 144 | C2P best + stop ihs=0.1;sg=5 | 70.71 | 110.91 | 11.47 | 0.26 / 0.03 / 0.00 | 6.50 / -415.96 / -74.18 | 108.50 / -1654.22 | 15.12 (4765.36) |

