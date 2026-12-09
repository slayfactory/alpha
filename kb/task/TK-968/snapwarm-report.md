# TK-968 968-A — warm vs snapshot-anchored replay of the 366 exact 2026 windows (amendment 10) — raw tables, no reading

**Dropped windows: 6 of 366 stored exact windows** (killed by OOM / extractor or feature error; removed from both sides — every table below holds the 360 windows present in both passes): nofill 1, touch 3, win 2.

| class | symbol | anchor | reason |
|---|---|---|---|
| nofill | BSBUSDT | 1774915413742 | feature error: no normal |
| touch | BSBUSDT | 1774902420000 | feature error: no normal |
| touch | BULLAUSDT | 1776094560000 | feature error: no normal |
| touch | ERAUSDT | 1779764340000 | feature error: no normal |
| win | BSBUSDT | 1774915445142 | feature error: no normal |
| win | ERAUSDT | 1779769034525 | feature error: no normal |

Reading note (critic of PS-1295): in rule 5(b) «same reading» means the H1–H3 AUC reading only. The chain's money verdicts on a set that holds a format-dependent family read «не ясно: данные», unless section H shows the same reading without that family.

Setups: stored exact 2026 windows 366 · warm windows with features 360 · compared (in both) 360 · engine trades 112 (loss 43, stop 6, win 63) · classes of all 360: loss 45, nofill 44, stop 6, touch 201, win 64.


## A. Frames found at each moment (stored / warm), with and without the bad flag

| moment | setups | stored frame | warm frame | warm frame missing, stored there | stored missing, warm there | both | ignoring bad: warm frame | ignoring bad: warm bad-flagged at the frame |
|---|---|---|---|---|---|---|---|---|
| signal − 3 min | 360 | 360 | 344 | 16 | 0 | 344 | 360 | 16 |
| signal | 360 | 360 | 344 | 16 | 0 | 344 | 360 | 17 |
| entry (signal + 4 ms) | 112 | 112 | 105 | 7 | 0 | 105 | 112 | 7 |

Entry frame = signal frame (stored): 112 of 112 trades.


## A2. Tape-family gate — the noise floor of tables B–F (amendment 13, Fable U9): book-independent features (`ntr3`, `sell60`, `buy60`, `sell3_ns`) and the top of the book (`spread_bps`, `bbL_N`, `imb1_10`) must not move between the two replays

Per feature and moment: share of setups with |Δ| > 20 % · median ratio warm ÷ stored · n both finite.

| feature | signal − 3 min | signal | entry (signal + 4 ms) |
|---|---|---|---|
| ntr3 | 0 % · 1,000 · 344 | 0 % · 1,000 · 344 | 0 % · 1,000 · 105 |
| sell60 | 1 % · 1,000 · 344 | 1 % · 1,000 · 344 | 1 % · 1,000 · 105 |
| buy60 | 1 % · 1,000 · 344 | 1 % · 1,000 · 344 | 0 % · 1,000 · 105 |
| sell3_ns | 0 % · 1,000 · 344 | 1 % · 1,000 · 344 | 0 % · 1,000 · 105 |
| spread_bps | 0 % · 1,000 · 344 | 0 % · 1,000 · 344 | 0 % · 1,000 · 105 |
| bbL_N | 0 % · 1,000 · 344 | 0 % · 1,000 · 344 | 0 % · 1,000 · 105 |
| imb1_10 | 0 % · 1,000 · 318 | 0 % · 1,000 · 343 | 0 % · 1,000 · 105 |

**Tape-family gate: FAIL** — max share of setups with |Δ| > 20 % over the 7 features and the 3 moments: 1 % (must be 0 %) — the noise floor of tables B–F is above 0. The differences of the book-dependent features in tables B–F are not read until the cause of this difference is found.

## B. Wall at L — signal − 3 min (stored vs warm; 360 setups)

| feature | n both | median warm ÷ stored | share \|Δ\| > 20 % | Spearman ρ warm vs stored | only stored | only warm |
|---|---|---|---|---|---|---|
| P | 343 | 1,000 | 0 % | 1,000 | 16 | 0 |
| ZL | 343 | 1,000 | 0 % | 1,000 | 16 | 0 |
| ZL_P | 197 | 1,000 | 0 % | — | 10 | 0 |
| P_norm | 343 | 1,000 | 0 % | 1,000 | 16 | 0 |
| ZL_norm | 343 | 1,000 | 0 % | 1,000 | 16 | 0 |
| normL | 360 | 1,000 | 1 % | 1,000 | 0 | 0 |
| N | 360 | 1,000 | 0 % | 1,000 | 0 | 0 |

## B. Wall at L — signal (stored vs warm; 360 setups)

| feature | n both | median warm ÷ stored | share \|Δ\| > 20 % | Spearman ρ warm vs stored | only stored | only warm |
|---|---|---|---|---|---|---|
| P | 343 | 1,000 | 0 % | 0,991 | 16 | 0 |
| ZL | 343 | 1,000 | 0 % | 0,989 | 16 | 0 |
| ZL_P | 328 | 1,000 | 0 % | 0,999 | 16 | 0 |
| P_norm | 343 | 1,000 | 1 % | 0,991 | 16 | 0 |
| ZL_norm | 343 | 1,000 | 1 % | 0,995 | 16 | 0 |
| normL | 360 | 1,000 | 1 % | 1,000 | 0 | 0 |
| N | 360 | 1,000 | 0 % | 1,000 | 0 | 0 |

## B. Wall at L — entry (signal + 4 ms) (stored vs warm; 112 setups)

| feature | n both | median warm ÷ stored | share \|Δ\| > 20 % | Spearman ρ warm vs stored | only stored | only warm |
|---|---|---|---|---|---|---|
| P | 105 | 1,000 | 0 % | 1,000 | 7 | 0 |
| ZL | 105 | 1,000 | 0 % | 1,000 | 7 | 0 |
| ZL_P | 104 | 1,000 | 0 % | 1,000 | 7 | 0 |
| P_norm | 105 | 1,000 | 1 % | 0,999 | 7 | 0 |
| ZL_norm | 105 | 1,000 | 1 % | 1,000 | 7 | 0 |
| normL | 112 | 1,000 | 2 % | 0,999 | 0 | 0 |
| N | 112 | 1,000 | 0 % | 1,000 | 0 | 0 |

## C. Stored walls the warm book misses (wall = P_norm / ZL_norm ≥ θ in the stored frame; measure in normal units or in $ (P = P_norm × normL, ZL = ZL_norm × normL); missed = warm < fraction × stored; same frame, both finite)

