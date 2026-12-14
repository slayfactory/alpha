# TK-1055 step 0 on stored rows (one counted look; seen data, no engine cell; money in pp of the deposit a month, $ on $500: 1 pp = $5; 16 months, 2025 = 5, 2026 = 11)

## 0. Isolation: max entry day of every stored file opened (STOP at >= 2026-12-11)

| cell | rows (all days) | max entry day over the 14 windows | windows with a row after 2026-11-13 |
|---|---|---|---|
| x_e25_cn | 770 | 2026-11-13 | 0 |
| p10k6 | 760 | 2026-11-13 | 0 |
| p10h0 | 758 | 2026-11-13 | 0 |

## 1. Counts and the 626 vs 615 reconciliation (base cell, rows of the stored TK-1053 root)

Raw rows 770 = owned days 626 + not owned 144; owned rows after 13.11.2026 (used-up days 14.11-10.12): 0; pool rows <= 13.11.2026: 626; first-come (reading A): 615; non-first-come rows: 11 (the 626 - 615 = 11 rows, listed):

| day | coin | kind | take legs | net $ | window |
|---|---|---|---|---|---|
| 2025-08-14 | MYROUSDT | rt | 1 | +0.50 | y08 |
| 2025-09-10 | SOMIUSDT | trail | 14 | +6.94 | y09 |
| 2025-10-07 | BLESSUSDT | rt | 0 | +0.18 | y10 |
| 2025-10-11 | PLUMEUSDT | trail | 7 | +2.61 | y10 |
| 2025-10-13 | FARTCOINUSDT | rt | 0 | -0.82 | y10 |
| 2025-10-13 | ASTERUSDT | trail | 9 | +3.36 | y10 |
| 2025-10-22 | ZENUSDT | rt | 0 | -0.88 | y10 |
| 2025-11-18 | PENGUUSDT | rt | 0 | -0.77 | y11 |
| 2025-12-17 | SUIUSDT | rt | 3 | +0.50 | y12 |
| 2025-12-27 | RAVEUSDT | rt | 0 | -0.73 | y12 |
| 2026-09-04 | TUSDT | trail | 16 | +8.83 | wb |

Take legs of the base row: all raw rows 0 / >= 1 = 365 / 405 (the count that fixed R1, TK-1055 draft); first-come <= 13.11.2026 rows 0 / >= 1 = 291 / 324 of 615. R1's threshold >= 1 take leg is a natural binary (a base trade either banked a take or not), fixed from the counts, not tuned.

## 2. Base-kind table (615 first-come; kind of the BASE row x take legs; n; Σ paired Δ in $ of the stored p10k6 and p10h0 = cell - base)

| base kind | take legs | n | Σ Δ p10k6 $ | Σ Δ p10h0 $ | p10k6 far stops n |
|---|---|---|---|---|---|
| rt | 0 | 249 | +34.8 | +40.8 | 99 |
| rt | >= 1 | 192 | -16.4 | -20.2 | 82 |
| stop | 0 | 42 | +6.4 | +19.3 | 41 |
| trail | >= 1 | 132 | +64.3 | +49.9 | 36 |

