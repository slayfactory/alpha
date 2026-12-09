# TK-956 — fresh full re-review (Fable 5.2), 09.12.2026

Owner (verbatim): «заново въеби критика только fable 5.2 high на этот сегмент и на все связанное с давлением»; «тут только разово критик на фебл». One-time review; the live critic stays `thr_r8jykevxrf`.

Reviewed: branch `origin/bb/tk-956-lgbm-all-walls-v1-thr_3i49ytxphb` @ b1d71efb8 (code `tools/p42/tk956/*`, card, prereg PS-1240 + PS-1269 / 1270 / 1272 / 1273 / 1274 / 1276, verdict L-848), srv `/data/tk956` read-only at 09:55–10:00 UTC 09.12 (incl. the newer srv-only `null_c5.py` / `run_cand.sh` of «review 7»), engine source `src/breakout/tick/run.rs`, `tick_cli/compute.rs`, `tick/xe.rs` (master).

**Finished in two passes (В-161: context cleared once).** Pass 1 read `outcome.py`, `outcome_rows.py`, `null_c5.py` v1 (branch + srv), `model.py`, `walls.py`, `apply.py`, `build_x.py`, `report3.py`, `analyze_x.py`, `setups.py`, all run scripts → D1–D7. Pass 2 (09.12 ≈ 10:00–10:10 UTC, section «Second pass» below): the fu measurement on the finished c5n candidate run, the trade counts of the v1 null cells (one window), `null_c5.py` v2 + `read_c5.py` of amendment 7 (branch @ 0322104b6, PS-1278), `extract.py`, `pack.py`, `book.py`, `sample.py`, `validate.py`, `pipeline.sh`, the 29 missing jobs, and the diff against `two-axis-speed-2026-12-09.md` (branch `bb/v1-thr_r8jykevxrf` @ d087c31ec). Pass 2 corrects D2 (guess → measured) and withdraws the chain-kill part of D3 (measured: no object).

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
- The pool is 54 % latent re-touch candidates (2026: 2 405 unique candidates in the read months, 1 106 base-traded; 2025: 1 376 / 635). The model flags whole level chains (same coin, near-equal features): x0all has only 44 refills in 2026 (403 vs 359 offline). A uniform 70 % skip breaks chains: a skipped base trade is refilled by its unflagged re-touch. Measured in pass 2 (v1 cells, window y11, trade counts only): P(minus) action 145 trades vs null p5 / p50 / p95 165 / 174 / 182; P(stop) 86 vs 131 / 140 / 148 → the v1 null is void (the pass-1 guess «≈ 600 vs 403» was too high: the gap is +20 % and +63 %).
- Sign of the bias: latent candidates stand-alone mean +0,76 $ (2026) and −0,63 $ (2025) (`cand.csv`). Extra refills raise the 2026 null and LOWER the 2025 null → 2025 (offline pct 91) can cross p95 by construction.
- Base-state balance itself is fine (measured): flagged ∩ base-traded 747 vs 771 expected under uniform (2026, P(minus)); 377 vs 389 (2025); P(stop) 762 vs 794, 467 vs 440. So month × base-state strata alone do not fix it; the chain structure does.
- **FIX:** (a) before any read, report per year the trade count n of the action line vs the null cells (p5 / p50 / p95); if they differ by > 10 %, the null is void; (b) build the null by permuting the model's per-chain flag patterns among chains of equal length within the month (chain = window + sym + `level` of the candidate run's `short-trades.csv`) — same flag count, same within-chain correlation, random chains; (c) `nlev` counts use the signal month (`null_c5.py:66-69`), the pool uses the entry-day month (`:45-49`) — use one.

### D3. Levers null and `fu=1` (coordinator's extra item)
Engine facts (`compute.rs:291-312`, `run.rs:572-585`, `params.rs:2440`): with `fu=1` an fa-dropped candidate that would have been traded consumes its level; without `fu` it is removed from the stream and the level stays alive; `xk` (`run.rs:702-707`) skips without consuming the level.
- Removing `fu=1` in the c5n signal-mode run is mechanically right (at `reentry=2` no level is ever consumed, `fu` has no object). cand(c0z) − cand(c5n) = the candidates the lever filters reject one by one.
- It under-counts the levers' action: in the real K5N every later filter-passing candidate of an fa-killed level is dead too; those sit in cand(c5n) and are not counted. **Measured in pass 2: 17 candidates of 3 781 (0,4 %) — no object; this part of the FIX is withdrawn (see «Second pass» § 1).**
- The null is a different action either way: nlev skips by `xk` (level alive → refill), the levers kill the level. Same D2 problem, larger (the levers never refill a killed level).
- **FIX (pass 2: the «later candidates» term is withdrawn — 17 candidates; L = direct rejections):** build the lever-equivalent skip set L = direct rejections ∪ every later candidate of a chain after its first fa-rejected candidate; validate it first: c0z + xk(L) through the engine must reproduce the K5N traded keys (561 of 567 K5N trades are c0z trades; mismatches listed). nlev null = the D2 chain-pattern permutation of L. Report the levers' removed base trades (old count Σ 1 461) beside.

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
| step 2, C5 re-read by В-267 (not read) | — | v1 null void (measured); v2 of amendment 7 reviewed — PASS («Second pass» § 3) |

