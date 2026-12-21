# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 94.97 | 6.37 | 9.45 | 3.00 / 100.00 | 49.50 / 211.46 | 0.00 | 0.00 / 0.00 / 0.00 / 7.50 | 0.00 | 2040.50 | - / - / - |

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
| OFF (no stop) | - | 2040.50 | 1.06 / 3.57 / 14.32 | 28.74 / 43.11 / 71.85 / 143.70 | 27.39 / 41.09 / 68.48 / 136.96 | !10x | 94.97 | 6.37 | 9.45 |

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
| 8 | OFF | 94.97 | 6.37 | 9.45 | 3.00 / 100.00 | 49.50 / 211.46 | 0.00 | 0.00 / 0.00 / 0.00 / 7.50 | 0.00 | 2040.50 | - / - / - |
| 34 | C2P best + stop ihs=0.3;sg=5 | 39.41 | 7.69 | 4.54 | 3.00 / 79.16 | 35.00 / 338.69 | 0.00 | 0.00 / 0.00 / 0.00 / 8.50 | 0.00 | 206.50 | not / - / - |
| 33 | C2P best + stop ihs=0.1;sg=5 | 39.02 | 7.39 | 4.33 | 3.00 / 79.16 | 36.00 / 342.70 | 0.00 | 0.00 / 0.00 / 0.00 / 8.50 | 0.00 | 265.50 | not / - / - |
| 35 | C4P best + stop ihs=0.1;sg=5 | 38.48 | 7.55 | 4.16 | 3.00 / 83.33 | 36.00 / 367.11 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 245.50 | not / - / - |
| 36 | C4P best + stop ihs=0.3;sg=5 | 38.81 | 7.59 | 4.11 | 3.00 / 83.33 | 36.50 / 367.87 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 186.50 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 2.62 (2.33 - 3.01) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 5.60 (5.35 - 5.78); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 5 days (the longest of the 4 phases: [1, 1, 5, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 995.80 | - | - | 94.97 | - | 9.45 | 11.97 | - |
| 34 | C2P best + stop ihs=0.3;sg=5 | 882.88 | 62.50 | -229.91 .. 406.83 | 44.45 (94.97) | -72.60 .. -21.55 | 4.54 | 6.67 (11.97) | not |
| 33 | C2P best + stop ihs=0.1;sg=5 | 886.52 | 59.90 | -237.92 .. 451.46 | 43.83 (94.97) | -73.28 .. -21.58 | 4.33 | 7.03 (11.97) | not |
| 35 | C4P best + stop ihs=0.1;sg=5 | 961.33 | 57.00 | -327.64 .. 463.42 | 39.86 (94.97) | -75.02 .. -15.10 | 4.16 | 8.42 (11.97) | not |
| 36 | C4P best + stop ihs=0.3;sg=5 | 961.38 | 57.80 | -329.85 .. 429.00 | 40.20 (94.97) | -75.10 .. -15.92 | 4.11 | 7.93 (11.97) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 48.83 | 107.72 | 82.62 | 89.91 / 64.60 / 52.02 | 10.50 / -642.36 / -71.23 | 2040.50 / -16804.43 | 94.97 (7000.00) |
| 34 | C2P best + stop ihs=0.3;sg=5 | 60.28 | 106.35 | 31.24 | 0.88 / 0.08 / 0.01 | 15.00 / -999.06 / -79.95 | 206.50 / -3037.89 | 44.45 (8459.20) |
| 33 | C2P best + stop ihs=0.1;sg=5 | 60.89 | 106.71 | 30.58 | 0.85 / 0.08 / 0.01 | 15.00 / -993.06 / -79.42 | 265.50 / -3409.48 | 43.83 (8424.52) |
| 35 | C4P best + stop ihs=0.1;sg=5 | 59.95 | 105.53 | 32.01 | 0.79 / 0.08 / 0.01 | 10.00 / -639.91 / -75.18 | 245.50 / -2847.37 | 39.86 (7768.84) |
| 36 | C4P best + stop ihs=0.3;sg=5 | 58.48 | 105.87 | 32.30 | 0.83 / 0.08 / 0.01 | 10.00 / -645.47 / -75.18 | 186.50 / -2531.89 | 40.20 (7768.44) |

## Host H-H

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 60.80 | 5.19 | 8.72 | 3.00 / 100.00 | 52.00 / 230.60 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 866.50 | - / - / - |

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
| OFF (no stop) | - | 866.50 | 1.08 / 3.64 / 13.82 | 27.73 / 41.60 / 69.33 / 138.66 | 26.28 / 39.41 / 65.69 / 131.38 | !10x | 60.80 | 5.19 | 8.72 |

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
| 8 | OFF | 60.80 | 5.19 | 8.72 | 3.00 / 100.00 | 52.00 / 230.60 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 866.50 | - / - / - |
| 36 | C4P best + stop ihs=0.3;sg=5 | 29.57 | 5.54 | 4.44 | 3.00 / 91.67 | 47.50 / 348.61 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 82.50 | not / - / - |
| 35 | C4P best + stop ihs=0.1;sg=5 | 29.47 | 5.50 | 4.43 | 3.00 / 91.67 | 48.50 / 352.93 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 103.00 | not / - / - |
| 34 | C2P best + stop ihs=0.3;sg=5 | 27.01 | 5.36 | 4.31 | 3.00 / 83.33 | 42.50 / 366.13 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 89.50 | not / - / - |
| 33 | C2P best + stop ihs=0.1;sg=5 | 26.90 | 5.33 | 4.28 | 3.00 / 83.33 | 42.00 / 368.64 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 111.50 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 2.08 (1.47 - 2.60) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 4.88 (4.65 - 5.18); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 2 days (the longest of the 4 phases: [2, 2, 2, 2]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 732.54 | - | - | 60.80 | - | 8.72 | 9.60 | - |
| 36 | C4P best + stop ihs=0.3;sg=5 | 679.76 | 90.20 | -215.55 .. 112.01 | 31.87 (60.80) | -41.87 .. -7.07 | 4.44 | 8.40 (9.60) | not |
| 35 | C4P best + stop ihs=0.1;sg=5 | 675.85 | 90.30 | -219.70 .. 97.68 | 31.94 (60.80) | -41.38 .. -6.43 | 4.43 | 8.67 (9.60) | not |
| 34 | C2P best + stop ihs=0.3;sg=5 | 641.19 | 83.20 | -186.96 .. 145.55 | 30.85 (60.80) | -47.20 .. -12.00 | 4.31 | 7.40 (9.60) | not |
| 33 | C2P best + stop ihs=0.1;sg=5 | 637.29 | 84.60 | -188.27 .. 120.69 | 30.92 (60.80) | -46.99 .. -11.32 | 4.28 | 7.59 (9.60) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 49.59 | 103.70 | 52.54 | 91.82 / 69.21 / 55.97 | 5.50 / -313.41 / -63.85 | 866.50 / -7328.05 | 60.80 (5000.00) |
| 36 | C4P best + stop ihs=0.3;sg=5 | 51.67 | 104.97 | 25.32 | 0.55 / 0.05 / 0.00 | 3.00 / -172.27 / -60.74 | 82.50 / -1231.14 | 31.87 (4849.41) |
| 35 | C4P best + stop ihs=0.1;sg=5 | 51.16 | 105.21 | 25.16 | 0.50 / 0.05 / 0.00 | 3.00 / -170.30 / -60.25 | 103.00 / -1283.22 | 31.94 (4877.42) |
| 34 | C2P best + stop ihs=0.3;sg=5 | 54.55 | 120.06 | 22.15 | 0.58 / 0.05 / 0.00 | 6.50 / -428.34 / -73.88 | 89.50 / -1496.25 | 30.85 (5141.04) |
| 33 | C2P best + stop ihs=0.1;sg=5 | 53.72 | 118.32 | 22.05 | 0.53 / 0.05 / 0.00 | 6.50 / -424.40 / -72.75 | 111.50 / -1578.81 | 30.92 (5172.58) |

