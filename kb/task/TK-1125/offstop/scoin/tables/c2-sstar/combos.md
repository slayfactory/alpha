# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 71.52 | 7.28 | 8.64 | 3.00 / 100.00 | 46.00 / 187.71 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 1884.00 | - / - / - |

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
| OFF (no stop) | - | 1884.00 | 1.13 / 3.80 / 14.63 | 29.35 / 44.03 / 73.38 / 146.75 | 27.26 / 40.88 / 68.14 / 136.28 | !10x | 71.52 | 7.28 | 8.64 |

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
| 82 | OFF | 71.52 | 7.28 | 8.64 | 3.00 / 100.00 | 46.00 / 187.71 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 1884.00 | - / - / - |
| 110 | C4P best + stop ihs=0.3;sg=5 | 37.11 | 5.54 | 5.33 | 3.00 / 91.67 | 35.00 / 311.15 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 172.00 | dd-lower / - / - |
| 109 | C4P best + stop ihs=0.1;sg=5 | 36.01 | 5.63 | 5.13 | 3.00 / 87.50 | 33.50 / 321.34 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 220.50 | dd-lower / - / - |
| 108 | C2P best + stop ihs=0.3;sg=5 | 35.14 | 6.90 | 4.74 | 3.00 / 83.33 | 37.00 / 301.86 | 0.00 | 0.00 / 0.00 / 0.00 / 6.50 | 0.00 | 191.50 | dd-lower / - / - |
| 107 | C2P best + stop ihs=0.1;sg=5 | 33.68 | 6.87 | 4.61 | 3.00 / 83.33 | 36.00 / 309.82 | 0.00 | 0.00 / 0.00 / 0.00 / 6.50 | 0.00 | 238.00 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| dd-lower | 3 | 0 | 0 |
| not | 1 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 1.55 (1.20 - 1.74) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 5.99 (5.65 - 6.24); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 3 / 1 / 0 of 4 books.
- OFF's max-drawdown episode: 5 days (the longest of the 4 phases: [5, 2, 5, 2]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 829.12 | - | - | 71.52 | - | 8.64 | 8.99 | - |
| 110 | C4P best + stop ihs=0.3;sg=5 | 696.16 | 99.00 | -487.62 .. -83.38 | 44.20 (71.52) | -38.33 .. 11.17 | 5.33 | 7.05 (8.99) | dd-lower |
| 109 | C4P best + stop ihs=0.1;sg=5 | 701.57 | 98.00 | -484.67 .. -65.10 | 42.55 (71.52) | -41.32 .. 9.67 | 5.13 | 6.76 (8.99) | dd-lower |
| 108 | C2P best + stop ihs=0.3;sg=5 | 742.14 | 95.50 | -440.72 .. -16.33 | 39.25 (71.52) | -46.65 .. 6.01 | 4.74 | 5.73 (8.99) | dd-lower |
| 107 | C2P best + stop ihs=0.1;sg=5 | 730.32 | 94.30 | -431.76 .. 16.37 | 38.23 (71.52) | -47.81 .. 3.62 | 4.61 | 5.45 (8.99) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 54.64 | 113.91 | 59.82 | 89.96 / 65.40 / 52.78 | 12.50 / -791.63 / -73.38 | 1884.00 / -16390.33 | 71.52 (7000.00) |
| 110 | C4P best + stop ihs=0.3;sg=5 | 53.92 | 117.56 | 32.00 | 0.57 / 0.03 / 0.00 | 6.50 / -420.41 / -73.17 | 172.00 / -2223.80 | 44.20 (8932.37) |
| 109 | C4P best + stop ihs=0.1;sg=5 | 55.36 | 117.12 | 30.90 | 0.52 / 0.03 / 0.00 | 6.50 / -418.84 / -73.17 | 220.50 / -2508.72 | 42.55 (8863.61) |
| 108 | C2P best + stop ihs=0.3;sg=5 | 53.32 | 117.72 | 30.71 | 0.58 / 0.03 / 0.00 | 11.50 / -777.14 / -80.52 | 191.50 / -2611.22 | 39.25 (8379.01) |
| 107 | C2P best + stop ihs=0.1;sg=5 | 54.89 | 117.77 | 29.29 | 0.54 / 0.03 / 0.00 | 11.50 / -775.57 / -80.48 | 238.00 / -2958.92 | 38.23 (8514.68) |

## Host H-H

