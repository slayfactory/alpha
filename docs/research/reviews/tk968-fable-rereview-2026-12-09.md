# TK-968 — fresh full re-review of the book-pressure segment (Fable 5.2, one-time), 09.12.2026

Owner 09.12 (verbatim): «заново въеби критика только fable 5.2 high на этот сегмент и на все связанное с давлением». Coordinator correction: «тут только разово критик на фебл» — one-time review; the live critic stays `thr_54iehchbse`.

Read: prereg PS-1267 + amendments PS-1268 / PS-1271 / PS-1275 (no amendment 4 in the Chronicle at review time), `tools/p42/tk968/{feat,f950,lib968,q1,q2,q2b,cells,money,skipnull,q3b}.py`, `tools/p42/tk954/park.py`, `tools/p42/affected.py`, TK-955 `window.py` / `extract955.py` / `tickfix955.py`, engine key docs `src/breakout/params.rs:386-411`, branch `origin/bb/tk-968-pressure-park-full-windows-v1-thr_hygf2255ba` @ ff4b7162f, srv `/data/tk968/{eng,null,full,b267}` (read-only checks, scripts `/tmp/fable_chk1.py`, `/tmp/fable_chk2.py`).

**Second pass (after the context clear):** the diff against the earlier critic reviews and `test_affected.py` — section «Second pass» at the end; it corrects D2 and D9 below. Not read: TK-969 (skipped by the coordinator), `q1.md` Q1a / Q1b tables.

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

**D9. Data: TK-968 features predate the TK-955 tick patch.** `/data/tk955/win/meta.jsonl` was patched after `frames.npz` was built (mtime later). Of 117 k > 1 setups 113 agree with the patched tick; 4 differ: SIREN 16.06.2026 ×3 (TK-968 1e-5 / 2e-5 / 2e-5 vs TK-955 1e-4; one is a win trade) and BANK 15.09.2025 (2e-6 vs 1e-5, a win). The k > 1 normal at L is a sum of medians (×0,72–0,88), 10 truncated normals, 1 error. Re-running `feat.py` today gives different features for these setups (k = 1 path on patched normals) — the pass is not reproducible from current inputs. Promised refit without k > 1 (PS-1271 item 1) was replaced by an evaluation-only read. Weight: 36 trades, 5 of 48 stops; but 2025 base money sits there — base 2025 Σ +145 $ → +43 $, Sharpe 0,86 → 0,29 without the 17 k > 1 trades. Fix (delta only, ≈ 10 min): recompute the k > 1 setups from the patched windows, drop `rebin`.

**D10. Small look-ahead items (no verdict change expected).** (a) `feat.py:212-216`: N = the coin's median NATR over ALL its setups (both years, future) — 6 of the 28 TK-950 features are scaled by it; (b) TK-955 normals use [t − 60 min, t − 60 s], frames start at t − 3 min → pre-signal frames see ≤ 2 min of later book in the normal; (c) the skip row is sent at signal − 4 ms but scored on the frame τ = signal (data up to the signal); (d) `f950.py:129`: `tau >= arr` counts a print at exactly τ; (e) shape cuts S9 / S10 / S18 are percentiles over both years (`lib968.py:78-92`). (f) Not quantified: the CHFT book is warm — levels untouched since signal − 90 min are missing (`exact` for 369 setups only); walls and the wall at L may be understated.

**Checked and clean:** frame τ uses rows / trades / liquidations < τ in `park.py` and `f950.py` (replay loop, `roll`, `fl`, lags); eat label on the frame grid has no leak into the last positive frame; entry = signal + 4 ms (no pre-entry fires: 0 rows at or after the exit); `(sym, sig_ms)` is unique in 7 checked variants (714 rows = 714 keys); c5n gate; base counts 28 / 82 / 132 and 20 / 113 / 201.

## FIX list for the executor

1. D2: `affected.verdict` — require affected Δ > 0 in both years; 0 eligible months is not a pass; null delays from acting rows of the test year.
2. D5: `x2m=2` for the lot-2 cell and its null before `tk968-b267` runs.
3. D1: boost re-read at an outcome-blind equal rate (bottom 5 / 10 / 20 % by causal rank), month-stratified null; 2025 cells with < 20 boosted trades → «мало сделок». Card wording «leverage, not selection» → per year.
4. D1 / D8: eat entry, lot 2 and Q2 precision — verdict «не проверено» until a causal equal-rate threshold run; Q2 at fixed counts 30 / 60 / 100.
5. D4: the stop-capture table above into the card; adverse score at equal fired-trade counts; list «tighter stop / half exit at the fire» as not checked.
6. D6 / D7: into every verdict's not-checked list: walk-forward on pooled history; path aggregates of the 3 min before the signal.
7. D9: recompute the k > 1 setups (117; 116 have feature rows) from the patched TK-955 windows, or pin the pre-patch meta path in the card.
8. D3: skip read by В-267 shows removed and added stops separately (the split already does); note that added trades are unscored.

