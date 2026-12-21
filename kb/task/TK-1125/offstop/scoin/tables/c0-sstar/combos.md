# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 82.23 | 6.41 | 10.90 | 3.00 / 100.00 | 48.50 / 198.66 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 1884.00 | - / - / - |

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
| OFF (no stop) | - | 1884.00 | 1.04 / 3.50 / 14.32 | 28.74 / 43.11 / 71.85 / 143.70 | 27.39 / 41.09 / 68.48 / 136.96 | !10x | 82.23 | 6.41 | 10.90 |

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
| 8 | OFF | 82.23 | 6.41 | 10.90 | 3.00 / 100.00 | 48.50 / 198.66 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 1884.00 | - / - / - |
| 36 | C4P best + stop ihs=0.3;sg=5 | 37.72 | 5.64 | 5.48 | 3.00 / 83.33 | 39.50 / 322.65 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 167.00 | not / - / - |
| 35 | C4P best + stop ihs=0.1;sg=5 | 37.36 | 5.61 | 5.09 | 3.00 / 83.33 | 36.50 / 334.35 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 216.00 | not / - / - |
| 34 | C2P best + stop ihs=0.3;sg=5 | 36.19 | 6.53 | 4.83 | 3.00 / 79.16 | 39.00 / 317.40 | 0.00 | 0.00 / 0.00 / 0.00 / 6.50 | 0.00 | 187.50 | not / - / - |
| 33 | C2P best + stop ihs=0.1;sg=5 | 35.28 | 6.50 | 4.44 | 3.00 / 79.16 | 37.50 / 325.44 | 0.00 | 0.00 / 0.00 / 0.00 / 6.50 | 0.00 | 238.00 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 2.38 (2.09 - 2.69) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 7.62 (7.38 - 7.88); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 5 days (the longest of the 4 phases: [5, 2, 5, 2]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 754.86 | - | - | 82.23 | - | 10.90 | 11.30 | - |
| 36 | C4P best + stop ihs=0.3;sg=5 | 671.69 | 78.30 | -357.12 .. 151.34 | 42.39 (82.23) | -58.94 .. -2.36 | 5.48 | 7.74 (11.30) | not |
| 35 | C4P best + stop ihs=0.1;sg=5 | 710.82 | 76.40 | -348.33 .. 197.16 | 39.67 (82.23) | -59.18 .. -2.12 | 5.09 | 7.82 (11.30) | not |
| 34 | C2P best + stop ihs=0.3;sg=5 | 750.89 | 75.00 | -266.52 .. 195.26 | 36.38 (82.23) | -61.44 .. -8.56 | 4.83 | 6.16 (11.30) | not |
| 33 | C2P best + stop ihs=0.1;sg=5 | 782.25 | 71.60 | -265.53 .. 234.29 | 34.04 (82.23) | -62.76 .. -9.11 | 4.44 | 6.20 (11.30) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 50.64 | 111.72 | 69.96 | 89.96 / 65.36 / 52.78 | 10.50 / -642.36 / -71.23 | 1884.00 / -15344.64 | 82.23 (7000.00) |
| 36 | C4P best + stop ihs=0.3;sg=5 | 55.67 | 109.06 | 31.92 | 0.51 / 0.03 / 0.00 | 7.00 / -482.77 / -75.18 | 167.00 / -2316.09 | 42.39 (8428.61) |
| 35 | C4P best + stop ihs=0.1;sg=5 | 57.14 | 108.46 | 31.87 | 0.46 / 0.03 / 0.00 | 7.00 / -482.34 / -75.18 | 216.00 / -2517.57 | 39.67 (7964.62) |
| 34 | C2P best + stop ihs=0.3;sg=5 | 55.70 | 123.31 | 30.56 | 0.51 / 0.03 / 0.00 | 12.00 / -826.34 / -79.95 | 187.50 / -2777.27 | 36.38 (7539.55) |
| 33 | C2P best + stop ihs=0.1;sg=5 | 56.42 | 118.09 | 30.35 | 0.47 / 0.03 / 0.00 | 12.00 / -820.34 / -79.42 | 238.00 / -3060.84 | 34.04 (7237.34) |

## Host H-H

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 49.42 | 4.80 | 9.15 | 3.00 / 100.00 | 49.50 / 225.81 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 807.00 | - / - / - |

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
| OFF (no stop) | - | 807.00 | 1.05 / 3.71 / 13.82 | 27.73 / 41.60 / 69.33 / 138.66 | 26.28 / 39.41 / 65.69 / 131.38 | !10x | 49.42 | 4.80 | 9.15 |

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
| 8 | OFF | 49.42 | 4.80 | 9.15 | 3.00 / 100.00 | 49.50 / 225.81 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 807.00 | - / - / - |
| 36 | C4P best + stop ihs=0.3;sg=5 | 27.69 | 4.05 | 6.01 | 3.00 / 87.50 | 48.50 / 280.20 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 74.00 | not / - / - |
| 35 | C4P best + stop ihs=0.1;sg=5 | 27.53 | 3.99 | 5.99 | 3.00 / 87.50 | 49.50 / 280.20 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 92.50 | not / - / - |
| 34 | C2P best + stop ihs=0.3;sg=5 | 24.14 | 4.06 | 4.98 | 3.00 / 83.33 | 45.50 / 290.11 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 81.00 | not / - / - |
| 33 | C2P best + stop ihs=0.1;sg=5 | 24.24 | 4.09 | 4.95 | 3.00 / 83.33 | 43.00 / 296.62 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 101.00 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 2.31 (2.11 - 2.48) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 6.18 (6.09 - 6.19); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 2 / 2 / 0 of 4 books.
- OFF's max-drawdown episode: 9 days (the longest of the 4 phases: [9, 2, 2, 2]) against the bootstrap block of 5 days - **the block is shorter than the episode: a draw cuts it**.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 573.26 | - | - | 49.42 | - | 9.15 | 10.37 | - |
| 36 | C4P best + stop ihs=0.3;sg=5 | 471.20 | 96.00 | -231.64 .. -15.05 | 33.69 (49.42) | -28.65 .. 4.39 | 6.01 | 7.59 (10.37) | not |
| 35 | C4P best + stop ihs=0.1;sg=5 | 467.30 | 96.50 | -234.18 .. -18.60 | 33.77 (49.42) | -28.11 .. 4.69 | 5.99 | 7.77 (10.37) | not |
| 34 | C2P best + stop ihs=0.3;sg=5 | 484.22 | 89.20 | -198.52 .. 59.03 | 28.58 (49.42) | -35.60 .. -2.50 | 4.98 | 5.96 (10.37) | not |
| 33 | C2P best + stop ihs=0.1;sg=5 | 488.74 | 90.10 | -201.78 .. 44.44 | 28.43 (49.42) | -35.28 .. -2.70 | 4.95 | 5.99 (10.37) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 56.05 | 103.27 | 42.07 | 91.90 / 69.62 / 56.37 | 5.50 / -313.41 / -63.85 | 807.00 / -6794.98 | 49.42 (5000.00) |
| 36 | C4P best + stop ihs=0.3;sg=5 | 49.87 | 109.52 | 23.85 | 0.28 / 0.03 / 0.00 | 2.50 / -159.99 / -60.74 | 74.00 / -1138.91 | 33.69 (5474.73) |
| 35 | C4P best + stop ihs=0.1;sg=5 | 50.27 | 108.49 | 23.60 | 0.23 / 0.03 / 0.00 | 2.50 / -159.99 / -60.25 | 92.50 / -1175.20 | 33.77 (5520.48) |
| 34 | C2P best + stop ihs=0.3;sg=5 | 52.22 | 111.75 | 20.80 | 0.28 / 0.03 / 0.00 | 5.50 / -375.12 / -73.88 | 81.00 / -1404.02 | 28.58 (5327.52) |
| 33 | C2P best + stop ihs=0.1;sg=5 | 52.57 | 110.52 | 20.90 | 0.23 / 0.03 / 0.00 | 5.50 / -371.18 / -72.75 | 101.00 / -1470.78 | 28.43 (5278.31) |

