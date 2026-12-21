# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 67.30 | 7.51 | 6.71 | 3.00 / 100.00 | 43.00 / 220.01 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 1922.50 | - / - / - |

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
| OFF (no stop) | - | 1922.50 | 1.19 / 3.80 / 14.69 | 29.48 / 44.22 / 73.70 / 147.41 | 27.41 / 41.12 / 68.53 / 137.06 | !10x | 67.30 | 7.51 | 6.71 |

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
| 45 | OFF | 67.30 | 7.51 | 6.71 | 3.00 / 100.00 | 43.00 / 220.01 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 1922.50 | - / - / - |
| 73 | C4P best + stop ihs=0.3;sg=5 | 24.15 | 8.21 | 2.68 | 3.00 / 75.00 | 28.50 / 439.77 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 174.50 | not / - / - |
| 71 | C2P best + stop ihs=0.3;sg=5 | 21.83 | 7.93 | 2.46 | 3.00 / 70.84 | 28.50 / 425.51 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 190.50 | not / - / - |
| 72 | C4P best + stop ihs=0.1;sg=5 | 22.72 | 8.51 | 2.42 | 2.00 / 79.16 | 27.00 / 457.48 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 226.00 | not / - / - |
| 70 | C2P best + stop ihs=0.1;sg=5 | 19.90 | 8.13 | 2.13 | 3.00 / 70.84 | 27.50 / 451.82 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 243.50 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 1.57 (1.50 - 1.71) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 5.17 (4.76 - 5.70); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 5 days (the longest of the 4 phases: [2, 1, 5, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 1002.74 | - | - | 67.30 | - | 6.71 | 7.87 | - |
| 73 | C4P best + stop ihs=0.3;sg=5 | 956.90 | 73.70 | -481.17 .. 336.95 | 25.31 (67.30) | -55.45 .. 0.36 | 2.68 | 5.32 (7.87) | not |
| 71 | C2P best + stop ihs=0.3;sg=5 | 884.73 | 73.70 | -367.65 .. 343.40 | 24.75 (67.30) | -56.16 .. -8.96 | 2.46 | 3.53 (7.87) | not |
| 72 | C4P best + stop ihs=0.1;sg=5 | 971.38 | 68.40 | -466.78 .. 419.52 | 23.45 (67.30) | -58.41 .. -4.36 | 2.42 | 4.93 (7.87) | not |
| 70 | C2P best + stop ihs=0.1;sg=5 | 928.44 | 67.30 | -367.23 .. 409.61 | 21.50 (67.30) | -59.23 .. -13.31 | 2.13 | 3.27 (7.87) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 55.20 | 107.61 | 56.20 | 90.05 / 65.23 / 52.68 | 14.50 / -909.09 / -72.18 | 1922.50 / -17370.66 | 67.30 (7000.00) |
| 73 | C4P best + stop ihs=0.3;sg=5 | 73.94 | 109.09 | 19.50 | 0.53 / 0.03 / 0.00 | 7.00 / -458.40 / -74.58 | 174.50 / -2486.50 | 25.31 (7597.27) |
| 71 | C2P best + stop ihs=0.3;sg=5 | 76.16 | 104.72 | 17.65 | 0.55 / 0.03 / 0.00 | 12.00 / -803.75 / -81.42 | 190.50 / -2885.04 | 24.75 (8217.00) |
| 72 | C4P best + stop ihs=0.1;sg=5 | 79.41 | 108.47 | 18.07 | 0.48 / 0.03 / 0.00 | 8.50 / -536.74 / -74.58 | 226.00 / -2887.39 | 23.45 (7484.06) |
| 70 | C2P best + stop ihs=0.1;sg=5 | 82.34 | 103.94 | 15.87 | 0.50 / 0.03 / 0.00 | 13.50 / -882.10 / -81.42 | 243.50 / -3344.46 | 21.50 (7830.15) |

## Host H-H

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 43.94 | 5.53 | 5.83 | 3.00 / 100.00 | 47.00 / 237.99 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 833.50 | - / - / - |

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
| OFF (no stop) | - | 833.50 | 1.22 / 4.45 / 14.19 | 28.47 / 42.71 / 71.18 / 142.35 | 26.30 / 39.44 / 65.74 / 131.48 | !10x | 43.94 | 5.53 | 5.83 |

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
| 45 | OFF | 43.94 | 5.53 | 5.83 | 3.00 / 100.00 | 47.00 / 237.99 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 833.50 | - / - / - |
| 73 | C4P best + stop ihs=0.3;sg=5 | 21.69 | 5.41 | 3.67 | 3.00 / 83.33 | 42.50 / 359.58 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 78.50 | not / - / - |
| 72 | C4P best + stop ihs=0.1;sg=5 | 20.92 | 5.53 | 3.26 | 3.00 / 79.16 | 42.00 / 362.54 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 96.50 | not / - / - |
| 71 | C2P best + stop ihs=0.3;sg=5 | 19.21 | 5.77 | 2.72 | 3.00 / 83.33 | 38.00 / 400.62 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 85.50 | not / - / - |
| 70 | C2P best + stop ihs=0.1;sg=5 | 18.34 | 6.13 | 2.55 | 3.00 / 79.16 | 34.50 / 440.37 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 105.00 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 1.75 (1.66 - 1.86) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 4.82 (4.53 - 5.09); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 5 days (the longest of the 4 phases: [2, 2, 5, 2]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 752.79 | - | - | 43.94 | - | 5.83 | 6.24 | - |
| 73 | C4P best + stop ihs=0.3;sg=5 | 655.97 | 94.00 | -289.27 .. 23.19 | 24.89 (43.94) | -28.82 .. 7.90 | 3.67 | 5.82 (6.24) | not |
| 72 | C4P best + stop ihs=0.1;sg=5 | 664.58 | 92.00 | -279.68 .. 60.69 | 23.70 (43.94) | -30.78 .. 4.88 | 3.26 | 5.28 (6.24) | not |
| 71 | C2P best + stop ihs=0.3;sg=5 | 629.71 | 89.70 | -260.00 .. 60.55 | 22.96 (43.94) | -34.19 .. -1.87 | 2.72 | 5.18 (6.24) | not |
| 70 | C2P best + stop ihs=0.1;sg=5 | 665.85 | 86.10 | -247.68 .. 85.94 | 20.74 (43.94) | -36.12 .. -3.87 | 2.55 | 4.72 (6.24) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 45 | OFF | 57.28 | 103.98 | 37.29 | 92.01 / 69.85 / 56.59 | 7.50 / -439.27 / -64.78 | 833.50 / -7824.75 | 43.94 (5000.00) |
| 73 | C4P best + stop ihs=0.3;sg=5 | 54.56 | 101.51 | 18.29 | 0.28 / 0.03 / 0.00 | 3.00 / -174.62 / -61.17 | 78.50 / -1166.32 | 24.89 (5164.12) |
| 72 | C4P best + stop ihs=0.1;sg=5 | 56.33 | 101.00 | 17.56 | 0.20 / 0.03 / 0.00 | 3.50 / -200.29 / -61.17 | 96.50 / -1303.81 | 23.70 (5097.29) |
| 71 | C2P best + stop ihs=0.3;sg=5 | 59.25 | 116.56 | 16.10 | 0.28 / 0.03 / 0.00 | 6.00 / -389.46 / -73.96 | 85.50 / -1427.45 | 22.96 (5379.51) |
| 70 | C2P best + stop ihs=0.1;sg=5 | 60.65 | 115.24 | 15.31 | 0.20 / 0.03 / 0.00 | 6.50 / -415.14 / -73.96 | 105.00 / -1596.87 | 20.74 (5087.57) |