R1 / R2 counts (stored p10k6 rows, entries <= 13.11): R1 keeps the far part on 324 of 615 base trades, drops it on 291 (Δ = 0 there). R2 (3 far stops in a row, 24 h pause from the third stop's exit): far stops 258, pauses 25, paused entries 29, of them in 2025-08: 1, outside 2025-08: 28 (the pause counts are counts of keys, no money printed here: R1 / R2 money is read in the result reader).

## 3. The headline signal read: leave-top-N-out on a FIXED key set against the same-trim null (400 draws, seed 1055, trim applied inside each draw)

(a) Paired Δ vs the base (the record; the 615 base keys; A-pre rows). The null here does not exist for a paired-vs-base statistic of a structure that touches every key (see (b) p10h0); the curve is descriptive.

| cell | N out | pooled pp a month | bootstrap 90 % (7-day blocks, trim inside each resample) | 2025 | 2026 | share of the top-N in the total |
|---|---|---|---|---|---|---|
| p10k6 | 0 | +1.11 | [-0.28; +2.47] | +0.19 | +1.53 | 0 % |
| p10k6 | 5 | +0.59 | [-0.81; +1.93] | -0.87 | +1.26 | 47 % |
| p10k6 | 10 | +0.13 | [-1.26; +1.47] | -1.46 | +0.85 | 88 % |
| p10k6 | 20 | -0.75 | [-2.12; +0.57] | -1.74 | -0.30 | 168 % |
| p10k6 | p10k6 fixed top-10 keys (F6) | +0.13 | [-1.15; +1.34] | -1.46 | +0.85 | 88 % |
| p10h0 | 0 | +1.12 | [-0.48; +2.78] | +0.69 | +1.32 | 0 % |
| p10h0 | 5 | -0.03 | [-1.42; +1.40] | -1.65 | +0.71 | 103 % |
| p10h0 | 10 | -0.62 | [-1.98; +0.78] | -2.40 | +0.20 | 155 % |
| p10h0 | 20 | -1.53 | [-2.82; -0.20] | -3.57 | -0.59 | 236 % |
| p10h0 | p10k6 fixed top-10 keys (F6) | -0.08 | [-1.53; +1.46] | -1.59 | +0.60 | 107 % |

(b) Affected Δ (RULEBOOK §3: cell - its twin on the keys where they differ; p10k6 vs p10h0 = the +6R take; p10h0 vs the base = the far part itself) against the same-trim null of the same count of month-stratified base keys.

| cell vs twin | affected n (2025 / 2026) | N out | obs pooled | obs 2025 | obs 2026 | null 2025 p50 / p75 / p95 | null 2026 p50 / p75 / p95 |
|---|---|---|---|---|---|---|---|
| p10k6 vs p10h0 | 52 (16 / 36) | 0 | -0.01 | -0.50 | +0.21 | +0.00 / +0.20 / +0.33 | +0.02 / +0.10 / +0.26 |
| p10k6 vs p10h0 | 52 (16 / 36) | 5 | -0.47 | -1.00 | -0.22 | +0.00 / +0.00 / +0.00 | -0.07 / -0.03 / -0.00 |
| p10k6 vs p10h0 | 52 (16 / 36) | 10 | -0.79 | -1.82 | -0.32 | +0.00 / +0.00 / +0.00 | -0.07 / -0.04 / -0.00 |
| p10k6 vs p10h0 | 52 (16 / 36) | 20 | -1.04 | -1.89 | -0.66 | +0.00 / +0.00 / +0.00 | -0.07 / -0.04 / -0.00 |
| p10k6 vs p10h0 | 52 (16 / 36) | p10k6 fixed top-10 keys (null trim 10) | +0.21 | +0.13 | +0.25 | +0.00 / +0.00 / +0.00 | -0.07 / -0.04 / -0.00 |
| p10h0 vs base | 615 (247 / 368) | 0 | +1.12 | +0.69 | +1.32 | +0.69 / +0.69 / +0.69 | +1.32 / +1.32 / +1.32 |
| p10h0 vs base | 615 (247 / 368) | 5 | -0.03 | -1.65 | +0.71 | -1.65 / -1.65 / -1.65 | +0.71 / +0.71 / +0.71 |
| p10h0 vs base | 615 (247 / 368) | 10 | -0.62 | -2.40 | +0.20 | -2.40 / -2.40 / -2.40 | +0.20 / +0.20 / +0.20 |
| p10h0 vs base | 615 (247 / 368) | 20 | -1.53 | -3.57 | -0.59 | -3.57 / -3.57 / -3.57 | -0.59 / -0.59 / -0.59 |
| p10h0 vs base | 615 (247 / 368) | p10k6 fixed top-10 keys (null trim 10) | -0.08 | -1.59 | +0.60 | -2.40 / -2.40 / -2.40 | +0.20 / +0.20 / +0.20 |

Null note: for p10k6 vs p10h0 the draws are zero on every untouched key (d = 0 where the +6R touch did not fire), so the null is lenient by construction; for p10h0 vs base the affected set is 615 of 615 keys, so a same-count draw is nearly the whole pool and the null is degenerate. Printed, not hidden.
Gate G1-e: the N = 0 null of `lib55.null_trim` equals `read53.aff_null` draw by draw (seed 1055, 400 draws): max |difference| 2.22e-16 pp; obs 2025 / 2026 by read53 -0.4992 / +0.2144.

## 4. The 10 best paired trades of the stored p10k6 (the fixed key set), by entry: coin, episode, R1 and the far stops 3 / 4 %

| rank | entry day | coin | paired Δ $ | far kind | base take legs | far MAE % (p10k6 life) | stop 3 % kills | stop 4 % kills | episode |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 2025-10-10 | USELESSUSDT | +11.14 | far stop | 0 | 5.3 | yes | yes | 2 |
| 2 | 2025-12-18 | FHEUSDT | +7.75 | take / pre-empted | 0 | 2.0 | no | no | 4 |
| 3 | 2026-08-30 | 4USDT | +7.68 | take / pre-empted | 3 | 5.0 | yes | yes | 9 |
| 4 | 2025-10-27 | RVVUSDT | +7.63 | take / pre-empted | 0 | 5.1 | yes | yes | 3 |
| 5 | 2026-05-29 | GENIUSUSDT | +7.50 | take / pre-empted | 0 | 4.3 | yes | yes | 8 |
| 6 | 2026-01-29 | SKRUSDT | +7.46 | take / pre-empted | 0 | 0.3 | no | no | 6 |
| 7 | 2025-09-01 | XPLUSDT | +7.45 | take / pre-empted | 8 | 0.0 | no | no | 1 |
| 8 | 2026-04-06 | JCTUSDT | +7.40 | take / pre-empted | 3 | 3.6 | yes | no | 7 |
| 9 | 2026-01-28 | PIPPINUSDT | +7.36 | take / pre-empted | 4 | 0.1 | no | no | 6 |
| 10 | 2025-12-25 | BEATUSDT | +7.36 | take / pre-empted | 3 | 1.9 | no | no | 5 |

Episodes (entries chained by gaps <= 24 h): **9 episodes for 10 trades** (1, 1, 1, 1, 1, 2, 1, 1, 1 trades each); distinct entry days 10; distinct coins 10; top-10 sum $+78.7 of $+89.1 (88 %).
Of the 10: base had >= 1 take leg (R1 keeps) 5 / killed by R1 5; the far stop 3 % ends the far part before its take / pre-emption on 5; the far stop 4 % on 4.
Second line, p10h0's own top 10: 5 of them are in the p10k6 top 10; p10h0 top-10 share 155 %.

## 5. Model of the far stop 3 / 4 % on stored prints (raw, before fees / funding / engine fills; the 4,5 bps exit cost once; A-pre p10k6, fp 10; MODEL, not the engine)

| far stop | far stops n (of the full-window first-come) | Δ vs the stop 6 % pooled pp a month | 2025 | 2026 |
|---|---|---|---|---|
| 3 % | 382 | -1.52 | -1.06 | -1.72 |
| 4 % | 330 | -1.48 | -1.06 | -1.66 |
| 6 % | 245 | +0.00 | +0.00 | +0.00 |
