# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 85.51 | 6.42 | 8.50 | 3.00 / 100.00 | 48.50 / 210.87 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 1981.50 | - / - / - |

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
| OFF (no stop) | - | 1981.50 | 1.05 / 3.49 / 14.32 | 28.74 / 43.11 / 71.85 / 143.70 | 27.39 / 41.09 / 68.48 / 136.96 | !10x | 85.51 | 6.42 | 8.50 |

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
| 8 | OFF | 85.51 | 6.42 | 8.50 | 3.00 / 100.00 | 48.50 / 210.87 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 1981.50 | - / - / - |
| 34 | C2P best + stop ihs=0.3;sg=5 | 33.55 | 7.37 | 3.91 | 3.00 / 75.00 | 36.00 / 339.24 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 200.00 | not / - / - |
| 35 | C4P best + stop ihs=0.1;sg=5 | 34.30 | 7.53 | 3.72 | 3.00 / 83.33 | 36.00 / 369.01 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 237.00 | not / - / - |
| 36 | C4P best + stop ihs=0.3;sg=5 | 35.04 | 7.55 | 3.72 | 3.00 / 83.33 | 36.50 / 368.20 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 181.00 | not / - / - |
| 33 | C2P best + stop ihs=0.1;sg=5 | 32.75 | 7.31 | 3.57 | 3.00 / 75.00 | 35.50 / 342.80 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 257.00 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 2.40 (2.23 - 2.77) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 5.83 (5.49 - 6.08); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 5 days (the longest of the 4 phases: [1, 1, 5, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 995.80 | - | - | 85.51 | - | 8.50 | 10.70 | - |
| 34 | C2P best + stop ihs=0.3;sg=5 | 882.88 | 67.00 | -241.15 .. 396.65 | 37.84 (85.51) | -69.07 .. -15.29 | 3.91 | 6.09 (10.70) | not |
| 35 | C4P best + stop ihs=0.1;sg=5 | 961.33 | 59.50 | -337.35 .. 457.58 | 35.53 (85.51) | -68.59 .. -8.24 | 3.72 | 7.75 (10.70) | not |
| 36 | C4P best + stop ihs=0.3;sg=5 | 961.38 | 60.50 | -342.79 .. 406.67 | 36.29 (85.51) | -67.98 .. -7.93 | 3.72 | 7.66 (10.70) | not |
| 33 | C2P best + stop ihs=0.1;sg=5 | 884.05 | 62.50 | -245.47 .. 453.90 | 36.88 (85.51) | -69.41 .. -15.63 | 3.57 | 6.15 (10.70) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 48.52 | 107.72 | 73.24 | 89.98 / 64.88 / 52.34 | 10.50 / -642.36 / -71.23 | 1981.50 / -16156.47 | 85.51 (7000.00) |
| 34 | C2P best + stop ihs=0.3;sg=5 | 58.99 | 107.55 | 27.54 | 0.58 / 0.03 / 0.00 | 12.00 / -826.34 / -79.95 | 200.00 / -2913.56 | 37.84 (8459.20) |
| 35 | C4P best + stop ihs=0.1;sg=5 | 60.36 | 105.52 | 28.55 | 0.53 / 0.03 / 0.00 | 7.00 / -482.34 / -75.18 | 237.00 / -2694.00 | 35.53 (7768.84) |
| 36 | C4P best + stop ihs=0.3;sg=5 | 59.03 | 106.34 | 28.99 | 0.57 / 0.03 / 0.00 | 7.00 / -482.77 / -75.18 | 181.00 / -2419.64 | 36.29 (7768.44) |
| 33 | C2P best + stop ihs=0.1;sg=5 | 61.05 | 106.69 | 26.68 | 0.54 / 0.03 / 0.00 | 12.00 / -820.34 / -79.42 | 257.00 / -3256.11 | 36.88 (8448.06) |

## Host H-H

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 53.65 | 5.20 | 7.95 | 3.00 / 100.00 | 51.50 / 230.58 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 845.50 | - / - / - |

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
| OFF (no stop) | - | 845.50 | 1.07 / 3.60 / 13.82 | 27.73 / 41.60 / 69.33 / 138.66 | 26.28 / 39.41 / 65.69 / 131.38 | !10x | 53.65 | 5.20 | 7.95 |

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
| 8 | OFF | 53.65 | 5.20 | 7.95 | 3.00 / 100.00 | 51.50 / 230.58 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 845.50 | - / - / - |
| 36 | C4P best + stop ihs=0.3;sg=5 | 27.46 | 5.56 | 4.23 | 3.00 / 87.50 | 46.50 / 350.98 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 80.50 | not / - / - |
| 35 | C4P best + stop ihs=0.1;sg=5 | 27.35 | 5.53 | 4.22 | 3.00 / 87.50 | 47.50 / 352.93 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 101.00 | not / - / - |
| 34 | C2P best + stop ihs=0.3;sg=5 | 23.93 | 5.39 | 3.85 | 3.00 / 83.33 | 41.50 / 368.72 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 87.50 | not / - / - |
| 33 | C2P best + stop ihs=0.1;sg=5 | 23.82 | 5.36 | 3.83 | 3.00 / 83.33 | 40.00 / 369.51 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 109.50 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 1.60 (1.17 - 2.09) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 5.15 (5.12 - 5.19); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 2 days (the longest of the 4 phases: [2, 2, 2, 2]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 732.54 | - | - | 53.65 | - | 7.95 | 8.37 | - |
| 36 | C4P best + stop ihs=0.3;sg=5 | 680.97 | 90.40 | -225.92 .. 112.01 | 29.54 (53.65) | -36.47 .. 1.78 | 4.23 | 7.88 (8.37) | not |
| 35 | C4P best + stop ihs=0.1;sg=5 | 677.07 | 90.70 | -231.81 .. 97.87 | 29.59 (53.65) | -36.26 .. 2.28 | 4.22 | 8.13 (8.37) | not |
| 34 | C2P best + stop ihs=0.3;sg=5 | 642.40 | 84.00 | -195.07 .. 131.59 | 27.28 (53.65) | -41.29 .. -6.13 | 3.85 | 6.30 (8.37) | not |
| 33 | C2P best + stop ihs=0.1;sg=5 | 638.50 | 85.00 | -198.87 .. 118.32 | 27.33 (53.65) | -41.09 .. -6.39 | 3.83 | 6.47 (8.37) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 8 | OFF | 51.78 | 103.70 | 46.31 | 91.94 / 69.60 / 56.34 | 5.50 / -313.41 / -63.85 | 845.50 / -7092.29 | 53.65 (5000.00) |
| 36 | C4P best + stop ihs=0.3;sg=5 | 52.09 | 105.07 | 23.62 | 0.27 / 0.03 / 0.00 | 2.50 / -159.99 / -60.74 | 80.50 / -1184.94 | 29.54 (4840.75) |
| 35 | C4P best + stop ihs=0.1;sg=5 | 52.40 | 104.02 | 23.42 | 0.21 / 0.03 / 0.00 | 2.50 / -159.99 / -60.25 | 101.00 / -1237.02 | 29.59 (4868.67) |
| 34 | C2P best + stop ihs=0.3;sg=5 | 55.33 | 119.54 | 20.06 | 0.27 / 0.03 / 0.00 | 5.50 / -375.12 / -73.88 | 87.50 / -1450.05 | 27.28 (5131.35) |
| 33 | C2P best + stop ihs=0.1;sg=5 | 54.88 | 117.82 | 19.93 | 0.22 / 0.03 / 0.00 | 5.50 / -371.18 / -72.75 | 109.50 / -1532.60 | 27.33 (5162.74) |

