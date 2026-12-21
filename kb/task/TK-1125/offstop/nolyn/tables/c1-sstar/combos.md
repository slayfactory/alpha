# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 70.22 | 7.84 | 7.00 | 3.00 / 100.00 | 45.00 / 218.61 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 1981.50 | - / - / - |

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
| OFF (no stop) | - | 1981.50 | 1.17 / 3.74 / 14.69 | 29.48 / 44.22 / 73.70 / 147.41 | 27.41 / 41.12 / 68.53 / 137.06 | !10x | 70.22 | 7.84 | 7.00 |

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
| 45 | OFF | 70.22 | 7.84 | 7.00 | 3.00 / 100.00 | 45.00 / 218.61 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 1981.50 | - / - / - |
| 73 | C4P best + stop ihs=0.3;sg=5 | 26.94 | 7.98 | 2.98 | 3.00 / 75.00 | 31.50 / 411.97 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 181.50 | not / - / - |
| 72 | C4P best + stop ihs=0.1;sg=5 | 25.41 | 8.28 | 2.70 | 2.00 / 79.16 | 28.50 / 427.11 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 233.50 | not / - / - |
| 71 | C2P best + stop ihs=0.3;sg=5 | 24.82 | 7.86 | 2.70 | 3.00 / 70.84 | 30.50 / 369.33 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 201.00 | not / - / - |
| 70 | C2P best + stop ihs=0.1;sg=5 | 22.88 | 8.07 | 2.36 | 3.00 / 70.84 | 29.00 / 410.00 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 253.50 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 1.51 (1.39 - 1.60) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 5.31 (4.99 - 5.73); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 5 days (the longest of the 4 phases: [2, 1, 5, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 1002.75 | - | - | 70.22 | - | 7.00 | 7.91 | - |
| 73 | C4P best + stop ihs=0.3;sg=5 | 938.76 | 76.10 | -476.44 .. 332.91 | 28.77 (70.22) | -55.43 .. 1.60 | 2.98 | 5.76 (7.91) | not |
| 72 | C4P best + stop ihs=0.1;sg=5 | 948.83 | 70.30 | -453.63 .. 408.97 | 26.86 (70.22) | -58.14 .. -2.70 | 2.70 | 5.34 (7.91) | not |
| 71 | C2P best + stop ihs=0.3;sg=5 | 889.30 | 76.40 | -390.31 .. 309.32 | 27.99 (70.22) | -56.36 .. -7.19 | 2.70 | 4.19 (7.91) | not |
| 70 | C2P best + stop ihs=0.1;sg=5 | 933.00 | 70.70 | -379.06 .. 388.58 | 24.59 (70.22) | -58.72 .. -10.91 | 2.36 | 3.87 (7.91) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 54.63 | 107.61 | 58.84 | 89.98 / 64.95 / 52.34 | 14.50 / -909.09 / -72.18 | 1981.50 / -17659.78 | 70.22 (7000.00) |
| 73 | C4P best + stop ihs=0.3;sg=5 | 70.66 | 105.28 | 21.86 | 0.58 / 0.03 / 0.00 | 7.00 / -458.40 / -74.58 | 181.50 / -2544.60 | 28.77 (8011.32) |
| 72 | C4P best + stop ihs=0.1;sg=5 | 75.56 | 104.88 | 20.34 | 0.53 / 0.03 / 0.00 | 8.50 / -536.74 / -74.58 | 233.50 / -2947.41 | 26.86 (7926.25) |
| 71 | C2P best + stop ihs=0.3;sg=5 | 71.45 | 105.71 | 20.40 | 0.60 / 0.03 / 0.00 | 12.00 / -803.75 / -81.42 | 201.00 / -2944.15 | 27.99 (8456.83) |
| 70 | C2P best + stop ihs=0.1;sg=5 | 76.72 | 105.28 | 18.53 | 0.55 / 0.03 / 0.00 | 13.50 / -882.10 / -81.42 | 253.50 / -3406.90 | 24.59 (8060.69) |

## Host H-H

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 44.95 | 5.62 | 5.97 | 3.00 / 100.00 | 48.00 / 238.94 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 845.50 | - / - / - |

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
| OFF (no stop) | - | 845.50 | 1.21 / 4.42 / 14.19 | 28.47 / 42.71 / 71.18 / 142.35 | 26.30 / 39.44 / 65.74 / 131.48 | !10x | 44.95 | 5.62 | 5.97 |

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
| 45 | OFF | 44.95 | 5.62 | 5.97 | 3.00 / 100.00 | 48.00 / 238.94 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 845.50 | - / - / - |
| 73 | C4P best + stop ihs=0.3;sg=5 | 22.62 | 5.39 | 3.73 | 3.00 / 87.50 | 42.50 / 348.61 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 80.50 | not / - / - |
| 72 | C4P best + stop ihs=0.1;sg=5 | 21.80 | 5.66 | 3.26 | 3.00 / 83.34 | 42.00 / 356.91 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 100.00 | not / - / - |
| 71 | C2P best + stop ihs=0.3;sg=5 | 19.93 | 5.68 | 2.86 | 3.00 / 83.33 | 38.50 / 398.72 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 87.50 | not / - / - |
| 70 | C2P best + stop ihs=0.1;sg=5 | 19.01 | 6.05 | 2.68 | 3.00 / 79.16 | 35.00 / 415.15 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 108.50 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 1.69 (1.47 - 1.83) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 4.75 (4.53 - 5.09); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 5 days (the longest of the 4 phases: [2, 2, 5, 2]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 756.31 | - | - | 44.95 | - | 5.97 | 6.38 | - |
| 73 | C4P best + stop ihs=0.3;sg=5 | 653.50 | 93.80 | -298.20 .. 29.53 | 26.18 (44.95) | -28.93 .. 7.60 | 3.73 | 5.77 (6.38) | not |
| 72 | C4P best + stop ihs=0.1;sg=5 | 662.10 | 92.20 | -279.54 .. 58.99 | 24.90 (44.95) | -31.48 .. 5.68 | 3.26 | 5.29 (6.38) | not |
| 71 | C2P best + stop ihs=0.3;sg=5 | 620.88 | 91.40 | -267.51 .. 44.28 | 24.27 (44.95) | -34.76 .. -1.59 | 2.86 | 5.18 (6.38) | not |
| 70 | C2P best + stop ihs=0.1;sg=5 | 660.39 | 87.60 | -252.70 .. 85.48 | 21.77 (44.95) | -36.81 .. -3.98 | 2.68 | 4.71 (6.38) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 56.66 | 103.98 | 38.30 | 91.94 / 69.69 / 56.34 | 7.50 / -439.27 / -64.78 | 845.50 / -7922.30 | 44.95 (5000.00) |
| 73 | C4P best + stop ihs=0.3;sg=5 | 54.01 | 102.40 | 19.21 | 0.33 / 0.03 / 0.00 | 3.00 / -174.62 / -61.17 | 80.50 / -1189.44 | 26.18 (5207.95) |
| 72 | C4P best + stop ihs=0.1;sg=5 | 55.70 | 101.70 | 18.45 | 0.25 / 0.03 / 0.00 | 3.50 / -200.29 / -61.17 | 100.00 / -1338.56 | 24.90 (5140.30) |
| 71 | C2P best + stop ihs=0.3;sg=5 | 57.70 | 118.03 | 16.80 | 0.34 / 0.03 / 0.00 | 6.00 / -389.46 / -73.96 | 87.50 / -1450.56 | 24.27 (5481.52) |
| 70 | C2P best + stop ihs=0.1;sg=5 | 59.09 | 116.66 | 15.96 | 0.26 / 0.03 / 0.00 | 6.50 / -415.14 / -73.96 | 108.50 / -1631.62 | 21.77 (5153.57) |

