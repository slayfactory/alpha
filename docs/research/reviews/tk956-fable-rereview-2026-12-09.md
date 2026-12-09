# TK-956 — fresh full re-review (Fable 5.2), 09.12.2026

Owner (verbatim): «заново въеби критика только fable 5.2 high на этот сегмент и на все связанное с давлением»; «тут только разово критик на фебл». One-time review; the live critic stays `thr_r8jykevxrf`.

Reviewed: branch `origin/bb/tk-956-lgbm-all-walls-v1-thr_3i49ytxphb` @ b1d71efb8 (code `tools/p42/tk956/*`, card, prereg PS-1240 + PS-1269 / 1270 / 1272 / 1273 / 1274 / 1276, verdict L-848), srv `/data/tk956` read-only at 09:55–10:00 UTC 09.12 (incl. the newer srv-only `null_c5.py` / `run_cand.sh` of «review 7»), engine source `src/breakout/tick/run.rs`, `tick_cli/compute.rs`, `tick/xe.rs` (master).

**Stopped at the context limit (В-161).** Read in full: `outcome.py`, `outcome_rows.py`, `null_c5.py` (branch + srv), `model.py`, `walls.py`, `apply.py`, `build_x.py`, `report3.py`, `analyze_x.py`, `setups.py`, all run scripts. NOT read: `extract.py`, `pack.py`, `book.py`, `sample.py`, `validate.py`. NOT done: the diff against `two-axis-speed-2026-12-09.md` (not opened, as ordered — the «missed / wrong» list is still owed); the fu measurement on the finished c5n candidate run (y09–y12 were still running); the dates of the 29 missing jobs. See «Open».

## Defects, ranked by how much they can change a verdict

### D1. C5 «не работает» is a framing, not a true negative (В-263) — verdict L-848 needs re-wording
`outcome.py:237-255`, `report3.py:36-39`: the rule passes only on strict dominance over K5N on 4 metrics at once, both years. Measured (`/data/tk956/outcome/res4/report.json`, x0all `res.json`), K0z + skip top P(minus) at q_lev, walk-forward:

| 2026 | n | Σ $ | Sharpe | перехай d | stops n · $ (per 100) | small n · $ (per 100) | wins n · $ |
|---|---|---|---|---|---|---|---|
| K0z base | 1 106 | +205 | 0,39 | 294 | 94 · −3 467 (8,5) | 457 · −1 374 (41,3) | 555 · +5 046 |
| model, offline (no refills) | 359 | +1 018 | 3,43 | 70 | 20 · −752 (5,6) | 130 · −351 (36,2) | 209 · +2 122 |
| model, engine x0all | 403 | +969 | 3,12 | 66 | 25 · −915 (6,2) | 145 · −398 (36,0) | — |
| K5N (levers) | 325 | +1 058 | 3,65 | 39 | 18 · −701 (5,5) | 108 · −295 (33,2) | 199 · +2 054 |

- 2026: the model cuts 79 % of the stops with 67,5 % of the trades cut (stop enrichment, п. 46), offline null pct 100 on Σ, 98,7 on stops n, 99,3 on small n. It reaches 96 % (offline) / 92 % (engine) of the levers' Σ. This is a working skip on K0z in 2026, reported as «не работает».
- The benchmark is not like-for-like: the K5N levers (nc24 ≥ 190 000, night 00–04, overheated 1,25, t1h / t24) were fitted on these same 2025–2026 data; the model is out-of-sample month by month. «модель, на допущении»: an in-sample benchmark overstates the levers' side of the gap; not measured (no walk-forward levers exist).
- 2025 (Sep–Dec) is the model's cold start because of В-266: `qlev` train counts are 72 / 152 / 337 / 596 K0z short rows for Sep / Oct / Nov / Dec. 2025 Σ −129 (offline) vs K5N +183, null pct 91 — a low-power year, «не ясно», not a negative.
- Correct 4-cell reading: «модель не заменяет рычаги» = true− (2026 affected Δ +764 vs levers +853; 2025 +787 vs +1 214), with the two caveats above; «P(minus) skip on K0z» = candidate (В-267: > p95 in 2026, > p50 in 2025), pending D2.

