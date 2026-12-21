# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 73.73 | 7.34 | 7.58 | 3.00 / 100.00 | 46.50 / 213.37 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 1981.50 | - / - / - |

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
| OFF (no stop) | - | 1981.50 | 1.15 / 3.76 / 14.63 | 29.35 / 44.03 / 73.38 / 146.75 | 27.26 / 40.88 / 68.14 / 136.28 | !10x | 73.73 | 7.34 | 7.58 |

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
| 82 | OFF | 73.73 | 7.34 | 7.58 | 3.00 / 100.00 | 46.50 / 213.37 | 0.00 | 0.00 / 0.00 / 0.00 / 6.00 | 0.00 | 1981.50 | - / - / - |
| 110 | C4P best + stop ihs=0.3;sg=5 | 33.58 | 7.83 | 3.59 | 3.00 / 83.33 | 34.50 / 345.48 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 187.50 | not / - / - |
| 109 | C4P best + stop ihs=0.1;sg=5 | 32.56 | 7.89 | 3.46 | 3.00 / 79.16 | 32.00 / 345.70 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 240.00 | not / - / - |
| 108 | C2P best + stop ihs=0.3;sg=5 | 31.51 | 7.68 | 3.40 | 3.00 / 79.16 | 34.00 / 332.37 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 203.00 | not / - / - |
| 107 | C2P best + stop ihs=0.1;sg=5 | 30.12 | 7.66 | 3.27 | 3.00 / 79.16 | 32.00 / 332.91 | 0.00 | 0.00 / 0.00 / 0.00 / 7.00 | 0.00 | 258.00 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 1.46 (1.30 - 1.55) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 5.66 (5.40 - 5.80); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 0 / 4 / 0 of 4 books.
- OFF's max-drawdown episode: 5 days (the longest of the 4 phases: [2, 1, 5, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 972.87 | - | - | 73.73 | - | 7.58 | 8.54 | - |
| 110 | C4P best + stop ihs=0.3;sg=5 | 925.47 | 85.60 | -453.72 .. 188.29 | 35.30 (73.73) | -51.97 .. 3.74 | 3.59 | 7.09 (8.54) | not |
| 109 | C4P best + stop ihs=0.1;sg=5 | 925.38 | 84.20 | -446.68 .. 200.59 | 34.23 (73.73) | -53.24 .. 1.85 | 3.46 | 6.82 (8.54) | not |
| 108 | C2P best + stop ihs=0.3;sg=5 | 859.97 | 85.70 | -370.45 .. 172.63 | 35.65 (73.73) | -53.99 .. -2.06 | 3.40 | 5.22 (8.54) | not |
| 107 | C2P best + stop ihs=0.1;sg=5 | 855.30 | 83.30 | -372.52 .. 191.83 | 34.26 (73.73) | -55.24 .. -4.65 | 3.27 | 5.06 (8.54) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 52.58 | 107.82 | 62.03 | 89.98 / 64.98 / 52.34 | 12.50 / -791.63 / -73.38 | 1981.50 / -17308.30 | 73.73 (7000.00) |
| 110 | C4P best + stop ihs=0.3;sg=5 | 59.61 | 108.48 | 28.47 | 0.64 / 0.03 / 0.00 | 6.50 / -420.41 / -73.17 | 187.50 / -2339.13 | 35.30 (7884.09) |
| 109 | C4P best + stop ihs=0.1;sg=5 | 61.23 | 108.08 | 27.44 | 0.60 / 0.03 / 0.00 | 6.50 / -418.84 / -73.17 | 240.00 / -2692.44 | 34.23 (7884.90) |
| 108 | C2P best + stop ihs=0.3;sg=5 | 58.83 | 104.25 | 27.09 | 0.66 / 0.03 / 0.00 | 11.50 / -777.14 / -80.52 | 203.00 / -2730.88 | 35.65 (8484.53) |
| 107 | C2P best + stop ihs=0.1;sg=5 | 60.66 | 104.25 | 25.74 | 0.61 / 0.03 / 0.00 | 11.50 / -775.57 / -80.48 | 258.00 / -3155.03 | 34.26 (8530.96) |