| moment | measure | θ (gate) | stored walls | warm < 0,5 × stored | warm < 0,8 × stored | warm = 0 | warm gate < θ | warm walls where stored < θ (of non-walls) |
|---|---|---|---|---|---|---|---|---|
| signal − 3 min | P_norm | 1 (P_norm) | 177 | 0 (0 %) | 0 (0 %) | 0 | 0 | 0 of 166 |
| signal − 3 min | P_norm | 3 (P_norm) | 91 | 0 (0 %) | 0 (0 %) | 0 | 0 | 0 of 252 |
| signal − 3 min | P_norm | 5 (P_norm) | 55 | 0 (0 %) | 0 (0 %) | 0 | 1 | 1 of 288 |
| signal − 3 min | P_norm | 10 (P_norm) | 31 | 0 (0 %) | 0 (0 %) | 0 | 0 | 0 of 312 |
| signal − 3 min | P ($) | 1 (P_norm) | 177 | 0 (0 %) | 0 (0 %) | 0 | 0 | 0 of 166 |
| signal − 3 min | P ($) | 3 (P_norm) | 91 | 0 (0 %) | 0 (0 %) | 0 | 0 | 0 of 252 |
| signal − 3 min | P ($) | 5 (P_norm) | 55 | 0 (0 %) | 0 (0 %) | 0 | 1 | 1 of 288 |
| signal − 3 min | P ($) | 10 (P_norm) | 31 | 0 (0 %) | 0 (0 %) | 0 | 0 | 0 of 312 |
| signal − 3 min | ZL_norm | 1 (ZL_norm) | 177 | 0 (0 %) | 0 (0 %) | 0 | 0 | 0 of 166 |
| signal − 3 min | ZL_norm | 3 (ZL_norm) | 91 | 0 (0 %) | 0 (0 %) | 0 | 0 | 0 of 252 |
| signal − 3 min | ZL_norm | 5 (ZL_norm) | 55 | 0 (0 %) | 0 (0 %) | 0 | 1 | 1 of 288 |
| signal − 3 min | ZL_norm | 10 (ZL_norm) | 31 | 0 (0 %) | 0 (0 %) | 0 | 0 | 0 of 312 |
| signal − 3 min | ZL ($) | 1 (ZL_norm) | 177 | 0 (0 %) | 0 (0 %) | 0 | 0 | 0 of 166 |
| signal − 3 min | ZL ($) | 3 (ZL_norm) | 91 | 0 (0 %) | 0 (0 %) | 0 | 0 | 0 of 252 |
| signal − 3 min | ZL ($) | 5 (ZL_norm) | 55 | 0 (0 %) | 0 (0 %) | 0 | 1 | 1 of 288 |
| signal − 3 min | ZL ($) | 10 (ZL_norm) | 31 | 0 (0 %) | 0 (0 %) | 0 | 0 | 0 of 312 |
| signal | P_norm | 1 (P_norm) | 327 | 1 (0 %) | 1 (0 %) | 0 | 1 | 0 of 16 |
| signal | P_norm | 3 (P_norm) | 242 | 1 (0 %) | 1 (0 %) | 0 | 1 | 1 of 101 |
| signal | P_norm | 5 (P_norm) | 186 | 1 (1 %) | 1 (1 %) | 0 | 1 | 0 of 157 |
| signal | P_norm | 10 (P_norm) | 107 | 1 (1 %) | 1 (1 %) | 0 | 1 | 3 of 236 |
| signal | P ($) | 1 (P_norm) | 327 | 1 (0 %) | 1 (0 %) | 0 | 1 | 0 of 16 |
| signal | P ($) | 3 (P_norm) | 242 | 1 (0 %) | 1 (0 %) | 0 | 1 | 1 of 101 |
| signal | P ($) | 5 (P_norm) | 186 | 1 (1 %) | 1 (1 %) | 0 | 1 | 0 of 157 |
| signal | P ($) | 10 (P_norm) | 107 | 1 (1 %) | 1 (1 %) | 0 | 1 | 3 of 236 |
| signal | ZL_norm | 1 (ZL_norm) | 275 | 1 (0 %) | 1 (0 %) | 1 | 2 | 1 of 68 |
| signal | ZL_norm | 3 (ZL_norm) | 122 | 0 (0 %) | 0 (0 %) | 0 | 1 | 0 of 221 |
| signal | ZL_norm | 5 (ZL_norm) | 82 | 0 (0 %) | 0 (0 %) | 0 | 1 | 0 of 261 |
| signal | ZL_norm | 10 (ZL_norm) | 53 | 0 (0 %) | 0 (0 %) | 0 | 0 | 2 of 290 |
| signal | ZL ($) | 1 (ZL_norm) | 275 | 1 (0 %) | 1 (0 %) | 1 | 2 | 1 of 68 |
| signal | ZL ($) | 3 (ZL_norm) | 122 | 0 (0 %) | 0 (0 %) | 0 | 1 | 0 of 221 |
| signal | ZL ($) | 5 (ZL_norm) | 82 | 0 (0 %) | 0 (0 %) | 0 | 1 | 0 of 261 |
| signal | ZL ($) | 10 (ZL_norm) | 53 | 0 (0 %) | 0 (0 %) | 0 | 0 | 2 of 290 |

### C2. Amendment 10a + 10b + 13 decision table — rule 5(a) reads the LARGEST of six lines: stored walls (P_norm ≥ θ) the warm book misses (warm < f × stored) on P_norm and on P in $; phantom walls (warm P_norm ≥ θ) the stored book does not confirm (stored < f × warm) on the same two measures; and the two UPPER lines (Fable U9): the stored walls with no warm value (no warm frame at the moment, or the value undefined in it) counted as missed = (missed + no warm value) ÷ every stored wall, on P_norm and on P in $