## Second pass — diff vs the earlier critic reviews, and the test of the В-267 hole

Read: the live critic's 7 reviews on `origin/bb/tk-965-pump-snowflake-v1-thr_54iehchbse` (`tk968-prereg-critic`, `-sanity-critic`, `-step0-critic`, `-q12-critic`, `-q3-critic`, `-v267-module-critic`, `affected-trades-rule-critic`) and its ruling `tk968-fable-adjudication` @ f6f26d377 (all 8 FIX accepted); `tools/p42/affected.py` + `test_affected.py` on master @ c30349968; amendment 5 (PS-1279) draft; `q3b.py` on the executor's tree @ abfece9f9.

### Corrections to my first pass

- **D2 overstated for «работает».** `drop_month > 0` and `drop_coin > 0` in both years (`year_pass`) already imply affected Δ > 0 in both years, at ff4b7162f too. The hole was «кандидат» only. Reproduced on master @ 7c3ab58bf with `year_read`: a skip of winners, Δ −200 $ in both years, null p50 −261 / p95 −231 → «кандидат»; Δ +289 $ (> p95) in one year and −200 $ (> p50) in the other → «кандидат».
- **D2 sub-item «0 eligible months»** was already the module critic's FIX 4 (fixed in 7c3ab58bf, after the commit I read).
- **D9 count:** 117 k > 1 setups (as `sanity.md`), 116 with feature rows + the EVAA 16.11.2025 error; «118» was wrong. The executor's delta `tk968-d9` runs the 116.
- **D1 boost 2026 «above random p95» is not a candidate:** 1 of 12 cells, margin 0,02 Sharpe; P(some of 12 cells > p95 by chance) ≈ 0,46. It only removes «не работает: leverage»; the verdict stays «не проверено» until the causal-rate read.

### Does `test_affected.py` cover «a losing action passes»?

- @ 7c3ab58bf (what the null batch was built on): **no** — every verdict case had Δ > 0 and a zero-mean or positive null.
- @ c30349968 (master now): **yes for the rule** — `verdict` returns «не работает» unless Δ > 0 in both years; the test asserts it for the > p95 year, both argument orders, and the «кандидат» path. `test_affected.py` green on merged master; my two end-to-end cases above now give «не работает».
- Left (small): the test patches the read dict (`delta=-40, p50=-46, p95=-60` — a null with p95 < p50 cannot exist) instead of building a losing action through `year_read`; no case pins that «работает» is blocked by the sign alone.

### Diff table

| my finding | earlier reviews | status |
|---|---|---|
| D1 eat θ does not transfer | found: prereg 7, q12 FIX 1–2, q3 FIX 2 | same defect; verdict differed («не работает for the spec» vs «не проверено») — withdrawn by the critic |
| D1 skip / boost / small-coming rates, boost 2025 on 3–9 trades | missed; q3 passed boost «не работает» true− | new; conflict resolved in the ruling |
| D1 cause: θ of the inner 75 % model applied to the full model's scores | q12 FIX 2 asked for the cause (guess: normal scale by year; `sanity.md` shows k = 1 ratio 1,000) | new mechanism; not yet tested by a number |
| D2 losing action → «кандидат» | missed (rule review holes 1–8, module review «verdict logic = В-267») | new; fixed on master |
| D2 null delays from all rows | rule hole 5 / module (a) «the cell's own rows» = accepted as is | new refinement; in amendment 5 |
| D3 knock-on trades unscored | prereg 6 and q3 FIX 1 covered null validity and stop enrichment | same verdict (true−); new not-checked line |
| D4 stop-coming enriches stops ×3–6 | q12 FIX 4 «mechanical, not a finding»; q3 PASS on exit | conflict in reading, same money verdict; equal-count adverse comparison was missing |
| D5 lot 2 on `x2m=1` | missed in q3 and module reviews (the mode sits in PS-1267) | new; verdict void |
| D6 walk-forward on pooled history | prereg «cross-year only — accepted as is» + pooled CV guard | conflict; goes to not-checked |
| D7 3 min before = value / max / min | q12 already states it as not checked; sanity FIX 4 added `pre_min` / `post` | duplicate; only its place (in the verdict) is new |
| D8 Q2 precision | q12 FIX 1 (equal counts) + FIX 6 (< 30 = «мало») | duplicate, plus: N = SR's count is 12 in 2025, so FIX 1 could never give a 2025 verdict; `at_count` is label-blind but not causal |
| D9 k > 1 on pre-patch ticks | step0 FIX 2 ordered the delta; q3 accepted the evaluation-only swap | conflict; recompute reinstated |
| D10 a–f | none | new, no verdict change |