## Second pass (09.12 ≈ 10:00–10:10 UTC)

Local scripts and tables: `/tmp/tk956fin/` on the thread host (not in the repo); inputs = `cand/run`, `cand5/run`, `x0all`, `x3`, `outcome/cand.csv`, `res4/xk0all.csv`, `store/meta.jsonl`, `walls/days.jsonl` of srv `/data/tk956`.

### 1. The fu = 1 under-count (owed item) — measured, no object

Every K0z candidate of the read months (unique `sym` + signal ms; chain = window + sym + level; D = rejected by the c5n filters, U = passes the filters but sits after a rejected candidate of its chain — the upper bound of what fu = 1 can kill, any filter, not fa only):

| year | candidates | D direct | pass, clean chain | U (after a rejection) | K5N trades among U |
|---|---|---|---|---|---|
| 2025 Sep–Dec | 1 376 | 918 | 455 | 3 | 2 |
| 2026 | 2 405 | 1 766 | 625 | 14 | 0 |

- The levers reject whole chains: of the chains with ≥ 2 candidates only 6 of 322 (2025) and 9 of 537 (2026) are mixed. The fu chain kill has ≤ 17 candidates to act on (0,6 % of the 2 684 direct rejections), and K5N traded 2 of them anyway.
- Offline, «the first non-rejected candidate of every base-traded chain» reproduces K5N: 217 keys vs 215 K5N trades (215 common) in 2025, 335 vs 326 (325 common) in 2026 → the `lev` validation of PS-1278 should pass (expected mismatch 0,9 % / 3,4 %, limit 5 %).
- Confirmed by the executor's own v2 build (srv `/data/tk956/n5/counts.json`, 10:11 UTC): candidates 3 776, direct rejections 2 681, fa-rejected 284, `lev_dead_after_fa` 15, model flags outside the owned candidates 3 / 4.
- Consequence: L = the direct rejections; the «later candidates after the first fa-rejection» term and the c5f run are harmless but not needed. D3's remaining point stands: the null must permute chain patterns.

### 2. The v1 nlev count (review 7's fix as built) was inflated — void, replaced by v2

`null_c5.py` v1 counted cand(c0z) − cand(c5n) per window, warm-up overlap included: 3 162 vs 2 684 unique candidates (+18 %); the count reached the whole pool in 2026-01 (212 of 212) and exceeded it in 2026-08 (206 of 165) and 2026-09 (163 of 157) — every candidate of 3 months skipped in every draw. `lev removed trades` 1 461 is inflated the same way (unique: 1 205). v1 was never run in full; v2 keeps each candidate in one owned window.

### 3. `null_c5.py` v2 + `read_c5.py` (amendment 7, branch @ 0322104b6) — PASS