| moment | θ | stored walls (both frames) | missed: P_norm | missed: P ($) | warm walls | phantom: P_norm | phantom: P ($) | stored walls with no warm value: P_norm (of them no warm frame) | UPPER P_norm: (missed + no warm) ÷ all stored walls | UPPER P ($) | largest of the six, f = 0,5 | largest, f = 0,8 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| signal − 3 min | 1 | 177 | 0 (0 %) | 0 (0 %) | 177 | 0 (0 %) | 0 (0 %) | 10 of 187 (10) | 10 (5 %) | 10 (5 %) | 5 % | 5 % |
| signal − 3 min | 3 | 91 | 0 (0 %) | 0 (0 %) | 91 | 0 (0 %) | 0 (0 %) | 5 of 96 (5) | 5 (5 %) | 5 (5 %) | 5 % | 5 % |
| signal − 3 min | 5 | 55 | 0 (0 %) | 0 (0 %) | 55 | 0 (0 %) | 0 (0 %) | 3 of 58 (3) | 3 (5 %) | 3 (5 %) | 5 % | 5 % |
| signal − 3 min | 10 | 31 | 0 (0 %) | 0 (0 %) | 31 | 0 (0 %) | 0 (0 %) | 1 of 32 (1) | 1 (3 %) | 1 (3 %) | 3 % | 3 % |
| signal | 1 | 327 | 1 (0 %) | 1 (0 %) | 326 | 0 (0 %) | 0 (0 %) | 16 of 343 (16) | 17 (5 %) | 17 (5 %) | 5 % | 5 % |
| signal | 3 | 242 | 1 (0 %) | 1 (0 %) | 242 | 0 (0 %) | 0 (0 %) | 13 of 255 (13) | 14 (5 %) | 14 (5 %) | 5 % | 5 % |
| signal | 5 | 186 | 1 (1 %) | 1 (1 %) | 185 | 0 (0 %) | 0 (0 %) | 11 of 197 (11) | 12 (6 %) | 12 (6 %) | 6 % | 6 % |
| signal | 10 | 107 | 1 (1 %) | 1 (1 %) | 109 | 0 (0 %) | 0 (0 %) | 8 of 115 (8) | 9 (8 %) | 9 (8 %) | 8 % | 8 % |

Rule 5(a) cell (signal − 3 min, θ = 3, f = 0,5): stored walls 91 with both frames, 96 in all (5 with no warm value on P_norm, of them 5 with no warm frame at the moment); warm walls 91; the four shares 0 % · 0 % · 0 % · 0 % (missed P_norm · missed P $ · phantom P_norm · phantom P $) and the two upper lines 5 % · 5 % (P_norm · P $); **rule 5(a) reads the largest of the six: 5 %**. The replay warms for exactly 90 min and about 40 % of the 2025 windows warmed longer, so these shares are an upper bound for 2025.