### D2. The C5 engine null (`null_c5.py`, n5 batch) is not «the same action on a random selection» — can flip the 2025 cell to a false+
`null_c5.py:71-82` (srv copy the same): uniform draw over the month's candidates, stratified by month only.
- The pool is 54 % latent re-touch candidates (2026: 2 405 unique candidates in the read months, 1 106 base-traded; 2025: 1 376 / 635). The model flags whole level chains (same coin, near-equal features): x0all has only 44 refills in 2026 (403 vs 359 offline). A uniform 70 % skip breaks chains: a skipped base trade is refilled by its unflagged re-touch. «Догадка» from the shares: ≈ 250–300 refills per null cell in 2026, i.e. null lines with ≈ 600 trades vs the model's 403.
- Sign of the bias: latent candidates stand-alone mean +0,76 $ (2026) and −0,63 $ (2025) (`cand.csv`). Extra refills raise the 2026 null and LOWER the 2025 null → 2025 (offline pct 91) can cross p95 by construction.
- Base-state balance itself is fine (measured): flagged ∩ base-traded 747 vs 771 expected under uniform (2026, P(minus)); 377 vs 389 (2025); P(stop) 762 vs 794, 467 vs 440. So month × base-state strata alone do not fix it; the chain structure does.
- **FIX:** (a) before any read, report per year the trade count n of the action line vs the null cells (p5 / p50 / p95); if they differ by > 10 %, the null is void; (b) build the null by permuting the model's per-chain flag patterns among chains of equal length within the month (chain = window + sym + `level` of the candidate run's `short-trades.csv`) — same flag count, same within-chain correlation, random chains; (c) `nlev` counts use the signal month (`null_c5.py:66-69`), the pool uses the entry-day month (`:45-49`) — use one.

### D3. Levers null and `fu=1` (coordinator's extra item)
Engine facts (`compute.rs:291-312`, `run.rs:572-585`, `params.rs:2440`): with `fu=1` an fa-dropped candidate that would have been traded consumes its level; without `fu` it is removed from the stream and the level stays alive; `xk` (`run.rs:702-707`) skips without consuming the level.
- Removing `fu=1` in the c5n signal-mode run is mechanically right (at `reentry=2` no level is ever consumed, `fu` has no object). cand(c0z) − cand(c5n) = the candidates the lever filters reject one by one.
- It under-counts the levers' action: in the real K5N every later filter-passing candidate of an fa-killed level is dead too; those sit in cand(c5n) and are not counted. Size not measured (run unfinished: m01 cand(c5n) 67 vs cand(c0z) 267, K5N owned trades 23).
- The null is a different action either way: nlev skips by `xk` (level alive → refill), the levers kill the level. Same D2 problem, larger (the levers never refill a killed level).
- **FIX:** build the lever-equivalent skip set L = direct rejections ∪ every later candidate of a chain after its first fa-rejected candidate; validate it first: c0z + xk(L) through the engine must reproduce the K5N traded keys (561 of 567 K5N trades are c0z trades; mismatches listed). nlev null = the D2 chain-pattern permutation of L. Report the levers' removed base trades (old count Σ 1 461) beside.

### D4. «K5N own cut-off не работает» — true− for this model, with an untested opposite direction
`outcome.py:303-307`: θ_k5 comes from scores of K5N train-month trades that are training rows (561 / 567 K5N trades ⊂ c0z) — in-sample scores; realised fire share is close to q anyway (2026 q10 29 of 325, q20 69), so not the cause.
- Measured: K5N trades flagged high P(minus) are better than average in all 4 cells — skip Σ pct 4,9 / 17,3 (2025 q10 / q20), 21,9 / 13,9 (2026); 2026 q10 fired 29 = 3 stops, 5 small, 21 wins; small-n pct 0,8. Per trade: +4,7 $ flagged vs +3,25 $ base (2026), +8,4 vs +0,85 (2025, n 14).
- Not a finding (2 independent years, combined p ≈ 0,1, post-hoc), but the opposite direction (×1,5 on high P(minus) inside K5N) was never run. List it under «not tested».
- The model is trained on K0z, where 70 % of rows are lever-rejected; «no residual signal inside K5N» is about this model, not about any model. A model trained on K5N-like rows (levers as features or K5N rows only) is untested.

### D5. «×1,5 boost не работает» was tested on one label only
PS-1270 §4, `outcome.py:204-218`: boost = bottom q of P(stop) only. P(stop) has no skip signal in 2026 (K0z pct 27–49); P(minus), the label that works in 2026, was not used for the boost. Measured for P(stop): K5N pct 62 / 44 (2026), 75 / 68 (2025); K0z q10 2026 pct 97,7 (one cell of 8, q20 = 45). Verdict stands as «не работает на P(stop)»; boost on low P(minus) = not tested.