Rows a pass 5 (5 distinct identities), cells = 5 x 4 phases = 20; distinct books (the 4 phase hashes) 5; combo + stop rows 4: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 0 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 44.40 | 5.25 | 7.61 | 3.00 / 100.00 | 50.00 / 200.82 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 807.00 | - / - / - |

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
| OFF (no stop) | - | 807.00 | 1.13 / 4.38 / 13.59 | 27.28 / 40.92 / 68.19 / 136.39 | 26.14 / 39.21 / 65.35 / 130.71 | !10x | 44.40 | 5.25 | 7.61 |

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
| 82 | OFF | 44.40 | 5.25 | 7.61 | 3.00 / 100.00 | 50.00 / 200.82 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 807.00 | - / - / - |
| 110 | C4P best + stop ihs=0.3;sg=5 | 27.44 | 3.76 | 6.03 | 3.00 / 91.67 | 49.00 / 242.12 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 76.50 | dd-lower / - / - |
| 109 | C4P best + stop ihs=0.1;sg=5 | 26.94 | 3.85 | 5.87 | 3.00 / 91.67 | 49.50 / 242.40 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 93.00 | dd-lower / - / - |
| 108 | C2P best + stop ihs=0.3;sg=5 | 24.70 | 3.81 | 5.86 | 3.00 / 91.67 | 43.50 / 235.55 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 83.50 | dd-lower / - / - |
| 107 | C2P best + stop ihs=0.1;sg=5 | 24.09 | 3.90 | 5.57 | 3.00 / 91.67 | 42.50 / 239.76 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 101.00 | not / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| dd-lower | 3 | 0 | 0 |
| not | 1 | 0 | 0 |

### Power of B1 and the drawdown axis, vs OFF (4 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 2.15 (1.15 - 3.16) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 5.53 (4.87 - 6.22); books called better 0 of 4, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 4 / 0 / 0 of 4 books.
- OFF's max-drawdown episode: 9 days (the longest of the 4 phases: [9, 2, 5, 2]) against the bootstrap block of 5 days - **the block is shorter than the episode: a draw cuts it**.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 628.78 | - | - | 44.40 | - | 7.61 | 9.10 | - |
| 110 | C4P best + stop ihs=0.3;sg=5 | 430.94 | 100.00 | -305.93 .. -123.71 | 40.04 (44.40) | -15.99 .. 11.93 | 6.03 | 6.85 (9.10) | dd-lower |
| 109 | C4P best + stop ihs=0.1;sg=5 | 434.12 | 100.00 | -302.92 .. -113.97 | 39.02 (44.40) | -18.14 .. 10.57 | 5.87 | 6.40 (9.10) | dd-lower |
| 108 | C2P best + stop ihs=0.3;sg=5 | 432.02 | 97.00 | -276.36 .. -29.18 | 35.95 (44.40) | -28.85 .. 8.47 | 5.86 | 6.32 (9.10) | dd-lower |
| 107 | C2P best + stop ihs=0.1;sg=5 | 440.12 | 97.40 | -270.60 .. -30.65 | 34.42 (44.40) | -29.89 .. 6.50 | 5.57 | 6.02 (9.10) | not |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 82 | OFF | 58.63 | 108.84 | 37.13 | 91.90 / 69.71 / 56.37 | 5.50 / -330.92 / -65.30 | 807.00 / -7301.22 | 44.40 (5000.00) |
| 110 | C4P best + stop ihs=0.3;sg=5 | 45.25 | 102.42 | 24.25 | 0.35 / 0.03 / 0.00 | 2.50 / -144.85 / -60.55 | 76.50 / -982.44 | 40.04 (6565.95) |
| 109 | C4P best + stop ihs=0.1;sg=5 | 45.99 | 102.42 | 23.80 | 0.27 / 0.03 / 0.00 | 2.50 / -144.85 / -60.55 | 93.00 / -1087.91 | 39.02 (6517.93) |
| 108 | C2P best + stop ihs=0.3;sg=5 | 48.22 | 112.48 | 21.80 | 0.35 / 0.03 / 0.00 | 5.50 / -369.98 / -77.37 | 83.50 / -1249.03 | 35.95 (6549.54) |
| 107 | C2P best + stop ihs=0.1;sg=5 | 48.39 | 101.27 | 21.27 | 0.27 / 0.03 / 0.00 | 5.50 / -369.98 / -77.37 | 101.00 / -1390.95 | 34.42 (6429.00) |