Earlier findings I did not repeat and did not re-check: prereg 5 (W+ definition), sanity FIX 5 (1/4 of negatives in the eat training rows), q12 FIX 3 (eat AUC partly the label read early → RW comparator), step0 FIX 3 (boost size vs depth at L), q3 FIX 3 (c5n = bot f190c; f190 untested). One reading I disagree with: q3 deviation 3 says a too-quiet null «cannot turn a fail into a pass» — a quieter null lowers p95, so it can; the acting-vs-affected gap check of amendment 4 now covers it. `sanity.md` «[d − 1, d + 3]» is a distance window (ticks), not days — no look-ahead.

### New defects

**D11. The pick on the training year is by exposure, not by selection (false− risk; amendment 3 item 2, `q3b.py:137`).** The cell with the largest raw affected Δ on year A is tested on year B. A same-count random action has a non-zero expectation that grows with the count: skip 2026, 32 trades: null p50 −46 $ (≈ −1,4 $ per skipped trade) → a 5 % cell (17–19 trades) starts ≈ 50–70 $ ahead of a 20 % cell (53–67 trades); boost ×1,5 gains ≈ +0,5 × count × mean base trade. So skip / exit / cut picks drift to the cell that acts least, boost picks to the cell that boosts most (the amendment 5 boost pick leans to q = 20 % when the base year earns). The test year stays fair (same-count null), so no false+; but the best-selecting cell may never reach the test. Fix before the null rows are regenerated (the rows depend on the pick): pick by affected Δ minus the same-count chance expectation on year A — skip: + count × mean base trade $ of year A; boost: − 0,5 × count × mean base trade $; exit / cut: the per-acting-trade mean Δ of the Q3 random draws × count — or pick inside each q level and read every q level (3 reads per family and direction, trials stated).

**D12. В-267 card ≠ code for «кандидат».** `kb/decision/В-267.md:42` @ 31d03e017: «affected Δ > 0 and > p95 in one year, and > p50 in the other» — reads as the sign in one year; the code and the ruling need Δ > 0 in BOTH years. Fix the card line (coordinator).

### FIX delta (items 9–12; 1–8 above stand as accepted)

9. D11: pick metric = Δ minus the same-count chance expectation (or per-q picks), as an amendment before `tk968-b267` rows are rebuilt; the same for TK-956 picks.
10. D12: card line «Кандидат»: «affected Δ > 0 in BOTH years; > p95 in one, > p50 in the other».
11. Test: one end-to-end losing action through `year_read` (skip of winners vs a negative null → «не работает»), and a possible null in the patched case (p50 −60, p95 −46).
12. D9: include the EVAA 16.11.2025 setup (i 71) in the delta if the patched window gives it a normal; D1 cause: one number — θ of the inner model vs the same quantile of the full model's scores on the hold-out year.

## Third pass — attack on the current state (09.12, executor tree @ 8a8171f6f, srv 13:57 UTC)

Owner 09.12 (verbatim): «дай пройтись критику фейблу по задачам и разъебать». Read: card, amendments 6–11b, `snapwarm.md`, `d9chain.sh`, `p3chain.sh`, `run.sh`, `cells.py` (causal eat cells), `cells3.py`, `q3b.py` 132–262, `q3c.py` 99–270, `q1.py` models / main, `lib968.fit` / `threads`, `eqgate.py`, `annot.py`, `snapwarm.py` (stats, Q1c part), `src/breakout/params.rs:386-420`; srv read-only (`/tmp/fable_ino.py`, `/tmp/fable_be.py`, `/tmp/fable_be2.py` on the pre-D9 fires). srv state: q1 of the chain running, no `eng2` / `eng3` / `b267b` yet, warm replay still extracting — every FIX below is before a read.

**Not done (context limit):** the diff against the live critic's later files (`tk968-amend7-critic`, `-amend10-critic`, `-amend11-critic`, `-lgb-threads-critic`, `fable-all-adjudication`) — not opened; `q3c.py` read / R1 part, `snapwarm.py` tables A–G, `q2b.py` not read line by line. Speed rows marked (agent) come from one read-only helper audit; I checked only the ones cited with my own line numbers.

### Verdict-moving

