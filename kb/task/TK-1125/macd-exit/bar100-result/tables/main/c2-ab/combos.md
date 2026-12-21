# TK-1125 MACD exit combos: tables (computed in Rust, `retune combos-tables`)

The reading rule is the one written in `src/wickentry/retune/combos_tables.rs` (module doc) and the pre-registration; labels are per (host, cell), never a verdict. Bootstrap: 1000 draws of circular day blocks of 5 days (seed 1125021), the same days for a cell and its reference, the median over the 4 phases of the `calmar` difference per draw, the 5 % - 95 % band; the drawdown axis D reads the same draws (module doc).

## Host H-J

Rows a pass 13 (13 distinct identities), cells = 13 x 4 phases = 52; distinct books (the 4 phase hashes) 13; combo + stop rows 6: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 6 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 38 | OFF | 134.17 | 38.52 | 2.59 | 3.00 / 91.67 | 46.50 / 187.84 | 73.00 | 6.00 / 13.00 / 54.00 / 194.50 | 0.00 | 0.00 | - / - / - |
| 41 | C1 default no stop | 7.33 | 11.32 | 0.61 | 2.00 / 62.50 | 21.00 / 554.56 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 0.00 | dd-lower / - / - |
| 40 | C1 default + stop mw100 | 7.04 | 10.11 | 0.63 | 2.50 / 66.67 | 17.00 / 594.93 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / not |
| 44 | C2 default no stop | 8.12 | 11.93 | 0.62 | 2.00 / 54.16 | 17.00 / 747.11 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 0.00 | dd-lower / - / - |
| 43 | C2 default + stop mw100 | 7.74 | 10.22 | 0.70 | 2.50 / 66.67 | 18.00 / 675.40 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 47 | C3 default no stop | 8.27 | 10.62 | 0.79 | 2.00 / 75.00 | 24.50 / 519.25 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / - |
| 46 | C3 default + stop mw100 | 7.86 | 7.73 | 0.77 | 2.50 / 66.67 | 25.00 / 473.00 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 50 | C4 default no stop | 7.18 | 11.18 | 0.54 | 2.00 / 62.50 | 16.00 / 761.13 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / - |
| 49 | C4 default + stop mw100 | 9.61 | 8.27 | 0.96 | 2.50 / 66.67 | 25.00 / 557.29 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |

Stop binding on the combos (a combo + stop row byte-equal to its no-stop twin is not a separate cell):

- C1 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C1 default: 1 of 1 stop tails change the book (best by return / max drawdown shown above).
- C2 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C2 default: 1 of 1 stop tails change the book (best by return / max drawdown shown above).
- C3 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C3 default: 1 of 1 stop tails change the book (best by return / max drawdown shown above).
- C4 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C4 default: 1 of 1 stop tails change the book (best by return / max drawdown shown above).

### Stop tails: OFF + stop (median of 4 phases; worst = the worst of the 4 phases)

Loss to the stop = the adverse move from the lot's entry price to its exit price on the lots stopped out (`how` 4), % of the entry price. Worst lot / position loss in % of the margin at leverage L (margin = notional / L; a position = the coin's lots of one side in one job; above 100 % the margin is gone). Flag: the worst position loss exceeds the margin at 5x (`!5x`) or at 10x (`!10x`).

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | stop exits | loss to stop % median / p90 / max | worst lot % of margin 2x / 3x / 5x / 10x | worst position % of margin 2x / 3x / 5x / 10x | flag | return % | max DD % | return / max DD |
|---|---|---|---|---|---|---|---|---|---|
| OFF (no stop) | - | 0.00 | 0.00 / 0.00 / 0.00 | 145.27 / 217.90 / 363.16 / 726.33 | 126.31 / 189.47 / 315.79 / 631.57 | !5x | 134.17 | 38.52 | 2.59 |

### At the same stop level, setting best: return / max drawdown; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|

### At the same stop level, setting best: stop exits (median of 4 phases); `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|

### At the same stop level, setting best: worst position loss, % of the margin at 5x; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|

