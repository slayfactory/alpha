# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 70.78 | 7.10 | 7.28 | 3.00 / 100.00 | 45.50 / 211.79 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 1922.50 | - / - / - |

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
| OFF (no stop) | - | 1922.50 | 1.17 / 3.83 / 14.63 | 29.35 / 44.03 / 73.38 / 146.75 | 27.26 / 40.88 / 68.14 / 136.28 | !10x | 70.78 | 7.10 | 7.28 |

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
| 82 | OFF | 70.78 | 7.10 | 7.28 | 3.00 / 100.00 | 45.50 / 211.79 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 1922.50 | - / - / - |
| 110 | C4P best + stop ihs=0.3;sg=5 | 30.22 | 7.96 | 3.29 | 3.00 / 83.33 | 32.00 / 394.66 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 180.50 | not / - / - |
| 109 | C4P best + stop ihs=0.1;sg=5 | 29.23 | 8.01 | 3.16 | 3.00 / 79.16 | 29.50 / 399.70 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 232.50 | not / - / - |
| 108 | C2P best + stop ihs=0.3;sg=5 | 28.46 | 7.76 | 3.11 | 3.00 / 75.00 | 32.00 / 338.14 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 195.00 | not / - / - |
| 107 | C2P best + stop ihs=0.1;sg=5 | 27.09 | 7.82 | 2.95 | 3.00 / 75.00 | 30.00 / 348.02 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 250.00 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 1.47 (1.35 - 1.57) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 5.40 (5.16 - 5.58); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 5 days (the longest of the 4 phases: [2, 1, 5, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 972.85 | - | - | 70.78 | - | 7.28 | 8.22 | - |
| 110 | C4P best + stop ihs=0.3;sg=5 | 930.47 | 82.00 | -448.03 .. 208.29 | 31.60 (70.78) | -52.39 .. 1.90 | 3.29 | 6.42 (8.22) | not |
| 109 | C4P best + stop ihs=0.1;sg=5 | 930.38 | 80.70 | -442.27 .. 222.09 | 30.56 (70.78) | -54.06 .. 0.94 | 3.16 | 6.22 (8.22) | not |
| 108 | C2P best + stop ihs=0.3;sg=5 | 862.62 | 81.20 | -355.21 .. 222.20 | 32.09 (70.78) | -53.89 .. -4.62 | 3.11 | 4.67 (8.22) | not |
| 107 | C2P best + stop ihs=0.1;sg=5 | 866.93 | 79.90 | -354.17 .. 231.00 | 30.41 (70.78) | -55.61 .. -7.13 | 2.95 | 4.40 (8.22) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 53.47 | 107.82 | 59.37 | 90.05 / 65.29 / 52.68 | 12.50 / -791.63 / -73.38 | 1922.50 / -17022.57 | 70.78 (7000.00) |
| 110 | C4P best + stop ihs=0.3;sg=5 | 62.27 | 104.25 | 25.73 | 0.60 / 0.03 / 0.00 | 6.50 / -420.41 / -73.17 | 180.50 / -2288.80 | 31.60 (7580.21) |
| 109 | C4P best + stop ihs=0.1;sg=5 | 64.17 | 103.91 | 24.79 | 0.55 / 0.03 / 0.00 | 6.50 / -418.84 / -73.17 | 232.50 / -2641.37 | 30.56 (7580.95) |
| 108 | C2P best + stop ihs=0.3;sg=5 | 62.77 | 103.56 | 24.25 | 0.61 / 0.03 / 0.00 | 11.50 / -777.14 / -80.52 | 195.00 / -2678.96 | 32.09 (8176.49) |
| 107 | C2P best + stop ihs=0.1;sg=5 | 64.87 | 105.44 | 22.99 | 0.56 / 0.03 / 0.00 | 11.50 / -775.57 / -80.48 | 250.00 / -3084.89 | 30.41 (8135.75) |

## Host H-H

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 46.65 | 5.36 | 6.73 | 3.00 / 100.00 | 50.00 / 233.16 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 833.50 | - / - / - |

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
| OFF (no stop) | - | 833.50 | 1.16 / 4.29 / 13.59 | 27.28 / 40.92 / 68.19 / 136.39 | 26.14 / 39.21 / 65.35 / 130.71 | !10x | 46.65 | 5.36 | 6.73 |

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
| 82 | OFF | 46.65 | 5.36 | 6.73 | 3.00 / 100.00 | 50.00 / 233.16 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 833.50 | - / - / - |
| 110 | C4P best + stop ihs=0.3;sg=5 | 25.28 | 4.87 | 4.43 | 3.00 / 87.50 | 45.00 / 298.59 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 81.00 | not / - / - |
| 109 | C4P best + stop ihs=0.1;sg=5 | 24.89 | 4.89 | 4.39 | 3.00 / 87.50 | 44.50 / 309.16 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 99.50 | not / - / - |
| 108 | C2P best + stop ihs=0.3;sg=5 | 22.79 | 5.03 | 3.75 | 3.00 / 83.33 | 40.00 / 350.74 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 88.00 | not / - / - |
| 107 | C2P best + stop ihs=0.1;sg=5 | 22.29 | 5.16 | 3.65 | 3.00 / 83.33 | 38.50 / 366.72 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 107.00 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 1.59 (1.14 - 2.03) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 4.99 (4.78 - 5.14); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 4 / 0 / 0 of 4 books.
- OFF's max-drawdown episode: 5 days (the longest of the 4 phases: [2, 2, 5, 2]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 716.66 | - | - | 46.65 | - | 6.73 | 7.16 | - |
| 110 | C4P best + stop ihs=0.3;sg=5 | 597.20 | 97.80 | -284.66 .. -70.01 | 30.34 (46.65) | -25.19 .. 8.73 | 4.43 | 7.11 (7.16) | not |
| 109 | C4P best + stop ihs=0.1;sg=5 | 600.22 | 97.50 | -280.58 .. -64.03 | 29.71 (46.65) | -25.96 .. 6.75 | 4.39 | 6.72 (7.16) | not |
| 108 | C2P best + stop ihs=0.3;sg=5 | 560.23 | 95.20 | -274.06 .. -4.25 | 29.15 (46.65) | -32.74 .. 0.99 | 3.75 | 6.20 (7.16) | not |
| 107 | C2P best + stop ihs=0.1;sg=5 | 575.55 | 95.30 | -269.26 .. -2.57 | 27.75 (46.65) | -33.40 .. 0.47 | 3.65 | 6.04 (7.16) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 54.83 | 104.08 | 39.72 | 92.01 / 69.85 / 56.59 | 5.50 / -330.92 / -65.30 | 833.50 / -7564.80 | 46.65 (5000.00) |
| 110 | C4P best + stop ihs=0.3;sg=5 | 47.58 | 101.95 | 22.10 | 0.31 / 0.03 / 0.00 | 2.50 / -144.85 / -60.55 | 81.00 / -1034.88 | 30.34 (5400.11) |
| 109 | C4P best + stop ihs=0.1;sg=5 | 48.22 | 101.95 | 21.74 | 0.23 / 0.03 / 0.00 | 2.50 / -144.85 / -60.55 | 99.50 / -1130.35 | 29.71 (5372.94) |
| 108 | C2P best + stop ihs=0.3;sg=5 | 51.93 | 104.39 | 19.89 | 0.31 / 0.03 / 0.00 | 5.50 / -369.98 / -77.37 | 88.00 / -1286.73 | 29.15 (5756.51) |
| 107 | C2P best + stop ihs=0.1;sg=5 | 51.97 | 104.02 | 19.48 | 0.23 / 0.03 / 0.00 | 5.50 / -369.98 / -77.37 | 107.00 / -1426.80 | 27.75 (5603.33) |