normL (the normal at L: the median over the setup's samples of the 5-tick window sum at distance 2 from the best bid) warm ÷ stored per setup (both finite, stored > 0); it is one number per setup, the same at every moment:

| setups | n | median | p10 | p90 |
|---|---|---|---|---|
| all compared | 359 | 1,000 | 0,997 | 1,000 |
| stored walls at the signal (P_norm ≥ 3) | 255 | 1,000 | 0,999 | 1,000 |

Warm ÷ stored, P_norm at the signal, quantiles over the setups with stored P_norm ≥ 1 (both finite):

| moment | n | p10 | p25 | p50 | p75 | p90 |
|---|---|---|---|---|---|---|
| signal − 3 min | 177 | 1,000 | 1,000 | 1,000 | 1,000 | 1,000 |
| signal | 327 | 1,000 | 1,000 | 1,000 | 1,000 | 1,000 |

## D. Depth family (13 features): median warm ÷ stored · share |Δ| > 20 % · Spearman ρ · n both

| feature | signal − 3 min | signal | entry (signal + 4 ms) |
|---|---|---|---|
| zb_m | 1,000 · 0 % · 0,995 · 315 | 1,000 · 1 % · 0,997 · 343 | 1,000 · 0 % · 0,999 · 105 |
| zu_m | 1,000 · 0 % · 1,000 · 315 | 1,000 · 1 % · 0,998 · 343 | 1,000 · 0 % · 0,998 · 105 |
| za_m | 1,000 · 0 % · 0,995 · 315 | 1,000 · 1 % · 0,998 · 343 | 1,000 · 0 % · 0,998 · 105 |
| db10_m | 1,000 · 0 % · 0,999 · 315 | 1,000 · 1 % · 0,999 · 343 | 1,000 · 0 % · 0,999 · 105 |
| da10_m | 1,000 · 0 % · 0,999 · 315 | 1,000 · 1 % · 0,999 · 343 | 1,000 · 0 % · 0,999 · 105 |
| db50_m | 1,000 · 0 % · 0,993 · 315 | 1,000 · 1 % · 0,998 · 343 | 1,000 · 0 % · 0,999 · 105 |
| da50_m | 1,000 · 0 % · 0,995 · 315 | 1,000 · 1 % · 0,998 · 343 | 1,000 · 0 % · 0,998 · 105 |
| za_g30 | 1,000 · 0 % · 1,000 · 303 | 1,000 · 0 % · 0,993 · 338 | 1,000 · 0 % · 1,000 · 104 |
| zu_g30 | 1,000 · 0 % · 1,000 · 168 | 1,000 · 0 % · 1,000 · 266 | 1,000 · 0 % · 1,000 · 89 |
| zb_g10 | 1,000 · 0 % · 1,000 · 308 | 1,000 · 0 % · 0,995 · 336 | 1,000 · 0 % · 1,000 · 105 |
| zb_n | 1,000 · 2 % · 0,995 · 315 | 1,000 · 1 % · 0,997 · 343 | 1,000 · 1 % · 0,999 · 105 |
| zu_n | 1,000 · 1 % · 0,998 · 315 | 1,000 · 2 % · 0,999 · 343 | 1,000 · 3 % · 1,000 · 105 |
| za_n | 1,000 · 1 % · 0,991 · 315 | 1,000 · 1 % · 0,993 · 343 | 1,000 · 0 % · 0,999 · 105 |

## E. All park / TK-950 features by family (amendment 10b): per moment — median over the family's features of the share |Δ| > 20 % · features with share > 50 % · median Spearman ρ · features with ρ < 0,8 · median of the features' median ratios warm ÷ stored · the family's minimum ρ and its feature; last column = the class at the signal (rank lost: median ρ < 0,8; scale shift: ρ ≥ 0,8 and median ratio outside 0,8…1,25; share > 50 %: median share above 50 %; else stable). Per feature: `features-cmp.tsv`

| family | features | signal − 3 min | signal | entry (signal + 4 ms) | class at the signal |
|---|---|---|---|---|---|
| absorb | 1 | 0 % · 0 · 1,000 · 0 · 1,000 · min ρ 1,000 (absorb10) | 0 % · 0 · 0,987 · 0 · 1,000 · min ρ 0,987 (absorb10) | 0 % · 0 · 1,000 · 0 · 1,000 · min ρ 1,000 (absorb10) | stable |
| blink | 14 | 1 % · 0 · 0,999 · 0 · 1,000 · min ρ 0,993 (blink_bL_10) | 1 % · 0 · 0,999 · 0 · 1,000 · min ρ 0,991 (blink_aabove_10) | 1 % · 0 · 1,000 · 0 · 1,000 · min ρ 1,000 (blink_bnear_10) | stable |
| combo | 4 | 0 % · 0 · 1,000 · 0 · 1,000 · min ρ 0,998 (park_wall_blink) | 0 % · 0 · 1,000 · 0 · 1,000 · min ρ 0,999 (park_wall_blink) | 0 % · 0 · 1,000 · 0 · 1,000 · min ρ 1,000 (park_wall_blink) | stable |
| depth | 13 | 0 % · 0 · 0,998 · 0 · 1,000 · min ρ 0,991 (za_n) | 1 % · 0 · 0,998 · 0 · 1,000 · min ρ 0,993 (za_n) | 0 % · 0 · 0,999 · 0 · 1,000 · min ρ 0,998 (zu_m) | stable |
| flow | 30 | 1 % · 0 · 1,000 · 0 · 1,000 · min ρ 1,000 (add_bL_30) | 1 % · 0 · 0,998 · 0 · 1,000 · min ρ 0,991 (cancel_bL_10) | 0 % · 0 · 1,000 · 0 · 1,000 · min ρ 1,000 (cancel_bL_10) | stable |
| iceberg | 12 | 0 % · 0 · 1,000 · 0 · 1,000 · min ρ 1,000 (refill_anear_10) | 1 % · 0 · 0,999 · 0 · 1,000 · min ρ 0,988 (refill_bL_10) | 0 % · 0 · 1,000 · 0 · 1,000 · min ρ 1,000 (refill_bnear_30) | stable |
| layering | 4 | 1 % · 0 · 1,000 · 0 · 1,000 · min ρ 0,999 (ladder_b10) | 2 % · 0 · 0,998 · 0 · 1,000 · min ρ 0,995 (ladder_b10) | 1 % · 0 · 1,000 · 0 · 1,000 · min ρ 0,998 (ladder_a30) | stable |
| liq | 10 | 0 % · 0 · 1,000 · 0 · 1,000 · min ρ 1,000 (liqL900) | 0 % · 0 · 1,000 · 0 · 1,000 · min ρ 0,980 (liqL10) | 0 % · 0 · 1,000 · 0 · 1,000 · min ρ 1,000 (liqL900) | stable |
| queue | 6 | 0 % · 0 · 1,000 · 0 · 1,000 · min ρ 1,000 (bbq) | 0 % · 0 · 0,999 · 0 · 1,000 · min ρ 0,998 (imb10) | 0 % · 0 · 1,000 · 0 · 1,000 · min ρ 1,000 (baq) | stable |
| spoof | 10 | 3 % · 0 · 0,999 · 0 · 1,000 · min ρ 0,997 (pulln_b10) | 3 % · 0 · 0,995 · 0 · 1,000 · min ρ 0,987 (bid_cancel_add) | 1 % · 0 · 1,000 · 0 · 1,000 · min ρ 0,999 (pulln_a10) | stable |
| stuffing | 2 | 0 % · 0 · 1,000 · 0 · 1,000 · min ρ 1,000 (rate_ratio) | 0 % · 0 · 0,991 · 0 · 1,000 · min ρ 0,990 (rate1_ratio) | 0 % · 0 · 1,000 · 0 · 1,000 · min ρ 1,000 (rate_ratio) | stable |
| tape | 14 | 0 % · 0 · 1,000 · 0 · 1,000 · min ρ 1,000 (sell60) | 1 % · 0 · 0,999 · 0 · 1,000 · min ρ 0,989 (bb_d10) | 0 % · 0 · 1,000 · 0 · 1,000 · min ρ 1,000 (sell10) | stable |
| tk950 | 28 | 0 % · 0 · 1,000 · 0 · 1,000 · min ρ 0,999 (asks10_norm) | 0 % · 0 · 0,996 · 0 · 1,000 · min ρ 0,987 (cancL3_P) | 0 % · 0 · 1,000 · 0 · 1,000 · min ρ 0,999 (asks10_norm) | stable |
| walls | 16 | 1 % · 0 · 0,999 · 0 · 1,000 · min ρ 0,973 (amax_bps) | 2 % · 0 · 0,998 · 0 · 1,000 · min ρ 0,967 (bmax_bps) | 2 % · 0 · 0,999 · 0 · 1,000 · min ρ 0,981 (bmax_bps) | stable |

## F. The 24 shape flags (warm features use the stored cuts): setups where the flag flips · on stored / on warm · 0→1 / 1→0

| flag | signal − 3 min | signal | entry (signal + 4 ms) |
|---|---|---|---|
| S1 thick bids between price and L | 1 of 315 (0 %) · 173 / 174 · 1 / 0 | 2 of 343 (1 %) · 106 / 108 · 2 / 0 | 0 of 105 (0 %) · 38 / 38 · 0 / 0 |
| S2 bid wall under the price, above L | 0 of 315 (0 %) · 22 / 22 · 0 / 0 | 1 of 343 (0 %) · 96 / 97 · 1 / 0 | 0 of 105 (0 %) · 27 / 27 · 0 / 0 |
| S3 asks stacking onto the price | 0 of 303 (0 %) · 11 / 11 · 0 / 0 | 0 of 338 (0 %) · 17 / 17 · 0 / 0 | 0 of 104 (0 %) · 4 / 4 · 0 / 0 |
| S4 thin gap under L | 0 of 315 (0 %) · 131 / 131 · 0 / 0 | 1 of 343 (0 %) · 21 / 22 · 1 / 0 | 0 of 105 (0 %) · 1 / 1 · 0 / 0 |
| S5 ask wall within 100 bps above | 0 of 315 (0 %) · 152 / 152 · 0 / 0 | 0 of 343 (0 %) · 174 / 174 · 0 / 0 | 0 of 105 (0 %) · 55 / 55 · 0 / 0 |
| S6 bids under L pulled (30 s) | 0 of 168 (0 %) · 18 / 18 · 0 / 0 | 1 of 266 (0 %) · 8 / 9 · 1 / 0 | 0 of 89 (0 %) · 1 / 1 · 0 / 0 |
| S7 taker-sell burst (10 s) | 0 of 344 (0 %) · 32 / 32 · 0 / 0 | 0 of 344 (0 %) · 163 / 163 · 0 / 0 | 0 of 105 (0 %) · 34 / 34 · 0 / 0 |
| S8 sells absorbed at the best bid | 0 of 340 (0 %) · 24 / 24 · 0 / 0 | 1 of 344 (0 %) · 52 / 53 · 1 / 0 | 0 of 105 (0 %) · 13 / 13 · 0 / 0 |
| S9 blinking bids | 0 of 331 (0 %) · 88 / 88 · 0 / 0 | 0 of 343 (0 %) · 88 / 88 · 0 / 0 | 0 of 105 (0 %) · 25 / 25 · 0 / 0 |
| S10 blinking asks | 0 of 331 (0 %) · 80 / 80 · 0 / 0 | 2 of 343 (1 %) · 77 / 77 · 1 / 1 | 1 of 105 (1 %) · 24 / 23 · 0 / 1 |
| S11 iceberg refill on bids | 0 of 344 (0 %) · 180 / 180 · 0 / 0 | 0 of 344 (0 %) · 187 / 187 · 0 / 0 | 0 of 105 (0 %) · 57 / 57 · 0 / 0 |
| S12 iceberg refill on asks | 0 of 344 (0 %) · 262 / 262 · 0 / 0 | 0 of 344 (0 %) · 314 / 314 · 0 / 0 | 0 of 105 (0 %) · 97 / 97 · 0 / 0 |
| S13 ask ladder (layering) | 0 of 344 (0 %) · 201 / 201 · 0 / 0 | 1 of 344 (0 %) · 255 / 256 · 1 / 0 | 1 of 105 (1 %) · 75 / 76 · 1 / 0 |
| S14 bid ladder (layering) | 0 of 344 (0 %) · 254 / 254 · 0 / 0 | 2 of 344 (1 %) · 309 / 309 · 1 / 1 | 0 of 105 (0 %) · 95 / 95 · 0 / 0 |
| S15 update-rate surge (stuffing) | 0 of 326 (0 %) · 12 / 12 · 0 / 0 | 0 of 342 (0 %) · 28 / 28 · 0 / 0 | 0 of 105 (0 %) · 9 / 9 · 0 / 0 |
| S16 ask-heavy top of book | 0 of 318 (0 %) · 26 / 26 · 0 / 0 | 0 of 343 (0 %) · 11 / 11 · 0 / 0 | 0 of 105 (0 %) · 4 / 4 · 0 / 0 |
| S17 bid-heavy top of book | 0 of 318 (0 %) · 21 / 21 · 0 / 0 | 0 of 343 (0 %) · 13 / 13 · 0 / 0 | 0 of 105 (0 %) · 4 / 4 · 0 / 0 |
| S18 quiet tape | 1 of 344 (0 %) · 181 / 180 · 0 / 1 | 2 of 344 (1 %) · 114 / 112 · 0 / 2 | 0 of 105 (0 %) · 40 / 40 · 0 / 0 |
| S19 bids near the price pulled > added | 0 of 344 (0 %) · 16 / 16 · 0 / 0 | 1 of 344 (0 %) · 40 / 39 · 0 / 1 | 0 of 105 (0 %) · 11 / 11 · 0 / 0 |
| S1m thick bids, mean unit | 0 of 315 (0 %) · 3 / 3 · 0 / 0 | 1 of 343 (0 %) · 16 / 15 · 0 / 1 | 1 of 105 (1 %) · 10 / 9 · 0 / 1 |
| S2m bid wall, mean unit | 0 of 315 (0 %) · 9 / 9 · 0 / 0 | 0 of 343 (0 %) · 37 / 37 · 0 / 0 | 0 of 105 (0 %) · 13 / 13 · 0 / 0 |
| S3m asks stacking, mean unit | 0 of 303 (0 %) · 3 / 3 · 0 / 0 | 0 of 338 (0 %) · 14 / 14 · 0 / 0 | 0 of 104 (0 %) · 3 / 3 · 0 / 0 |
| S4m thin gap under L, mean unit | 0 of 315 (0 %) · 155 / 155 · 0 / 0 | 1 of 343 (0 %) · 29 / 30 · 1 / 0 | 0 of 105 (0 %) · 3 / 3 · 0 / 0 |
| S5m ask wall above, mean unit | 0 of 315 (0 %) · 102 / 102 · 0 / 0 | 1 of 343 (0 %) · 110 / 111 · 1 / 0 | 0 of 105 (0 %) · 33 / 33 · 0 / 0 |
| all 24 flags | 2 of 7666 (0 %) | 17 of 8152 (0 %) | 3 of 2502 (0 %) |

Rule 5(b), format-dependent at the signal: families none; flags with ≥ 20 % flips: none; columns removed in the «without» sets of section H: 0 of 188.

## I. Window format and warm-up

- warm-up age at the signal, minutes (p10 / p50 / p90): stored 90,0 / 90,9 / 310,3 · warm 90,0 / 90,1 / 90,8.
- warm book age at the signal incl. chain breaks before the window start (annot's wu_min counts breaks inside [w0, w1] only), minutes (p10 / p50 / p90): 51,6 / 90,0 / 90,8; warm windows with a chain break between the replay start and the signal: 63.
- warm windows by status: ok 333, partial 27 (stored: all 366 ok).
- warm windows with a chain break inside [signal − 3 min, window end]: 14; with an unverified span inside the window: 27 (stored 0 of 366).
- snapshot messages ignored per warm window (p10 / p50 / p90 / max): 1,0 / 3,0 / 4,0 / 73,0; age of the last snapshot at the signal, minutes (p10 / p50 / p90): 3,7 / 30,7 / 55,6 (343 setups with a snapshot before the signal); setups with a snapshot message inside [signal − 3 min, signal + 3 min]: 39.
- stored errors / missing in the warm pass: stored exact windows 366, warm windows with features 360, compared 360.

## G. Q1 at the signal — single features on the 2026 exact engine trades: stored vs warm (same trades, rows with both finite; setup bootstrap, 500 draws)

Trades 112: loss 43, stop 6, win 63. AUC = P(score of a loss > score of a rest trade), raw, not folded. **Decision line (amendment 13, Fable U8): the UNSELECTED line — every feature with ≥ 10 common rows, ≥ 3 positives and ≥ 3 rest; rule 5(b) at table G reads it only** (format-dependent iff the correlation of the AUCs stored vs warm < 0,80 or the mean |ΔAUC| ≥ 0,05; a stop label never confirms agreement). The top-8 table below is DESCRIPTIVE: its features are the Q1a top 8 (sig moment, by the weaker year, trades of both years, stored) of «stop vs rest» ∪ «small vs win», picked on STORED values of trades that include these 2026 trades, so the stored AUC carries the selection and «warm − stored» is biased below 0; it is not read and decides nothing.


### stop vs rest (positives 6 of 112)

**Decision line — all 188 features, unselected:** correlation of AUC stored vs warm 0,998; mean |ΔAUC| 0,002; max |ΔAUC| 0,020; features with |ΔAUC| ≥ 0,05: 0 of 188; features with |AUC − 0,5| ≥ 0,10: stored 29 · warm 28 · both (same sign) 27. **Rule 5(b) at table G: no difference seen (a stop label never confirms agreement: 6 stops, PS-1289 5(c)).**

Beside the decision line (critic of PS-1301; decides nothing, except that fewer than 10 informative features read «не ясно: нет сигнала»), the INFORMATIVE subset — features with |AUC − 0,5| ≥ 0,05 on the stored or the warm side: 93 of 188; correlation of AUC stored vs warm 0,998; mean |ΔAUC| 0,003.

Top 8 of the Q1a lists — descriptive, selected on stored values (not read):

| feature | family | in Q1a top | AUC stored [CI] | AUC warm [CI] | warm − stored [CI] | rule 5(c) (descriptive) | n both |
|---|---|---|---|---|---|---|---|
| bmax_bps | walls | small | 0,556 [0,391; 0,694] | 0,566 [0,398; 0,707] | 0,010 [0,000; 0,030] | n/a (stored CI has 0,5) | 105 |
| zu_m | depth | stop | 0,338 [0,156; 0,595] | 0,328 [0,149; 0,555] | −0,010 [−0,030; 0,000] | n/a (stored CI has 0,5) | 105 |
| za_m | depth | small | 0,438 [0,188; 0,654] | 0,418 [0,156; 0,651] | −0,020 [−0,080; 0,009] | n/a (stored CI has 0,5) | 105 |
| baq | queue | stop | 0,411 [0,121; 0,742] | 0,412 [0,121; 0,747] | 0,002 [0,000; 0,010] | n/a (stored CI has 0,5) | 105 |
| buy1 | tape | stop/small | 0,593 [0,354; 0,792] | 0,594 [0,356; 0,797] | 0,002 [0,000; 0,010] | n/a (stored CI has 0,5) | 105 |
| buy_burst | tape | small | 0,434 [0,218; 0,674] | 0,434 [0,218; 0,674] | 0,000 [0,000; 0,000] | n/a (stored CI has 0,5) | 105 |
| mliqL60 | liq | stop | 0,470 [0,223; 0,730] | 0,470 [0,223; 0,730] | 0,000 [0,000; 0,000] | n/a (stored CI has 0,5) | 105 |
| za_n | depth | stop | 0,431 [0,139; 0,728] | 0,411 [0,141; 0,704] | −0,020 [−0,079; 0,009] | n/a (stored CI has 0,5) | 105 |
| under_norm | tk950 | stop | 0,362 [0,175; 0,572] | 0,355 [0,165; 0,569] | −0,007 [−0,029; 0,007] | n/a (stored CI has 0,5) | 105 |
| sell3_P | tk950 | stop | 0,452 [0,194; 0,676] | 0,452 [0,194; 0,676] | 0,000 [0,000; 0,000] | n/a (stored CI has 0,5) | 104 |
| buy1_P | tk950 | stop/small | 0,565 [0,298; 0,775] | 0,565 [0,298; 0,775] | 0,000 [0,000; 0,000] | n/a (stored CI has 0,5) | 104 |
| buy3_P | tk950 | small | 0,480 [0,173; 0,736] | 0,480 [0,173; 0,736] | 0,000 [0,000; 0,000] | n/a (stored CI has 0,5) | 104 |
| buy3_ns | tk950 | small | 0,462 [0,186; 0,714] | 0,460 [0,186; 0,714] | −0,002 [−0,010; 0,000] | n/a (stored CI has 0,5) | 105 |
| rows3_rel | tk950 | small | 0,524 [0,349; 0,664] | 0,524 [0,349; 0,664] | 0,000 [0,000; 0,000] | n/a (stored CI has 0,5) | 105 |

### loss vs win (positives 49 of 112)

**Decision line — all 188 features, unselected:** correlation of AUC stored vs warm 0,999; mean |ΔAUC| 0,001; max |ΔAUC| 0,010; features with |ΔAUC| ≥ 0,05: 0 of 188; features with |AUC − 0,5| ≥ 0,10: stored 7 · warm 6 · both (same sign) 6. **Rule 5(b) at table G: not format-dependent.**

Beside the decision line (critic of PS-1301; decides nothing, except that fewer than 10 informative features read «не ясно: нет сигнала»), the INFORMATIVE subset — features with |AUC − 0,5| ≥ 0,05 on the stored or the warm side: 50 of 188; correlation of AUC stored vs warm 1,000; mean |ΔAUC| 0,001.

Top 8 of the Q1a lists — descriptive, selected on stored values (not read):

| feature | family | in Q1a top | AUC stored [CI] | AUC warm [CI] | warm − stored [CI] | rule 5(c) (descriptive) | n both |
|---|---|---|---|---|---|---|---|
| bmax_bps | walls | small | 0,598 [0,488; 0,700] | 0,595 [0,487; 0,699] | −0,003 [−0,022; 0,015] | n/a (stored CI has 0,5) | 105 |
| zu_m | depth | stop | 0,483 [0,376; 0,602] | 0,481 [0,369; 0,599] | −0,002 [−0,008; 0,003] | n/a (stored CI has 0,5) | 105 |
| za_m | depth | small | 0,495 [0,395; 0,603] | 0,491 [0,389; 0,601] | −0,003 [−0,012; 0,003] | n/a (stored CI has 0,5) | 105 |
| baq | queue | stop | 0,408 [0,293; 0,519] | 0,407 [0,292; 0,518] | −0,001 [−0,006; 0,002] | n/a (stored CI has 0,5) | 105 |
| buy1 | tape | stop/small | 0,457 [0,348; 0,562] | 0,457 [0,349; 0,562] | 0,000 [0,000; 0,002] | n/a (stored CI has 0,5) | 105 |
| buy_burst | tape | small | 0,396 [0,295; 0,505] | 0,396 [0,295; 0,505] | 0,000 [0,000; 0,000] | n/a (stored CI has 0,5) | 105 |
| mliqL60 | liq | stop | 0,517 [0,401; 0,623] | 0,517 [0,401; 0,623] | 0,000 [0,000; 0,000] | n/a (stored CI has 0,5) | 105 |
| za_n | depth | stop | 0,539 [0,426; 0,648] | 0,538 [0,426; 0,648] | −0,001 [−0,008; 0,004] | n/a (stored CI has 0,5) | 105 |
| under_norm | tk950 | stop | 0,398 [0,292; 0,507] | 0,401 [0,292; 0,511] | 0,003 [−0,005; 0,013] | n/a (stored CI has 0,5) | 105 |
| sell3_P | tk950 | stop | 0,423 [0,323; 0,533] | 0,423 [0,323; 0,533] | 0,000 [0,000; 0,000] | n/a (stored CI has 0,5) | 104 |
| buy1_P | tk950 | stop/small | 0,448 [0,345; 0,550] | 0,448 [0,345; 0,550] | 0,000 [0,000; 0,000] | n/a (stored CI has 0,5) | 104 |
| buy3_P | tk950 | small | 0,410 [0,309; 0,513] | 0,410 [0,309; 0,513] | 0,000 [0,000; 0,000] | n/a (stored CI has 0,5) | 104 |
| buy3_ns | tk950 | small | 0,403 [0,296; 0,519] | 0,402 [0,295; 0,519] | −0,001 [−0,003; 0,000] | n/a (stored CI has 0,5) | 105 |
| rows3_rel | tk950 | small | 0,399 [0,290; 0,503] | 0,399 [0,290; 0,503] | 0,000 [0,000; 0,000] | n/a (stored CI has 0,5) | 105 |

## H. Q1c at the signal — decision models WITHOUT wu_min (amendment 10b; Fable T5, T4)

Trades with features: 2025 230 (stops 28, loss 106), 2026 321 (stops 20, loss 128); the swap replaces the features of 112 stored / 105 warm of the 112 exact 2026 engine trades. PS-1267 parameters, min leaf max(15, 1 % of the rows); θ_q = the (1 − q) quantile of the model's score on a time-ordered inner 25 % hold-out of its training rows; AUC CI = setup bootstrap (500 draws). «× q» = fired share ÷ nominal q (1,0 = the nominal rate). q = 2 % is not printed: ≈ 2 expected fires, a blind check.


### H1. θ check in the blow-up direction — fits on 2026, scored on 2025 (stored 2026 fit vs the fit with the exact windows swapped to the warm replay)

| label | set | columns | model | train n (pos) | scored 2025: n · AUC [CI] | fired at q 5 / 10 / 20 % (count, share, × q) | blow-up (≥ 1,5 × q at ≥ 2 of 3 q) |
|---|---|---|---|---|---|---|---|
| stop | T | 56 | 2026 stored | 321 (20) | 230 · 0,435 [0,332; 0,534] | 16 (7 %, ×1,39) · 28 (12 %, ×1,22) · 64 (28 %, ×1,39) of 230 | no |
| stop | T | 56 | 2026 exact swapped to warm | 314 (20) | 230 · 0,421 [0,323; 0,528] | 19 (8 %, ×1,65) · 39 (17 %, ×1,70) · 71 (31 %, ×1,54) of 230 | yes |
| stop | N | 110 | 2026 stored | 321 (20) | 230 · 0,432 [0,333; 0,540] | 15 (7 %, ×1,30) · 37 (16 %, ×1,61) · 60 (26 %, ×1,30) of 230 | no |
| stop | N | 110 | 2026 exact swapped to warm | 314 (20) | 230 · 0,472 [0,374; 0,583] | 29 (13 %, ×2,52) · 39 (17 %, ×1,70) · 63 (27 %, ×1,37) of 230 | yes |
| stop | A | 376 | 2026 stored | 321 (20) | 230 · 0,499 [0,375; 0,620] | 34 (15 %, ×2,96) · 47 (20 %, ×2,04) · 100 (43 %, ×2,17) of 230 | yes |
| stop | A | 376 | 2026 exact swapped to warm | 314 (20) | 230 · 0,469 [0,355; 0,573] | 33 (14 %, ×2,87) · 41 (18 %, ×1,78) · 74 (32 %, ×1,61) of 230 | yes |
| stop | A-liq | 356 | 2026 stored | 321 (20) | 230 · 0,432 [0,330; 0,546] | 33 (14 %, ×2,87) · 51 (22 %, ×2,22) · 79 (34 %, ×1,72) of 230 | yes |
| stop | A-liq | 356 | 2026 exact swapped to warm | 314 (20) | 230 · 0,482 [0,395; 0,584] | 54 (23 %, ×4,70) · 74 (32 %, ×3,22) · 96 (42 %, ×2,09) of 230 | yes |
| loss | T | 56 | 2026 stored | 321 (128) | 230 · 0,453 [0,381; 0,531] | 2 (1 %, ×0,17) · 11 (5 %, ×0,48) · 62 (27 %, ×1,35) of 230 | no |
| loss | T | 56 | 2026 exact swapped to warm | 314 (124) | 230 · 0,463 [0,392; 0,537] | 6 (3 %, ×0,52) · 13 (6 %, ×0,57) · 51 (22 %, ×1,11) of 230 | no |
| loss | N | 110 | 2026 stored | 321 (128) | 230 · 0,484 [0,411; 0,561] | 12 (5 %, ×1,04) · 21 (9 %, ×0,91) · 53 (23 %, ×1,15) of 230 | no |
| loss | N | 110 | 2026 exact swapped to warm | 314 (124) | 230 · 0,509 [0,436; 0,583] | 11 (5 %, ×0,96) · 23 (10 %, ×1,00) · 43 (19 %, ×0,93) of 230 | no |
| loss | A | 376 | 2026 stored | 321 (128) | 230 · 0,505 [0,431; 0,583] | 6 (3 %, ×0,52) · 21 (9 %, ×0,91) · 80 (35 %, ×1,74) of 230 | no |
| loss | A | 376 | 2026 exact swapped to warm | 314 (124) | 230 · 0,488 [0,415; 0,571] | 2 (1 %, ×0,17) · 29 (13 %, ×1,26) · 73 (32 %, ×1,59) of 230 | no |
| loss | A-liq | 356 | 2026 stored | 321 (128) | 230 · 0,487 [0,417; 0,562] | 6 (3 %, ×0,52) · 22 (10 %, ×0,96) · 65 (28 %, ×1,41) of 230 | no |
| loss | A-liq | 356 | 2026 exact swapped to warm | 314 (124) | 230 · 0,493 [0,420; 0,574] | 12 (5 %, ×1,04) · 26 (11 %, ×1,13) · 59 (26 %, ×1,28) of 230 | no |

### H2. The 2025 → 2026 check beside it — one 2025 fit, scored on the 2026 rows stored and with the exact windows swapped

| label | set | model | scored 2026: n · AUC [CI] | fired at q 5 / 10 / 20 % (count, share, × q) | blow-up |
|---|---|---|---|---|---|
| stop | T | 2025 fit on 2026 stored | 321 · 0,472 [0,340; 0,617] | 7 (2 %, ×0,44) · 26 (8 %, ×0,81) · 52 (16 %, ×0,81) of 321 | no |
| stop | T | 2025 fit on 2026 exact swapped to warm | 314 · 0,479 [0,344; 0,635] | 7 (2 %, ×0,45) · 25 (8 %, ×0,80) · 52 (17 %, ×0,83) of 314 | no |
| stop | N | 2025 fit on 2026 stored | 321 · 0,456 [0,328; 0,575] | 12 (4 %, ×0,75) · 23 (7 %, ×0,72) · 71 (22 %, ×1,11) of 321 | no |
| stop | N | 2025 fit on 2026 exact swapped to warm | 314 · 0,461 [0,333; 0,596] | 12 (4 %, ×0,76) · 23 (7 %, ×0,73) · 70 (22 %, ×1,11) of 314 | no |
| stop | A | 2025 fit on 2026 stored | 321 · 0,420 [0,291; 0,551] | 21 (7 %, ×1,31) · 54 (17 %, ×1,68) · 87 (27 %, ×1,36) of 321 | no |
| stop | A | 2025 fit on 2026 exact swapped to warm | 314 · 0,419 [0,285; 0,553] | 21 (7 %, ×1,34) · 54 (17 %, ×1,72) · 87 (28 %, ×1,39) of 314 | no |
| stop | A-liq | 2025 fit on 2026 stored | 321 · 0,484 [0,358; 0,613] | 12 (4 %, ×0,75) · 19 (6 %, ×0,59) · 39 (12 %, ×0,61) of 321 | no |
| stop | A-liq | 2025 fit on 2026 exact swapped to warm | 314 · 0,483 [0,348; 0,611] | 12 (4 %, ×0,76) · 19 (6 %, ×0,61) · 39 (12 %, ×0,62) of 314 | no |
| loss | T | 2025 fit on 2026 stored | 321 · 0,506 [0,442; 0,570] | 14 (4 %, ×0,87) · 17 (5 %, ×0,53) · 44 (14 %, ×0,69) of 321 | no |
| loss | T | 2025 fit on 2026 exact swapped to warm | 314 · 0,502 [0,436; 0,564] | 12 (4 %, ×0,76) · 15 (5 %, ×0,48) · 40 (13 %, ×0,64) of 314 | no |
| loss | N | 2025 fit on 2026 stored | 321 · 0,510 [0,452; 0,570] | 6 (2 %, ×0,37) · 15 (5 %, ×0,47) · 30 (9 %, ×0,47) of 321 | no |
| loss | N | 2025 fit on 2026 exact swapped to warm | 314 · 0,506 [0,443; 0,576] | 6 (2 %, ×0,38) · 14 (4 %, ×0,45) · 28 (9 %, ×0,45) of 314 | no |
| loss | A | 2025 fit on 2026 stored | 321 · 0,560 [0,495; 0,625] | 32 (10 %, ×1,99) · 40 (12 %, ×1,25) · 62 (19 %, ×0,97) of 321 | no |
| loss | A | 2025 fit on 2026 exact swapped to warm | 314 · 0,567 [0,502; 0,633] | 31 (10 %, ×1,97) · 41 (13 %, ×1,31) · 61 (19 %, ×0,97) of 314 | no |
| loss | A-liq | 2025 fit on 2026 stored | 321 · 0,556 [0,489; 0,616] | 18 (6 %, ×1,12) · 28 (9 %, ×0,87) · 47 (15 %, ×0,73) of 321 | no |
| loss | A-liq | 2025 fit on 2026 exact swapped to warm | 314 · 0,561 [0,499; 0,626] | 17 (5 %, ×1,08) · 27 (9 %, ×0,86) · 46 (15 %, ×0,73) of 314 | no |

### H3. The 2025 fit on the exact 2026 trades only — stored vs warm features of the same trades (paired)

| label | set | n stored / warm / common (pos) | AUC stored [CI] | AUC warm [CI] | warm − stored [CI] | rule 5(c) | rank corr of scores |
|---|---|---|---|---|---|---|---|
| stop | T | 112 / 105 / 105 (6) | 0,552 [0,242; 0,814] | 0,588 [0,273; 0,832] | 0,035 [0,000; 0,119] | n/a (stored CI has 0,5) | 0,998 |
| stop | N | 112 / 105 / 105 (6) | 0,476 [0,213; 0,722] | 0,490 [0,239; 0,725] | 0,013 [0,000; 0,039] | n/a (stored CI has 0,5) | 0,999 |
| stop | A | 112 / 105 / 105 (6) | 0,498 [0,240; 0,761] | 0,497 [0,238; 0,762] | −0,002 [−0,014; 0,009] | n/a (stored CI has 0,5) | 0,999 |
| stop | A-liq | 112 / 105 / 105 (6) | 0,574 [0,365; 0,772] | 0,571 [0,350; 0,768] | −0,003 [−0,020; 0,010] | n/a (stored CI has 0,5) | 0,999 |
| loss | T | 112 / 105 / 105 (45) | 0,492 [0,392; 0,601] | 0,493 [0,395; 0,602] | 0,001 [0,000; 0,005] | n/a (stored CI has 0,5) | 1,000 |
| loss | N | 112 / 105 / 105 (45) | 0,490 [0,387; 0,594] | 0,493 [0,390; 0,595] | 0,003 [0,000; 0,008] | n/a (stored CI has 0,5) | 1,000 |
| loss | A | 112 / 105 / 105 (45) | 0,595 [0,493; 0,702] | 0,600 [0,498; 0,707] | 0,004 [−0,002; 0,015] | n/a (stored CI has 0,5) | 0,998 |
| loss | A-liq | 112 / 105 / 105 (45) | 0,573 [0,475; 0,671] | 0,578 [0,479; 0,676] | 0,005 [−0,001; 0,014] | n/a (stored CI has 0,5) | 0,999 |