### At the same stop level, setting default: return / max drawdown; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|

### At the same stop level, setting default: stop exits (median of 4 phases); `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|

### At the same stop level, setting default: worst position loss, % of the margin at 5x; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|


### Ranking by return / max drawdown (top 25 distinct books; a combo + stop row equal to its no-stop twin is left out)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 38 | OFF | 134.17 | 38.52 | 2.59 | 3.00 / 91.67 | 46.50 / 187.84 | 73.00 | 6.00 / 13.00 / 54.00 / 194.50 | 0.00 | 0.00 | - / - / - |
| 53 | C2T default no stop | 27.22 | 9.19 | 2.58 | 3.00 / 70.84 | 25.50 / 477.02 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 0.00 | dd-lower / - / - |
| 56 | C4T default no stop | 26.48 | 9.91 | 2.20 | 3.00 / 66.67 | 28.00 / 510.08 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / - |
| 55 | C4T default + stop mw100 | 13.82 | 7.89 | 1.64 | 2.50 / 75.00 | 23.50 / 415.73 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / not |
| 49 | C4 default + stop mw100 | 9.61 | 8.27 | 0.96 | 2.50 / 66.67 | 25.00 / 557.29 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 52 | C2T default + stop mw100 | 10.08 | 10.80 | 0.89 | 2.00 / 75.00 | 15.00 / 804.23 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / not |
| 47 | C3 default no stop | 8.27 | 10.62 | 0.79 | 2.00 / 75.00 | 24.50 / 519.25 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / - |
| 46 | C3 default + stop mw100 | 7.86 | 7.73 | 0.77 | 2.50 / 66.67 | 25.00 / 473.00 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 43 | C2 default + stop mw100 | 7.74 | 10.22 | 0.70 | 2.50 / 66.67 | 18.00 / 675.40 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / partly |
| 40 | C1 default + stop mw100 | 7.04 | 10.11 | 0.63 | 2.50 / 66.67 | 17.00 / 594.93 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / not |
| 44 | C2 default no stop | 8.12 | 11.93 | 0.62 | 2.00 / 54.16 | 17.00 / 747.11 | 0.00 | 0.00 / 0.00 / 0.00 / 5.50 | 0.00 | 0.00 | dd-lower / - / - |
| 41 | C1 default no stop | 7.33 | 11.32 | 0.61 | 2.00 / 62.50 | 21.00 / 554.56 | 0.00 | 0.00 / 0.00 / 0.00 / 5.00 | 0.00 | 0.00 | dd-lower / - / - |
| 50 | C4 default no stop | 7.18 | 11.18 | 0.54 | 2.00 / 62.50 | 16.00 / 761.13 | 0.00 | 0.00 / 0.00 / 0.00 / 4.50 | 0.00 | 0.00 | dd-lower / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| dd-lower | 12 | 0 | 0 |
| not | 0 | 0 | 3 |
| partly | 0 | 0 | 3 |