- Chain structure, measured: the base trade is the first candidate of its chain in 630 of 638 (2025) and 1 101 of 1 107 (2026) base-traded chains; the model flags whole chains too (mixed chains: P(minus) 41 of 322 / 78 of 537; P(stop) 42 / 70). A chain-pattern permutation within month × chain length is the right «same action on a random selection».
- Simulated offline (400 draws, trade = the first unflagged candidate of a base-traded chain; the same rule gives 400 vs the engine's 403 for P(minus) 2026):

| line | year | n action | null p5 / p50 / p95 | base-traded chains in strata without variation |
|---|---|---|---|---|
| P(minus) | 2025 | 276 | 267 / 271 / 276 | 1 % |
| P(minus) | 2026 | 400 | 393 / 397 / 400 | 4 % |
| P(stop) | 2025 | 195 | 201 / 205 / 209 | 1 % |
| P(stop) | 2026 | 373 | 374 / 378 / 382 | 4 % |
| levers | 2025 | 217 | 205 / 209 / 213 | 3 % |
| levers | 2026 | 335 | 328 / 331 / 334 | 7 % |

- The n check (action vs null p50 within 10 %) should pass on every line. 32 of 124 strata hold one chain (long chains), but they carry 1–7 % of the traded chains — the pull of the null towards the action is immaterial.
- `read_c5.py`: n check and levers validation before the read, c5n taken from the same batch as c0z (closes review 3's «different 2026 universes»), void null → no verdict. No defect found.
- Edge, no action: flags and L in a window's warm-up are skipped by the action but not by a null cell when the key is not an owned candidate (`flags_outside_owned_candidates` in `counts.json` — expected ≈ 0; read it).

### 4. Data scripts (`extract.py`, `pack.py`, `book.py`, `sample.py`, `validate.py`, `pipeline.sh`)

No look-ahead and no defect that moves a verdict. Found:
- **2025 book is «warm» and never repaired (state it in the step-1 / step-2 verdict).** 2025 hours carry no snapshots; a chain gap leaves the book wrong until the coin-day ends (levels cancelled inside the gap stay as phantoms, levels added inside it are missing), and after 30 min the frames count as verified (`extract.py:141-147`). 677 of 1 069 coin-days of 2025 (63 %) have ≥ 1 gap; in 2026 485 of 1 909 (25 %), repaired by the next hour's snapshot. `validate.py` cannot see it (the full replay follows the same rule). Size of the effect on walls: not measured. **Check:** replay ≈ 10 gap-bearing 2026 coin-days with the snapshots ignored and count the K ≥ 3 wall episodes that differ from the normal replay; until then a 2025-vs-2026 difference in step 1 / step 2 is «не ясно: данные».
- `extract.py:144 / :161`: `S.clear_t` is reset before the early return (no reference price) → the cold-start unverified span is lost; needs a warm-up hour without trades and without a snapshot = 2 coin-days of 2025. Immaterial.
- Trade-id duplicates and holes are searched per hour, not across hours; `tr_dup` = 0 on all 2 978 coin-days. Immaterial.
- `sample.py`: strata by the whole-period median volume (design, not a feature). Run with `TK956_LO` = 1 M$ (the docstring says 5 M$): sample coins 1,0–132 M$. Transfer to step 2: 543 of 567 setups sit on coins inside that range, 12 on coins with < 90 active days, 87 on the 100 sampled coins → no liquidity gap between the training walls and our levels.
- `book.py` / `pack.py`: anchor prune, enter rows and resets are applied in the order `extract.py` writes them; delta columns restore exactly. Correct.

### 5. The 29 missing jobs

All 29 have status `download` (curl timeouts, `err_000`, `err_302`); 23 of them are job ids 2335–2360 = one provider outage in a random job order. Months: 2026-01 8, 2025-09 6, others ≤ 2. The 30 heaviest coin-days (raw bytes) are all present; the 8 coin-days that hit `MemoryError` in pass A were finished by pass B. No bias — review 2 of the live critic was right.

### 6. Diff against `two-axis-speed-2026-12-09.md` (TK-956 parts only; TK-968 / TK-955 and the speed axis were not re-reviewed)

Missed:
1. Review 5 filed C5 P(minus) as true−. The rule it had written itself (review 2 FIX 1: strict dominance over K5N on 4 metrics) compares a walk-forward model with levers fitted on the same data, without saying so; the skip is a 2026 candidate (D1).
2. Reviews 6–7 passed the uniform month-stratified engine null for C5. Review 6 asked for base-state strata in step 2 but not for chains; the v1 cells trade 20–63 % more than the action (D2, measured).
3. Review 7's nlev fix was right in idea and wrong as built: the count was never compared with the pool (§ 2: +18 %, three months ≥ 100 %).
4. Review 5 closed the opposite direction on P(stop) only (D5) and did not see that K5N trades flagged high P(minus) earn more in 4 of 4 cells (D4).
5. No review checks step 1 for «beats the rule by construction» and the tk950-only reference (D6), nor the fire split of step 2 (D7).
6. C2 (transfer) names the wall strength only; the 2025 unrepaired book (§ 4) is raised for TK-955 (B2) but not carried to TK-956 step 1.

Wrong or to correct:
1. Carried note «review 7's nlev fix is superseded by item 2 (the direct count misses chain kills)» — the direct count misses 17 candidates (§ 1); the cause of the void was duplicates + uniform draws. Carried item 2 («levers set L … after its first fa-rejected candidate») can be closed as «L = direct rejections».
2. Review 6 speed note: «≈ 12 000 engine cells ≈ 20–55 core-hours per part» — measured 92 s per window for 1 201 cells in one batch (≈ 20 min per part).

Right (re-checked): 29 missing jobs unbiased; review 3 condition 2 (universes); review 4 item 1 → review 5 «re-signals on unused levels» (the chain finding in other words); C1, C5, C6, C7 of review 1.

## Open

- The n5 v2 batch and the C5 re-read are the executor's; this one-time review ends here. Expected by the offline simulation: n checks pass, `lev` validation passes.
- The 2025 «warm book» check of § 4 is the only new item for the executor.

## Third pass (09.12 ≈ 13:50–14:00 UTC) — partial, stopped at the context limit (В-161)

Owner (verbatim): «дай пройтись критику фейблу по задачам и разъебать». Reviewed: executor branch @ 3b4f36dd2 (`model.py`, `read_s1.py`, `after_fit.sh`, `s2chain.sh`, `apply.py`, `sigjobs.py`, `build_sig.py`, card «Handoff 5 / 6»), srv `/data/tk956` at 13:53–13:58 UTC (forward fit at 2026-07, 10 months logged; backward at 2026-10; `tk956-afit` waiting). Own findings only — the live critic's reviews 8–16 were NOT opened yet (the diff is owed). «Read» = from the code, «measured» = from srv counters / logs.

### Findings, verdict-moving first

| # | finding | cell it can flip | where | FIX |
|---|---|---|---|---|
| T1 | Step 2 proceeds on a partial store. `s2chain.sh` waits while `coord-ext2-resume` / `tk956-ext2` are active and fails only on `is-failed`; a coordinator `systemctl stop tk956-ext2` (it happened 09.12 10:16 UTC) or an inactive resume unit lets `apply.py sig` run on 365 of 542 coin-days → a batch on a third-missing, non-random population (read) | false+ / false− (wrong population reaches the read) | `s2chain.sh:13-17` | gate before `apply.py sig`: every (sym, day) of `set/jobs.csv` is in `setstore/meta.jsonl` with status ok, else FAIL |
| T2 | Step-2 θ pools scores of different monthly models. Each candidate is scored by its own month's model; θ(m) = a quantile of the earlier months' scores. The monthly base rate moves 0,35 % → 4,3 % and the causal step-1 θ 0,04 → 0,40 (measured, `pipe.log`), so the score scale drifts by month → the realised flag share leaves q → «degenerate (flat θ)» or a skip that is a month effect (read) | false− (void by construction) or false+ (month pattern passes as a score) | `build_sig.py:52-57`, `apply.py:134` | before any step-2 output: θ(m) = quantile of **model-m** scores on the earlier months' candidate frames (`sigX.npz` has the rows; causal — model m is trained before m) |
| T3 | The score is used where its label has no support. Label w2 = wall ≤ 10 % within 2 s; the signal frame sits 17–30 bps from L (card, `dsig.py`). A «не работает» of step 2 would be by construction (read; base rate at 25–30 bps not measured) | false− | `apply.py:107-117`, PS-1286 | word any fail as «the 2-s eat score carries no information at 28 bps»; the fitting test is a hold-or-break label per approach (not tested); add the w2 base rate and model AUC per distance bin (0–1 / 1–5 / 5–15 / 15–25 / 25–30 bps) to the step-1 read |
| T4 | Gap-clean subset is episode-level. `clean = t0 < first unrepaired gap + 30 min`: frames of an episode opened before the gap stay «clean» for hours after it (long-lived walls = the phantom risk), and episodes opened inside [gap, gap + 30 min) count as clean (read; share not measured) | false+ («работает on clean data, both years») | `read_s1.py:114-115` | frame-level: clean = frame τ < the coin-day's first unrepaired gap start (`pool.npz` has `tau`); report the share of weight that moves |
| T5 | Hour re-weighting repairs the hour-of-day mix only. Clean 2025 is also selected on «no gap yet» (gaps follow message bursts → calm stretches); weights concentrate on few early hours → few effective trades in step 2 (read) | false+ / false− on the 2025-vs-2026 line | `read_s1.py:195-199`, `read_sig.py` | print Kish effective n = (Σw)² / Σw² for every hour-weighted line (< 30 trades → «мало сделок»); beside: base rate and frames per coin-day-hour, clean 2025 vs weighted clean 2026; differ → «не ясно: данные» |
| T6 | AUC 0,94–0,97 vs rule 0,47–0,80: no leakage found (day split, embargo 1 day, coin-days sampled days apart, episodes never cross a coin-day, NEG weights unbiased). The level is the population: frames run from 30 bps to the wall; the rule ties every frame beyond 3 ticks at −1 (rule_k = 3 in 29 of 30 rows); th_rule = 0 in 2025-09 / 10 (measured) | false+ («работает» vs a crippled rule) | `model.py:149-152`, `read_s1.py:166-173` | add one-feature baselines to the read (AUC of −dist_bps and of −ZL_P, no training) and name the best trivial baseline in the verdict line; headline stays model − tk950 (+0,004 … +0,009 in 10 of 10 logged months, measured) |
| T7 | Forward ≡ backward: `month_fit` is a pure extraction of the forward loop (diff 5e670adce~1 … tip), same PARAMS / seed / threads 2. Not guaranteed bit-equal: `deterministic` / `force_col_wise` are unset, LightGBM picks row- or col-wise by a timing test. `merge` proves model file ↔ logged AUC, not forward ≡ backward (read) | none expected (size ≈ 1e-4 AUC) | `model.py:34-35`, `read_s1.py:57` | `refit950` already compares a re-fit with the logged `auc_950` per month — make it record max abs diff and state it (0 → reproducible) |

### Wasted compute / order (В-213)

- **The step-1 read waits for `refit950`** (`after_fit.sh:40-42`): 16 re-trainings of the tk950 model only because `month_fit` drops the m9 scores (`model.py:222-223`). Estimate 3–4 h at the measured ≈ 1,1 cores per fit process. `read_s1.py read` runs without the s950 dir (CI column «—»). FIX: read first, refit950 after; any later fit saves `s950` in `months/<mo>.npz`.
- pt2 / w2b are 2 of the 4 trainings per month and feed no verdict (scores not kept). Do not repeat them in any refit.
- The fit processes get ≈ 1 core each for 2 threads (fitm 21 729 CPU-s in 19 604 s; CPU pressure «some» avg300 45 %; 8 cores, tk968 units beside). Thread count is frozen by the equality claim — nothing to change before the merge.
- Rule lines of step 2 (xk731–742 + their nulls = 1 604 of 3 209 cells): `rule_score` is −1 beyond 3 ticks, the signal is 17–30 bps away → all candidates tie (read, not measured). FIX: `build_sig.py` drops a line whose tie share > 90 % and records «rule: degenerate at the signal».
- `after_fit.sh` `met()` needs 3 label rows per forward month; a label skipped by `model.py:202` would make it wait for the whole forward fit. 30 rows = 10 months × 3 so far (measured) — no action.

**Update (part 2 below):** T3 and T4 are withdrawn by measurement, T2's false+ half and T5 at step 1 too; the «Not done» list is closed in «Third pass — part 2».

### Not done (handoff)

1. `read_sig.py`, `affected.py`, `sigcond.py`, `eps_t0.py`, `gapexp.py`, `snapgap.py`, `unskip.py`, `read_p1.py` — unread.
2. Measurements planned, not run: w2 base rate and AUC by distance bin (sample of `walls/<sym>/<day>.npz`), one-feature baselines, share of «clean» weight after the gap (pool `tau` + `eps_t0.npz`).
3. The live critic's reviews 8–16 and the diff; TK-955; the speed axis beyond the lines above.

## Third pass — part 2 (09.12 ≈ 14:00–14:45 UTC)

Reviewed: the unread scripts @ 3b4f36dd2 (`read_sig.py`, `tools/p42/affected.py`, `sigcond.py`, `eps_t0.py`, `gapexp.py`, `snapgap.py`, `unskip.py`, `read_p1.py`), then the executor's amendment 11 PS-1294 code @ c5d4fc52c (T1–T7 applied, live critic review 18 PASS) — the line numbers below are @ c5d4fc52c. Measurements on srv: unit `tk956-fab3` / `tk956-fab4` (Nice 15, CPUQuota 100 %, 1 thread, ≈ 15 min in all), scripts and outputs in `/tmp/tk956fab/` (srv and thread host; not in the repo): `m1.py` (distance bins + one-feature baselines, 5 test months = 8,1 M pooled frames, the month's own walk-forward model), `m3.py` (clean weight after the gap, all test months), `m4.py` (step-2 structure from `sig/cands.csv`, no score), `p1x.py` (P-1 exact null percentiles), `sg2.py` (the `snapgap.py` replay split by the first gap). No step-1 read and no step-2 output existed at the time (fit not merged; `sigscores.csv` absent).

### 1. The three planned measurements — two of my own findings are withdrawn

**(a) w2 base rate and AUC by distance to the wall** (months 2025-10 / 2025-12 / 2026-03 / 2026-06 / 2026-11, range over the 5 months):

| distance, bps | weight share | share of positives | base rate | model AUC inside the bin |
|---|---|---|---|---|
| 0–1 | 5–8 % | 21–29 % | 3,4–14,9 % | 0,84–0,93 |
| 1–5 | 31–39 % | 54–60 % | 1,4–6,8 % | 0,90–0,94 |
| 5–15 | 19–25 % | 5–11 % | 0,37–1,69 % | 0,93–0,96 |
| 15–25 | 21–25 % | 1,6–2,5 % | 0,08–0,49 % | 0,93–0,96 |
| 25–30 | 12–14 % | 0,4–0,7 % | 0,04–0,24 % (531–7 985 positives a month) | 0,935–0,965 |

- **T3 is withdrawn.** At the signal distance the label is rare but present, the model ranks it at AUC 0,93–0,96 inside the bin, and 98–99 % of the scores at 17–30 bps are distinct (no flat zone). A step-2 fail is therefore NOT «by construction», and the wording I asked for («the 2-s eat score carries no information at 28 bps») is false on the walls population.
- **T2 is confirmed by measurement:** the score scale at 17–30 bps moves by month — p50 0,00005 (2025-10, 2025-12, 2026-03) … 0,00046 (2026-06), × 9; p90 0,0004 … 0,018, × 43. Part of it is the month itself (base rate at 25–30 bps × 6), so the realised flag share can leave q even with the model-scale θ of PS-1294 (finding U6).
- T2's false+ half («a month pattern passes as a score») was wrong: the null keeps the flag count per month, so a month pattern cannot pass. Only the false− / void half stands.

**(b) One-feature baselines, no training** (same 5 months): −`dist_N` 0,855–0,906 (best in 4 of 5), +`tow10_P` 0,851–0,894 (best in 2026-06), −`dist_bps` 0,81–0,82 (2 months; below the 10th-best feature in the other 3), rule 0,53–0,70, model 0,942–0,966. Model − best single feature = +0,061 … +0,079 in 5 of 5 months. At fixed distance (pair-weighted AUC inside the bins): model 0,90–0,94, −`dist_bps` 0,59–0,63, −`ZL_P` 0,33–0,35 (wrong sign: a larger `ZL_P` is eaten more often).
- T6's false+ worry is answered: the model beats the best trivial baseline and keeps AUC ≥ 0,90 at fixed distance. The rule sits 0,19–0,35 AUC below a single raw feature — «model > rule» says nothing (as filed).
- New defect U1 below: the amended reader picks the «best trivial» from the two weakest candidates.

**(c) «Clean» weight that sits after the gap** (w2 population, episode-level clean of the old reader):

| year | clean share of weight | of it: frame after gap + 30 min | share of clean positives there | frames inside the 30-min span |
|---|---|---|---|---|
| 2025 | 60,3 % | 0,8 % | 0,02 % | 0 |
| 2026 | 89,6 % | 0,1 % | 0,001 % | 0 |

- **T4 is withdrawn** (worst month 2026-03: 10,7 % of a clean share of 9,8 %, 0,2 % of its positives). The frame-level clean of PS-1294 is harmless and moves < 1 % of the weight; no verdict cell depends on it.
- **T5 at step 1: no object.** Hour weights 0,55–1,59; Kish effective coin-days of clean 2026: 212 → 219 after the weights. Note for the read: the pooled AUC rests on ≈ 135 (clean 2025; 160 all 2025) and ≈ 212 (clean 2026) effective coin-days of 760 / 796 / 1 533 — a few heavy coin-days carry the weight; the day-block CI is the right interval.
- T5 at step 2 stands (measured on the 764 of 1 095 candidates whose coin-day is extracted): weights 0–9,6 (one candidate at 18 h UTC carries × 9,6), Kish n 122 of 241 clean 2026 candidates. PS-1294 prints Kish n — enough.
- T1 measured: the coin-days still missing are not random — the extracted 2026 clean candidates end in June (Jan 40 / Feb 57 / Mar 5 / Apr 46 / May 73 / Jun 20, Jul–Nov 0): the missing third is the Jun–Nov 2026 block. The gate of PS-1294 covers it.

### 2. New findings (unread scripts + PS-1294 code), verdict-moving first

| # | finding | cell it can flip | where (@ c5d4fc52c) | FIX |
|---|---|---|---|---|
| U1 | The «best trivial baseline» in the step-1 verdict line is the better of −`dist_bps` and −`ZL_P` only. Measured: −`dist_bps` 0,81–0,82, −`ZL_P` below 0,5 inside every distance bin; the real best single feature is −`dist_N` 0,855–0,906 (+`tow10_P` 0,85–0,89). The line would print «model − trivial ≈ +0,13» where the measured gap is +0,06 … +0,08 | false+ in size (the verdict itself holds: 5 of 5 months) | `read_s1.py:253-255`, `:171` | add −`dist_N` and +`tow10_P` to the candidate set (or all 59 features, both signs, picked on the train months as `rule_k` is); print model − best single per year with the day-block CI next to model − tk950 |
| U2 | The gap-clean subset is not a data control. `snapgap.py` drops every snapshot, so its «81 % reproduced» mixes «gap» with «no snapshot at all». Split by the coin-day's first gap (`sg2.py`, same 13 coin-days; 5 carry 99,9 % of the episodes): BEFORE any gap the 2025-like replay reproduces 17 850 of 22 309 episodes (80 %; per coin-day 53 / 62 / 88 / 96 / 96 %), AFTER 56 404 of 68 956 (82 %; 37 / 71 / 55 / 91 / 87 %). A warm-only book differs before the first gap too; the gap adds on 4 of 5 coin-days | false+ («работает on full and clean → data fine»; «2025 = 2026 on clean») | PS-1284, `read_s1.py:240`, `read_sig.py:157-159`, `snapgap.py:32-48`, `gapexp.py:39` | wording now, no compute: clean = «no chain gap yet», not «book verified»; every 2025 frame and every 2026 coin-day without a snapshot is warm-only (≈ 20 % of episodes differ, 5 coin-days) → a 2025-vs-2026 difference stays «не ясно: данные» on the clean subset too, and full + clean passing does not clear the data question. The control that exists (not run): 2026 split by «snapshot seen on the coin-day before the frame / signal» (`rs_t` of `b_f = 1` rows; setstore is on srv → cheap for step 2; the pass-1 store is on the Storage Box) |
| U3 | Step-2 null strata without variation: of the 1 095 candidates, 10,5 % (2025) and 20,3 % (2026) sit in a (month, chain length) stratum that holds ONE chain — the null equals the action there in every draw; 37,7 % / 36,2 % sit in strata of ≤ 3 chains (measured on `sig/cands.csv`; the scored mask of review 13 splits the strata further). n5 had 1–7 % | false− (the excess is computed on 80–90 % of the action; a long flagged chain never counts) | `build_sig.py:107-110` | before GO2 (no output exists): strata with < 4 chains merge to (quarter, length), then (year, length); `counts.json` gets, per line × year, the share of FLAGGED candidates in one-chain strata; > 15 % → «null pulled to the action» in the verdict line |
| U4 | A full-set «работает» / «кандидат» becomes «не ясно: данные» whenever the clean verdict is anything else — also «мало сделок», a void null or «degenerate». Clean 2025 has 302 of the 440 extracted candidates (68,6 %), flags exist only in Oct–Dec → q 20 % ≈ 50 flags, about half of them traded keys ≈ 20–30 affected (estimate) vs the 20 minimum | false− (a size failure reported as a data failure) | `read_sig.py:157-159` | three outcomes: clean passes → stands; clean «мало сделок» / void → «full verdict; clean underpowered (n = …)»; clean Δ ≤ 0 or < null p50 with n ≥ 20 → «не ясно: данные» |
| U5 | The hard-coded T3 wording line prints a statement my measurement refutes («the label has little support … нет информации на ≈ 28 bps») | false− in the text of a fail | `read_sig.py:197-198` | replace: «a wf fail = the 2-s eat score (walls at 25–30 bps: base rate 0,04–0,24 %, AUC 0,94–0,96 inside the bin) does not sort our setups; forced episodes at L are not K ≥ 3 walls (P_norm ≥ 3 share printed); hold-or-break is not tested» |
| U6 | The flat-θ check is the unweighted mean of the monthly flag shares per year: a 5-candidate month weighs as a 100-candidate one, and opposite months cancel (0,6 and 0,0 pass q 30 %). With the measured × 9 / × 43 monthly drift of the score scale the monthly shares will swing even with the model-scale θ; the line then ends as «degenerate, no verdict» | false− (void by procedure) | `read_sig.py:99-100`, `build_sig.py:97` | void rule on the pooled share per year (Σ flagged / Σ scored), monthly n flagged printed; file before GO2 the fallback for a degenerate line: the same q by rank inside the month (same null, labelled «ranking only, θ not causal») in the cells freed by the dropped rule lines |
| U7 | «Model better than rule» is computed against rule lines whenever the tie share is ≤ 90 %; at 60–90 % ties the rule lines flag most candidates (Δ ≈ −K5N Σ, excess ≈ 0) and the model «wins» by construction | false+ on that sentence | `read_sig.py:164-165`, `build_sig.py:47, :85` | `better_than_rule` = «rule degenerate» also when the rule line's own verdict is «degenerate (flat θ)» or void |
| U8 | The 4 wf looks (low / high × q 20 / 30) have a per-line chance only; `read_p1.py:91` prints the family, `read_sig.py:199` does not | false+ (best of 4, both directions) | `read_sig.py:199` | print 1 − Π(1 − p) over the 4 wf lines (an upper bound: the q lines are nested) |
| U9 | `sigcond.py` compares the signal scores with step-1 frames at 25–30 bps, while the signals sit at 17–30 bps (p10 17, p50 28); the score p50 differs × 1,2–2,6 between the 15–25 and 25–30 bins | none (reading condition) | `sigcond.py:27` | band 17–30 bps, or both bins |

### 3. P-1 «un-skip» (`unskip.py`, `read_p1.py`, L-851 / L-852) — the false− attack failed, the verdict stands

- Code: candidates / chains / L as n5, causal θ, rescue patterns permuted among L-subchains of (month, length), levers validation, n check, identity — no defect found.
- Exact null percentile of the affected Δ (`p1x.py`, 400 draws): 2026 q 10 / 20 / 30 = 96,3 / 93,3 / 91,3 (n 19 / 65 / 129); 2025 = 43,8 / 46,0 / 86,5 (n 38 / 70 / 88).
- The 2025 fail is not only the October θ: without October (50 of the 71 q10 rescues of 2025; θ from 168 September scores of a 72-row model) the percentiles are 24,8 / 39,8 / 85,5 (n 13 / 38 / 55, Δ −53 / −88 / +33 $) — null-like at q 10 / 20. «Мало обучения» (337 / 596 train rows in November / December) stays as a caveat. «не работает» = true− for the tested lines; 2026 at pct 91–96 on one year is not a candidate.
- Size of what the test can see (wording): 2026 null SD 61 / 97 / 140 $ → the smallest Δ that passes p95 is +93 / +84 / +145 $ = 8–13 % of K5N's 2026 Σ. A smaller real effect is invisible here.
- T2 analogue, measured, no action: the realised rescue share of L is 22 % in 2025-10 at q 10 % (50 of 225) and 0–4 % in the other months; 2026 rescues 1,5 / 5,9 / 12,9 % of L (27 / 105 / 229 of 1 779) because θ is a quantile over all candidates. «θ over L only» is already in the not-tested list (review 14).

### 4. Checked and found correct

- `tools/p42/affected.py`: placement by the base trade's entry day, one row per setup enforced, identity against the raw csv sums, Δ > 0 in both years needed, incomplete null → no verdict. `chance()` is ≈ 0 for a skip on a profitable base because of the Δ > 0 rule — expected, not a significance claim.
- `eps_t0.py`: key packing has no overflow (day < 32 768, episode id < 2^23, asserted), duplicates asserted; every pooled frame finds its episode (15,9 M episodes).
- `gapexp.py`: exposure counts episodes, and treats the rest of the coin-day as exposed even when a later snapshot repairs the book → the 2026 share (3,8 %) is an upper bound. Frames inside the 30-min unverified span are absent from the pool (measured 0), so «+ 30 min» in the clean rule is right.
- `read_sig.py:69`: a candidate whose coin-day is absent from the meta counts as clean, and 12 of 543 clean candidates have their signal inside [gap, gap + 30 min) — these get «no frame» and are never flagged; immaterial behind the T1 gate.
- PS-1294 code: the completeness gate, the model-scale θ, the rule-tie drop, Kish n and the read-before-refit order are as review 18 describes.

### 5. Diff against the live critic's reviews 8–18 (`two-axis-speed-2026-12-09.md` @ 949ad0feb)

Missed:
1. Reviews 9 and 15–16 take the gap-clean subset as the data control; the replay never separated «gap» from «no snapshot» (U2).
2. Review 13 passed the null strata without the no-variation share (U3); review 13 condition 1 (scored mask) makes it larger.
3. Review 15 fix 3 introduced the «не ясно: данные» field without the «мало сделок» case (U4); no family chance for the 4 looks (U8); mean-of-months flat-θ (U6).
4. Review 18 passed the «best trivial» pick from −`dist_bps` / −`ZL_P` (U1) and the hard-coded T3 wording (U5) — both come from my third-pass text; the measurement corrects them.

To correct (mine and the live critic's):
1. Review 17: «T4 … needs an amendment» — no object (0,8 % / 0,1 % of the clean weight). T3 «agreed» and review 11's «the label is almost never positive at ≈ 28 bps … near-random by construction» — measured: rare, but ranked at AUC 0,94–0,96 with distinct scores.
2. Review 14 (2025 = cold start, so «не ясно, мало обучения») — 2025 without October is null-like at q 10 / 20 as well (§ 3): the 2025 fail is weaker evidence than a clean year, but not only a θ artefact.

Right (re-checked): review 10 (4-ms window), review 12 (un-skip code), review 14 verdict, review 13 condition 1, review 16 fixes, review 18 on T1 / T2 / T7 and the order.

### 6. Order of work (В-213)

- Before GO1 (step-1 read): U1 only (a few lines in `read_s1.py`). U2 is wording in the read.
- Before GO2 (`build_sig.py`): U3 and U6 change a filed rule (null strata; flat-θ rule and its fallback) → one amendment; U4, U5, U7, U8 are reader-only.
- No new run is asked for. The snapshot split of U2 is optional and cheap only for step 2 (setstore on srv).

### 7. 4-cell status after part 2

| line | cell | note |
|---|---|---|
| step 1 «model beats the rule» (not read yet) | true+ expected, by construction vs the rule | honest size: model − best single feature +0,06 … +0,08 (5 months), model − tk950 +0,004 … +0,009 |
| step 1, 2025 vs 2026 | «не ясно: данные» | warm-only book differs before any gap (U2) |
| step 2 (not run) | — | not void by construction (T3 withdrawn); false− risks: U3, U4, U6 |
| P-1 un-skip «не работает» | true− | 2025 without October null-like at q 10 / 20; 2026 pct 91–96, one year |
