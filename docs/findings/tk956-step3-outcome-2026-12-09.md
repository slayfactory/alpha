# TK-956 step 3 — trade-outcome model on K0z (levers removed) applied to K5N; C5 «does the model replace the levers» — 09.12.2026

Prereg PS-1240 + PS-1269 + PS-1270 (critic PASS, review 3 @ 682462cc8) + **amendment 4 PS-1272 / PS-1273** (critic review 4 FIX @ 43118cf4c: C5 rerun with every K0z candidate scored, K5N-calibrated θ, boost null, wording). Money 500 $ margin, lev 5, 4 ms, engine = TK-954 binary md5 8a9ce172, gates passed (x3: K5N c5n byte-equal to `/data/tk951` on 15 windows; x0 and x0all: K0z c0z byte-equal to TK-957 on 15 windows; long mirror both-sides gate PASS on 15 windows). Windows from 28.06.2025 (В-266): 2025 = Sep–Dec (y09–y12 owned; Aug = training only), 2026 = Jan–Nov. Rows: c0z 3 642 (2025 1 468 / 2026 2 174, both sides), c5n 567, K0z candidates 4 742 (2025 1 766 / 2026 2 976). Model: LightGBM 7 leaves, 200 trees, TK-906 signal-time features, walk-forward by month. srv: `/data/tk956/outcome/res4/` (report.json, report3.md; `res/` = the PS-1270 run), `/data/tk956/x3`, `/data/tk956/x0`, `/data/tk956/x0all`, `/data/tk956/cand`.

## C5 re-read by В-267 (post-hoc; PS-1274 / PS-1276 / PS-1278 / PS-1280; critic review 8 PASS, Fable pass 2 PASS) — 09.12.2026

**Line one: the P(minus) skip is a candidate vs K0z only; as a trading line it is below K5N on every key metric in both years (2026 Sharpe 3,14 vs 3,77, перехай 66 vs 39 d, win rate 57,8 vs 61,4 %, R:R 1,27 vs 1,31; 2025 Σ −244 vs +183 $) → no forward days for it alone.** Critic review 9: PASS on numbers and rule (day-block CI re-run with 3 seeds on srv).

Affected setups only (`tools/p42/affected.py`), base = c0z, same-count null = 400 engine cells per line that permute the action's per-level-chain skip pattern among chains of equal length within the month (batch `/data/tk956/n5`, 1 203 cells, gate c0z == TK-957 PASS; `null_c5.py` v2), read `read_c5.py` → `/data/tk956/n5/c5read.json` / `.md`. The lines were read before (L-848, P(minus) offline pct 100 in 2026) → **post-hoc**; both labels reported, no label choice. Checks before the read: n of every line within 10 % of its null p50 (P(minus) 281 vs 277 / 403 vs 403; P(stop) 196 vs 210 / 375 vs 385; levers 215 vs 214 / 329 vs 329); the levers as a skip set L (`lev` = c0z + xk(L)) reproduce the c5n traded keys exactly (215 / 215, 329 / 329, 0 unmatched); Σ affected Δ = full-line Δ (identity ok on every line); affected keys outside the candidate set 0.

| line | year | affected n | Δ $ | Δ − null p50 $ | null p50 / p95 | CI 95 % | stops removed − added n · Δ $ | small n · Δ $ | wins n · Δ $ | months ≥ 3 aff. (share Δ ≥ 0) | перехай line / c0z d | stops in a row | verdict |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **skip P(minus) at q_lev** | 2025 | 404 | +787 | +264 | +523 / +870 | −108 … +1 764 | −42 · +1 512 | −154 · +554 | −158 · −1 280 | 4 (0,75) | 108 / 117 | 2 / 3 | |
| | 2026 | 793 | +764 | +843 | −78 / +296 | −117 … +1 764 | −69 · +2 553 | −312 · +976 | −322 · −2 764 | 11 (0,82) | 66 / 287 | 2 / 2 | **кандидат** |
| skip P(stop) at q_lev | 2025 | 503 | +712 | +21 | +690 / +1 007 | −263 … +1 738 | −50 · +1 856 | −182 · +589 | −207 · −1 734 | 4 (0,75) | 109 / 117 | 2 / 3 | |
| | 2026 | 797 | −262 | −220 | −43 / +319 | −1 133 … +569 | −59 · +2 146 | −293 · +897 | −379 · −3 306 | 11 (0,45) | 287 / 287 | 2 / 2 | **не работает** |
| levers (K5N c5n vs c0z; = lev) | 2025 | 428 | +1 214 | +639 | +575 / +878 | +275 … +2 263 | −50 · +1 827 | −196 · +665 | −174 · −1 279 | 4 (0,75) | 43 / 117 | 2 / 3 | |
| | 2026 | 781 | +881 | +953 | −72 / +272 | −122 … +1 942 | −76 · +2 767 | −348 · +1 079 | −353 · −2 964 | 11 (0,73) | 39 / 287 | 2 / 2 | **работает** (lev the same) |

Full lines (key metrics; 2025 = Sep–Dec, model cold start: q_lev train rows 72 / 152 / 337 / 596 for Sep / Oct / Nov / Dec):

| line | year | n | Sharpe | перехай d | max stops in a row | max minuses in a row | Σ $ |
|---|---|---|---|---|---|---|---|
| K0z c0z | 2025 / 2026 | 635 / 1 106 | −4,08 / 0,40 | 117 / 287 | 3 / 2 | 9 / 9 | −1 031 / +205 |
| K0z + skip P(minus) | 2025 / 2026 | 281 / 403 | −1,87 / 3,14 | 108 / 66 | 2 / 2 | 6 / 6 | −244 / +969 |
| K0z + skip P(stop) | 2025 / 2026 | 196 / 375 | −2,35 / −0,18 | 109 / 287 | 2 / 2 | 10 / 7 | −320 / −58 |
| K5N (c5n, same batch) | 2025 / 2026 | 215 / 329 | 1,28 / 3,77 | 43 / 39 | 2 / 2 | 8 / 6 | +183 / +1 086 |

P(minus) affected Δ per month: 2025 Sep +276, Oct +448, Nov +145, Dec −82; 2026 Jan −1, Feb +67, Mar +172, Apr +26, May +28, Jun +147, Jul +194, Aug +94, Sep +80, Oct −45, Nov +4 $.

Full lines, costs per year (critic review 9 item 3; `c5extra.py` → `/data/tk956/n5/c5extra.md`):

| line | year | n | win rate % | stops n · $ | small n · $ | wins n · $ | R:R |
|---|---|---|---|---|---|---|---|
| K0z c0z | 2025 | 635 | 46.1 | 74 · -2691 | 268 · -882 | 293 · +2542 | 0.83 |
| K0z c0z | 2026 | 1106 | 50.2 | 94 · -3467 | 457 · -1374 | 555 · +5046 | 1.03 |
| skip P(minus) | 2025 | 281 | 48.0 | 32 · -1179 | 114 · -328 | 135 · +1263 | 0.91 |
| skip P(minus) | 2026 | 403 | 57.8 | 25 · -915 | 145 · -398 | 233 · +2282 | 1.27 |
| skip P(stop) | 2025 | 196 | 43.9 | 24 · -835 | 86 · -293 | 86 · +809 | 0.92 |
| skip P(stop) | 2026 | 375 | 46.9 | 35 · -1321 | 164 · -477 | 176 · +1741 | 1.09 |
| K5N c5n | 2025 | 215 | 55.3 | 24 · -864 | 72 · -217 | 119 · +1264 | 0.94 |
| K5N c5n | 2026 | 329 | 61.4 | 18 · -701 | 109 · -295 | 202 · +2082 | 1.31 |

Skip P(minus) line per month:

| month | stops n · $ | small n · $ | wins n · $ | Σ $ |
|---|---|---|---|---|
| 2025-09 | 7 · -252 | 9 · -30 | 23 · +286 | +5 |
| 2025-10 | 10 · -350 | 32 · -117 | 29 · +288 | -179 |
| 2025-11 | 13 · -513 | 58 · -148 | 56 · +452 | -209 |
| 2025-12 | 2 · -63 | 15 · -33 | 27 · +236 | +139 |
| 2026-01 | 4 · -130 | 11 · -34 | 16 · +173 | +9 |
| 2026-02 | 2 · -108 | 23 · -64 | 35 · +364 | +193 |
| 2026-03 | 3 · -91 | 16 · -34 | 20 · +125 | -1 |
| 2026-04 | 2 · -64 | 12 · -23 | 18 · +164 | +77 |
| 2026-05 | 3 · -97 | 12 · -42 | 26 · +316 | +177 |
| 2026-06 | 4 · -170 | 11 · -31 | 24 · +218 | +18 |
| 2026-07 | 3 · -130 | 10 · -31 | 23 · +298 | +137 |
| 2026-08 | 1 · -33 | 19 · -54 | 27 · +181 | +93 |
| 2026-09 | 2 · -58 | 7 · -14 | 17 · +206 | +134 |
| 2026-10 | 1 · -34 | 11 · -41 | 12 · +74 | -1 |
| 2026-11 | 0 · +0 | 13 · -29 | 15 · +163 | +134 |

Equal-risk side lines (no decision; the action scaled to the c0z max dd / daily SD, 100 % reinvest on 500 $; c0z itself loses in 2025, so the 2025 scalings blow up):

| line | year | equal risk: max dd = c0z ×f · $ | daily SD = c0z ×f · $ | reinvest % (dd / sd / c0z) |
|---|---|---|---|---|
| xk623 | 2025 | ×2.67 · -653 | ×1.94 · -474 | -88 / -74 / -92 |
| xk623 | 2026 | ×4.29 · +4158 | ×1.67 · +1622 | +2800 / +1297 / -17 |
| xk613 | 2025 | ×2.14 · -683 | ×1.86 · -594 | -86 / -80 / -92 |
| xk613 | 2026 | ×1.54 · -89 | ×1.60 · -93 | -52 / -55 / -17 |
| levers | 2025 | ×5.83 · +1065 | ×1.78 · +325 | -98 / +29 / -92 |
| levers | 2026 | ×4.67 · +5069 | ×1.79 · +1947 | +21840 / +2564 / -17 |