### Power of B1 and the drawdown axis, vs OFF (12 distinct books, host H-J)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 7.27 (6.52 - 7.46) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 9.32 (7.85 - 11.69); books called better 0 of 12, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 12 / 0 / 0 of 12 books.
- OFF's max-drawdown episode: 1 days (the longest of the 4 phases: [1, 1, 1, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 38 | OFF | 5244.41 | - | - | 134.17 | - | 2.59 | 6.58 | - |
| 53 | C2T default no stop | 1102.27 | 98.70 | -4621.60 .. -383.85 | 129.52 (134.17) | -138.26 .. 139.33 | 2.58 | 4.71 (6.58) | dd-lower |
| 56 | C4T default no stop | 1196.15 | 98.20 | -4701.82 .. -316.79 | 116.09 (134.17) | -149.30 .. 202.02 | 2.20 | 5.08 (6.58) | dd-lower |
| 55 | C4T default + stop mw100 | 871.24 | 99.70 | -4698.61 .. -606.28 | 83.21 (134.17) | -167.66 .. 49.13 | 1.64 | 2.91 (6.58) | dd-lower |
| 49 | C4 default + stop mw100 | 915.45 | 98.80 | -4720.94 .. -509.19 | 55.03 (134.17) | -182.96 .. 24.94 | 0.96 | 1.93 (6.58) | dd-lower |
| 52 | C2T default + stop mw100 | 1127.88 | 99.20 | -4379.85 .. -576.54 | 46.87 (134.17) | -173.58 .. -14.85 | 0.89 | 1.38 (6.58) | dd-lower |
| 47 | C3 default no stop | 1213.50 | 96.40 | -4698.28 .. -174.62 | 35.72 (134.17) | -184.03 .. 37.08 | 0.79 | 1.88 (6.58) | dd-lower |
| 46 | C3 default + stop mw100 | 875.88 | 99.60 | -4752.04 .. -569.10 | 47.08 (134.17) | -180.07 .. 18.41 | 0.77 | 1.85 (6.58) | dd-lower |
| 43 | C2 default + stop mw100 | 1104.47 | 98.40 | -4498.59 .. -433.54 | 36.77 (134.17) | -179.92 .. -29.62 | 0.70 | 1.44 (6.58) | dd-lower |
| 40 | C1 default + stop mw100 | 1052.43 | 98.70 | -4549.77 .. -508.73 | 35.06 (134.17) | -175.73 .. -30.20 | 0.63 | 1.39 (6.58) | dd-lower |
| 44 | C2 default no stop | 1288.68 | 96.10 | -4543.06 .. -75.15 | 33.03 (134.17) | -183.07 .. 10.38 | 0.62 | 1.80 (6.58) | dd-lower |
| 41 | C1 default no stop | 1219.12 | 96.00 | -4462.79 .. -51.20 | 31.54 (134.17) | -178.79 .. -5.44 | 0.61 | 1.60 (6.58) | dd-lower |
| 50 | C4 default no stop | 1178.91 | 96.00 | -4683.13 .. -82.52 | 31.95 (134.17) | -188.52 .. 40.15 | 0.54 | 2.00 (6.58) | dd-lower |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 38 | OFF | 53.62 | 100.99 | 116.03 | 89.60 / 86.82 / 83.06 | 158.50 / -15135.18 / -338.01 | 0.00 / 0.00 | 134.17 (7750.00) |
| 41 | C1 default no stop | 169.86 | 113.56 | 3.93 | 0.14 / 0.02 / 0.01 | 7.00 / -460.98 / -69.94 | 0.00 / 0.00 | 31.54 (21509.09) |
| 44 | C2 default no stop | 157.62 | 102.27 | 4.30 | 0.30 / 0.02 / 0.01 | 10.50 / -671.57 / -72.98 | 0.00 / 0.00 | 33.03 (21365.31) |
| 47 | C3 default no stop | 140.91 | 103.97 | 5.31 | 0.14 / 0.02 / 0.01 | 4.00 / -266.21 / -64.58 | 0.00 / 0.00 | 35.72 (21608.52) |
| 50 | C4 default no stop | 183.88 | 102.36 | 3.38 | 0.31 / 0.02 / 0.01 | 6.50 / -425.44 / -70.84 | 0.00 / 0.00 | 31.95 (23354.65) |
| 53 | C2T default no stop | 81.58 | 103.63 | 21.15 | 27.24 / 0.12 / 0.01 | 18.00 / -1038.80 / -75.47 | 0.00 / 0.00 | 129.52 (26168.05) |
| 56 | C4T default no stop | 75.53 | 103.35 | 20.52 | 25.10 / 0.10 / 0.01 | 13.50 / -763.06 / -68.66 | 0.00 / 0.00 | 116.09 (24114.25) |
| 55 | C4T default + stop mw100 | 99.56 | 115.48 | 9.86 | 0.12 / 0.03 / 0.01 | 2.50 / -135.63 / -55.98 | 0.00 / 0.00 | 83.21 (30097.39) |
| 49 | C4 default + stop mw100 | 143.51 | 106.77 | 5.64 | 0.04 / 0.02 / 0.01 | 4.00 / -211.46 / -55.98 | 0.00 / 0.00 | 55.03 (28643.89) |
| 52 | C2T default + stop mw100 | 146.20 | 107.66 | 6.49 | 0.17 / 0.03 / 0.01 | 7.50 / -501.86 / -80.24 | 0.00 / 0.00 | 46.87 (23249.07) |
| 46 | C3 default + stop mw100 | 166.75 | 132.81 | 3.11 | 0.04 / 0.02 / 0.01 | 0.50 / -25.04 / -49.34 | 0.00 / 0.00 | 47.08 (29937.78) |
| 43 | C2 default + stop mw100 | 165.31 | 145.60 | 3.64 | 0.04 / 0.02 / 0.01 | 7.50 / -408.55 / -59.71 | 0.00 / 0.00 | 36.77 (23741.75) |
| 40 | C1 default + stop mw100 | 186.90 | 134.55 | 2.00 | 0.04 / 0.02 / 0.01 | 3.50 / -196.59 / -59.68 | 0.00 / 0.00 | 35.06 (24915.60) |