**T1. Whole stake at the eat fire is a 60–97 % skip, not an entry timing (false− by construction).** `params.rs:389`: «No row — no trade». The causal cells fire at a SETUP rate of 5 / 10 / 20 %, band ≤ 2 r of base trades (`cells.py:144-172`), so 60–97 % of the K1 trades vanish. Then «Δ > 0 in both years» cannot hold where the base earns (2026 K1 Sharpe 2,94) and holds for free where it loses (2025 K1 −0,34). The eat itself happens in 214 / 358 setups (25 % / 32 %, `out/q2.md:3`) — above the whole rate grid. The pick chance (`q3b.py:193-212`) covers the fired rows only, so the skipped trades' money drives the pick: densest cell on an earning year, sparsest on a losing one (D11 again). FIX: (a) read the family split — fired setups: cell − base; unfired: −base, as stops / small / wins n · $; (b) verdict on the combined line «cell trade on fired setups + K1 base trade on the rest» (post-hoc, knock-ons stated), the null built the same way; (c) add rates 30 / 50 % (at and above the eat base rate), trials stated; (d) pick chance = Σ over fired rows of the mean grid trade $ at the delay. Lot 2 on `x2m=2` is not affected (no row → the limit).

**T2. Stop to breakeven at the stop-coming fire: not testable at the first fire, and the «on return» form loses post-hoc (true−, saves the batch).** Pre-D9 fires, both years, 12 cells: the position is in profit at the first fire in 0 trades in 20 of 24 cell-years, at most 4 of 64 (`/tmp/fable_be.py`). The fire comes at a median +31…63 bps against the entry in W, +76…136 bps in W ∪ W+ (stop = 250 bps). Under `xbm=1` every cell has 0–4 effective rows → «мало сделок» in all 12; the grid 401–490 and both null passes of this family buy nothing. Exit at the entry when the price RETURNS after the fire (60–75 % of fired trades return): the stops do not return — 0 of the fired stops in 2026 in every cell, 1–3 in 2025, against 4–15 fired stops that never return — while 2–33 wins per cell-year would be cut; post-hoc Δ < 0 in 21 of 24 cell-years (`/tmp/fable_be2.py`; no slot knock-ons, lot-1 price). FIX: do not run the stop-be grid and nulls; report the mechanism with these counts (the critic's reporting rule of PS-1293); the open variant is a TIGHTER stop after a W fire (190–220 bps still to the stop at the fire) — post-hoc from the frames first (max adverse after the fire vs a stop at entry + 100 / 150 bps), engine only if that table is positive.

**T3. Add-on: the 12 cells are 2 row sets, and half of them are «мало сделок» before any null.** Rows per year (smoke `cells.log`, all trades): entry + 60 s 34 / 31, entry + 180 s 16–19; the no-fire condition removes 0–6 rows, so 341–352 ≈ 361 / 362 and «best of 12» is best of 2. With the print-within-1 s share the 180 s cells sit below 20 effective per year. The null is «add-on on random trades», so a pass means «in profit at + 60 s», a price rule — say so in the verdict line. FIX: `q3c.py rows1` skips a null job when the picked cell has < 20 affected setups in either year (`affected.verdict` returns «мало сделок» before the null is read); trials = 2.

**T4. The skip / boost scores now come from a model that has the warm-up age as a feature.** `q1.py:196` stacks `wu_min` into every Q1c fit and `q1.py:233` hands those scores to the cells. That is not the PS-1267 park model, and a live bot (snapshot-anchored book) has no such feature. A «работает» could be the window format or signal clustering; a «не работает» is diluted. FIX: decision scores from the fit WITHOUT `wu_min`; the fit with it beside (AUC both, gain %). Fits take ≈ 1 s each now.

**T5. Warm-vs-snapshot replay: what the read rule cannot say.**
- θ check tests the direction without a blow-up: trained on 2025 → scored on 2026 fired 5,7 / 9,6 / 15,9 % at nominal 5 / 10 / 20; the blow-up was 2026 → 2025 (14 / 21,5 / 36 %). At q 2 % of ≈ 115 trades the expected count is 2 — the «> 2 × q» rule is blind. FIX: refit on 2026 with the 366 windows swapped to their warm replay, score 2025, compare the fired share with the stored-2026 fit.
- `snapwarm.py:526-527`: the warm side gets its own `wu_min` (90 min), the stored side a longer one → the score difference mixes the book with the control feature. FIX: hold `wu_min` equal, or use the no-wu model (T4).
- `cmp_stats` (`snapwarm.py:44`) has ratio and share |Δ| > 20 %, no per-feature rank correlation: a pure scale shift (hurts only the cross-format model) and a rank loss (hurts any read on warm data) look the same. FIX: Spearman per feature and moment; rule: ρ < 0,8 → the family is «не ясно: данные» inside 2025 too; ρ ≥ 0,8 with ratio outside 0,8…1,25 → only cross-format reads fall.
- Rule 5(c) «AUC agree» is vacuous where the stored AUC ≈ 0,5: two noise values agree. Rule 5(a) counts missed walls only; walls that exist only in the warm book (thinner normal → larger P_norm) are printed, not judged. Rule 5(b) names «format-dependent» with no consequence for a verdict. FIX: add the phantom share to 5(a); 5(b) → a set holding such a family is re-read without it.
- The replay warms for exactly 90 min; 40 % of the 2025 windows warm longer → the miss share is an upper bound for 2025. The live book is snapshot-anchored: a format-dependent feature means the 2025-trained models are not deployable whatever Q1 says.

### Chain and gates

**T6.** (a) `d9chain.sh:27-28`: `cp -l` then `cp -f` wrote the D9 files THROUGH the hard links — 116 of 116 D9 setups share one inode in `full/f` and `full2/f`, mtime = the merge. «full/ untouched» is false: the pre-D9 per-setup features are gone, `full/frames.npz` (old) no longer matches `full/f`. No read uses `full/` now; any later «before vs after D9» from `f/` would show 0 change. FIX: `cp --remove-destination`; card note. (b) `d9chain.sh:55-57`: `LAST` of n26 is taken from n25's `cells.txt` (`p3chain.sh` does it per directory). (c) `run.sh:34-39`: a window is skipped when `$LAST/short-trades.csv` exists; nothing ties an output to the `xe.csv` that made it → write md5(`xe.csv`, `cells.txt`) into the window and compare on skip and at the read. (d) `full2/.critic-ok` was set at 11:00 UTC, before q1 … n26 ran and before the 13:36 restart → the read starts by itself with no look at `rows.log` (P-3 does it right: the critic sets the file after the rows). FIX: remove it now, set after `rows.log` + gates. (e) `lib968` frames cache: no key on `f/` or `info.jsonl`, `np.savez` not atomic; `evaa` is marked done without a status check.

**T7.** Causal eat cells, part «all» (`cells.py:149-166`): θ comes from the per-setup max over ALL setups, but non-trades have frames to signal + 3 min and trades to the exit → trades fire above r. Check `share` vs `share_all` per cell; pool of part «all» = earlier base trades, or drop the part.

**T8.** Equal-count adverse comparator (`adv_eq.py`, `cells3.py:100-117`): at k = 8…54 the threshold is 76…233 bps — the stop distance; it fires at the stop, lead ≈ 0. «Adverse ≥ park» at equal count is then by construction. FIX: print the adverse bps at the park fire and add a comparator matched on it (θ = the park fires' median bps).

### Speed (no number changes unless stated)

| where | waste | fix |
|---|---|---|
| `q1.py:176`, chain order (agent) | 14 of 18 sets are family table rows; cells need T / N / A only; they hold the engine batch for hours | main sets first → fires; family tables beside the engine |
| `q2b.py` vs `q2.py` (agent) | q2b refits every q2 model (72 trains) | save scores / θ in q2, or one process |
| `lib968.Boot.ci` (agent) | per-draw loops over all frames, ≈ 450 frame-level bootstraps | setup-pair matrix once, batched draws — bit-equal |
| `q1.py:63-79` `single()` (agent, benchmarked) | ≈ 1,59 M `auc` calls, minutes | rank once + label matrix, ×18–30, bit-equal |
| `q1.py:221` | pooled CV trains the inner 75 % model and drops θ | `inner=False` |
| `d9chain.sh:58`, `:48-49` | Q1d rows waits behind the nulls; q1 and q2 run in sequence | start after annot; two processes (build `frames.npz` once first) |
| T2 / T3 | stop-be grid 90 variants + 2 null passes; nulls of «мало сделок» jobs | skip |
| `lib968.py:11-12`, `threads` | frame-level 6 → 4 threads never timed or compared; no `deterministic` / `force_row_wise`; no `OMP_WAIT_POLICY=PASSIVE` in the units | one frame-level fit at 1 / 2 / 4 threads under load: time, max \|Δp\|, first-fire set; pin the two flags (changes numbers once) |

Thread change 6 → 1 below 200k rows: `eqgate.py` proves one cell (sig · stop · N); fine for trade-level fits, says nothing about frame level.

### FIX list (13–24)

13. T1 entry read: split, combined line, rates 30 / 50 %, pick chance on fired trades.
14. T2: drop the stop-be grid and nulls; mechanism line with the counts; tighter-stop post-hoc table.
15. T3: null-job gate at < 20 affected; trials = 2; verdict wording «in profit at + 60 s».
16. T4: decision scores without `wu_min`.
17. T5: θ check in the blow-up direction; equal `wu_min`; Spearman per feature; phantom walls and 5(b) consequence in the rule — before `report.md` is read.
18. T6a card note + `cp --remove-destination`; 19. T6b per-dir `LAST`; 20. T6c md5 mark; 21. T6d remove `full2/.critic-ok` until `rows.log`.
22. T7 share check of part «all»; 23. T8 comparator matched on bps at the fire; 24. speed table.

## Third pass — part 2 (09.12, executor tree @ df07b2275 … 7862cd593, srv 14:06–14:20 UTC)

Done: `q2b.py` and `q2.py` line by line, `q3c.py` 1–536 (read / R1 / null), `q3b.make_rows`, `snapwarm.py` 1–626 (tables A–I, control), `affected.stratified_draw` / `year_pass`, `f950.py` 50–136; the five live-critic files and the third-pass adjudication (@ af9fb8eef). srv read-only, nice 15, one core: `/tmp/fable_q2b.py`, `/tmp/fable_q2c.py` (pre-D9 `full/q/q2-scores.npz`), `/tmp/fable_dl2.py` (pre-D9 null rows `b267/`), `/tmp/fable_boot.py`. The chain restarted q1 at 14:07 UTC, q2 / q2b have not run on D9 — every FIX below is before a read.

### Verdict-moving

**U1. The eat models saturate in 2026; the equal-count pick is then the calendar.** Model trained on 2025, scored on 2026, owner window: the per-setup max score is exactly 1,0 (float32) in 1 036 of 1 075 setups for set T, 980 for N, 1 040 for A; 7,2 / 4,0 / 8,0 % of the frames are exactly 1,0. In 2025 (model on 2026): 0 setups. `q2b.at_count` (`q2b.py:34-52`) takes the n-th largest per-setup max and breaks ties by «the earliest first fire» — an absolute time (`q2b.py:49-51`). So «park @ N» in 2026 = the 90 calendar-first tied setups: all of January 2026, 0 eats in the first 100, while all saturated setups together hold 1,9 % (20 of 1 036). The printed row «park @ N 2026: 0,0 % · 90» against «SR 24,4 % · 90» for T, N and A (`full/q/q2b.md:13,15,17`) is this artifact; the fixed counts 30 / 60 / 100 (my D8 of the first pass) have the same hole. Cell: Q2 «the park predicts the eat no better than the simple rule» in 2026 is a false− by construction (and would be as arbitrary if positive).
- Same cause downstream: `cells.py:142-161` — θ_d = the (1 − r) quantile of the per-setup max = 1,0, every tied frame fires → the fired share ≈ 96 % → outside [r / 2; 2 r] → all 18 causal eat cells are «not read» in 2026: the entry / lot 2 at the eat fire family cannot get a 2026 read, whatever T1 does. The q 2 % eat fires (`q2.py:167`, θ = 1,0000) fire on ≈ every 2026 trade at its first saturated frame.
- Not the window format: saturated 348 of 363 snapshot-anchored and 688 of 712 warm setups. The PS-1267 leaf (`T|rows`) saturates too: 952 / 376 / 660 setups for T / N / A. The warm replay will not explain it.
- `q2b.py:129` stores float32, `q2.py` compares float64: 1 028 fires in `q2.md` vs 1 036 in `q2b.md` for the same model and θ.
- FIX 25: (a) score, θ, pools and `at_count` on the RAW margin (`predict(raw_score=True)`), stored float64; (b) print per set · year · part the setups tied at the threshold; ties > 10 % of n → the cell reads «не читается: насыщение», never a time tie-break; (c) print the cause before the 2026 read: the trees / leaves that carry the margin (leaf value, split feature and threshold, share of 2025 vs 2026 frames beyond it); (d) beside run without `is_unbalance` (weight ≈ × 580 at a 0,17 % base rate) for the four main sets, labelled; which of the two is read in 2026 is written as an amendment before the read.

**U2. «RW @ N» is dead by construction.** 0,0 % in every row of both years (`full/q/q2b.md:12-17`). The top n of −(wall ÷ P) are walls at 0 with no registered eat (pulled: `f950.py:92-94` needs sells ≥ the fill share), tied at 0 → the same calendar tie-break. Cell: «park ≥ the remaining-wall rule at equal count» is a false+ for the park by construction. FIX 26: drop the «RW @ N / @ M» columns (`q2b.py:161,163,216`), or define the equal-count RW on frames with the wall > 0 and sells at L in the last 3 s > 0; the native rows RW(r) stay.

**U3. The «causal frame set» rests on a wrong premise (live critic, amendment 7 FIX 1).** `t_eat10` and `t_thru` are first-passage times of conditions observable at τ: wall ≤ 10 % of the running peak with sells in the last 10 s (`f950.py:92-94`), best bid < L − 3 ticks (`f950.py:95-96`). «τ < t_eat10 and τ < t_thru» is a state the bot knows at τ, not future data. The re-check of PS-1283 verified that P is a running max and did not look at these two. The causal set (`q2b.py:79`) adds the frames AFTER the eat / through: the models were trained on pre-eat frames only (`q2b.py:72`, scored out of their training range), the θ_d pool takes its per-setup max there, and a first fire there is an entry after the wall is gone. Cell: entry / lot 2 at the eat fire «не работает» → false− (late fires); «causal set» precision rows are diluted the same way. FIX 27: print per causal cell · year the first fires at τ ≥ t_eat10 or ≥ t_thru; if > 20 % of the fires, the fire frames and the θ pool go back to the live-state set (`rows`: not eaten, not through, τ ≥ signal) — no refit; remove the label «look-ahead» from the eat-frame rows (`q2b.py:222`).

**U4. The null acts earlier in the trade than the cell (exit / cut / stop-be).** `q3b.py:241-246` and `q3c.py:203-205` redraw the DELAY until the drawn trade is open at it (`affected.py:210`, 50 tries): a short trade gets a short delay, long delays are under-drawn. Pre-D9 null rows (`b267/`, 400 draws per job):

| job | cell delays p10 / p50 / p90, s | null rows |
|---|---|---|
| exit → 2025 | 5 / 27 / 112 | 0 / 18 / 82 |
| cut → 2025 | 3 / 168 / 917 | 0 / 4 / 264 |
| exit → 2026 | 3 / 33 / 160 | 1 / 16 / 113 |
| cut → 2026 | 0 / 0 / 82 | 0 / 0 / 18 |

«The same delays after the signal» (card, `q3c.py` header) is false; an exit or a cancel 2–40 × earlier is a different action, so null p50 / p95 can sit on either side → false+ or false− of «exit», «cut» and of stop-be (same code). The add-on is not affected (one delay per cell). The live critic's PS-1293 PASS says «Delays are drawn as now»; I read these lines in the third pass and missed it. FIX 28: slot-wise draw — each effective row of the cell gives one slot (its month, its delay); per slot draw a trade of that month open at THAT delay (rejection on the trade, not on the delay); `rows.log` / `rows1.log` print null vs cell delays p10 / p50 / p90 per job, gate |Δ p50| ≤ 10 %.

**U5. «мало сделок» in q3c counts knock-ons.** `affected.py:284`: few = affected n < 20, and affected = every setup whose outcome differs, slot knock-ons and new setups included (`affected.py:88-93`); `q3c.py:434` passes it through; the effective count (`q3c.py:504`) is printed and not used. A cell with 6 armed lots and 15 knock-on setups gets a verdict. Cell: stop-be / add-on «работает» or «не работает» from slot noise. FIX 29: in `q3c.read` the verdict is «мало сделок» when the effective n < 20 in either year (the adjudicated rule of FIX 15, now in the code); affected n stays beside.

### Smaller

**U6.** R1 «stops-cut % ÷ trades-cut %» (`q3c.py:514`, from `q3b.py:390`) divides by removed − added trades. Stop-be and the add-on do not remove trades (≈ 0 or a few knock-ons) → NaN, ± huge, or a sign set by one knock-on. FIX 30: no ratio in q3c; for stop-be print what the base stops and the base wins of the effective setups became (be / stop / win, n · $).

**U7.** θ «matched to SR» is taken from the FULL model's scores on rows it was trained on (`q2.py:131-133`, `q2b.py:113-124`: `ho` is the last 25 % of the training rows, `b` saw them). In-sample scores sit higher → fewer fires than SR by construction; one of the «causes» of FIX 2's θ shift. Descriptive columns only («park @ M»). FIX 31: `lib968.fit` returns the inner model; θ matched from it.

**U8.** snapwarm table G (`snapwarm.py:531`): the top 8 features are picked by |AUC − 0,5| on STORED values of trades that include the compared 2026 trades → the stored AUC carries the selection, «warm − stored» is biased below 0 → a false «format-dependent» under 5(b). FIX 32: the decision reads the unselected line («all features»: correlation of AUCs, mean |ΔAUC|, `snapwarm.py:556-566`); or pick the top on 2025 + the non-exact 2026 trades.

**U9.** snapwarm tables B–F use setups with both frames finite; a stored wall whose warm frame is bad or missing leaves every miss share (the count is in table A and «only stored»). FIX 33: C2 adds «stored walls with no warm frame» and the miss share with them counted as missed; 5(a) reads that upper line. `snapwarm.py:270`: `Frames(wdir, cuts=…)` ignores `cuts` when `wdir/frames.npz` exists (`lib968.py:49-52`) → `assert Fw.cuts == Fs.cuts` in `Pair`.

Checked, fine: frame alignment and top of book in the replay — on the 7 smoke windows the book-independent features (`ntr3`, `sell60`, `buy60`, `sell3_ns`) and `spread_bps`, `bbL_N`, `imb1_10` have ratio 1 and 0 setups beyond 20 % at the signal → the noise floor of tables B–F is 0, the differences are resting levels. Print this line in the report as a gate (tape family: max share must be 0). `control()`, `wall_miss`, `paired_auc`, `select_draw`, the pass-2 short rule, the identity check, the `c5n` assert: no defect found. The stop-coming fires (Q1d) do not saturate: q 5 % fires on 19–21 % of trades in both years.

### Speed rows marked (agent) — own checks

| row | check | result |
|---|---|---|
| `lib968.Boot.ci` | timed on the stored eat frames, owner window, one core under load | 0,05 s per draw at 0,79 M frames, 0,04 s at 1,12 M → 1,4–1,6 min per 2 000-draw CI. Calls: `q2.py` 76 CIs + 152 of 500 draws, Q1d (`q1.py:301,316`) 152 + 304 → hours (оценка: up to 8 h if every part had 1 M frames; the W+ and exact / warm parts are smaller). Setup-pair matrix (once, 0,4–0,5 s) + `w·M·w` per draw: 1,3–5 s per CI, the first 10 draws bit-equal to `Boot.ci` on the same seed in both years. Confirmed, larger than stated; it is the main cost of q1 and q2 now |
| `q1.py:56-79` `single()` | counted + timed | 7 moments × 3 contrasts × 402 × 188 = 1 587 096 `auc` calls ✔; 230 µs each (PC, 300 rows) ≈ 6 min idle. Rank once + label matrix: × 519 on the null loop, bit-equal (200 × 200 AUCs, max \|Δ\| 0). The helper's «× 18–30» was low |
| `q2b.py` vs `q2.py` | counted | q2: 18 sets × 2 directions × (inner + full) = 72 trains; q2b: 22 × 2 × 2 = 88, of them 72 repeat q2 (`q2b.py:99-108` = `q2.py:119-122`) ✔. With FIX 25 q2 stores the raw scores and θ, q2b fits only the 4 «rows» variants |
| `q1.py:176`, chain order | re-read after the thread fix | WRONG CAUSE in my table: the Q1c fits are ≈ 1 s now; the 14 family sets cost through the frame-level bootstraps of Q1d (row 1), not through fits. The remedy stands (main sets → fires → engine; family rows beside) |
| `q1.py:227` | re-read @ 7862cd593 | still trains the inner 75 % model per month and drops θ |

### Diff vs the live critic's files

| file | what it missed | what I got wrong |
|---|---|---|
| `tk968-amend7-critic` | FIX 1 premise (U3): the eat / through times are observable states; FIX 2 explains the 71–85 % fire share by «frame quantile ≠ setup rate» — in 2026 it is saturation (U1), and the [r / 2; 2 r] band turns it into a silent «not read» | first and second pass: I accepted the causal set and proposed the fixed counts 30 / 60 / 100 (D8) without looking at ties |
| `fable-all-adjudication` | 968-A «a plausible cause of the asymmetric θ blow-up» — for the eat models the blow-up is 2025 → 2026 and equal in both window formats (U1) | that sentence is mine (968-A); T5 bullet 1 named only the 2026 → 2025 direction of the trade-level models |
| `tk968-amend11-critic` (PS-1293 PASS) | delays of the null (U4); the knock-on count in «мало сделок» (U5); R1 ratio undefined for these families (U6) | third pass: read `q3c.py` 99–270, missed U4 |
| `tk968-amend10-critic` | selection in table G (U8); both-finite survivorship (U9) | T5 asked for Spearman and phantom walls, not for these two |
| `tk968-lgb-threads-critic` | nothing wrong; the time is in the bootstraps, not in the fits — nobody had timed it | speed table: cause of the `q1.py:176` row, «bit-equal» stated without a check (now checked: holds) |
| third-pass adjudication | T1 (b) reads the combined line on fired setups — in 2026 there are no readable fired cells until U1 is fixed; T2 gate «≥ 20 effective» is not in the code (U5) | — |

### FIX list (25–33)

25. U1: raw margin float64 for θ / pools / equal counts; tie count and «не читается: насыщение»; cause table; beside run without `is_unbalance` — before q2b and the cells are read.
26. U2: RW equal-count columns dropped or redefined.
27. U3: late-fire count per causal cell; > 20 % → live-state frame set, no refit; label fixed.
28. U4: slot-wise null draw in `q3b.make_rows` and `q3c.rows1`; delay gate in the rows log — before the nulls run.
29. U5: effective n < 20 → «мало сделок» in `q3c.read`.
30. U6: no R1 ratio in q3c; fate table of the base stops / wins.
31. U7: θ matched from the inner model.
32. U8: table G decision on the unselected line.
33. U9: upper miss share with missing warm frames; cuts assert; tape gate line.
Speed (bit-equal, measured): setup-pair matrix in `Boot.ci`; rank-once in `single()`; q2b reuses q2's scores.