## Host H-H

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 47.68 | 5.43 | 6.89 | 3.00 / 100.00 | 51.50 / 233.37 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 845.50 | - / - / - |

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
| OFF (no stop) | - | 845.50 | 1.15 / 4.28 / 13.59 | 27.28 / 40.92 / 68.19 / 136.39 | 26.14 / 39.21 / 65.35 / 130.71 | !10x | 47.68 | 5.43 | 6.89 |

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
| 82 | OFF | 47.68 | 5.43 | 6.89 | 3.00 / 100.00 | 51.50 / 233.37 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 845.50 | - / - / - |
| 110 | C4P best + stop ihs=0.3;sg=5 | 26.28 | 4.83 | 4.59 | 3.00 / 87.50 | 46.00 / 294.53 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 83.00 | not / - / - |
| 109 | C4P best + stop ihs=0.1;sg=5 | 25.87 | 4.86 | 4.55 | 3.00 / 87.50 | 46.50 / 298.59 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 101.50 | not / - / - |
| 108 | C2P best + stop ihs=0.3;sg=5 | 23.57 | 4.95 | 3.92 | 3.00 / 83.33 | 40.50 / 337.87 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 90.00 | not / - / - |
| 107 | C2P best + stop ihs=0.1;sg=5 | 23.05 | 5.08 | 3.81 | 3.00 / 83.33 | 40.00 / 338.98 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 110.00 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| not | 4 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 1.54 (1.13 - 1.96) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 4.97 (4.87 - 5.01); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 4 / 0 / 0 of 4 books.
- OFF's max-drawdown episode: 5 days (the longest of the 4 phases: [2, 2, 5, 2]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 716.66 | - | - | 47.68 | - | 6.89 | 7.31 | - |
| 110 | C4P best + stop ihs=0.3;sg=5 | 593.48 | 97.70 | -287.07 .. -77.96 | 31.74 (47.68) | -25.30 .. 9.29 | 4.59 | 7.36 (7.31) | not |
| 109 | C4P best + stop ihs=0.1;sg=5 | 596.50 | 97.50 | -283.15 .. -66.66 | 31.08 (47.68) | -25.88 .. 7.33 | 4.55 | 6.91 (7.31) | not |
| 108 | C2P best + stop ihs=0.3;sg=5 | 560.23 | 95.70 | -276.71 .. -10.32 | 30.15 (47.68) | -32.98 .. 1.18 | 3.92 | 6.51 (7.31) | not |
| 107 | C2P best + stop ihs=0.1;sg=5 | 568.93 | 95.60 | -273.67 .. -8.21 | 29.03 (47.68) | -34.06 .. 0.19 | 3.81 | 6.22 (7.31) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 54.26 | 104.08 | 40.75 | 91.94 / 69.69 / 56.34 | 5.50 / -330.92 / -65.30 | 845.50 / -7658.70 | 47.68 (5000.00) |
| 110 | C4P best + stop ihs=0.3;sg=5 | 47.36 | 102.46 | 23.10 | 0.36 / 0.03 / 0.00 | 2.50 / -144.85 / -60.55 | 83.00 / -1055.41 | 31.74 (5434.00) |
| 109 | C4P best + stop ihs=0.1;sg=5 | 48.02 | 102.12 | 22.73 | 0.28 / 0.03 / 0.00 | 2.50 / -144.85 / -60.55 | 101.50 / -1154.16 | 31.08 (5406.49) |
| 108 | C2P best + stop ihs=0.3;sg=5 | 50.59 | 105.56 | 20.66 | 0.37 / 0.03 / 0.00 | 5.50 / -369.98 / -77.37 | 90.00 / -1306.25 | 30.15 (5756.51) |
| 107 | C2P best + stop ihs=0.1;sg=5 | 50.62 | 105.17 | 20.23 | 0.29 / 0.03 / 0.00 | 5.50 / -369.98 / -77.37 | 110.00 / -1457.20 | 29.03 (5668.48) |