## Host H-H

Rows a pass 13 (13 distinct identities), cells = 13 x 4 phases = 52; distinct books (the 4 phase hashes) 13; combo + stop rows 6: byte-equal to the no-stop twin in all 4 phases 0, with 0 stop exits in all 4 phases 6 (printed once as the twin in the label counts).

### Headline (median of the 4 phases)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 38 | OFF | 98.44 | 18.32 | 4.14 | 3.00 / 95.84 | 52.50 / 208.67 | 41.50 | 4.00 / 8.00 / 29.50 / 109.00 | 0.00 | 0.00 | - / - / - |
| 41 | C1 default no stop | 17.41 | 6.07 | 2.57 | 3.00 / 75.00 | 38.50 / 428.44 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 40 | C1 default + stop mw100 | 14.55 | 4.36 | 2.85 | 3.00 / 75.00 | 39.00 / 430.09 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 44 | C2 default no stop | 15.72 | 5.73 | 2.60 | 3.00 / 75.00 | 34.50 / 438.88 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 0.00 | dd-lower / - / - |
| 43 | C2 default + stop mw100 | 15.59 | 4.68 | 2.84 | 3.00 / 79.16 | 40.00 / 430.95 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 47 | C3 default no stop | 20.18 | 5.88 | 2.88 | 3.00 / 83.33 | 43.00 / 430.55 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / - |
| 46 | C3 default + stop mw100 | 17.58 | 4.35 | 3.56 | 3.00 / 83.33 | 43.50 / 430.09 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 50 | C4 default no stop | 18.52 | 5.66 | 2.85 | 3.00 / 83.33 | 34.50 / 428.44 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 0.00 | dd-lower / - / - |
| 49 | C4 default + stop mw100 | 19.77 | 4.36 | 3.84 | 3.00 / 87.50 | 43.50 / 346.47 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | dd-lower / - / partly |

Stop binding on the combos (a combo + stop row byte-equal to its no-stop twin is not a separate cell):

- C1 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C1 default: 1 of 1 stop tails change the book (best by return / max drawdown shown above).
- C2 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C2 default: 1 of 1 stop tails change the book (best by return / max drawdown shown above).
- C3 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C3 default: 1 of 1 stop tails change the book (best by return / max drawdown shown above).
- C4 best: the stop is not binding at any of the 0 tails (byte-equal to the no-stop row in all 4 phases).
- C4 default: 1 of 1 stop tails change the book (best by return / max drawdown shown above).

### Stop tails: OFF + stop (median of 4 phases; worst = the worst of the 4 phases)

Loss to the stop = the adverse move from the lot's entry price to its exit price on the lots stopped out (`how` 4), % of the entry price. Worst lot / position loss in % of the margin at leverage L (margin = notional / L; a position = the coin's lots of one side in one job; above 100 % the margin is gone). Flag: the worst position loss exceeds the margin at 5x (`!5x`) or at 10x (`!10x`).

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | stop exits | loss to stop % median / p90 / max | worst lot % of margin 2x / 3x / 5x / 10x | worst position % of margin 2x / 3x / 5x / 10x | flag | return % | max DD % | return / max DD |
|---|---|---|---|---|---|---|---|---|---|
| OFF (no stop) | - | 0.00 | 0.00 / 0.00 / 0.00 | 130.89 / 196.34 / 327.23 / 654.46 | 119.53 / 179.30 / 298.83 / 597.67 | !5x | 98.44 | 18.32 | 4.14 |

