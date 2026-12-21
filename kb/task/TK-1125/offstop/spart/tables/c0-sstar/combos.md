# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 82.38 | 6.35 | 8.19 | 3.00 / 100.00 | 50.00 / 209.11 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 1922.50 | - / - / - |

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
| OFF (no stop) | - | 1922.50 | 1.07 / 3.55 / 14.32 | 28.74 / 43.11 / 71.85 / 143.70 | 27.39 / 41.09 / 68.48 / 136.96 | !10x | 82.38 | 6.35 | 8.19 |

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
| 8 | OFF | 82.38 | 6.35 | 8.19 | 3.00 / 100.00 | 50.00 / 209.11 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 1922.50 | - / - / - |
| 34 | C2P best + stop ihs=0.3;sg=5 | 30.47 | 7.48 | 3.57 | 3.00 / 75.00 | 34.50 / 378.28 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 191.00 | not / - / - |
| 36 | C4P best + stop ihs=0.3;sg=5 | 31.95 | 7.66 | 3.40 | 3.00 / 83.33 | 33.50 / 388.27 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 174.00 | not / - / - |
| 35 | C4P best + stop ihs=0.1;sg=5 | 31.22 | 7.65 | 3.40 | 3.00 / 83.33 | 34.50 / 393.06 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 228.50 | not / - / - |
| 33 | C2P best + stop ihs=0.1;sg=5 | 29.62 | 7.39 | 3.23 | 3.00 / 75.00 | 34.00 / 383.29 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 247.50 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 2.54 (2.27 - 2.95) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 5.49 (5.32 - 5.71); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 5 days (the longest of the 4 phases: [1, 1, 5, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 998.08 | - | - | 82.38 | - | 8.19 | 10.34 | - |
| 34 | C2P best + stop ihs=0.3;sg=5 | 884.64 | 61.50 | -211.47 .. 423.20 | 34.37 (82.38) | -68.79 .. -19.48 | 3.57 | 5.22 (10.34) | not |
| 36 | C4P best + stop ihs=0.3;sg=5 | 965.53 | 59.10 | -332.69 .. 446.38 | 33.03 (82.38) | -67.60 .. -11.25 | 3.40 | 7.05 (10.34) | not |
| 35 | C4P best + stop ihs=0.1;sg=5 | 965.48 | 58.20 | -324.61 .. 469.80 | 32.27 (82.38) | -68.37 .. -12.36 | 3.40 | 6.87 (10.34) | not |
| 33 | C2P best + stop ihs=0.1;sg=5 | 890.62 | 56.60 | -211.96 .. 492.52 | 33.19 (82.38) | -69.56 .. -20.58 | 3.23 | 5.23 (10.34) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 49.05 | 107.72 | 70.25 | 90.05 / 65.16 / 52.68 | 10.50 / -642.36 / -71.23 | 1922.50 / -15888.29 | 82.38 (7000.00) |
| 34 | C2P best + stop ihs=0.3;sg=5 | 61.89 | 107.26 | 24.74 | 0.55 / 0.03 / 0.00 | 12.00 / -826.34 / -79.95 | 191.00 / -2861.05 | 34.37 (8179.64) |
| 36 | C4P best + stop ihs=0.3;sg=5 | 61.22 | 105.93 | 26.60 | 0.53 / 0.03 / 0.00 | 7.00 / -482.77 / -75.18 | 174.00 / -2374.35 | 33.03 (7494.37) |
| 35 | C4P best + stop ihs=0.1;sg=5 | 62.80 | 104.72 | 26.25 | 0.48 / 0.03 / 0.00 | 7.00 / -482.34 / -75.18 | 228.50 / -2640.27 | 32.27 (7494.80) |
| 33 | C2P best + stop ihs=0.1;sg=5 | 64.37 | 105.97 | 23.83 | 0.50 / 0.03 / 0.00 | 12.00 / -820.34 / -79.42 | 247.50 / -3202.26 | 33.19 (8124.77) |

## Host H-H

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 52.58 | 5.23 | 7.78 | 3.00 / 100.00 | 52.00 / 229.12 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 833.50 | - / - / - |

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
| OFF (no stop) | - | 833.50 | 1.07 / 3.63 / 13.82 | 27.73 / 41.60 / 69.33 / 138.66 | 26.28 / 39.41 / 65.69 / 131.38 | !10x | 52.58 | 5.23 | 7.78 |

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
| 8 | OFF | 52.58 | 5.23 | 7.78 | 3.00 / 100.00 | 52.00 / 229.12 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 833.50 | - / - / - |
| 36 | C4P best + stop ihs=0.3;sg=5 | 26.42 | 5.60 | 4.04 | 3.00 / 83.33 | 45.00 / 361.36 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 78.50 | not / - / - |
| 35 | C4P best + stop ihs=0.1;sg=5 | 26.29 | 5.57 | 4.03 | 3.00 / 83.33 | 46.00 / 362.54 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 97.50 | not / - / - |
| 34 | C2P best + stop ihs=0.3;sg=5 | 23.03 | 5.48 | 3.60 | 3.00 / 83.33 | 40.00 / 370.76 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 85.50 | not / - / - |
| 33 | C2P best + stop ihs=0.1;sg=5 | 22.91 | 5.44 | 3.57 | 3.00 / 83.33 | 39.00 / 370.77 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 106.00 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 1.76 (1.24 - 2.24) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 5.15 (5.14 - 5.24); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 2 days (the longest of the 4 phases: [2, 2, 2, 2]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 732.54 | - | - | 52.58 | - | 7.78 | 8.49 | - |
| 36 | C4P best + stop ihs=0.3;sg=5 | 684.47 | 89.90 | -217.35 .. 129.47 | 28.27 (52.58) | -36.48 .. 0.52 | 4.04 | 7.78 (8.49) | not |
| 35 | C4P best + stop ihs=0.1;sg=5 | 680.57 | 90.20 | -220.38 .. 105.86 | 28.30 (52.58) | -36.03 .. 0.95 | 4.03 | 7.81 (8.49) | not |
| 34 | C2P best + stop ihs=0.3;sg=5 | 645.91 | 79.90 | -188.64 .. 151.74 | 26.12 (52.58) | -41.15 .. -7.48 | 3.60 | 6.21 (8.49) | not |
| 33 | C2P best + stop ihs=0.1;sg=5 | 642.00 | 81.80 | -192.16 .. 136.54 | 26.14 (52.58) | -41.08 .. -7.80 | 3.57 | 6.68 (8.49) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 52.10 | 103.94 | 45.24 | 92.01 / 69.72 / 56.59 | 5.50 / -313.41 / -63.85 | 833.50 / -6999.34 | 52.58 (5000.00) |
| 36 | C4P best + stop ihs=0.3;sg=5 | 52.79 | 104.15 | 22.60 | 0.27 / 0.03 / 0.00 | 2.50 / -159.99 / -60.74 | 78.50 / -1167.62 | 28.27 (4816.00) |
| 35 | C4P best + stop ihs=0.1;sg=5 | 53.16 | 103.12 | 22.38 | 0.20 / 0.03 / 0.00 | 2.50 / -159.99 / -60.25 | 97.50 / -1212.63 | 28.30 (4843.63) |
| 34 | C2P best + stop ihs=0.3;sg=5 | 56.73 | 117.86 | 19.19 | 0.27 / 0.03 / 0.00 | 5.50 / -375.12 / -73.88 | 85.50 / -1432.73 | 26.12 (5103.51) |
| 33 | C2P best + stop ihs=0.1;sg=5 | 56.06 | 116.18 | 19.04 | 0.20 / 0.03 / 0.00 | 5.50 / -371.18 / -72.75 | 106.00 / -1508.21 | 26.14 (5134.59) |

