# TK-968 — fresh full re-review of the book-pressure segment (Fable 5.2, one-time), 09.12.2026

Owner 09.12 (verbatim): «заново въеби критика только fable 5.2 high на этот сегмент и на все связанное с давлением». Coordinator correction: «тут только разово критик на фебл» — one-time review; the live critic stays `thr_54iehchbse`.

Read: prereg PS-1267 + amendments PS-1268 / PS-1271 / PS-1275 (no amendment 4 in the Chronicle at review time), `tools/p42/tk968/{feat,f950,lib968,q1,q2,q2b,cells,money,skipnull,q3b}.py`, `tools/p42/tk954/park.py`, `tools/p42/affected.py`, TK-955 `window.py` / `extract955.py` / `tickfix955.py`, engine key docs `src/breakout/params.rs:386-411`, branch `origin/bb/tk-968-pressure-park-full-windows-v1-thr_hygf2255ba` @ ff4b7162f, srv `/data/tk968/{eng,null,full,b267}` (read-only checks, scripts `/tmp/fable_chk1.py`, `/tmp/fable_chk2.py`).

**Not done (context limit):** the diff against the previous critic reviews (`tk968-*critic*`, `tk969-*`, `affected-trades-rule-critic-*`) — they were not opened; `test_affected.py`, `q1.md` Q1a / Q1b tables and TK-969 were not read. Findings below are independent of the earlier reviews, except what the card and `q2b.py` docstring quote from them.

## Verdicts in the 4 cells (В-264)

| verdict in the card | my cell | why |
|---|---|---|
| Nothing in the park separates outcomes at the signal (Q1) | true− for stops, **«не ясно, слабо»** for loss | stops: cross-year AUC 0,41–0,53, pooled 0,46–0,51, no skip cell enriches stops in 2026 (D3 table). Loss: pooled month-blocked AUC 0,549 [0,501; 0,597] / 0,550 [0,503; 0,599] excludes 0,5; the guard was set at 0,55. Untested: the 3 min before the signal as a path (D7), walk-forward on pooled history (D6). |
| After the entry only the price path separates; park < adverse move (Q1d) | true− for money, **understated** as a finding | the stop-coming model enriches stops ×3–6 in both years cross-year (D4), but at the fire the loss is already ≈ the stop loss. «park < adverse» is an AUC statement, not at equal fire counts. |
| Eat: park AUC > rule, precision «не работает» (Q2) | **не проверено** (not true−) | fire counts unequal (2026: 620–1 070 vs 90; 2025: 9–45 vs 12); SR has 12 fires in 2025 → «мало» at any SR-count read (D8). |
| Skip «не работает» | true−, low power | no stop enrichment; 2026 top = 6th percentile of the random-skip null in $; but knock-on trades are unscored (D3). |
| Exit all «не работает» | true− for «exit all at market at the first fire» | stops saved ≈ small minuses added (2025: +422 vs −417 + wins −43); tighter-stop / partial variants untested (D4). |
| Cut lot 2 «не работает» | true− | all cells within ±30 $ of base, no stop line change by design. |
| Lot ×1,5 on low P(loss) «не работает: leverage, not selection» | **false− risk → «мало сделок» (2025) / above random (2026)** | D1: the top cells boost 3–9 trades in 2025; in 2026 boost11 is above its random p95 (Sharpe 3,71 vs 3,69; Δ +158 $ [+60; +258]). |
| Whole stake / lot 2 at the eat fire «не работает» | **не проверено** | D1: the «2 %» rule fired on 81–85 % (2025) / 71–81 % (2026) of base trades; lot 2 uses the look-ahead mode `x2m=1` (D5); whole stake is compared with the two-lot base, not with K1. |

No «работает» exists in the segment, so there is no false+ to remove; the risks are false− (D1, D4, D6, D7, D8) and a hole in the В-267 rule that can create a false+ at the re-read (D2).

## Defects, ranked by how much they can change a verdict

**D1. Thresholds carried between years do not give the nominal rate (false−; boost, eat entry, lot 2, partly skip).** `lib968.py:207-222`: θ_q is a quantile of the INNER model (75 % of the training year) on its hold-out, applied to the FULL model's scores on the other year. Realised share of base trades (srv `eng/x/xe.csv` vs c5n, `/tmp/fable_chk1.py`):