### At the same stop level, setting best: return / max drawdown; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|

### At the same stop level, setting best: stop exits (median of 4 phases); `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|

### At the same stop level, setting best: worst position loss, % of the margin at 5x; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|

### At the same stop level, setting default: return / max drawdown; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|

### At the same stop level, setting default: stop exits (median of 4 phases); `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|

### At the same stop level, setting default: worst position loss, % of the margin at 5x; `!5x` / `!10x` = the worst position loss exceeds the margin at 5x / 10x

| G s | X % beyond the stop reference (sr=w: the window's adverse extreme, sr=f: the fill price) | OFF + stop | C1 | C2 | C3 | C4 |
|---|---|---|---|---|---|---|


### Ranking by return / max drawdown (top 25 distinct books; a combo + stop row equal to its no-stop twin is left out)

| id | cell | return % (marked) | max DD % | return / max DD | positive months / weeks % | new-high days / longest gap h | iso liq 2x+3x+5x | 2x / 3x / 5x / 10x | wipe 2 500 $ | stop exits | label vs OFF / vs OFF + stop / vs no-stop twin |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 55 | C4T default + stop mw100 | 21.38 | 4.23 | 4.22 | 3.00 / 91.67 | 46.00 / 316.27 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 38 | OFF | 98.44 | 18.32 | 4.14 | 3.00 / 95.84 | 52.50 / 208.67 | 41.50 | 4.00 / 8.00 / 29.50 / 109.00 | 0.00 | 0.00 | - / - / - |
| 49 | C4 default + stop mw100 | 19.77 | 4.36 | 3.84 | 3.00 / 87.50 | 43.50 / 346.47 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 52 | C2T default + stop mw100 | 18.17 | 4.41 | 3.58 | 3.00 / 83.33 | 41.00 / 379.14 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 46 | C3 default + stop mw100 | 17.58 | 4.35 | 3.56 | 3.00 / 83.33 | 43.50 / 430.09 | 0.00 | 0.00 / 0.00 / 0.00 / 0.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 56 | C4T default no stop | 24.49 | 6.52 | 2.98 | 3.00 / 91.67 | 43.00 / 419.85 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |
| 47 | C3 default no stop | 20.18 | 5.88 | 2.88 | 3.00 / 83.33 | 43.00 / 430.55 | 0.00 | 0.00 / 0.00 / 0.00 / 2.00 | 0.00 | 0.00 | dd-lower / - / - |
| 50 | C4 default no stop | 18.52 | 5.66 | 2.85 | 3.00 / 83.33 | 34.50 / 428.44 | 0.00 | 0.00 / 0.00 / 0.00 / 2.50 | 0.00 | 0.00 | dd-lower / - / - |
| 40 | C1 default + stop mw100 | 14.55 | 4.36 | 2.85 | 3.00 / 75.00 | 39.00 / 430.09 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 43 | C2 default + stop mw100 | 15.59 | 4.68 | 2.84 | 3.00 / 79.16 | 40.00 / 430.95 | 0.00 | 0.00 / 0.00 / 0.00 / 1.50 | 0.00 | 0.00 | dd-lower / - / partly |
| 53 | C2T default no stop | 21.00 | 6.54 | 2.83 | 3.00 / 87.50 | 40.50 / 408.24 | 0.00 | 0.00 / 0.00 / 0.00 / 4.00 | 0.00 | 0.00 | dd-lower / - / - |
| 44 | C2 default no stop | 15.72 | 5.73 | 2.60 | 3.00 / 75.00 | 34.50 / 438.88 | 0.00 | 0.00 / 0.00 / 0.00 / 3.50 | 0.00 | 0.00 | dd-lower / - / - |
| 41 | C1 default no stop | 17.41 | 6.07 | 2.57 | 3.00 / 75.00 | 38.50 / 428.44 | 0.00 | 0.00 / 0.00 / 0.00 / 3.00 | 0.00 | 0.00 | dd-lower / - / - |

### Label counts (among distinct (book, reference) pairs; vs OFF / vs OFF + stop / vs no-stop twin; a stop row equal to its twin is «same» and not counted)

| label | vs OFF | vs OFF + stop | vs twin |
|---|---|---|---|
| dd-lower | 12 | 0 | 0 |
| partly | 0 | 0 | 6 |

### Power of B1 and the drawdown axis, vs OFF (12 distinct books, host H-H)

- B1 power: a book needs a `calmar` gain over OFF of about (difference - 5 % end of the band) = median (min - max) 6.32 (5.89 - 6.83) before the paired band calls it better; the width of the band (95 % end - 5 % end) = 10.32 (7.86 - 12.17); books called better 0 of 12, the smallest difference called better none.
- Drawdown axis D vs OFF (the cell's `dd_usd` lower in at least 95.00 % of the paired draws / neither / higher in at least 95.00 %): 12 / 0 / 0 of 12 books.
- OFF's max-drawdown episode: 1 days (the longest of the 4 phases: [1, 1, 1, 1]) against the bootstrap block of 5 days.

### Drawdown axis vs OFF (the ranking's top 25 and OFF; median of the 4 phases, the band over the paired draws)

| id | cell | max DD $ | DD lower than OFF's in % of draws | paired DD difference $ (5 % - 95 %) | return % at OFF's max DD (OFF's return %) | that minus OFF's % (5 % - 95 %) | return / max DD | without the worst day (OFF's) | label vs OFF |
|---|---|---|---|---|---|---|---|---|---|
| 38 | OFF | 2354.53 | - | - | 98.44 | - | 4.14 | 5.19 | - |
| 55 | C4T default + stop mw100 | 500.82 | 100.00 | -2064.42 .. -507.10 | 100.53 (98.44) | -71.49 .. 107.54 | 4.22 | 6.19 (5.19) | dd-lower |
| 49 | C4 default + stop mw100 | 522.62 | 99.90 | -2092.29 .. -481.87 | 89.07 (98.44) | -82.73 .. 113.62 | 3.84 | 5.69 (5.19) | dd-lower |
| 52 | C2T default + stop mw100 | 507.52 | 100.00 | -1937.24 .. -475.34 | 84.30 (98.44) | -83.12 .. 31.98 | 3.58 | 4.69 (5.19) | dd-lower |
| 46 | C3 default + stop mw100 | 519.65 | 100.00 | -2083.10 .. -470.87 | 79.66 (98.44) | -83.02 .. 100.14 | 3.56 | 5.29 (5.19) | dd-lower |
| 56 | C4T default no stop | 790.74 | 98.90 | -2011.31 .. -246.18 | 72.92 (98.44) | -87.83 .. 122.68 | 2.98 | 7.22 (5.19) | dd-lower |
| 47 | C3 default no stop | 703.19 | 99.10 | -2069.19 .. -349.29 | 67.56 (98.44) | -92.49 .. 109.10 | 2.88 | 6.17 (5.19) | dd-lower |
| 50 | C4 default no stop | 663.33 | 99.10 | -2043.99 .. -336.81 | 65.74 (98.44) | -95.29 .. 98.68 | 2.85 | 5.86 (5.19) | dd-lower |
| 40 | C1 default + stop mw100 | 508.34 | 100.00 | -2013.51 .. -452.99 | 67.41 (98.44) | -93.87 .. 40.12 | 2.85 | 4.21 (5.19) | dd-lower |
| 43 | C2 default + stop mw100 | 547.00 | 100.00 | -2013.87 .. -457.69 | 67.11 (98.44) | -90.98 .. 51.83 | 2.84 | 4.42 (5.19) | dd-lower |
| 53 | C2T default no stop | 779.71 | 99.10 | -1975.19 .. -249.71 | 63.42 (98.44) | -88.71 .. 67.64 | 2.83 | 6.50 (5.19) | dd-lower |
| 44 | C2 default no stop | 653.81 | 99.20 | -2012.63 .. -330.70 | 56.60 (98.44) | -98.65 .. 53.72 | 2.60 | 5.14 (5.19) | dd-lower |
| 41 | C1 default no stop | 713.28 | 99.10 | -1998.93 .. -325.62 | 57.47 (98.44) | -94.60 .. 53.65 | 2.57 | 5.40 (5.19) | dd-lower |

### Concentration, hold and the stop's cost (median of the 4 phases)

| id | cell | top-5 coins' share of the result % | top-5 share of the DD episode % | return % without the best coin | hold > 10 / 30 / 60 s % | lots under -10 % (n / $ / worst lot $) | stop exits / stop $ | return at OFF's DD % (peak open $) |
|---|---|---|---|---|---|---|---|---|
| 38 | OFF | 56.19 | 100.67 | 83.15 | 91.66 / 89.01 / 84.68 | 61.50 / -5521.96 / -295.70 | 0.00 / 0.00 | 98.44 (5000.00) |
| 41 | C1 default no stop | 72.25 | 118.56 | 14.00 | 0.23 / 0.00 / 0.00 | 5.00 / -297.65 / -63.69 | 0.00 / 0.00 | 57.47 (14029.08) |
| 44 | C2 default no stop | 66.97 | 102.39 | 12.88 | 0.43 / 0.00 / 0.00 | 5.00 / -324.35 / -66.96 | 0.00 / 0.00 | 56.60 (15305.38) |
| 47 | C3 default no stop | 63.41 | 101.92 | 16.47 | 0.23 / 0.00 / 0.00 | 2.00 / -128.44 / -58.81 | 0.00 / 0.00 | 67.56 (14230.48) |
| 50 | C4 default no stop | 60.64 | 99.49 | 15.20 | 0.43 / 0.00 / 0.00 | 2.00 / -133.76 / -64.93 | 0.00 / 0.00 | 65.74 (15085.60) |
| 53 | C2T default no stop | 70.44 | 102.81 | 16.73 | 30.90 / 0.19 / 0.00 | 9.00 / -527.00 / -69.46 | 0.00 / 0.00 | 63.42 (12833.91) |
| 56 | C4T default no stop | 60.78 | 102.77 | 20.96 | 28.61 / 0.16 / 0.00 | 6.00 / -332.30 / -63.47 | 0.00 / 0.00 | 72.92 (12654.89) |
| 55 | C4T default + stop mw100 | 50.10 | 102.88 | 18.67 | 0.16 / 0.00 / 0.00 | 0.00 / 0.00 / -49.97 | 0.00 / 0.00 | 100.53 (19980.69) |
| 49 | C4 default + stop mw100 | 67.26 | 105.32 | 15.55 | 0.05 / 0.00 / 0.00 | 0.50 / -25.35 / -50.34 | 0.00 / 0.00 | 89.07 (19147.42) |
| 52 | C2T default + stop mw100 | 60.06 | 111.22 | 15.06 | 0.18 / 0.00 / 0.00 | 4.00 / -310.22 / -80.24 | 0.00 / 0.00 | 84.30 (19716.73) |
| 46 | C3 default + stop mw100 | 70.13 | 129.46 | 13.89 | 0.05 / 0.00 / 0.00 | 0.00 / 0.00 / -47.05 | 0.00 / 0.00 | 79.66 (19256.68) |
| 40 | C1 default + stop mw100 | 80.51 | 131.47 | 10.51 | 0.05 / 0.00 / 0.00 | 3.50 / -196.59 / -59.38 | 0.00 / 0.00 | 67.41 (19685.31) |
| 43 | C2 default + stop mw100 | 75.07 | 115.48 | 11.36 | 0.05 / 0.00 / 0.00 | 3.50 / -197.61 / -59.03 | 0.00 / 0.00 | 67.11 (18293.67) |