Chance of «кандидат» or better under the null (each of the 400 draws read as an action against the others' p50 / p95, Δ > 0 both years): P(minus) 0.035, P(stop) 0.062; family of 2 labels 0.095.

Verdicts (4 cells):
- **«Модель заменяет рычаги»: нет — true− on these data, with a false− risk (the levers are in-sample).** P(minus) Δ below the levers in both years (+787 vs +1 214; +764 vs +881) and on the excess (+264 vs +639; +843 vs +953); перехай 108 / 66 d vs K5N 43 / 39 (guard ≤ × 1,25 fails both years). Caveat: the levers were fitted on these same data (in-sample), the model is walk-forward — the comparison favours the levers (size not measured).
- **Skip P(minus) on K0z: кандидат** (2026 Δ > p95 with 11 months, 82 % of them ≥ 0, without the best month +570; 2025 > p50 but < p95; CI includes 0 in both years). The gain is stop and small-minus removal (2026 net: 69 fewer stops — 74 removed, 5 added — +2 553 $ on stops; 312 fewer small minuses, +976 $) paid by 322 fewer wins (−2 764 $). Not «работает»: 2025 below p95 (cold start: 72–596 train rows), day-block CI lower bound < 0 in both years. False+ checks: post-hoc (lines read before), one-year strength (2026), the gap to the levers stays.
- **Skip P(stop) on K0z: не работает — true−** (2026 Δ −262, below p50; 2025 at p50).
- **Levers (K5N vs K0z): работает** (both years > p95, 2025 CI > 0) — reference only; fitted in-sample.

Not tested (Fable D4 / D5): ×1,5 boost on low P(minus) (only P(stop) was run); the opposite direction inside K5N (×1,5 on high P(minus): flagged K5N trades earn more in 4 of 4 cells, skip pct 5–22); a model trained on K5N-like rows (levers as features or K5N rows only).

## Verdicts (filed rules)

| cell | 2025 (Sep–Dec) | 2026 (Jan–Nov) | verdict |
|---|---|---|---|
| **C5 (decision, PS-1272): K0z + skip P(minus) at q_lev, every candidate scored (engine x0all)** | Σ −244 $ vs K5N +183, Sharpe −1,87 vs 1,28, перехай 108 vs 43 d, stops 32 · −1 179 (11,4 / 100) vs 24 · −864 (11,2), small 114 · −328 (40,6 / 100) vs 72 · −217 (33,5); null pct 91 | Σ +969 $ vs +1 058, Sharpe 3,12 vs 3,65, перехай 66 vs 39 d, stops 25 · −915 (6,2 / 100) vs 18 · −701 (5,5), small 145 · −398 (36,0) vs 108 · −295 (33,2), R:R 1,27 vs 1,31; null pct 100 | **не работает** (2025 fails every criterion; 2026 fails Sharpe, перехай, stops / 100, small / 100) |
| C5: K0z + skip P(stop) at q_lev (x0all) | Σ −320 $; realised skip share off target (offline +12,6 pp) → «не ясно» | Σ −58 $ vs +1 058, Sharpe −0,18, перехай 293 d; null pct 37 | **не работает** (2025 «не ясно», 2026 fails) |
| K5N + skip top P(stop) q 10 / 20 % (PS-1240) | Σ +183 → +239 / +241 $, Sharpe 1,28 → 1,67 / 1,70 — inside the null (pct 74–79), fired 2 / 3 stops → «мало стопов» | Σ +1 058 → +976 / +930 $, перехай 39 → 55 / 68 d; fired 34 / 57 trades: 1 / 2 stops, 24 / 40 wins | **не работает** (2026 worse, 2025 not readable on stops) |
| K5N + skip top P(minus) q 10 / 20 % (θ from K0z) | fires 1 / 11 trades | fires 2 / 9 trades | **не ясно, мало сделок (θ from K0z)** — K5N trades sit below a K0z-calibrated θ by construction |
| beside, post-hoc: K5N + skip P(minus) / P(small) / P(stop), θ calibrated on K5N (PS-1272 §2) | every skip / ×0,5 line below K5N Σ (+65 … +167 $ vs +183); null pct ≤ 52 | every line below K5N Σ; closest: skip P(small) q10 +1 055 vs +1 058, Sharpe 3,87 vs 3,65, перехай 35 vs 39 d (null pct 78); ×0,5 P(small) q10 +1 056 (pct 76) | **не работает** (no line ≥ p95 in either year; ×0,5 lines max pct 76) |

The PS-1270 engine line x0 (only the base K0z trades scored) is the unscored-refill bound: there the ≈ 374 re-signals on levels that a skip left unused traded unscored (2026: x0 733 trades vs x0all 403). The refills were re-touch signals on the same level (reentry=0: a skip does not use up the level), not freed portfolio slots: the c0z portfolio limits never bind (the signal-mode run without them gives the same trades). Candidate set = c0z in signal mode with reentry=2; every x0all trade is a scored candidate (0 of 931 xk623 / 791 xk613 trades outside the set).

What the numbers say: the levers are strong — K5N beats a same-count random K0z skip at pct 100 for Σ in both years and at 100 for small minuses (stops: 64 in 2025, 98 in 2026). The P(minus) model, with every candidate scored, closes **90 %** of the K0z → K5N Σ gap in 2026 (engine x0all +205 → +969 vs +1 058 $; offline 95 %: +1 018) and **65 %** in 2025 (−1 031 → −244 vs +183 $; offline 74 %), at about the levers' trade count (kept 36 % vs the target 31 % in 2026, 44 % vs 39 % in 2025). It does not reach the levers on any key metric in either year: 2026 Sharpe 3,12 vs 3,65, перехай 66 vs 39 d, stops 6,2 vs 5,5 / 100; 2025 negative.

Engine numbers, not offline (Fable § 4.2, critic review 10): in 2026 the P(minus) skip at q_lev takes K0z from 1 106 trades / 94 stops to 403 trades / 25 stops (trades −64 %, stops −73 %; offline the same skip read 94 → 20) — a stop enrichment of only ×1,15 over the trade cut; a same-count random skip keeps ≈ 34 stops, the model 25 (9 fewer). Its Σ is 92 % of the levers' Σ (+969 vs +1 058 $). In 2025 the stop rate does not move (K0z 11,7 → 11,4 per 100): the 2025 gain is skipping a losing base, not removing stops.

The useful reading of «модель не заменяет рычаги» is the other side of it: the walk-forward model, on the levers' own inputs (nc24, hour4, m3, coin240, btc_hot …) and without hindsight, recovers 90 % (2026) / 65 % (2025, cold start 72–596 train rows) of the K0z → K5N gap — out-of-sample support for the in-sample levers, not a failure of the model.

One-year qualifiers (percentile of 1 000 same-count random draws the Σ beats; ≈ 90 null cells were read — 30 lines × 3 year columns — the pct-100 cells are the best of them): P(minus) on K0z beats random in **2026 only** — q10 / q20 / q_lev pct 99 / 100 / 100 in 2026 vs 76 / 63 / 91 in 2025; P(stop) on K0z in **2025 only** — q10 / q20 pct 94 / 98 in 2025 vs 27 / 49 in 2026 (q_lev 32 / 37). Neither label carries information in both years (the TK-960 / TK-964 regime split). Null draws now run in a fixed month order; the PS-1270 run iterated a hash-ordered set, so its percentiles differ from these by Monte-Carlo noise (≤ 4 pp, e.g. P(stop) q_lev 34 / 35 → 32 / 37); lines, fired counts and C5 are identical.

Beside, no decision — ×1,5 on the bottom 10 / 20 % of P(stop) vs a same-count random ×1,5 per month (1 000 draws): K5N 2025 Σ +183 → +214 / +232 (null mean +194 / +211, pct 75 / 68), Sharpe 1,28 → 1,48 / 1,54 (pct 78 / 70); K5N 2026 Σ +1 058 → +1 156 / +1 182 (null +1 139 / +1 190, pct 62 / 44), Sharpe 3,65 → 3,54 / 3,50 (pct 28 / 25), перехай 39 → 44 d. K0z: pct 83 / 54 (2025), 98 / 45 (2026). The boost is not better than adding the same exposure at random (no line ≥ p95 in both years; K0z q10 2026 alone pct 98); the opposite direction of the stop label does not work either.

## Weak points

- 2025 = 4 test months; September is trained on August only (one window, y08); the stop-label skip in 2025 misses its target share by 12,6 pp (θ_lev from both-side scores, applied to short trades) → C5 stop line 2025 «не ясно».
- Few stops: K5N skip lines fire 1–3 stops per year → no stop-cut claim possible on K5N.
- Features = the TK-906 signal-time set only (minute bars, activity, BTC context, distance); no book / tape-at-level features; one fixed LightGBM setting (no tuning) — «не работает» is for this feature set.
- K0z m01–m06 uses the TK-947 rebuilt universe, K5N the old one (≈ +4–5 trades in 2026) — reading condition 2.
- Offline lines ignore re-signals; x0all includes them with every candidate scored; x0 (PS-1270) is the unscored bound. All three agree on every verdict.
- Untested: the model + a subset of levers (e.g. K0z minus only nc24), long side on K5N, other q on K0z for P(minus) beyond 10 / 20 % / q_lev, the P(minus) model as size ×0,5 on K0z at q_lev in the engine (offline `k0z-half-minus-qlev`: null pct 93 / 100).

## Full tables (report3.md of res4)

## C5 — skip share: realised vs target q_lev

| line | year | K0z n | skipped n | realised % | target q_lev % | Δ pp | ok |
|---|---|---|---|---|---|---|---|
| k0z-skip-stop-qlev | 2025 | 635 | 467 | 73.5 | 60.9 | +12.6 | NO → не ясно |
| k0z-skip-stop-qlev | 2025oct | 550 | 411 | 74.7 | 60.7 | +14.1 | NO → не ясно |
| k0z-skip-stop-qlev | 2026 | 1106 | 762 | 68.9 | 68.7 | +0.2 | yes |
| k0z-skip-minus-qlev | 2025 | 635 | 377 | 59.4 | 60.9 | -1.5 | yes |
| k0z-skip-minus-qlev | 2025oct | 550 | 329 | 59.8 | 60.7 | -0.9 | yes |
| k0z-skip-minus-qlev | 2026 | 1106 | 747 | 67.5 | 68.7 | -1.2 | yes |

## C5 — rule (PS-1270) per year

| line | source | year | Sharpe ≥ | перехай ≤ | stops/100 ≤ | small/100 ≤ | ≥ p95 null | fired stops | pass |
|---|---|---|---|---|---|---|---|---|---|
| k0z-skip-stop-qlev | offline | 2025 | False | False | False | False | False (32) | 51 | False |
| k0z-skip-stop-qlev | offline | 2026 | False | False | False | False | False (37) | 63 | False |
| k0z-skip-stop-qlev | engine | 2025 | False | False | False | False | False (32) | 51 | False |
| k0z-skip-stop-qlev | engine | 2026 | False | False | False | False | False (37) | 63 | False |
| k0z-skip-stop-qlev | engine-all | 2025 | False | False | False | False | False (32) | 51 | False |
| k0z-skip-stop-qlev | engine-all | 2026 | False | False | False | False | False (37) | 63 | False |
| k0z-skip-minus-qlev | offline | 2025 | False | False | True | False | False (91) | 46 | False |
| k0z-skip-minus-qlev | offline | 2026 | False | False | False | False | True (100) | 74 | False |
| k0z-skip-minus-qlev | engine | 2025 | False | False | False | False | False (91) | 46 | False |
| k0z-skip-minus-qlev | engine | 2026 | False | False | False | False | True (100) | 74 | False |
| k0z-skip-minus-qlev | engine-all | 2025 | False | False | False | False | False (91) | 46 | False |
| k0z-skip-minus-qlev | engine-all | 2026 | False | False | False | False | True (100) | 74 | False |

k0z-skip-stop-qlev offline: **не работает**; k0z-skip-stop-qlev engine: **не работает**; k0z-skip-stop-qlev engine-all: **не работает**; k0z-skip-minus-qlev offline: **не работает**; k0z-skip-minus-qlev engine: **не работает**; k0z-skip-minus-qlev engine-all: **не работает**

Reading condition 2: K0z m01–m06 = the TK-947 rebuilt universe, K5N = the old one (≈ +4–5 trades in 2026).

## C5 engine lines: trades kept vs the K0z base, and the share of the K0z → K5N Σ gap closed

| line | source | year | K0z n | line n | kept % | 1 − q_lev % | Σ line $ | Σ K0z $ | Σ K5N $ | gap closed % |
|---|---|---|---|---|---|---|---|---|---|---|
| k0z-skip-stop-qlev | offline | 2025 | 635 | 168 | 26.5 | 39.1 | -340 | -1031 | +183 | 57 |
| k0z-skip-stop-qlev | offline | 2025oct | 550 | 139 | 25.3 | 39.3 | -259 | -760 | +84 | 59 |
| k0z-skip-stop-qlev | offline | 2026 | 1106 | 344 | 31.1 | 31.3 | +20 | +205 | +1058 | -22 |
| k0z-skip-stop-qlev | engine | 2025 | 635 | 386 | 60.8 | 39.1 | -447 | -1031 | +183 | 48 |
| k0z-skip-stop-qlev | engine | 2025oct | 550 | 332 | 60.4 | 39.3 | -344 | -760 | +84 | 49 |
| k0z-skip-stop-qlev | engine | 2026 | 1106 | 721 | 65.2 | 31.3 | +266 | +205 | +1058 | 7 |
| k0z-skip-stop-qlev | engine-all | 2025 | 635 | 196 | 30.9 | 39.1 | -320 | -1031 | +183 | 59 |
| k0z-skip-stop-qlev | engine-all | 2025oct | 550 | 163 | 29.6 | 39.3 | -234 | -760 | +84 | 62 |
| k0z-skip-stop-qlev | engine-all | 2026 | 1106 | 375 | 33.9 | 31.3 | -58 | +205 | +1058 | -31 |
| k0z-skip-minus-qlev | offline | 2025 | 635 | 258 | 40.6 | 39.1 | -129 | -1031 | +183 | 74 |
| k0z-skip-minus-qlev | offline | 2025oct | 550 | 221 | 40.2 | 39.3 | -231 | -760 | +84 | 63 |
| k0z-skip-minus-qlev | offline | 2026 | 1106 | 359 | 32.5 | 31.3 | +1018 | +205 | +1058 | 95 |
| k0z-skip-minus-qlev | engine | 2025 | 635 | 449 | 70.7 | 39.1 | -512 | -1031 | +183 | 43 |
| k0z-skip-minus-qlev | engine | 2025oct | 550 | 389 | 70.7 | 39.3 | -422 | -760 | +84 | 40 |
| k0z-skip-minus-qlev | engine | 2026 | 1106 | 733 | 66.3 | 31.3 | +732 | +205 | +1058 | 62 |
| k0z-skip-minus-qlev | engine-all | 2025 | 635 | 281 | 44.3 | 39.1 | -244 | -1031 | +183 | 65 |
| k0z-skip-minus-qlev | engine-all | 2025oct | 550 | 242 | 44.0 | 39.3 | -249 | -760 | +84 | 61 |
| k0z-skip-minus-qlev | engine-all | 2026 | 1106 | 403 | 36.4 | 31.3 | +969 | +205 | +1058 | 90 |

## Boost ×1,5 on the bottom q of P(stop) vs a same-count random ×1,5 (% of 1 000 draws the line beats; beside)

| line | year | Σ $ (null mean) | Sharpe (null mean) | Σ pct | Sharpe pct | stops n pct | small n pct | stops $ pct | small $ pct |
|---|---|---|---|---|---|---|---|---|---|
| boost-stop-q10 | 2025 | +214 (+194) | 1.48 (1.31) | 75 | 78 | 0 | 0 | 83 | 19 |
| boost-stop-q10 | 2025oct | +116 (+91) | 1.00 (0.78) | 82 | 83 | 0 | 0 | 77 | 41 |
| boost-stop-q10 | 2026 | +1156 (+1139) | 3.54 (3.63) | 62 | 28 | 0 | 0 | 22 | 59 |
| boost-stop-q20 | 2025 | +232 (+211) | 1.54 (1.37) | 68 | 70 | 0 | 0 | 75 | 7 |
| boost-stop-q20 | 2025oct | +131 (+105) | 1.08 (0.85) | 75 | 75 | 0 | 0 | 69 | 26 |
| boost-stop-q20 | 2026 | +1182 (+1190) | 3.50 (3.63) | 44 | 25 | 0 | 0 | 21 | 60 |
| k0z-boost-stop-q10 | 2025 | -1009 (-1061) | -3.85 (-4.02) | 83 | 78 | 0 | 0 | 90 | 69 |
| k0z-boost-stop-q10 | 2025oct | -703 (-777) | -3.33 (-3.65) | 94 | 90 | 0 | 0 | 93 | 87 |
| k0z-boost-stop-q10 | 2026 | +376 (+229) | 0.68 (0.41) | 98 | 98 | 0 | 0 | 78 | 55 |
| k0z-boost-stop-q20 | 2025 | -1070 (-1075) | -3.91 (-3.95) | 54 | 57 | 0 | 0 | 64 | 44 |
| k0z-boost-stop-q20 | 2025oct | -749 (-784) | -3.39 (-3.58) | 72 | 73 | 0 | 0 | 71 | 71 |
| k0z-boost-stop-q20 | 2026 | +235 (+248) | 0.40 (0.43) | 45 | 44 | 0 | 0 | 20 | 40 |

## Levers vs a same-count random K0z skip (percentile the K5N line beats)

| year | Σ | stops n | small n | stops $ | small $ | stops/100 | small/100 |
|---|---|---|---|---|---|---|---|
| 2025 | 100 | 63 | 100 | 68 | 100 | 63 | 100 |
| 2025oct | 97 | 26 | 100 | 32 | 100 | 26 | 100 |
| 2026 | 100 | 99 | 100 | 97 | 100 | 99 | 100 |

## Engine x3 (K5N + model skip) — per year

| line | n | Σ $ | перехай d | WR % | Sharpe | stops in a row | minuses in a row | minuses n | stops n · $ | small n · $ | wins n · $ | R:R |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| K5N c5n 2025 | 215 | +183 | 43 | 55 | 1.28 | 2 | 8 | 96 | 24 · -864 | 72 · -217 | 119 · +1264 | 0.94 |
| skip-stop-q10 (xk511) 2025 | 209 | +239 | 43 | 56 | 1.67 | 2 | 7 | 92 | 22 · -801 | 70 · -219 | 117 · +1259 | 0.97 |
| skip-stop-q20 (xk512) 2025 | 196 | +241 | 43 | 55 | 1.70 | 2 | 7 | 88 | 21 · -768 | 67 · -204 | 108 · +1214 | 1.02 |
| skip-minus-q10 (xk521) 2025 | 214 | +163 | 43 | 55 | 1.14 | 2 | 8 | 96 | 24 · -864 | 72 · -217 | 118 · +1245 | 0.94 |
| skip-minus-q20 (xk522) 2025 | 208 | +140 | 43 | 55 | 1.03 | 2 | 7 | 94 | 23 · -832 | 71 · -218 | 114 · +1190 | 0.93 |
| K5N c5n 2025oct | 177 | +84 | 43 | 56 | 0.74 | 2 | 8 | 78 | 21 · -765 | 57 · -170 | 99 · +1019 | 0.86 |
| skip-stop-q10 (xk511) 2025oct | 171 | +142 | 43 | 57 | 1.24 | 2 | 4 | 74 | 19 · -702 | 55 · -170 | 97 · +1014 | 0.89 |
| skip-stop-q20 (xk512) 2025oct | 162 | +174 | 43 | 56 | 1.54 | 2 | 4 | 71 | 18 · -669 | 53 · -160 | 91 · +1004 | 0.94 |
| skip-minus-q10 (xk521) 2025oct | 176 | +65 | 43 | 56 | 0.57 | 2 | 8 | 78 | 21 · -765 | 57 · -170 | 98 · +1000 | 0.85 |
| skip-minus-q20 (xk522) 2025oct | 170 | +42 | 43 | 55 | 0.39 | 2 | 4 | 76 | 20 · -734 | 56 · -170 | 94 · +945 | 0.85 |
| K5N c5n 2026 | 325 | +1058 | 39 | 61 | 3.65 | 2 | 6 | 126 | 18 · -701 | 108 · -295 | 199 · +2054 | 1.31 |
| skip-stop-q10 (xk511) 2026 | 304 | +976 | 55 | 60 | 3.41 | 2 | 6 | 121 | 18 · -668 | 103 · -278 | 183 · +1921 | 1.34 |
| skip-stop-q20 (xk512) 2026 | 293 | +930 | 68 | 60 | 3.35 | 2 | 6 | 118 | 17 · -634 | 101 · -270 | 175 · +1834 | 1.37 |
| skip-minus-q10 (xk521) 2026 | 324 | +1056 | 39 | 61 | 3.64 | 2 | 6 | 126 | 18 · -701 | 108 · -296 | 198 · +2053 | 1.31 |
| skip-minus-q20 (xk522) 2026 | 320 | +1054 | 50 | 61 | 3.71 | 2 | 6 | 125 | 17 · -668 | 108 · -296 | 195 · +2017 | 1.34 |

## Engine x0 (K0z + model skip) — per year

| line | n | Σ $ | перехай d | WR % | Sharpe | stops in a row | minuses in a row | minuses n | stops n · $ | small n · $ | wins n · $ | R:R |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| K0z c0z 2025 | 635 | -1031 | 118 | 46 | -4.07 | 3 | 10 | 342 | 74 · -2691 | 268 · -882 | 293 · +2542 | 0.83 |
| xk611 2025 | 611 | -879 | 118 | 46 | -3.53 | 3 | 10 | 331 | 69 · -2498 | 262 · -868 | 280 · +2487 | 0.87 |
| xk612 2025 | 556 | -691 | 118 | 45 | -3.07 | 2 | 10 | 304 | 62 · -2228 | 242 · -765 | 252 · +2302 | 0.93 |
| xk613 2025 | 386 | -447 | 107 | 44 | -2.42 | 3 | 13 | 215 | 45 · -1646 | 170 · -522 | 171 · +1721 | 1.00 |
| xk621 2025 | 621 | -941 | 118 | 46 | -3.77 | 3 | 10 | 335 | 70 · -2551 | 265 · -867 | 286 · +2478 | 0.85 |
| xk622 2025 | 592 | -969 | 118 | 46 | -4.15 | 3 | 10 | 322 | 67 · -2489 | 255 · -842 | 270 · +2361 | 0.85 |
| xk623 2025 | 449 | -512 | 114 | 46 | -2.82 | 2 | 10 | 244 | 51 · -1891 | 193 · -568 | 205 · +1946 | 0.94 |
| K0z c0z 2025oct | 550 | -760 | 92 | 45 | -3.72 | 3 | 9 | 300 | 60 · -2175 | 240 · -781 | 250 · +2196 | 0.89 |
| xk611 2025oct | 531 | -698 | 92 | 45 | -3.41 | 3 | 8 | 292 | 57 · -2081 | 235 · -762 | 239 · +2146 | 0.92 |
| xk612 2025oct | 485 | -443 | 92 | 45 | -2.46 | 2 | 8 | 268 | 50 · -1811 | 218 · -669 | 217 · +2036 | 1.01 |
| xk613 2025oct | 332 | -344 | 92 | 44 | -2.34 | 3 | 11 | 186 | 37 · -1360 | 149 · -436 | 146 · +1452 | 1.03 |
| xk621 2025oct | 537 | -702 | 92 | 45 | -3.48 | 3 | 9 | 294 | 57 · -2069 | 237 · -766 | 243 · +2133 | 0.91 |
| xk622 2025oct | 510 | -731 | 92 | 45 | -3.92 | 3 | 8 | 282 | 54 · -2006 | 228 · -742 | 228 · +2017 | 0.91 |
| xk623 2025oct | 389 | -422 | 92 | 44 | -2.95 | 2 | 8 | 216 | 41 · -1543 | 175 · -507 | 173 · +1628 | 0.99 |
| K0z c0z 2026 | 1106 | +205 | 294 | 50 | 0.39 | 2 | 9 | 551 | 94 · -3467 | 457 · -1374 | 555 · +5046 | 1.03 |
| xk611 2026 | 1040 | +67 | 294 | 50 | 0.13 | 3 | 10 | 522 | 91 · -3311 | 431 · -1312 | 518 · +4689 | 1.02 |
| xk612 2026 | 987 | +110 | 294 | 49 | 0.22 | 3 | 9 | 500 | 85 · -3085 | 415 · -1242 | 487 · +4437 | 1.05 |
| xk613 2026 | 721 | +266 | 294 | 50 | 0.58 | 3 | 9 | 364 | 64 · -2362 | 300 · -860 | 357 · +3488 | 1.10 |
| xk621 2026 | 1051 | +298 | 294 | 51 | 0.57 | 2 | 9 | 519 | 90 · -3344 | 429 · -1293 | 532 · +4934 | 1.04 |
| xk622 2026 | 987 | +478 | 240 | 51 | 0.94 | 2 | 8 | 481 | 84 · -3079 | 397 · -1179 | 506 · +4736 | 1.06 |
| xk623 2026 | 733 | +732 | 106 | 53 | 1.61 | 3 | 7 | 344 | 60 · -2191 | 284 · -838 | 389 · +3761 | 1.10 |

## Engine x0all (K0z + model skip, every candidate scored) — per year

| line | n | Σ $ | перехай d | WR % | Sharpe | stops in a row | minuses in a row | minuses n | stops n · $ | small n · $ | wins n · $ | R:R |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| K0z c0z 2025 | 635 | -1031 | 118 | 46 | -4.07 | 3 | 10 | 342 | 74 · -2691 | 268 · -882 | 293 · +2542 | 0.83 |
| xk611 2025 | 598 | -858 | 118 | 46 | -3.49 | 3 | 9 | 320 | 68 · -2466 | 252 · -832 | 278 · +2440 | 0.85 |
| xk612 2025 | 506 | -535 | 118 | 46 | -2.54 | 3 | 9 | 273 | 55 · -1958 | 218 · -699 | 233 · +2121 | 0.94 |
| xk613 2025 | 196 | -320 | 109 | 44 | -2.35 | 2 | 11 | 110 | 24 · -835 | 86 · -293 | 86 · +809 | 0.92 |
| xk621 2025 | 612 | -929 | 118 | 46 | -3.76 | 3 | 10 | 328 | 69 · -2521 | 259 · -856 | 284 · +2448 | 0.84 |
| xk622 2025 | 556 | -864 | 118 | 46 | -3.74 | 3 | 10 | 300 | 64 · -2331 | 236 · -796 | 256 · +2262 | 0.85 |
| xk623 2025 | 281 | -244 | 108 | 48 | -1.87 | 2 | 7 | 146 | 32 · -1179 | 114 · -328 | 135 · +1263 | 0.91 |
| K0z c0z 2025oct | 550 | -760 | 92 | 45 | -3.72 | 3 | 9 | 300 | 60 · -2175 | 240 · -781 | 250 · +2196 | 0.89 |
| xk611 2025oct | 522 | -719 | 92 | 45 | -3.55 | 3 | 8 | 285 | 57 · -2081 | 228 · -737 | 237 · +2099 | 0.90 |
| xk612 2025oct | 440 | -325 | 92 | 45 | -1.94 | 3 | 8 | 241 | 44 · -1573 | 197 · -613 | 199 · +1861 | 1.03 |
| xk613 2025oct | 163 | -234 | 92 | 42 | -2.22 | 2 | 11 | 95 | 19 · -646 | 76 · -247 | 68 · +660 | 1.03 |
| xk621 2025oct | 529 | -689 | 92 | 46 | -3.45 | 3 | 9 | 287 | 56 · -2039 | 231 · -755 | 242 · +2105 | 0.89 |
| xk622 2025oct | 475 | -623 | 92 | 45 | -3.39 | 3 | 8 | 260 | 51 · -1848 | 209 · -696 | 215 · +1921 | 0.91 |
| xk623 2025oct | 242 | -249 | 92 | 46 | -2.57 | 2 | 7 | 130 | 25 · -927 | 105 · -299 | 112 · +977 | 0.92 |
| K0z c0z 2026 | 1106 | +205 | 294 | 50 | 0.39 | 2 | 9 | 551 | 94 · -3467 | 457 · -1374 | 555 · +5046 | 1.03 |
| xk611 2026 | 1007 | +99 | 294 | 50 | 0.19 | 3 | 10 | 505 | 88 · -3215 | 417 · -1252 | 502 · +4566 | 1.03 |
| xk612 2026 | 904 | +177 | 294 | 50 | 0.38 | 3 | 9 | 454 | 77 · -2791 | 377 · -1110 | 450 · +4078 | 1.05 |
| xk613 2026 | 375 | -58 | 293 | 47 | -0.18 | 3 | 7 | 199 | 35 · -1321 | 164 · -477 | 176 · +1741 | 1.09 |
| xk621 2026 | 1009 | +613 | 119 | 52 | 1.20 | 2 | 10 | 488 | 81 · -3051 | 407 · -1212 | 521 · +4875 | 1.07 |
| xk622 2026 | 892 | +851 | 96 | 53 | 1.76 | 2 | 9 | 423 | 69 · -2595 | 354 · -1043 | 469 · +4489 | 1.11 |
| xk623 2026 | 403 | +969 | 66 | 58 | 3.12 | 2 | 6 | 170 | 25 · -915 | 145 · -398 | 233 · +2282 | 1.27 |

## Offline lines per year (post-multiplication, no slot freeing)

| line | n | Σ $ | перехай d | WR % | Sharpe | stops in a row | minuses in a row | minuses n | stops n · $ | small n · $ | wins n · $ | R:R |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| K5N base 2025 | 215 | +183 | 43 | 55 | 1.28 | 2 | 8 | 96 | 24 · -864 | 72 · -217 | 119 · +1264 | 0.94 |
| boost-stop-q10 2025 | 215 | +214 | 43 | 55 | 1.48 | 2 | 8 | 96 | 24 · -864 | 72 · -228 | 119 · +1306 | 0.97 |
| boost-stop-q20 2025 | 215 | +232 | 43 | 55 | 1.54 | 2 | 8 | 96 | 24 · -896 | 72 · -241 | 119 · +1369 | 0.97 |
| half-minus-q10 2025 | 215 | +173 | 43 | 55 | 1.21 | 2 | 8 | 96 | 24 · -864 | 72 · -217 | 119 · +1254 | 0.94 |
| half-minus-q20 2025 | 215 | +165 | 43 | 55 | 1.20 | 2 | 8 | 96 | 24 · -848 | 72 · -211 | 119 · +1225 | 0.93 |
| half-small-q10 2025 | 215 | +173 | 43 | 55 | 1.21 | 2 | 8 | 96 | 24 · -864 | 72 · -217 | 119 · +1254 | 0.94 |
| half-small-q20 2025 | 215 | +143 | 43 | 55 | 1.04 | 2 | 8 | 96 | 24 · -848 | 72 · -215 | 119 · +1207 | 0.92 |
| half-stop-q10 2025 | 215 | +191 | 43 | 55 | 1.36 | 2 | 8 | 96 | 24 · -832 | 72 · -215 | 119 · +1238 | 0.95 |
| half-stop-q20 2025 | 215 | +191 | 43 | 55 | 1.38 | 2 | 8 | 96 | 24 · -816 | 72 · -195 | 119 · +1201 | 0.96 |
| k0z-base 2025 | 635 | -1031 | 118 | 46 | -4.07 | 3 | 10 | 342 | 74 · -2691 | 268 · -882 | 293 · +2542 | 0.83 |
| k0z-boost-stop-q10 2025 | 635 | -1009 | 118 | 46 | -3.85 | 3 | 10 | 342 | 74 · -2739 | 268 · -910 | 293 · +2639 | 0.84 |
| k0z-boost-stop-q20 2025 | 635 | -1070 | 118 | 46 | -3.91 | 3 | 10 | 342 | 74 · -2837 | 268 · -942 | 293 · +2709 | 0.84 |
| k0z-half-minus-q10 2025 | 635 | -981 | 118 | 46 | -3.94 | 3 | 10 | 342 | 74 · -2606 | 268 · -863 | 293 · +2488 | 0.84 |
| k0z-half-minus-q20 2025 | 635 | -928 | 118 | 46 | -3.88 | 3 | 10 | 342 | 74 · -2495 | 268 · -829 | 293 · +2396 | 0.84 |
| k0z-half-minus-qlev 2025 | 635 | -580 | 118 | 46 | -3.42 | 3 | 10 | 342 | 74 · -1854 | 268 · -588 | 293 · +1862 | 0.89 |
| k0z-half-small-q10 2025 | 635 | -1018 | 118 | 46 | -3.98 | 3 | 10 | 342 | 74 · -2627 | 268 · -868 | 293 · +2476 | 0.83 |
| k0z-half-small-q20 2025 | 635 | -961 | 118 | 46 | -3.99 | 3 | 10 | 342 | 74 · -2493 | 268 · -840 | 293 · +2372 | 0.83 |
| k0z-half-small-qlev 2025 | 635 | -645 | 118 | 46 | -3.82 | 3 | 10 | 342 | 74 · -1835 | 268 · -596 | 293 · +1787 | 0.86 |
| k0z-half-stop-q10 2025 | 635 | -925 | 118 | 46 | -3.75 | 3 | 10 | 342 | 74 · -2564 | 268 · -851 | 293 · +2489 | 0.85 |
| k0z-half-stop-q20 2025 | 635 | -769 | 118 | 46 | -3.41 | 3 | 10 | 342 | 74 · -2324 | 268 · -767 | 293 · +2323 | 0.88 |
| k0z-half-stop-qlev 2025 | 635 | -686 | 118 | 46 | -4.03 | 3 | 10 | 342 | 74 · -1732 | 268 · -561 | 293 · +1607 | 0.82 |
| k0z-skip-minus-q10 2025 | 606 | -932 | 118 | 47 | -3.77 | 3 | 10 | 324 | 69 · -2521 | 255 · -844 | 282 · +2434 | 0.83 |
| k0z-skip-minus-q20 2025 | 546 | -824 | 118 | 46 | -3.57 | 3 | 9 | 293 | 63 · -2299 | 230 · -775 | 253 · +2250 | 0.85 |
| k0z-skip-minus-qlev 2025 | 258 | -129 | 94 | 49 | -1.02 | 2 | 7 | 132 | 28 · -1017 | 104 · -294 | 126 · +1183 | 0.94 |
| k0z-skip-small-q10 2025 | 607 | -1006 | 118 | 46 | -3.86 | 3 | 11 | 327 | 70 · -2562 | 257 · -853 | 280 · +2410 | 0.82 |
| k0z-skip-small-q20 2025 | 557 | -890 | 118 | 45 | -3.79 | 2 | 10 | 304 | 62 · -2296 | 242 · -797 | 253 · +2202 | 0.86 |
| k0z-skip-small-qlev 2025 | 258 | -259 | 114 | 46 | -1.96 | 2 | 7 | 140 | 26 · -979 | 114 · -310 | 118 · +1031 | 0.95 |
| k0z-skip-stop-q10 2025 | 587 | -820 | 118 | 47 | -3.34 | 3 | 9 | 312 | 67 · -2436 | 245 · -819 | 275 · +2436 | 0.85 |
| k0z-skip-stop-q20 2025 | 493 | -507 | 118 | 47 | -2.39 | 3 | 8 | 263 | 55 · -1958 | 208 · -652 | 230 · +2103 | 0.92 |
| k0z-skip-stop-qlev 2025 | 168 | -340 | 109 | 43 | -2.70 | 2 | 9 | 96 | 23 · -772 | 73 · -240 | 72 · +672 | 0.89 |
| k5cal-half-minus-q10 2025 | 215 | +124 | 43 | 55 | 0.95 | 2 | 8 | 96 | 24 · -848 | 72 · -207 | 119 · +1179 | 0.90 |
| k5cal-half-minus-q20 2025 | 215 | +134 | 43 | 55 | 1.03 | 2 | 8 | 96 | 24 · -816 | 72 · -196 | 119 · +1146 | 0.91 |
| k5cal-half-small-q10 2025 | 215 | +160 | 43 | 55 | 1.16 | 2 | 8 | 96 | 24 · -833 | 72 · -211 | 119 · +1204 | 0.93 |
| k5cal-half-small-q20 2025 | 215 | +141 | 43 | 55 | 1.11 | 2 | 8 | 96 | 24 · -783 | 72 · -202 | 119 · +1125 | 0.92 |
| k5cal-half-stop-q10 2025 | 215 | +162 | 43 | 55 | 1.15 | 2 | 8 | 96 | 24 · -848 | 72 · -205 | 119 · +1215 | 0.93 |
| k5cal-half-stop-q20 2025 | 215 | +167 | 43 | 55 | 1.21 | 2 | 8 | 96 | 24 · -800 | 72 · -197 | 119 · +1164 | 0.94 |
| k5cal-skip-minus-q10 2025 | 201 | +65 | 58 | 56 | 0.52 | 2 | 6 | 89 | 23 · -832 | 66 · -198 | 112 · +1095 | 0.84 |
| k5cal-skip-minus-q20 2025 | 188 | +85 | 77 | 56 | 0.68 | 2 | 7 | 82 | 21 · -769 | 61 · -175 | 106 · +1029 | 0.84 |
| k5cal-skip-small-q10 2025 | 205 | +138 | 43 | 55 | 1.02 | 2 | 7 | 92 | 22 · -801 | 70 · -205 | 113 · +1144 | 0.93 |
| k5cal-skip-small-q20 2025 | 188 | +99 | 58 | 55 | 0.82 | 2 | 7 | 84 | 19 · -701 | 65 · -187 | 104 · +987 | 0.90 |
| k5cal-skip-stop-q10 2025 | 196 | +141 | 43 | 57 | 0.99 | 2 | 7 | 85 | 23 · -833 | 62 · -193 | 111 · +1166 | 0.87 |
| k5cal-skip-stop-q20 2025 | 174 | +152 | 43 | 56 | 1.10 | 2 | 9 | 77 | 20 · -736 | 57 · -176 | 97 · +1064 | 0.93 |
| skip-minus-q10 2025 | 214 | +163 | 43 | 55 | 1.14 | 2 | 8 | 96 | 24 · -864 | 72 · -217 | 118 · +1245 | 0.94 |
| skip-minus-q20 2025 | 204 | +148 | 43 | 55 | 1.09 | 2 | 6 | 91 | 23 · -832 | 68 · -206 | 113 · +1186 | 0.92 |
| skip-small-q10 2025 | 214 | +163 | 43 | 55 | 1.14 | 2 | 8 | 96 | 24 · -864 | 72 · -217 | 118 · +1245 | 0.94 |
| skip-small-q20 2025 | 207 | +104 | 43 | 55 | 0.77 | 2 | 7 | 94 | 23 · -832 | 71 · -213 | 113 · +1150 | 0.91 |
| skip-stop-q10 2025 | 204 | +199 | 43 | 56 | 1.41 | 2 | 7 | 89 | 22 · -801 | 67 · -212 | 115 · +1212 | 0.93 |
| skip-stop-q20 2025 | 183 | +199 | 43 | 57 | 1.44 | 2 | 7 | 78 | 21 · -768 | 57 · -172 | 105 · +1139 | 0.90 |
| K5N base 2025oct | 177 | +84 | 43 | 56 | 0.74 | 2 | 8 | 78 | 21 · -765 | 57 · -170 | 99 · +1019 | 0.86 |
| boost-stop-q10 2025oct | 177 | +116 | 43 | 56 | 1.00 | 2 | 8 | 78 | 21 · -765 | 57 · -176 | 99 · +1058 | 0.89 |
| boost-stop-q20 2025oct | 177 | +131 | 43 | 56 | 1.08 | 2 | 8 | 78 | 21 · -797 | 57 · -186 | 99 · +1114 | 0.89 |
| half-minus-q10 2025oct | 177 | +74 | 43 | 56 | 0.65 | 2 | 8 | 78 | 21 · -765 | 57 · -170 | 99 · +1009 | 0.85 |
| half-minus-q20 2025oct | 177 | +67 | 43 | 56 | 0.61 | 2 | 8 | 78 | 21 · -749 | 57 · -164 | 99 · +980 | 0.85 |
| half-small-q10 2025oct | 177 | +74 | 43 | 56 | 0.65 | 2 | 8 | 78 | 21 · -765 | 57 · -170 | 99 · +1009 | 0.85 |
| half-small-q20 2025oct | 177 | +45 | 43 | 56 | 0.41 | 2 | 8 | 78 | 21 · -749 | 57 · -168 | 99 · +962 | 0.83 |
| half-stop-q10 2025oct | 177 | +90 | 43 | 56 | 0.81 | 2 | 8 | 78 | 21 · -734 | 57 · -169 | 99 · +993 | 0.87 |
| half-stop-q20 2025oct | 177 | +105 | 43 | 56 | 0.95 | 2 | 8 | 78 | 21 · -717 | 57 · -152 | 99 · +974 | 0.88 |
| k0z-base 2025oct | 550 | -760 | 92 | 45 | -3.72 | 3 | 9 | 300 | 60 · -2175 | 240 · -781 | 250 · +2196 | 0.89 |
| k0z-boost-stop-q10 2025oct | 550 | -703 | 92 | 45 | -3.33 | 3 | 9 | 300 | 60 · -2192 | 240 · -800 | 250 · +2288 | 0.92 |
| k0z-boost-stop-q20 2025oct | 550 | -749 | 92 | 45 | -3.39 | 3 | 9 | 300 | 60 · -2274 | 240 · -827 | 250 · +2352 | 0.91 |
| k0z-half-minus-q10 2025oct | 550 | -725 | 92 | 45 | -3.61 | 3 | 9 | 300 | 60 · -2107 | 240 · -762 | 250 · +2144 | 0.90 |
| k0z-half-minus-q20 2025oct | 550 | -687 | 92 | 45 | -3.59 | 3 | 9 | 300 | 60 · -2012 | 240 · -728 | 250 · +2053 | 0.90 |
| k0z-half-minus-qlev 2025oct | 550 | -496 | 92 | 45 | -3.70 | 3 | 9 | 300 | 60 · -1520 | 240 · -522 | 250 · +1546 | 0.91 |
| k0z-half-small-q10 2025oct | 550 | -759 | 92 | 45 | -3.66 | 3 | 9 | 300 | 60 · -2127 | 240 · -766 | 250 · +2134 | 0.89 |
| k0z-half-small-q20 2025oct | 550 | -718 | 92 | 45 | -3.70 | 3 | 9 | 300 | 60 · -2010 | 240 · -741 | 250 · +2033 | 0.89 |
| k0z-half-small-qlev 2025oct | 550 | -473 | 92 | 45 | -3.61 | 3 | 9 | 300 | 60 · -1450 | 240 · -526 | 250 · +1502 | 0.91 |
| k0z-half-stop-q10 2025oct | 550 | -723 | 92 | 45 | -3.58 | 3 | 9 | 300 | 60 · -2113 | 240 · -755 | 250 · +2146 | 0.90 |
| k0z-half-stop-q20 2025oct | 550 | -531 | 92 | 45 | -2.93 | 3 | 9 | 300 | 60 · -1874 | 240 · -676 | 250 · +2019 | 0.95 |
| k0z-half-stop-qlev 2025oct | 550 | -509 | 92 | 45 | -3.76 | 3 | 9 | 300 | 60 · -1379 | 240 · -492 | 250 · +1362 | 0.87 |
| k0z-skip-minus-q10 2025oct | 523 | -691 | 92 | 46 | -3.46 | 3 | 9 | 283 | 56 · -2039 | 227 · -743 | 240 · +2091 | 0.89 |
| k0z-skip-minus-q20 2025oct | 466 | -615 | 92 | 45 | -3.34 | 3 | 7 | 254 | 51 · -1848 | 203 · -676 | 212 · +1909 | 0.91 |
| k0z-skip-minus-qlev 2025oct | 221 | -231 | 92 | 47 | -2.43 | 1 | 7 | 118 | 23 · -864 | 95 · -264 | 103 · +896 | 0.91 |
| k0z-skip-small-q10 2025oct | 524 | -759 | 92 | 45 | -3.57 | 3 | 11 | 286 | 57 · -2079 | 229 · -752 | 238 · +2072 | 0.88 |
| k0z-skip-small-q20 2025oct | 478 | -676 | 92 | 45 | -3.58 | 2 | 9 | 265 | 50 · -1844 | 215 · -701 | 213 · +1869 | 0.91 |
| k0z-skip-small-qlev 2025oct | 212 | -186 | 92 | 45 | -1.94 | 2 | 7 | 117 | 19 · -724 | 98 · -270 | 95 · +808 | 1.00 |
| k0z-skip-stop-q10 2025oct | 512 | -686 | 92 | 46 | -3.39 | 3 | 8 | 278 | 56 · -2051 | 222 · -729 | 234 · +2095 | 0.90 |
| k0z-skip-stop-q20 2025oct | 428 | -301 | 92 | 46 | -1.79 | 3 | 7 | 232 | 44 · -1573 | 188 · -570 | 196 · +1842 | 1.02 |
| k0z-skip-stop-qlev 2025oct | 139 | -259 | 92 | 40 | -2.69 | 2 | 9 | 83 | 18 · -583 | 65 · -203 | 56 · +527 | 0.99 |
| k5cal-half-minus-q10 2025oct | 177 | +25 | 43 | 56 | 0.25 | 2 | 8 | 78 | 21 · -749 | 57 · -160 | 99 · +935 | 0.81 |
| k5cal-half-minus-q20 2025oct | 177 | +33 | 43 | 56 | 0.32 | 2 | 8 | 78 | 21 · -718 | 57 · -151 | 99 · +901 | 0.82 |
| k5cal-half-small-q10 2025oct | 177 | +62 | 43 | 56 | 0.56 | 2 | 8 | 78 | 21 · -734 | 57 · -164 | 99 · +959 | 0.84 |
| k5cal-half-small-q20 2025oct | 177 | +24 | 43 | 56 | 0.24 | 2 | 8 | 78 | 21 · -701 | 57 · -155 | 99 · +881 | 0.81 |
| k5cal-half-stop-q10 2025oct | 177 | +72 | 43 | 56 | 0.64 | 2 | 8 | 78 | 21 · -750 | 57 · -159 | 99 · +981 | 0.85 |
| k5cal-half-stop-q20 2025oct | 177 | +81 | 43 | 56 | 0.74 | 2 | 8 | 78 | 21 · -701 | 57 · -154 | 99 · +936 | 0.86 |
| k5cal-skip-minus-q10 2025oct | 163 | -34 | 58 | 56 | -0.34 | 2 | 6 | 71 | 20 · -734 | 51 · -150 | 92 · +850 | 0.74 |
| k5cal-skip-minus-q20 2025oct | 151 | -18 | 77 | 57 | -0.18 | 2 | 7 | 65 | 18 · -670 | 47 · -132 | 86 · +784 | 0.74 |
| k5cal-skip-small-q10 2025oct | 167 | +39 | 43 | 56 | 0.36 | 2 | 7 | 74 | 19 · -702 | 55 · -158 | 93 · +899 | 0.83 |
| k5cal-skip-small-q20 2025oct | 151 | -35 | 58 | 56 | -0.37 | 2 | 7 | 67 | 17 · -638 | 50 · -140 | 84 · +742 | 0.76 |
| k5cal-skip-stop-q10 2025oct | 161 | +60 | 43 | 57 | 0.53 | 2 | 7 | 69 | 20 · -734 | 49 · -149 | 92 · +943 | 0.80 |
| k5cal-skip-stop-q20 2025oct | 141 | +77 | 43 | 56 | 0.70 | 2 | 9 | 62 | 17 · -638 | 45 · -137 | 79 · +852 | 0.86 |
| skip-minus-q10 2025oct | 176 | +65 | 43 | 56 | 0.57 | 2 | 8 | 78 | 21 · -765 | 57 · -170 | 98 · +1000 | 0.85 |
| skip-minus-q20 2025oct | 166 | +50 | 43 | 56 | 0.46 | 2 | 6 | 73 | 20 · -734 | 53 · -158 | 93 · +941 | 0.83 |
| skip-small-q10 2025oct | 176 | +65 | 43 | 56 | 0.57 | 2 | 8 | 78 | 21 · -765 | 57 · -170 | 98 · +1000 | 0.85 |
| skip-small-q20 2025oct | 169 | +5 | 43 | 55 | 0.05 | 2 | 7 | 76 | 20 · -734 | 56 · -166 | 93 · +905 | 0.82 |
| skip-stop-q10 2025oct | 168 | +97 | 43 | 57 | 0.86 | 2 | 7 | 73 | 19 · -702 | 54 · -169 | 95 · +967 | 0.85 |
| skip-stop-q20 2025oct | 151 | +126 | 43 | 58 | 1.15 | 2 | 7 | 63 | 18 · -669 | 45 · -134 | 88 · +929 | 0.83 |
| K5N base 2026 | 325 | +1058 | 39 | 61 | 3.65 | 2 | 6 | 126 | 18 · -701 | 108 · -295 | 199 · +2054 | 1.31 |
| boost-stop-q10 2026 | 325 | +1156 | 44 | 61 | 3.54 | 2 | 6 | 126 | 18 · -771 | 108 · -317 | 199 · +2243 | 1.31 |
| boost-stop-q20 2026 | 325 | +1182 | 44 | 61 | 3.50 | 2 | 6 | 126 | 18 · -804 | 108 · -332 | 199 · +2317 | 1.29 |
| half-minus-q10 2026 | 325 | +1059 | 39 | 61 | 3.65 | 2 | 6 | 126 | 18 · -701 | 108 · -293 | 199 · +2053 | 1.31 |
| half-minus-q20 2026 | 325 | +1051 | 50 | 61 | 3.68 | 2 | 6 | 126 | 18 · -684 | 108 · -291 | 199 · +2026 | 1.32 |
| half-small-q10 2026 | 325 | +1057 | 39 | 61 | 3.65 | 2 | 6 | 126 | 18 · -701 | 108 · -293 | 199 · +2051 | 1.31 |
| half-small-q20 2026 | 325 | +1041 | 39 | 61 | 3.63 | 2 | 6 | 126 | 18 · -701 | 108 · -293 | 199 · +2035 | 1.30 |
| half-stop-q10 2026 | 325 | +984 | 55 | 61 | 3.45 | 2 | 6 | 126 | 18 · -668 | 108 · -281 | 199 · +1933 | 1.29 |
| half-stop-q20 2026 | 325 | +897 | 55 | 61 | 3.27 | 2 | 6 | 126 | 18 · -652 | 108 · -269 | 199 · +1818 | 1.25 |
| k0z-base 2026 | 1106 | +205 | 294 | 50 | 0.39 | 2 | 9 | 551 | 94 · -3467 | 457 · -1374 | 555 · +5046 | 1.03 |
| k0z-boost-stop-q10 2026 | 1106 | +376 | 171 | 50 | 0.68 | 2 | 9 | 551 | 94 · -3585 | 457 · -1444 | 555 · +5405 | 1.07 |
| k0z-boost-stop-q20 2026 | 1106 | +235 | 294 | 50 | 0.40 | 2 | 9 | 551 | 94 · -3844 | 457 · -1515 | 555 · +5594 | 1.04 |
| k0z-half-minus-q10 2026 | 1106 | +399 | 254 | 50 | 0.78 | 2 | 9 | 551 | 94 · -3259 | 457 · -1284 | 555 · +4942 | 1.08 |
| k0z-half-minus-q20 2026 | 1106 | +518 | 119 | 50 | 1.06 | 2 | 9 | 551 | 94 · -2997 | 457 · -1192 | 555 · +4707 | 1.12 |
| k0z-half-minus-qlev 2026 | 1106 | +612 | 96 | 50 | 1.69 | 2 | 9 | 551 | 94 · -2110 | 457 · -863 | 555 · +3584 | 1.20 |
| k0z-half-small-q10 2026 | 1106 | +360 | 251 | 50 | 0.71 | 2 | 9 | 551 | 94 · -3293 | 457 · -1285 | 555 · +4938 | 1.07 |
| k0z-half-small-q20 2026 | 1106 | +500 | 127 | 50 | 1.01 | 2 | 9 | 551 | 94 · -3069 | 457 · -1210 | 555 · +4779 | 1.11 |
| k0z-half-small-qlev 2026 | 1106 | +539 | 96 | 50 | 1.51 | 2 | 9 | 551 | 94 · -2162 | 457 · -857 | 555 · +3558 | 1.17 |
| k0z-half-stop-q10 2026 | 1106 | +159 | 294 | 50 | 0.31 | 2 | 9 | 551 | 94 · -3293 | 457 · -1306 | 555 · +4757 | 1.03 |
| k0z-half-stop-q20 2026 | 1106 | +191 | 294 | 50 | 0.40 | 2 | 9 | 551 | 94 · -3098 | 457 · -1231 | 555 · +4520 | 1.04 |
| k0z-half-stop-qlev 2026 | 1106 | +112 | 294 | 50 | 0.30 | 2 | 9 | 551 | 94 · -2325 | 457 · -903 | 555 · +3340 | 1.03 |
| k0z-skip-minus-q10 2026 | 997 | +593 | 119 | 52 | 1.16 | 2 | 10 | 482 | 81 · -3051 | 401 · -1194 | 515 · +4839 | 1.07 |
| k0z-skip-minus-q20 2026 | 866 | +830 | 96 | 53 | 1.74 | 2 | 8 | 409 | 67 · -2527 | 342 · -1010 | 457 · +4367 | 1.11 |
| k0z-skip-minus-qlev 2026 | 359 | +1018 | 70 | 58 | 3.43 | 2 | 6 | 150 | 20 · -752 | 130 · -351 | 209 · +2122 | 1.38 |
| k0z-skip-small-q10 2026 | 999 | +516 | 116 | 52 | 1.02 | 2 | 10 | 483 | 84 · -3118 | 399 · -1196 | 516 · +4830 | 1.05 |
| k0z-skip-small-q20 2026 | 900 | +795 | 100 | 53 | 1.63 | 2 | 8 | 424 | 71 · -2671 | 353 · -1046 | 476 · +4513 | 1.08 |
| k0z-skip-small-qlev 2026 | 361 | +874 | 30 | 57 | 3.00 | 2 | 6 | 154 | 22 · -856 | 132 · -340 | 207 · +2070 | 1.29 |
| k0z-skip-stop-q10 2026 | 990 | +114 | 294 | 50 | 0.23 | 3 | 8 | 496 | 86 · -3118 | 410 · -1237 | 494 · +4469 | 1.03 |
| k0z-skip-stop-q20 2026 | 884 | +177 | 294 | 50 | 0.38 | 3 | 9 | 443 | 75 · -2729 | 368 · -1087 | 441 · +3994 | 1.05 |
| k0z-skip-stop-qlev 2026 | 344 | +20 | 178 | 48 | 0.06 | 2 | 7 | 178 | 31 · -1182 | 147 · -432 | 166 · +1634 | 1.09 |
| k5cal-half-minus-q10 2026 | 325 | +990 | 51 | 61 | 3.56 | 2 | 6 | 126 | 18 · -652 | 108 · -283 | 199 · +1925 | 1.30 |
| k5cal-half-minus-q20 2026 | 325 | +893 | 50 | 61 | 3.33 | 2 | 6 | 126 | 18 · -636 | 108 · -270 | 199 · +1798 | 1.26 |
| k5cal-half-small-q10 2026 | 325 | +1056 | 49 | 61 | 3.79 | 2 | 6 | 126 | 18 · -652 | 108 · -277 | 199 · +1985 | 1.35 |
| k5cal-half-small-q20 2026 | 325 | +968 | 51 | 61 | 3.57 | 2 | 6 | 126 | 18 · -636 | 108 · -256 | 199 · +1860 | 1.32 |
| k5cal-half-stop-q10 2026 | 325 | +984 | 55 | 61 | 3.44 | 2 | 6 | 126 | 18 · -668 | 108 · -286 | 199 · +1939 | 1.29 |
| k5cal-half-stop-q20 2026 | 325 | +919 | 55 | 61 | 3.31 | 2 | 6 | 126 | 18 · -652 | 108 · -272 | 199 · +1843 | 1.26 |
| k5cal-skip-minus-q10 2026 | 296 | +923 | 64 | 60 | 3.36 | 2 | 5 | 118 | 15 · -603 | 103 · -271 | 178 · +1796 | 1.36 |
| k5cal-skip-minus-q20 2026 | 256 | +729 | 62 | 60 | 2.77 | 2 | 6 | 103 | 14 · -571 | 89 · -244 | 153 · +1543 | 1.28 |
| k5cal-skip-small-q10 2026 | 293 | +1055 | 35 | 62 | 3.87 | 2 | 6 | 110 | 15 · -603 | 95 · -259 | 183 · +1917 | 1.34 |
| k5cal-skip-small-q20 2026 | 255 | +878 | 37 | 63 | 3.29 | 2 | 5 | 95 | 14 · -572 | 81 · -217 | 160 · +1666 | 1.26 |
| k5cal-skip-stop-q10 2026 | 297 | +911 | 62 | 60 | 3.15 | 2 | 7 | 120 | 17 · -636 | 103 · -277 | 177 · +1824 | 1.35 |
| k5cal-skip-stop-q20 2026 | 271 | +781 | 67 | 59 | 2.81 | 2 | 7 | 110 | 16 · -603 | 94 · -249 | 161 · +1632 | 1.31 |
| skip-minus-q10 2026 | 323 | +1061 | 39 | 61 | 3.66 | 2 | 6 | 125 | 18 · -701 | 107 · -291 | 198 · +2053 | 1.31 |
| skip-minus-q20 2026 | 316 | +1044 | 35 | 61 | 3.68 | 2 | 6 | 123 | 17 · -668 | 106 · -287 | 193 · +1999 | 1.33 |
| skip-small-q10 2026 | 323 | +1057 | 39 | 61 | 3.65 | 2 | 6 | 125 | 18 · -701 | 107 · -291 | 198 · +2049 | 1.30 |
| skip-small-q20 2026 | 321 | +1024 | 39 | 61 | 3.60 | 2 | 6 | 125 | 18 · -701 | 107 · -291 | 196 · +2016 | 1.30 |
| skip-stop-q10 2026 | 291 | +910 | 62 | 60 | 3.16 | 2 | 7 | 116 | 17 · -636 | 99 · -266 | 175 · +1812 | 1.33 |
| skip-stop-q20 2026 | 268 | +737 | 62 | 59 | 2.70 | 2 | 7 | 109 | 16 · -603 | 93 · -243 | 159 · +1583 | 1.28 |

## Null percentiles (% of 1 000 same-count random draws the line beats) and fired counts

| line | year | Σ | stops n | small n | stops $ | small $ | fired n | fired stops | fired small | fired wins |
|---|---|---|---|---|---|---|---|---|---|---|
| boost-stop-q10 | 2025 | 75 | 0 | 0 | 83 | 19 | 16 | 0 | 7 | 9 |
| boost-stop-q10 | 2025oct | 82 | 0 | 0 | 77 | 41 | 13 | 0 | 5 | 8 |
| boost-stop-q10 | 2026 | 62 | 0 | 0 | 22 | 59 | 50 | 3 | 14 | 33 |
| boost-stop-q20 | 2025 | 68 | 0 | 0 | 75 | 7 | 35 | 2 | 14 | 19 |
| boost-stop-q20 | 2025oct | 75 | 0 | 0 | 69 | 26 | 30 | 2 | 11 | 17 |
| boost-stop-q20 | 2026 | 44 | 0 | 0 | 21 | 60 | 81 | 5 | 27 | 49 |
| half-minus-q10 | 2025 | 7 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 |
| half-minus-q10 | 2025oct | 7 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 |
| half-minus-q10 | 2026 | 72 | 0 | 0 | 0 | 85 | 2 | 0 | 1 | 1 |
| half-minus-q20 | 2025 | 27 | 0 | 0 | 26 | 58 | 11 | 1 | 4 | 6 |
| half-minus-q20 | 2025oct | 27 | 0 | 0 | 26 | 58 | 11 | 1 | 4 | 6 |
| half-minus-q20 | 2026 | 56 | 0 | 0 | 62 | 58 | 9 | 1 | 2 | 6 |
| half-small-q10 | 2025 | 8 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 |
| half-small-q10 | 2025oct | 8 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 |
| half-small-q10 | 2026 | 55 | 0 | 0 | 0 | 83 | 2 | 0 | 1 | 1 |
| half-small-q20 | 2025 | 9 | 0 | 0 | 36 | 22 | 8 | 1 | 1 | 6 |
| half-small-q20 | 2025oct | 9 | 0 | 0 | 36 | 22 | 8 | 1 | 1 | 6 |
| half-small-q20 | 2026 | 13 | 0 | 0 | 0 | 57 | 4 | 0 | 1 | 3 |
| half-stop-q10 | 2025 | 79 | 0 | 0 | 76 | 24 | 11 | 2 | 5 | 4 |
| half-stop-q10 | 2025oct | 74 | 0 | 0 | 80 | 11 | 9 | 2 | 3 | 4 |
| half-stop-q10 | 2026 | 30 | 0 | 0 | 32 | 45 | 34 | 1 | 9 | 24 |
| half-stop-q20 | 2025 | 75 | 0 | 0 | 39 | 93 | 32 | 3 | 15 | 14 |
| half-stop-q20 | 2025oct | 82 | 0 | 0 | 50 | 94 | 26 | 3 | 12 | 11 |
| half-stop-q20 | 2026 | 11 | 0 | 0 | 27 | 56 | 57 | 2 | 15 | 40 |
| k0z-boost-stop-q10 | 2025 | 83 | 0 | 0 | 90 | 69 | 46 | 3 | 20 | 23 |
| k0z-boost-stop-q10 | 2025oct | 94 | 0 | 0 | 93 | 87 | 38 | 1 | 16 | 21 |
| k0z-boost-stop-q10 | 2026 | 98 | 0 | 0 | 78 | 55 | 114 | 6 | 43 | 65 |
| k0z-boost-stop-q20 | 2025 | 54 | 0 | 0 | 64 | 44 | 85 | 9 | 39 | 37 |
| k0z-boost-stop-q20 | 2025oct | 72 | 0 | 0 | 71 | 71 | 73 | 6 | 33 | 34 |
| k0z-boost-stop-q20 | 2026 | 45 | 0 | 0 | 20 | 40 | 220 | 19 | 92 | 109 |
| k0z-half-minus-q10 | 2025 | 75 | 0 | 0 | 83 | 45 | 29 | 5 | 13 | 11 |
| k0z-half-minus-q10 | 2025oct | 67 | 0 | 0 | 74 | 55 | 27 | 4 | 13 | 10 |
| k0z-half-minus-q10 | 2026 | 100 | 0 | 0 | 73 | 95 | 109 | 13 | 56 | 40 |
| k0z-half-minus-q20 | 2025 | 64 | 0 | 0 | 57 | 20 | 89 | 11 | 38 | 40 |
| k0z-half-minus-q20 | 2025oct | 49 | 0 | 0 | 44 | 25 | 84 | 9 | 37 | 38 |
| k0z-half-minus-q20 | 2026 | 100 | 0 | 0 | 90 | 97 | 240 | 27 | 115 | 98 |
| k0z-half-minus-qlev | 2025 | 93 | 0 | 0 | 70 | 98 | 377 | 46 | 164 | 167 |
| k0z-half-minus-qlev | 2025oct | 65 | 0 | 0 | 52 | 94 | 329 | 37 | 145 | 147 |
| k0z-half-minus-qlev | 2026 | 100 | 0 | 0 | 98 | 100 | 747 | 74 | 327 | 346 |
| k0z-half-small-q10 | 2025 | 41 | 0 | 0 | 63 | 26 | 28 | 4 | 11 | 13 |
| k0z-half-small-q10 | 2025oct | 30 | 0 | 0 | 44 | 31 | 26 | 3 | 11 | 12 |
| k0z-half-small-q10 | 2026 | 98 | 0 | 0 | 55 | 96 | 107 | 10 | 58 | 39 |
| k0z-half-small-q20 | 2025 | 49 | 0 | 0 | 71 | 12 | 78 | 12 | 26 | 40 |
| k0z-half-small-q20 | 2025oct | 36 | 0 | 0 | 64 | 13 | 72 | 10 | 25 | 37 |
| k0z-half-small-q20 | 2026 | 100 | 0 | 0 | 86 | 99 | 206 | 23 | 104 | 79 |
| k0z-half-small-qlev | 2025 | 76 | 0 | 0 | 79 | 91 | 377 | 48 | 154 | 175 |
| k0z-half-small-qlev | 2025oct | 66 | 0 | 0 | 77 | 84 | 338 | 41 | 142 | 155 |
| k0z-half-small-qlev | 2026 | 100 | 0 | 0 | 94 | 100 | 745 | 72 | 325 | 348 |
| k0z-half-stop-q10 | 2025 | 94 | 0 | 0 | 81 | 46 | 48 | 7 | 23 | 18 |
| k0z-half-stop-q10 | 2025oct | 74 | 0 | 0 | 48 | 46 | 38 | 4 | 18 | 16 |
| k0z-half-stop-q10 | 2026 | 31 | 0 | 0 | 40 | 40 | 116 | 8 | 47 | 61 |
| k0z-half-stop-q20 | 2025 | 98 | 0 | 0 | 89 | 88 | 142 | 19 | 60 | 63 |
| k0z-half-stop-q20 | 2025oct | 98 | 0 | 0 | 89 | 91 | 122 | 16 | 52 | 54 |
| k0z-half-stop-q20 | 2026 | 48 | 0 | 0 | 57 | 62 | 222 | 19 | 89 | 114 |
| k0z-half-stop-qlev | 2025 | 34 | 0 | 0 | 30 | 39 | 467 | 51 | 195 | 221 |
| k0z-half-stop-qlev | 2025oct | 29 | 0 | 0 | 32 | 42 | 411 | 42 | 175 | 194 |
| k0z-half-stop-qlev | 2026 | 35 | 0 | 0 | 18 | 46 | 762 | 63 | 310 | 389 |
| k0z-skip-minus-q10 | 2025 | 76 | 77 | 49 | 81 | 47 | 29 | 5 | 13 | 11 |
| k0z-skip-minus-q10 | 2025oct | 66 | 65 | 60 | 73 | 54 | 27 | 4 | 13 | 10 |
| k0z-skip-minus-q10 | 2026 | 99 | 87 | 99 | 72 | 95 | 109 | 13 | 56 | 40 |
| k0z-skip-minus-q20 | 2025 | 63 | 50 | 46 | 56 | 22 | 89 | 11 | 38 | 40 |
| k0z-skip-minus-q20 | 2025oct | 52 | 36 | 51 | 46 | 28 | 84 | 9 | 37 | 38 |
| k0z-skip-minus-q20 | 2026 | 100 | 94 | 98 | 90 | 97 | 240 | 27 | 115 | 98 |
| k0z-skip-minus-qlev | 2025 | 91 | 61 | 76 | 67 | 98 | 377 | 46 | 164 | 167 |
| k0z-skip-minus-qlev | 2025oct | 65 | 52 | 60 | 47 | 95 | 329 | 37 | 145 | 147 |
| k0z-skip-minus-qlev | 2026 | 100 | 99 | 99 | 98 | 100 | 747 | 74 | 327 | 346 |
| k0z-skip-small-q10 | 2025 | 40 | 57 | 27 | 60 | 25 | 28 | 4 | 11 | 13 |
| k0z-skip-small-q10 | 2025oct | 32 | 41 | 37 | 45 | 32 | 26 | 3 | 11 | 12 |
| k0z-skip-small-q10 | 2026 | 98 | 57 | 100 | 52 | 96 | 107 | 10 | 58 | 39 |
| k0z-skip-small-q20 | 2025 | 49 | 80 | 3 | 73 | 13 | 78 | 12 | 26 | 40 |
| k0z-skip-small-q20 | 2025oct | 39 | 69 | 4 | 63 | 14 | 72 | 10 | 25 | 37 |
| k0z-skip-small-q20 | 2026 | 100 | 92 | 100 | 85 | 99 | 206 | 23 | 104 | 79 |
| k0z-skip-small-qlev | 2025 | 78 | 84 | 13 | 79 | 91 | 377 | 48 | 154 | 175 |
| k0z-skip-small-qlev | 2025oct | 68 | 83 | 13 | 79 | 84 | 338 | 41 | 142 | 155 |
| k0z-skip-small-qlev | 2026 | 100 | 96 | 99 | 93 | 100 | 745 | 72 | 325 | 348 |
| k0z-skip-stop-q10 | 2025 | 94 | 74 | 76 | 79 | 45 | 48 | 7 | 23 | 18 |
| k0z-skip-stop-q10 | 2025oct | 73 | 50 | 59 | 47 | 46 | 38 | 4 | 18 | 16 |
| k0z-skip-stop-q10 | 2026 | 27 | 15 | 39 | 37 | 39 | 116 | 8 | 47 | 61 |
| k0z-skip-stop-q20 | 2025 | 98 | 80 | 44 | 91 | 87 | 142 | 19 | 60 | 63 |
| k0z-skip-stop-q20 | 2025oct | 99 | 85 | 34 | 91 | 91 | 122 | 16 | 52 | 54 |
| k0z-skip-stop-q20 | 2026 | 49 | 37 | 29 | 53 | 62 | 222 | 19 | 89 | 114 |
| k0z-skip-stop-qlev | 2025 | 32 | 13 | 30 | 31 | 37 | 467 | 51 | 195 | 221 |
| k0z-skip-stop-qlev | 2025oct | 28 | 12 | 19 | 32 | 40 | 411 | 42 | 175 | 194 |
| k0z-skip-stop-qlev | 2026 | 37 | 21 | 22 | 17 | 47 | 762 | 63 | 310 | 389 |
| k5cal-half-minus-q10 | 2025 | 5 | 0 | 0 | 22 | 83 | 14 | 1 | 6 | 7 |
| k5cal-half-minus-q10 | 2025oct | 5 | 0 | 0 | 22 | 83 | 14 | 1 | 6 | 7 |
| k5cal-half-minus-q10 | 2026 | 22 | 0 | 0 | 63 | 44 | 29 | 3 | 5 | 21 |
| k5cal-half-minus-q20 | 2025 | 17 | 0 | 0 | 36 | 96 | 27 | 3 | 11 | 13 |
| k5cal-half-minus-q20 | 2025oct | 14 | 0 | 0 | 37 | 93 | 26 | 3 | 10 | 13 |
| k5cal-half-minus-q20 | 2026 | 15 | 0 | 0 | 32 | 18 | 69 | 4 | 19 | 46 |
| k5cal-half-small-q10 | 2025 | 25 | 0 | 0 | 63 | 72 | 10 | 2 | 2 | 6 |
| k5cal-half-small-q10 | 2025oct | 25 | 0 | 0 | 63 | 72 | 10 | 2 | 2 | 6 |
| k5cal-half-small-q10 | 2026 | 76 | 0 | 0 | 58 | 78 | 32 | 3 | 13 | 16 |
| k5cal-half-small-q20 | 2025 | 27 | 0 | 0 | 89 | 77 | 27 | 5 | 7 | 15 |
| k5cal-half-small-q20 | 2025oct | 16 | 0 | 0 | 66 | 82 | 26 | 4 | 7 | 15 |
| k5cal-half-small-q20 | 2026 | 44 | 0 | 0 | 22 | 81 | 70 | 4 | 27 | 39 |
| k5cal-half-stop-q10 | 2025 | 37 | 0 | 0 | 13 | 81 | 19 | 1 | 10 | 8 |
| k5cal-half-stop-q10 | 2025oct | 40 | 0 | 0 | 16 | 82 | 16 | 1 | 8 | 7 |
| k5cal-half-stop-q10 | 2026 | 19 | 0 | 0 | 40 | 21 | 28 | 1 | 5 | 22 |
| k5cal-half-stop-q20 | 2025 | 49 | 0 | 0 | 28 | 51 | 41 | 4 | 15 | 22 |
| k5cal-half-stop-q20 | 2025oct | 55 | 0 | 0 | 36 | 41 | 36 | 4 | 12 | 20 |
| k5cal-half-stop-q20 | 2026 | 17 | 0 | 0 | 37 | 48 | 54 | 2 | 14 | 38 |
| k5cal-skip-minus-q10 | 2025 | 5 | 15 | 75 | 20 | 85 | 14 | 1 | 6 | 7 |
| k5cal-skip-minus-q10 | 2025oct | 5 | 15 | 75 | 20 | 85 | 14 | 1 | 6 | 7 |
| k5cal-skip-minus-q10 | 2026 | 22 | 60 | 1 | 60 | 45 | 29 | 3 | 5 | 21 |
| k5cal-skip-minus-q20 | 2025 | 17 | 37 | 80 | 38 | 96 | 27 | 3 | 11 | 13 |
| k5cal-skip-minus-q20 | 2025oct | 15 | 39 | 70 | 40 | 92 | 26 | 3 | 10 | 13 |
| k5cal-skip-minus-q20 | 2026 | 14 | 32 | 8 | 32 | 18 | 69 | 4 | 19 | 46 |
| k5cal-skip-small-q10 | 2025 | 26 | 64 | 12 | 63 | 72 | 10 | 2 | 2 | 6 |
| k5cal-skip-small-q10 | 2025oct | 26 | 64 | 12 | 63 | 72 | 10 | 2 | 2 | 6 |
| k5cal-skip-small-q10 | 2026 | 78 | 62 | 72 | 60 | 77 | 32 | 3 | 13 | 16 |
| k5cal-skip-small-q20 | 2025 | 25 | 85 | 17 | 88 | 73 | 27 | 5 | 7 | 15 |
| k5cal-skip-small-q20 | 2025oct | 12 | 67 | 22 | 64 | 79 | 26 | 4 | 7 | 15 |
| k5cal-skip-small-q20 | 2026 | 45 | 26 | 77 | 25 | 79 | 70 | 4 | 27 | 39 |
| k5cal-skip-stop-q10 | 2025 | 38 | 12 | 94 | 15 | 77 | 19 | 1 | 10 | 8 |
| k5cal-skip-stop-q10 | 2025oct | 41 | 15 | 89 | 18 | 79 | 16 | 1 | 8 | 7 |
| k5cal-skip-stop-q10 | 2026 | 20 | 13 | 3 | 41 | 22 | 28 | 1 | 5 | 22 |
| k5cal-skip-stop-q20 | 2025 | 52 | 28 | 66 | 30 | 56 | 41 | 4 | 15 | 22 |
| k5cal-skip-stop-q20 | 2025oct | 56 | 37 | 51 | 36 | 43 | 36 | 4 | 12 | 20 |
| k5cal-skip-stop-q20 | 2026 | 19 | 15 | 10 | 40 | 43 | 54 | 2 | 14 | 38 |
| skip-minus-q10 | 2025 | 8 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 |
| skip-minus-q10 | 2025oct | 8 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 |
| skip-minus-q10 | 2026 | 69 | 0 | 44 | 0 | 85 | 2 | 0 | 1 | 1 |
| skip-minus-q20 | 2025 | 30 | 22 | 52 | 28 | 61 | 11 | 1 | 4 | 6 |
| skip-minus-q20 | 2025oct | 30 | 22 | 52 | 28 | 61 | 11 | 1 | 4 | 6 |
| skip-minus-q20 | 2026 | 58 | 40 | 16 | 66 | 54 | 9 | 1 | 2 | 6 |
| skip-small-q10 | 2025 | 9 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 |
| skip-small-q10 | 2025oct | 9 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 1 |
| skip-small-q10 | 2026 | 55 | 0 | 46 | 0 | 82 | 2 | 0 | 1 | 1 |
| skip-small-q20 | 2025 | 10 | 30 | 4 | 37 | 22 | 8 | 1 | 1 | 6 |
| skip-small-q20 | 2025oct | 10 | 30 | 4 | 37 | 22 | 8 | 1 | 1 | 6 |
| skip-small-q20 | 2026 | 14 | 0 | 14 | 0 | 55 | 4 | 0 | 1 | 3 |
| skip-stop-q10 | 2025 | 78 | 72 | 77 | 75 | 24 | 11 | 2 | 5 | 4 |
| skip-stop-q10 | 2025oct | 75 | 78 | 46 | 80 | 13 | 9 | 2 | 3 | 4 |
| skip-stop-q10 | 2026 | 30 | 8 | 21 | 33 | 46 | 34 | 1 | 9 | 24 |
| skip-stop-q20 | 2025 | 75 | 32 | 96 | 38 | 94 | 32 | 3 | 15 | 14 |
| skip-stop-q20 | 2025oct | 79 | 44 | 94 | 49 | 94 | 26 | 3 | 12 | 11 |
| skip-stop-q20 | 2026 | 11 | 8 | 13 | 30 | 57 | 57 | 2 | 15 | 40 |

## Months — engine: K5N, K0z, C5 main lines

| line | n | Σ $ | перехай d | WR % | Sharpe | stops in a row | minuses in a row | minuses n | stops n · $ | small n · $ | wins n · $ | R:R |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| K5N 2025-09 | 38 | +99 | 20 | 53 | 3.52 | 1 | 3 | 18 | 3 · -99 | 15 · -47 | 20 · +245 | 1.51 |
| K0z 2025-09 | 85 | -272 | 26 | 51 | -5.74 | 2 | 5 | 42 | 14 · -516 | 28 · -102 | 43 · +346 | 0.55 |
| K0z skip stop qlev 2025-09 | 54 | -103 | 15 | 46 | -2.73 | 1 | 6 | 29 | 8 · -286 | 21 · -86 | 25 · +269 | 0.84 |
| K0z skip minus qlev 2025-09 | 60 | -90 | 22 | 53 | -2.34 | 2 | 5 | 28 | 10 · -348 | 18 · -60 | 32 · +319 | 0.68 |
| all: skip stop qlev 2025-09 | 33 | -86 | 17 | 55 | -2.77 | 1 | 5 | 15 | 5 · -189 | 10 · -46 | 18 · +149 | 0.53 |
| all: skip minus qlev 2025-09 | 39 | +5 | 16 | 59 | 0.14 | 2 | 3 | 16 | 7 · -252 | 9 · -30 | 23 · +286 | 0.71 |
| K5N 2025-10 | 75 | +15 | 16 | 56 | 0.39 | 2 | 4 | 33 | 8 · -289 | 25 · -80 | 42 · +384 | 0.82 |
| K0z 2025-10 | 184 | -627 | 31 | 43 | -11.09 | 2 | 8 | 104 | 26 · -966 | 78 · -274 | 80 · +613 | 0.64 |
| K0z skip stop qlev 2025-10 | 112 | -493 | 31 | 39 | -10.49 | 3 | 11 | 68 | 21 · -762 | 47 · -139 | 44 · +408 | 0.70 |
| K0z skip minus qlev 2025-10 | 127 | -492 | 31 | 39 | -10.45 | 2 | 8 | 78 | 21 · -791 | 57 · -184 | 49 · +483 | 0.79 |
| all: skip stop qlev 2025-10 | 55 | -247 | 31 | 38 | -6.69 | 2 | 4 | 34 | 9 · -322 | 25 · -99 | 21 · +174 | 0.67 |
| all: skip minus qlev 2025-10 | 71 | -179 | 31 | 41 | -6.30 | 2 | 4 | 42 | 10 · -350 | 32 · -117 | 29 · +288 | 0.89 |
| K5N 2025-11 | 61 | -53 | 12 | 51 | -1.12 | 2 | 8 | 30 | 10 · -381 | 20 · -62 | 31 · +390 | 0.85 |
| K0z 2025-11 | 256 | -354 | 14 | 45 | -3.93 | 3 | 9 | 140 | 28 · -1019 | 112 · -343 | 116 · +1008 | 0.89 |
| K0z skip stop qlev 2025-11 | 145 | -75 | 14 | 46 | -1.48 | 2 | 7 | 78 | 13 · -486 | 65 · -190 | 67 · +600 | 1.03 |
| K0z skip minus qlev 2025-11 | 182 | -158 | 13 | 46 | -3.31 | 2 | 8 | 98 | 16 · -609 | 82 · -217 | 84 · +669 | 0.94 |
| all: skip stop qlev 2025-11 | 71 | -177 | 14 | 38 | -5.28 | 2 | 11 | 44 | 9 · -293 | 35 · -105 | 27 · +220 | 0.90 |
| all: skip minus qlev 2025-11 | 127 | -209 | 13 | 44 | -5.20 | 1 | 7 | 71 | 13 · -513 | 58 · -148 | 56 · +452 | 0.87 |
| K5N 2025-12 | 41 | +121 | 7 | 63 | 5.02 | 1 | 2 | 15 | 3 · -95 | 12 · -28 | 26 · +245 | 1.14 |
| K0z 2025-12 | 110 | +221 | 10 | 49 | 5.32 | 1 | 5 | 56 | 6 · -190 | 50 · -164 | 54 · +576 | 1.68 |
| K0z skip stop qlev 2025-12 | 75 | +225 | 14 | 47 | 5.25 | 1 | 6 | 40 | 3 · -112 | 37 · -108 | 35 · +444 | 2.31 |
| K0z skip minus qlev 2025-12 | 80 | +228 | 14 | 50 | 5.40 | 2 | 3 | 40 | 4 · -143 | 36 · -105 | 40 · +476 | 1.92 |
| all: skip stop qlev 2025-12 | 37 | +190 | 16 | 54 | 6.02 | 1 | 4 | 17 | 1 · -32 | 16 · -43 | 20 · +265 | 3.00 |
| all: skip minus qlev 2025-12 | 44 | +139 | 5 | 61 | 5.98 | 1 | 3 | 17 | 2 · -63 | 15 · -33 | 27 · +236 | 1.54 |
| K5N 2025oct | 177 | +84 | 43 | 56 | 0.74 | 2 | 8 | 78 | 21 · -765 | 57 · -170 | 99 · +1019 | 0.86 |
| K0z 2025oct | 550 | -760 | 92 | 45 | -3.72 | 3 | 9 | 300 | 60 · -2175 | 240 · -781 | 250 · +2196 | 0.89 |
| K0z skip stop qlev 2025oct | 332 | -344 | 92 | 44 | -2.34 | 3 | 11 | 186 | 37 · -1360 | 149 · -436 | 146 · +1452 | 1.03 |
| K0z skip minus qlev 2025oct | 389 | -422 | 92 | 44 | -2.95 | 2 | 8 | 216 | 41 · -1543 | 175 · -507 | 173 · +1628 | 0.99 |
| all: skip stop qlev 2025oct | 163 | -234 | 92 | 42 | -2.22 | 2 | 11 | 95 | 19 · -646 | 76 · -247 | 68 · +660 | 1.03 |
| all: skip minus qlev 2025oct | 242 | -249 | 92 | 46 | -2.57 | 2 | 7 | 130 | 25 · -927 | 105 · -299 | 112 · +977 | 0.92 |
| K5N 2026-01 | 23 | +113 | 6 | 57 | 4.07 | 1 | 4 | 10 | 2 · -65 | 8 · -18 | 13 · +195 | 1.82 |
| K0z 2026-01 | 106 | +10 | 26 | 48 | 0.24 | 2 | 6 | 55 | 11 · -378 | 44 · -138 | 51 · +526 | 1.10 |
| K0z skip stop qlev 2026-01 | 64 | -80 | 26 | 52 | -1.64 | 2 | 5 | 31 | 10 · -389 | 21 · -54 | 33 · +364 | 0.77 |
| K0z skip minus qlev 2026-01 | 65 | -29 | 24 | 49 | -0.58 | 2 | 4 | 33 | 9 · -358 | 24 · -69 | 32 · +398 | 0.96 |
| all: skip stop qlev 2026-01 | 27 | +23 | 24 | 52 | 0.97 | 1 | 7 | 13 | 4 · -129 | 9 · -23 | 14 · +175 | 1.07 |
| all: skip minus qlev 2026-01 | 31 | +9 | 14 | 52 | 0.34 | 1 | 4 | 15 | 4 · -130 | 11 · -34 | 16 · +173 | 0.99 |
| K5N 2026-02 | 34 | +109 | 9 | 71 | 3.61 | 1 | 3 | 10 | 1 · -76 | 9 · -29 | 24 · +215 | 0.85 |
| K0z 2026-02 | 153 | +126 | 18 | 51 | 1.83 | 2 | 5 | 75 | 10 · -373 | 65 · -183 | 78 · +681 | 1.18 |
| K0z skip stop qlev 2026-02 | 108 | +185 | 18 | 51 | 2.79 | 2 | 4 | 53 | 8 · -269 | 45 · -121 | 55 · +575 | 1.42 |
| K0z skip minus qlev 2026-02 | 107 | +221 | 18 | 56 | 3.54 | 2 | 4 | 47 | 6 · -239 | 41 · -119 | 60 · +579 | 1.27 |
| all: skip stop qlev 2026-02 | 53 | +42 | 18 | 45 | 0.99 | 1 | 7 | 29 | 4 · -139 | 25 · -70 | 24 · +251 | 1.45 |
| all: skip minus qlev 2026-02 | 60 | +193 | 13 | 58 | 4.79 | 1 | 3 | 25 | 2 · -108 | 23 · -64 | 35 · +364 | 1.52 |
| K5N 2026-03 | 24 | +51 | 11 | 54 | 3.25 | 1 | 3 | 11 | 1 · -32 | 10 · -16 | 13 · +100 | 1.74 |
| K0z 2026-03 | 93 | -173 | 26 | 41 | -3.56 | 2 | 8 | 55 | 10 · -357 | 45 · -104 | 38 · +288 | 0.90 |
| K0z skip stop qlev 2026-03 | 58 | -151 | 26 | 36 | -3.59 | 2 | 9 | 37 | 7 · -270 | 30 · -73 | 21 · +191 | 0.98 |
| K0z skip minus qlev 2026-03 | 66 | -115 | 25 | 45 | -2.58 | 2 | 5 | 36 | 7 · -262 | 29 · -71 | 30 · +218 | 0.79 |
| all: skip stop qlev 2026-03 | 30 | -71 | 27 | 30 | -2.02 | 3 | 6 | 21 | 4 · -136 | 17 · -36 | 9 · +101 | 1.37 |
| all: skip minus qlev 2026-03 | 39 | -1 | 26 | 51 | -0.06 | 1 | 4 | 19 | 3 · -91 | 16 · -34 | 20 · +125 | 0.94 |
| K5N 2026-04 | 32 | +88 | 15 | 66 | 2.92 | 1 | 3 | 11 | 3 · -97 | 8 · -26 | 21 · +211 | 0.89 |
| K0z 2026-04 | 128 | +51 | 27 | 53 | 0.96 | 2 | 5 | 60 | 12 · -440 | 48 · -122 | 68 · +613 | 0.96 |
| K0z skip stop qlev 2026-04 | 80 | +98 | 23 | 50 | 2.40 | 2 | 4 | 40 | 5 · -196 | 35 · -95 | 40 · +388 | 1.34 |
| K0z skip minus qlev 2026-04 | 75 | +85 | 26 | 53 | 2.31 | 1 | 4 | 35 | 5 · -194 | 30 · -77 | 40 · +356 | 1.15 |
| all: skip stop qlev 2026-04 | 39 | -20 | 24 | 41 | -0.66 | 2 | 5 | 23 | 3 · -130 | 20 · -53 | 16 · +163 | 1.28 |
| all: skip minus qlev 2026-04 | 32 | +77 | 15 | 56 | 3.03 | 1 | 3 | 14 | 2 · -64 | 12 · -23 | 18 · +164 | 1.47 |
| K5N 2026-05 | 40 | +219 | 6 | 65 | 7.25 | 1 | 2 | 14 | 2 · -64 | 12 · -34 | 26 · +317 | 1.75 |
| K0z 2026-05 | 96 | +149 | 13 | 50 | 4.08 | 1 | 7 | 48 | 5 · -165 | 43 · -127 | 48 · +441 | 1.51 |
| K0z skip stop qlev 2026-05 | 67 | +43 | 13 | 45 | 1.55 | 1 | 8 | 37 | 5 · -161 | 32 · -95 | 30 · +299 | 1.44 |
| K0z skip minus qlev 2026-05 | 68 | +188 | 4 | 56 | 5.79 | 1 | 7 | 30 | 4 · -129 | 26 · -90 | 38 · +407 | 1.47 |
| all: skip stop qlev 2026-05 | 35 | +7 | 13 | 49 | 0.26 | 2 | 4 | 18 | 3 · -98 | 15 · -42 | 17 · +147 | 1.11 |
| all: skip minus qlev 2026-05 | 41 | +177 | 6 | 63 | 5.44 | 1 | 4 | 15 | 3 · -97 | 12 · -42 | 26 · +316 | 1.31 |
| K5N 2026-06 | 42 | -11 | 18 | 55 | -0.31 | 2 | 3 | 19 | 5 · -204 | 14 · -37 | 23 · +230 | 0.79 |
| K0z 2026-06 | 142 | -129 | 18 | 47 | -2.02 | 2 | 5 | 75 | 14 · -561 | 61 · -195 | 67 · +627 | 0.93 |
| K0z skip stop qlev 2026-06 | 91 | -161 | 21 | 45 | -2.95 | 3 | 6 | 50 | 10 · -405 | 40 · -124 | 41 · +368 | 0.85 |
| K0z skip minus qlev 2026-06 | 89 | -51 | 18 | 48 | -0.94 | 3 | 5 | 46 | 8 · -303 | 38 · -128 | 43 · +379 | 0.94 |
| all: skip stop qlev 2026-06 | 45 | -75 | 25 | 49 | -1.92 | 1 | 5 | 23 | 4 · -207 | 19 · -56 | 22 · +189 | 0.75 |
| all: skip minus qlev 2026-06 | 39 | +18 | 14 | 62 | 0.46 | 2 | 3 | 15 | 4 · -170 | 11 · -31 | 24 · +218 | 0.68 |
| K5N 2026-07 | 27 | +73 | 14 | 63 | 2.33 | 1 | 2 | 10 | 1 · -64 | 9 · -28 | 17 · +165 | 1.06 |
| K0z 2026-07 | 84 | -57 | 26 | 50 | -1.05 | 1 | 5 | 42 | 8 · -357 | 34 · -121 | 42 · +421 | 0.88 |
| K0z skip stop qlev 2026-07 | 50 | +122 | 14 | 56 | 3.40 | 1 | 4 | 22 | 2 · -98 | 20 · -66 | 28 · +287 | 1.37 |
| K0z skip minus qlev 2026-07 | 58 | +126 | 12 | 57 | 2.85 | 1 | 4 | 25 | 5 · -195 | 20 · -66 | 33 · +387 | 1.12 |
| all: skip stop qlev 2026-07 | 20 | -10 | 24 | 40 | -0.28 | 1 | 5 | 12 | 2 · -98 | 10 · -44 | 8 · +132 | 1.40 |
| all: skip minus qlev 2026-07 | 36 | +137 | 10 | 64 | 3.34 | 1 | 4 | 13 | 3 · -130 | 10 · -31 | 23 · +298 | 1.05 |
| K5N 2026-08 | 29 | +124 | 7 | 59 | 5.13 | 1 | 3 | 12 | 1 · -33 | 11 · -19 | 17 · +176 | 2.37 |
| K0z 2026-08 | 97 | -1 | 11 | 55 | -0.02 | 2 | 4 | 44 | 8 · -255 | 36 · -116 | 53 · +370 | 0.83 |
| K0z skip stop qlev 2026-08 | 66 | -15 | 16 | 53 | -0.60 | 1 | 3 | 31 | 7 · -220 | 24 · -66 | 35 · +271 | 0.84 |
| K0z skip minus qlev 2026-08 | 68 | +3 | 17 | 54 | 0.14 | 1 | 3 | 31 | 6 · -188 | 25 · -73 | 37 · +264 | 0.85 |
| all: skip stop qlev 2026-08 | 42 | -6 | 21 | 52 | -0.37 | 1 | 2 | 20 | 4 · -124 | 16 · -39 | 22 · +157 | 0.88 |
| all: skip minus qlev 2026-08 | 47 | +93 | 13 | 57 | 5.54 | 1 | 3 | 20 | 1 · -33 | 19 · -54 | 27 · +181 | 1.53 |
| K5N 2026-09 | 29 | +200 | 8 | 69 | 7.74 | 1 | 1 | 9 | 1 · -32 | 8 · -18 | 20 · +250 | 2.25 |
| K0z 2026-09 | 81 | +53 | 15 | 52 | 1.40 | 2 | 5 | 39 | 8 · -285 | 31 · -95 | 42 · +433 | 1.06 |
| K0z skip stop qlev 2026-09 | 51 | +26 | 23 | 55 | 0.71 | 1 | 6 | 23 | 5 · -194 | 18 · -40 | 28 · +260 | 0.91 |
| K0z skip minus qlev 2026-09 | 51 | +132 | 15 | 59 | 4.33 | 1 | 3 | 21 | 5 · -160 | 16 · -35 | 30 · +327 | 1.17 |
| all: skip stop qlev 2026-09 | 27 | -95 | 25 | 44 | -3.80 | 2 | 4 | 15 | 4 · -161 | 11 · -28 | 12 · +95 | 0.62 |
| all: skip minus qlev 2026-09 | 26 | +134 | 15 | 65 | 6.61 | 1 | 2 | 9 | 2 · -58 | 7 · -14 | 17 · +206 | 1.51 |
| K5N 2026-10 | 28 | -27 | 18 | 50 | -2.17 | 1 | 6 | 14 | 1 · -33 | 13 · -53 | 14 · +58 | 0.68 |
| K0z 2026-10 | 73 | +45 | 7 | 56 | 1.22 | 1 | 5 | 32 | 6 · -229 | 26 · -105 | 41 · +380 | 0.88 |
| K0z skip stop qlev 2026-10 | 46 | +83 | 5 | 54 | 2.41 | 2 | 5 | 21 | 3 · -100 | 18 · -64 | 25 · +247 | 1.27 |
| K0z skip minus qlev 2026-10 | 48 | +45 | 9 | 54 | 1.30 | 2 | 4 | 22 | 4 · -134 | 18 · -65 | 26 · +243 | 1.04 |
| all: skip stop qlev 2026-10 | 30 | -2 | 12 | 53 | -0.11 | 1 | 6 | 14 | 2 · -66 | 12 · -46 | 16 · +110 | 0.86 |
| all: skip minus qlev 2026-10 | 24 | -1 | 9 | 50 | -0.05 | 1 | 6 | 12 | 1 · -34 | 11 · -41 | 12 · +74 | 0.99 |
| K5N 2026-11 | 17 | +120 | 6 | 65 | 8.59 | 0 | 2 | 6 | 0 · +0 | 6 · -17 | 11 · +137 | 4.47 |
| K0z 2026-11 | 53 | +130 | 7 | 51 | 4.05 | 1 | 7 | 26 | 2 · -66 | 24 · -70 | 27 · +266 | 1.88 |
| K0z skip stop qlev 2026-11 | 40 | +114 | 10 | 52 | 3.81 | 1 | 7 | 19 | 2 · -61 | 17 · -63 | 21 · +238 | 1.74 |
| K0z skip minus qlev 2026-11 | 38 | +127 | 7 | 53 | 6.10 | 1 | 6 | 18 | 1 · -29 | 17 · -45 | 20 · +201 | 2.45 |
| all: skip stop qlev 2026-11 | 27 | +149 | 6 | 59 | 5.34 | 1 | 7 | 11 | 1 · -32 | 10 · -40 | 16 · +221 | 2.12 |
| all: skip minus qlev 2026-11 | 28 | +134 | 6 | 54 | 8.39 | 0 | 6 | 13 | 0 · +0 | 13 · -29 | 15 · +163 | 4.83 |

## P-1 «un-skip» (Fable proposal, amendment 10 PS-1287; critic review 12 PASS before the read) — 09.12.2026

Action: let the lever-rejected K0z candidates with the lowest step-3 P(minus) trade on top of the levers: c0z + xk(L − R_q), q 10 / 20 / 30 % (θ = quantile over earlier months' candidates); base = `lev` (c0z + xk(L) = the c5n keys exactly, 0 unmatched both years); null = rescue patterns permuted among L-subchains of (month, length), 400 engine cells per q (batch `/data/tk956/p1`, gate c0z == TK-957 PASS, n check within 1 % on every line, identity ok, 0 keys outside the candidates). Direction found on these data (Fable's offline look) → post-hoc. Script `tools/p42/tk956/read_p1.py`, out `/data/tk956/p1/p1read.json|md`.

| line | year | affected n | Δ $ | Δ − null p50 | null p50 / p95 | CI 95 % | stops Δ n · $ | small Δ n · $ | wins Δ n · $ | verdict |
|---|---|---|---|---|---|---|---|---|---|---|
| un-skip q10 | 2025 | 38 | −179 | −16 | −163 / −29 | −400 … +9 | +5 · −190 | +22 · −77 | +9 · +88 | |
| un-skip q10 | 2026 | 19 | +98 | +99 | −1 / +93 | −46 … +280 | +2 · −64 | +8 · −12 | +9 · +174 | мало сделок |
| un-skip q20 | 2025 | 70 | −259 | −11 | −248 / −62 | −596 … +42 | +8 · −320 | +42 · −128 | +18 · +190 | |
| un-skip q20 | 2026 | 65 | +76 | +144 | −68 / +84 | −149 … +279 | +5 · −156 | +30 · −84 | +30 · +316 | не работает |
| un-skip q30 | 2025 | 88 | −143 | +124 | −267 / −84 | −544 … +201 | +8 · −320 | +48 · −144 | +30 · +321 | |
| un-skip q30 | 2026 | 129 | +109 | +184 | −75 / +145 | −179 … +386 | +11 · −348 | +52 · −131 | +66 · +588 | не работает |

Full line vs K5N (key metrics):

| line | year | n | перехай d | win rate % | Sharpe | max stops row | max minuses row | stops n · $ | small n · $ | R:R |
|---|---|---|---|---|---|---|---|---|---|---|
| K5N | 2025 | 215 | 43 | 55,3 | 1,28 | 2 | 8 | 24 · −864 | 72 · −217 | 0,94 |
| un-skip q10 | 2025 | 251 | 49 | 51,0 | 0,03 | 2 | 8 | 29 · −1 054 | 94 · −294 | 0,96 |
| un-skip q20 | 2025 | 283 | 49 | 48,4 | −0,48 | 2 | 9 | 32 · −1 184 | 114 · −345 | 1,01 |
| un-skip q30 | 2025 | 301 | 46 | 49,5 | 0,24 | 2 | 10 | 32 · −1 184 | 120 · −361 | 1,05 |
| K5N | 2026 | 329 | 39 | 61,4 | 3,77 | 2 | 6 | 18 · −701 | 109 · −295 | 1,31 |
| un-skip q10 | 2026 | 348 | 35 | 60,6 | 3,93 | 2 | 6 | 20 · −765 | 117 · −307 | 1,37 |
| un-skip q20 | 2026 | 394 | 35 | 58,9 | 3,87 | 2 | 6 | 23 · −856 | 139 · −379 | 1,36 |
| un-skip q30 | 2026 | 458 | 37 | 58,5 | 3,76 | 2 | 6 | 29 · −1 048 | 161 · −427 | 1,28 |

Affected Δ per month, q30: 2025 Oct −176, Nov −41, Dec +74; 2026 Jan +8, Feb +87, Mar −23, Apr +20, May −38, Jun +11, Jul +87, Aug +16, Sep −44, Oct −38, Nov +21 $ (q10 / q20 in `p1read.json`).

Pick by excess: q30 on either year; checked on the other: 2026 Δ +109 < p95 +145; 2025 Δ −143 < 0. Chance of «кандидат» or better under the null: q10 0,005, q20 0,000, q30 0,005; «family of 3» 0,010 treats the nested R10 ⊂ R20 ⊂ R30 as independent → overstated.

**Verdict: un-skip of the lowest-P(minus) lever-rejected candidates — не работает (true− on these data, with a false− risk; critic review 14 PASS).** 2025 = «не ясно, мало обучения» (it loses at every q, but the model has a cold start of 72–596 train rows; PS-1278 §5). The verdict stands on 2026 alone: q10 Δ +98 > p95 +93 on only 19 affected setups («мало сделок»); q20 / q30 add +76 / +109 $, above the null p50 but below its p95. The excess over p50 is > 0 in 4 of 6 cells: the model ranks the rejected candidates better than random, but brings no money above chance — the rescues bring stops. That is +27 … +129 trades at the K5N stop and small-minus rate (q30: +11 stops, +52 small minuses, +66 wins). q10 2026 has 19 affected setups («мало сделок»). Fable's offline 2026 groups (+734 / +1 348 $ on 258 / 479 rows) are not support: they counted non-deduplicated rows with another θ, without the engine. False− risks, not tested: P(stop) or another model, un-skip inside one lever, ×0,5 size on the rescued trades, θ over L only.