### D6. Step 1 heads to a «работает» by construction (false+ guard before the read)
Seven forward months logged (`pipe.log`, 2025-09 … 2026-03): AUC model 0,954–0,966, rule 0,53–0,79, tk950-family-only model 0,948–0,960.
- The 31 new features (depth, queue, tape, wallflow, context) add +0,004 … +0,006 AUC over the TK-950 28. «Учиться на всём» ≈ the TK-950 model; its money result is known (TK-950 / 951 / 953).
- The rule baseline (`model.py:149-152`) has no partial-eat term, while the model holds `ZL_P`, `dZL1_P` against a label «ZL ≤ 10 % of P within 2 s». Beating this rule is by construction. The verdict line must name the tk950-only reference first.
- θ is unstable (`model.py:206`, in-sample 98 % quantile of the last train month): th 0,038 … 0,28, recall at θ 0,21 … 0,84, because the monthly base rate moves 0,35 % → 2,1 %. Step-2 fire counts will swing by month for this reason alone — report fires per month.
- `th_rule` = 0,0 in 2025-09 / 10 → the rule fires on every frame within 3 ticks (a touch rule, precision 1,6 %). Say so beside the rule lines.

### D7. Step 2 design points (before `apply.py` runs)
- `setups.py:34-43` + card: all 567 setups are traded K5N setups — the «no-fill» stratum of PS-1276 §1 is empty; say so.
- `apply.py:44`: a forced episode is re-opened per coin-day (peak P restarts at midnight); `walls.py:460` never ends it, so frames continue after t_eat10 where the model was never trained (`ZL_P` ≤ 0,1). Report fires split: before / after the eat, and wall at L (P / norm ≥ 3) vs no wall — the model is trained on K ≥ 3 walls only.

## Checked and found correct
- **Look-ahead in features:** `walls.py` applies book rows with t < τ (`:216-253`), trades with t < τ (`:570`, `_flow` `[a, b)`), normal from [τ − 60 min, τ − 60 s], history lookups ≤ τ (`:741-761`), NATR from complete minutes (`:634-636`). No look-ahead found.
- **Label leakage:** the frame at τ = t_eat10 is out of the population (`model.py:76-78`); dirty episodes are dropped whole (0,8 % of frames; outcome-dependent but not a feature leak).
- **Pool weights:** every-label positives kept with weight 1, the rest 1 of 32 with weight 32 (`model.py:83-88`) — unbiased.
- **Vectorised labeller:** `model.py:64-75` is equivalent to the per-episode masks (sorted ids, exact-hit check).
- **Walk-forward:** step 1 train day < month start − 1 (`:194`), step 3 train entry day < month start − 1 (`outcome.py:280`); features of step 3 are signal-time (`outcome_rows.py:240-308`), 0 table mismatches in the logs.
- **Backward / forward merge:** same `month_fit`, same threads; forward w2 AUCs re-predicted and compared to 1e-12; bootstrap rng in the same order (`model.py:291-334`). Check at merge time that every month has all 3 label rows.
- **Candidate scoring:** x0all skips are keyed by absolute signal ms (`xe.rs:91-94`); every K0z base trade and every K5N trade is in the candidate set (1 814 / 1 814, 567 / 567). `cand.csv` has 762 duplicate keys across windows (warm-up overlap) — deduplicated in `xk0all.csv`, counted twice in `report.json` → `cand`.

## 4-cell status of every verdict

| verdict (as filed) | cell | note |
|---|---|---|
| C5 P(minus) at q_lev «не работает» | **false− as worded** | «не заменяет рычаги» true−; the skip itself: candidate, 2026 pct 100, 2025 cold start (D1) |
| C5 P(stop) at q_lev «не работает» | true− | 2026 pct 37, 2025 pct 32; q10 / q20 2025 pct 94 / 98 is 2025-only |
| K5N + skip P(stop) q10 / q20 «не работает» | true− | 2026 worse than random (pct 30 / 11) |
| K5N + P(minus), θ from K0z «не ясно, мало сделок» | correct | 1–11 fired |
| K5N own cut-off «не работает» | true− for this model | opposite direction and a K5N-trained model untested (D4) |
| ×1,5 boost «не работает» | true− on P(stop) only | P(minus) boost untested (D5) |
| step 1 (not read) | — | false+ risk by construction (D6) |
| step 2, C5 re-read by В-267 (not read) | — | null void until D2 / D3 are fixed |

## Open (not done in this review)
1. Diff against `docs/research/reviews/two-axis-speed-2026-12-09.md` — not opened; the list of what it missed or got wrong is owed.
2. The fu under-count on the finished c5n candidate run (local copies of the trade files exist only for m01 … y08).
3. `extract.py`, `pack.py`, `book.py`, `sample.py`, `validate.py` unread; the 29 missing jobs (dates vs heavy days) unchecked.
4. Refill count of the null cells (D2) is a guess until the n5 timing window is read for n only.