| cell (nominal) | 2025 | 2026 |
|---|---|---|
| eat fire q 2 %, set T / N / A (all) | 200 / 200 / 206 of 242 | 255 / 271 / 271 of 334 |
| skip P(stop) A top 5 / 10 / 20 % | 14,0 / 21,5 / 36,0 % | 5,7 / 9,6 / 15,9 % |
| skip P(loss) A top 5 / 20 % | 2,9 / 36,8 % | 9,3 / 15,9 % |
| boost bottom 10 % P(loss) A (boost11) | 9 trades (3,7 %) | 70 (21 %) |
| boost bottom 5 % P(stop) A (boost4) | 0 | 16 |
| small coming W ∪ W+ A q 2 % | 16,9 % | 9,9 % |

Consequences: (a) the eat-entry and lot-2 families were never run as designed — their verdict is «не проверено»; (b) boost in 2025 rests on 3–9 trades (В-267: < 20 affected → «мало сделок», not «не работает»), and «equals a random ×1,5» is wrong for 2026 (above p95). Fix: one outcome-blind causal rate rule for every family (expanding or rolling quantile of the model's own past scores in the test year); boost is post-hoc — re-read it first (no engine).

**D2. В-267 as coded can give «кандидат» / «работает» to an action that loses money (false+ hole, `affected.py:237-253`).** The verdict compares the affected Δ only with the null; the null of skip / exit / cut is negative when the base has positive expectancy. Measured (200 engine random skips, `/data/tk968/null`): 2026, 32 skips: null Δ p5 / p50 / p95 = −171 / −46 / +61 $; 2025, 20 skips: −92 / +5 / +120 $. A cell with Δ = −40 $ in 2026 is «> p50» and with Δ > p95 in 2025 becomes «кандидат». «Работает» needs a lower CI > 0 in one year only — the other year may be negative but > p95. Fix: add affected Δ > 0 in both years to «работает» and «кандидат»; print the sign next to the null. Also `affected.py:240`: 0 eligible months passes the month check; `q3b.py:118`: null delays are drawn from ALL rows of the cell (both years, non-traded setups; eat cells have 1 541–1 597 rows vs ≈ 450 on trades) — use the acting rows of the test year.

**D3. Skip cells replace the skipped trades with unscored ones (dilution, reading).** Skipping frees slots: new trades = 35–55 % of the skipped count and nobody scored them (the skip score exists only for base trades, `cells.py:85-95`). Examples: vxk5 2025 skipped 52 (stops 7 · −228 $) → 28 new (stops 2 · −64 $); vxk6 2025 skipped 87 (stops 13) → 45 new (stops 6 · −223 $). The year line «stops 28 → 21» mixes removed and added stops. The verdict stands on the removed side alone: stops skipped % vs trades skipped % — 2025 25 vs 21,5 (A 10 %), 46 vs 36 (A 20 %), 32 vs 37 (P(loss) A 20 %); 2026 5 vs 10, 15 vs 16, 5 vs 16. Not checked line for the card: a skip that also scores the knock-on setups.

**D4. The one strong both-year result of the park is buried: «stop coming» enriches stops ×3–6, cross-year.** Base stop rate 11,6 % / 6,0 %. Fired trades (first fire, srv check):

| cell | 2025 fired · stops | 2026 fired · stops | lead to the stop exit, median s |
|---|---|---|---|
| W ∪ W+, set N, q 2 % | 21 · 12 of 28 | 21 · 8 of 20 | 257 / 500 |
| W ∪ W+, set N, q 5 % | 29 · 14 | 27 · 10 | 323 / 682 |
| W, set N, q 2 % | 18 · 6 | 22 · 4 | 880 / 962 |

The money negative is still right for the tested action: at the fire the trade already sits near the stop (2025 exit cell: stops +422 $, small −417 $, wins −43 $). So this is the price path, as the card says — but the card's «does not transfer (gap 0,4)» reads as «no signal», which is false. Untested and cheap: (a) the adverse-move score at the SAME fired-trade count (the adverse cells fire on 160–197 trades vs 15–65) — without it «park < simple price rule» is unproven for the top of the ranking; (b) a tighter stop / half exit at the fire instead of a full market exit (W-only fires in 2026: ≈ −9 $ per trade at the fire, 10 of 22 recover to wins).

**D5. «Lot 2 at the fire» runs in the engine's look-ahead mode.** `cells.py:182` sets `x2m=1`; `src/breakout/params.rs:404-405`: «the row replaces the e2 limit, no row → the limit as before (look-ahead: whether a row comes is known later)»; the causal mode is `x2m=2`. `q3b.py:137` uses the same mode for the null. Any non-negative В-267 read of this family is false+ by construction (TK-953 precedent). Fix before the null batch: `x2m=2` for the cell and the null.

**D6. Cross-year only = regime, and 2025 is 5 months of the flat.** 2025 here is Aug–Dec (242 trades, 28 stops), all inside the 10.05–31.12.2025 flat; each model learns from 20–28 stops. A live-like scheme was not run for Q1d / Q2 / Q3: walk-forward on pooled history (train on all months before month m, predict m). The pooled month-blocked CV exists only for 2 sets at the signal and mixes the same coin across neighbouring months. This is the main untested variant behind every «не работает».

**D7. The owner's «за 3 минуты до сетапа» is tested as 3 numbers per feature.** `q1.py:24-53`: value at the signal, max and min over the 3 min. No mean, no share of time a flag is on, no trend (last 30 s vs first 150 s), no time since the last fire. «Nothing at the signal» is true− for these aggregates only; the card lists it as one weak-point line — it belongs in the verdict.

**D8. Q2 precision cannot have a both-year verdict as designed.** SR is picked by precision with ≥ 5 fires → the strictest cell; in the 2025 test it has 12 first fires (`out/q2.md`), below the 30 minimum of `q2b.py`. `q2b.at_count` sets the threshold from the whole test year's per-setup maxima (label-blind, not causal). Fix: precision at fixed counts (30 / 60 / 100 setups) for park, SR score and remaining wall, per year; any «работает» from it must be redone with a causal threshold (D1).

**D9. Data: TK-968 features predate the TK-955 tick patch.** `/data/tk955/win/meta.jsonl` was patched after `frames.npz` was built (mtime later). Of 117 k > 1 setups 113 agree with the patched tick; 4 differ: SIREN 16.06.2026 ×3 (TK-968 1e-5 / 2e-5 / 2e-5 vs TK-955 1e-4; one is a win trade) and BANK 15.09.2025 (2e-6 vs 1e-5, a win). The k > 1 normal at L is a sum of medians (×0,72–0,88), 10 truncated normals, 1 error. Re-running `feat.py` today gives different features for these setups (k = 1 path on patched normals) — the pass is not reproducible from current inputs. Promised refit without k > 1 (PS-1271 item 1) was replaced by an evaluation-only read. Weight: 36 trades, 5 of 48 stops; but 2025 base money sits there — base 2025 Σ +145 $ → +43 $, Sharpe 0,86 → 0,29 without the 17 k > 1 trades. Fix (delta only, ≈ 10 min): recompute the 118 setups from the patched windows, drop `rebin`.

**D10. Small look-ahead items (no verdict change expected).** (a) `feat.py:212-216`: N = the coin's median NATR over ALL its setups (both years, future) — 6 of the 28 TK-950 features are scaled by it; (b) TK-955 normals use [t − 60 min, t − 60 s], frames start at t − 3 min → pre-signal frames see ≤ 2 min of later book in the normal; (c) the skip row is sent at signal − 4 ms but scored on the frame τ = signal (data up to the signal); (d) `f950.py:129`: `tau >= arr` counts a print at exactly τ; (e) shape cuts S9 / S10 / S18 are percentiles over both years (`lib968.py:78-92`). (f) Not quantified: the CHFT book is warm — levels untouched since signal − 90 min are missing (`exact` for 369 setups only); walls and the wall at L may be understated.

**Checked and clean:** frame τ uses rows / trades / liquidations < τ in `park.py` and `f950.py` (replay loop, `roll`, `fl`, lags); eat label on the frame grid has no leak into the last positive frame; entry = signal + 4 ms (no pre-entry fires: 0 rows at or after the exit); `(sym, sig_ms)` is unique in 7 checked variants (714 rows = 714 keys); c5n gate; base counts 28 / 82 / 132 and 20 / 113 / 201.

## FIX list for the executor

1. D2: `affected.verdict` — require affected Δ > 0 in both years; 0 eligible months is not a pass; null delays from acting rows of the test year.
2. D5: `x2m=2` for the lot-2 cell and its null before `tk968-b267` runs.
3. D1: boost re-read at an outcome-blind equal rate (bottom 5 / 10 / 20 % by causal rank), month-stratified null; 2025 cells with < 20 boosted trades → «мало сделок». Card wording «leverage, not selection» → per year.
4. D1 / D8: eat entry, lot 2 and Q2 precision — verdict «не проверено» until a causal equal-rate threshold run; Q2 at fixed counts 30 / 60 / 100.
5. D4: the stop-capture table above into the card; adverse score at equal fired-trade counts; list «tighter stop / half exit at the fire» as not checked.
6. D6 / D7: into every verdict's not-checked list: walk-forward on pooled history; path aggregates of the 3 min before the signal.
7. D9: recompute the 118 setups from the patched TK-955 windows, or pin the pre-patch meta path in the card.
8. D3: skip read by В-267 shows removed and added stops separately (the split already does); note that added trades are unscored.
