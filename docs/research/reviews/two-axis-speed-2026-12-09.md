# Critic — two axes (4 cells × speed) on TK-968 / TK-955 / TK-956 and the coordinator's plan — 09.12.2026

Critic thread `thr_r8jykevxrf` (read-only on srv). Owner 09.12 (verbatim): «так. все критиком пройти» · «выяснить что можно ускорить если процесс долговатый на пальцах даже» · «критик по двум осям если ты помнишь че это такое». Axis 1 = claim × truth → the 4 cells of В-264 + the 7 complaints of В-263 / В-264. Axis 2 = wall-clock and CPU. The TK-968 prereg FIX items (critic `thr_54iehchbse`, amendment PS-1268) are not repeated here; only what is still missing after them.

Sources: branches `bb/tk-968-pressure-park-full-windows-v1-thr_hygf2255ba` @ ffa831bb2, `bb/tk-955-chft-full-windows-v1-thr_dwcn6m2qgx` @ b5d4693ab, `bb/tk-956-lgbm-all-walls-v1-thr_3i49ytxphb` @ d8c342c47; srv counters 09.12 00:49–00:53 UTC (`systemctl show -p CPUUsageNSec -p ActiveEnterTimestamp`, logs). Every time / hour figure below that is not a counter is marked «estimate».

## Summary (the 1–2 checks per line that matter most)

| line | most important missing 4-cell checks |
|---|---|
| A TK-968 | (1) false+: no best-of-N null for the action families except skip — rank-then-check on random-fire cells of the same counts; (2) false−: no boost direction (×1,5 on the low-risk quantile, lot 2 ×1,5 at the eat fire) and no small-minus label for the lot-2 cut |
| B TK-955 | (1) false+: full replay checked on 5 coin-hours of 2 coins only — add ≈ 20 random coin-hours by year; (2) year-dependent book completeness (exact 369 of 2 015; `snaps 0` even on 2026 hours) can fake a cross-year «не работает» in A |
| C TK-956 | (1) false−: the owner's «снять рычаги» is never tested as a replacement — missing cell K0z + model skip vs K5N; (2) false+: step 1 «both years» = 2025 Nov–Dec only (2 months) |
| D plan | «restore CPU priorities» must fire when `tk968-feat` ends (step 1, not 5); `tk966-fut` deletes the 2025 days that TK-956 `run_x.sh` (y03–y06) and TK-968 y07 warm-up still need |

Top 3 speedups (estimate): (1) TK-956 caps 50 % → 300 % / 200 % at the end of `tk968-feat` — ≈ 15–25 h; (2) run TK-956 step 3 now, decoupled from `tk956-ext2` — the step-3 verdict ≈ 19 h earlier, ≈ 0 CPU; (3) sample-first fit + drop the secondary lomo in TK-956 step 1 — ≈ 5–20 h.

## Axis 1 — 4 cells

### A. TK-968 (pressure park on the ±3 min windows, 2 015 setups)

Verdicts it can produce: Q1 «separates» / «nothing separates» (single features, 24 shapes, models); Q2 «park beats the simple rule» / «does not»; Q3 per action family (skip, cut lot 2, exit, entry whole stake, lot 2 at the fire) «работает» / «работает, в шуме» / «не ясно» / «не работает»; «cost cutter». Data: 2025 270 trades (31 stops · 92 small · 147 wins), 2026 337 (20 · 115 · 202).

False+ attacks not covered yet:

- **A1 best-of-N per family.** 5 families × 2 ranking directions, top of ≈ 12 cells each; a random null exists only for skip (FIX 6). Chance of a random cell passing one direction ≈ P(Sharpe > base) × P(> SR) × P(перехай ≤ base) ≈ 0,5 × 0,5 × 0,6 ≈ 0,15, both directions ≈ 0,02–0,05, ≥ 1 of 5 families ≈ 10–20 % (estimate). Missing: per family, the same rank-on-one-year → check-on-the-other on random-fire cells with the realised fire counts per year (200 draws; post-multiplication for size, `xx` / `x2c` rows for exits); report P(pass by chance) next to the verdict.
- **A2 few stops.** FIX 7 counts fired trades (< 5 → «мало сделок»), not fired stops. Skip q 5 % on 2026 ≈ 17 trades, ≈ 1 stop expected at random (20 of 337). Missing: fired stops n and fired small minuses n per test year next to every cell; < 5 stops → no stop-cut claim («мало стопов»).
- **A3 by construction in Q1d (stop-coming per frame).** Late frames carry a price already near the stop, and W+ (219 trades, ≈ 50 h ≈ 720 k frames) is dominated by long trades. FIX 4 gives the adverse-move rule only in money. Missing: the adverse-move score (mid − entry, bps) as a baseline AUC inside Q1d, and per-trade frame weights (1 / n_frames) for every per-frame AUC.
- **A4 2026-only / regime.** TK-955 starts 28.06.2025 → «2025» = Jul–Dec only = the TK-960 flat (stop rate 11,9 % vs 8,0 %). A pattern that holds in 2026 and fails in 2025 is the expected TK-964 regime split, and «both years» = flat + 2026. Missing: «2025 = H2 only» in every table; a same-calendar line Jul–Nov 2025 vs Jul–Nov 2026.
- **A5 dropped frames are not random.** Unverified spans (4,4 % of window time), 45 setups without normals, 165 partial windows: if chain breaks come with crashes, stop frames are dropped more. Missing: stop / small / win counts of the dropped setups and of setups with ≥ 1 bad frame inside W.

False− attacks not covered yet:

- **A6 opposite direction.** Every money cell is a debuff (skip / cut / exit) or an entry move. Missing: ×1,5 on the bottom q of P(stop) at the signal and lot 2 ×1,5 at the eat fire — post-multiplication, 0 engine time. TK-963 already lists «opposite directions of e2 / w2 / lot-2 size» as untested.
- **A7 the second cost line.** The cut-lot-2 cells fire on stop-coming only; lot 2 carries 76–83 % of the small-minus $ (TK-948). Missing: a small-minus-coming label (small vs win, frames after the entry) for `x2c`; without it «cut lot 2 не работает» is a false− on small minuses.
- **A8 power.** «Separates» = |AUC − 0,5| ≥ 0,10 in both years. With 20 stops vs 317 in 2026 the AUC SE ≈ 0,07 (Hanley–McNeil at AUC 0,60) → a true AUC 0,60 is called «separates» in both years ≈ 25–30 % of the time (estimate). Missing: the minimum detectable AUC per contrast and year next to every «nothing separates»; below power → «не ясно» (as TK-957 did), never «не работает».
- **A9 the low-eat side.** `x2` moves lot 2 to the eat fire; the mirror — cancel the lot-2 limit when the eat score stays low through the approach (wall holds → bounce → stop) — is not a cell. One cell family (3 sets × q 2 / 5 %).

### B. TK-955 (continuous CHFT windows — data, claim «correct»)

Claims: «replay checked 0 mismatches», «old pieces equal except 22». Only the true+ / false+ cells apply (no «не работает» claim).

- **B1 sample of the full replay.** 0 mismatches = 5 coin-hours of 2 coins (STBL, EVAA, `sample5`); the 2 318-window check compares with old code that had its own bugs (9 old crossed books). Missing: full replay vs tk930/l2 on ≈ 20 random coin-hours, 10 per year, partial windows included (≈ 20 CPU-min, estimate).
- **B2 completeness by year.** `exact` = 369 of 2 015 setups; the `start_test955` log shows `snaps 0` on 2026 hours (ARIA 07.04.2026, BSB 18.05.2026), while TK-956's card says 2026 CHFT hours start with a snapshot. If book completeness differs by year, every depth / wall feature shifts by year and A's cross-year models fail for a data reason (false− in A). Missing: per year the share of exact setups and the median count of levels within ±1,5 % at the signal; settle the snapshot question once for both stores.
- **B3 the 6 open mismatches** (`start_test955`, 09.12 00:49 UTC): HEMI ×2, MORPHO, BSB = the chain-break rule (new clears the book at a break, old TK-930 kept the levels: missing 8 / 24 / 14 / 5 with break = clear, 0 with keep; the new window matches its own rule) → explained, new is the intended rule. ARIA (245 extra levels, same with both starts, no break) open; HOME not run yet. 2 of 2 015 setups → a Weak-points line + a sensitivity line in A without them; not a merge blocker.

### C. TK-956 (eat model on all big walls; outcome model on K0z)

Verdicts it can produce: step 1 «работает» / «не работает (the model does not beat touch + hits)»; step 2 «работает» / «не работает» per use (xe / x2) × scorer; step 3 «работает» / «не работает» per q × use × label (best of 8).

- **C1 false+ step 1 = 2026-only.** Test months 2025-11 … 2026-12 → 2025 = Nov–Dec (2 months) vs 13 months 2026; «ΔAUC > 0 in both years» is a 2-month check on 2025. Missing: months per year in the verdict line; 2025 < 4 months → «2025: мало месяцев», the verdict is 2026-only.
- **C2 false− step 2, transfer.** The step-1 model learns on K = 3 wall episodes; at our L it scores a forced episode (never ended, L not necessarily a wall). Missing: share of setups with a K ≥ 3 wall at L at the signal; and the step-1 model scored on TK-968's eat frames at L (labels w2 on the TK-950 rule exist there) → AUC at our L vs TK-968 T / N / A and SR — a direct transfer check that does not wait for the setstore.
- **C3 Σ framing in the filed rule.** Step 2 «работает» = Σ beats base in both years + перехай + stops line; step 3 the same + null. Owner 08.12: Σ / dd are not the key. Missing (beside, the rule is filed): Sharpe, small minuses n · $, and the TK-968 «cost cutter» clause (stops $ and small $ both cut in both years with Σ ≥ base − 5 %).
- **C4 one engine.** `run_x.sh` = `/data/tk954/bin/alpha` md5 8a9ce172, gate c5n vs tk951 or tk904 (y03–y06); TK-968 = `alpha-m` ccb1b6a0, gate tk951 only. C step 2 and A Q3 both test `xe` / `x2` at an eat fire; on two binaries the two answers cannot be compared. Use `alpha-m` for both or state it in both verdicts.
- **C5 false− step 3 = the owner's question not asked.** Owner: «да можно учиться на всем плюс снять рычаги которые режут сделки». The prereg trains on K0z (levers off) but applies the skip only on K5N (levers on). If the model and the levers cut the same trades, «не работает on K5N» = redundant, not useless. Missing cell: K0z + model skip (q 10 / 20 %) vs K5N — does the model replace the levers? One `xk` batch on the 22 c0z windows (≈ 4 min engine).
- **C6 false− step 3, direction and labels.** Only skip / ×0,5. Missing: ×1,5 on the bottom q of P(stop) (post-multiplication) and a small-only label (small vs win) beside P(stop) and P(stop + small).
- **C7 few stops.** Skip top 10 % of K5N 2025 ≈ 25–30 trades ≈ 3 stops at random; the null p95 decides on 2–5 stops. Missing: fired stops n per year; < 5 → «мало стопов».

### 7-complaints checklist (В-263 / В-264) per line

| complaint | A TK-968 | C TK-956 |
|---|---|---|
| 1 search «what works» first | covered (best working first) | covered |
| 2 Σ $ / story framing | covered (Sharpe + перехай) | gap C3 |
| 3 stops and small minuses merged | gap A7 (label «loss» = stop + small; lot-2 cut on stops only) | gap C6 |
| 4 key metrics by month | covered in tables; months not in the rule | gap C3 |
| 5 fit to 2026 | gap A4 (2025 = H2 flat) | gap C1 |
| 6 owner idea half-counted / no critic | covered (W ±3 min, whole park, critic planned) | gap C5 («снять рычаги» not tested as a replacement) |
| 7 too much text | enforce in the result brief (≤ 4 lines + compact table) | same |

B is data: only complaint 5 applies through B2.

### D. The coordinator's plan vs the owner's focus

Plan: A → B merge → C → refill the 2 h 19 min collector gap from CHFT → restore srv CPU priorities → rule cleanup. Owner 09.12: «давай идею пампа полностью сворачивать и возвращаться кпробоям где я просил за 3 минуты до сетапа сам сетап и после 3 минуты».

- A first — matches the owner exactly (W = signal ± 3 min, W+ beside).
- B merge does not block A (A reads `/data/tk955/win` on srv already): run the verifier in parallel, do not serialise.
- C is breakouts but not the ±3 min design; its step 2 asks A's Q2 / Q3 entry-timing question a second time (other data store, other features, other binary — C4). Order inside C: step 3 now (cheap, owner ask «снять рычаги»), step 1 fits after `tk968-feat`, step 2 after A's Q2 verdict — if the park does not beat SR at L, step 2's value is the C2 transfer check only.
- «Restore srv CPU priorities» is a trigger at the end of `tk968-feat` (≈ 03:35 UTC), not step 5 — it is speedup 1.
- The collector-gap refill costs minutes of CPU at Nice 19; nothing is gained by queueing it after C (1–2 days). Run it now.
- Missing in the plan: the `tk966-fut` hazard (S4 below) and the result-critic slots for A and C.

## Axis 2 — speed

### Budget now (srv: 8 cores, 62 GB, CPU pressure «some» avg300 72 %)

| unit / step | measured (counters 09.12 00:49–00:53 UTC) | wall left (estimate) |
|---|---|---|
| `tk968-feat` (A) | 3 615 CPU-s in 14 min (5 cores cap, workers at ≈ 74 % each); 194 / 2 015 setups at 00:53; ≈ 22 CPU-s per setup (smoke said 13,5) → ≈ 12 CPU-h total | ≈ 3,0 h → ends ≈ 03:35 UTC (07:35 GMT+4); the card's «≈ 1 h» is ×3 low |
| A after feat | q1 / q2 (LightGBM, 6 threads; q2 untested), cells.py + run.sh + money.py not written; engine batch ≈ 17 windows × 5–16 s | ≈ 1–2 h compute + ≈ 3–4 h executor (fresh context after the 04:40 handoff) + 1 result critic round ≈ 3–4 h → verdict ≈ 09.12 evening GMT+4 |
| `tk955-start-test` + side `fix2.py` | 1 276 CPU-s in 28 min (0,76 core) + ≈ 1 core | diagnosis of 2 setups |
| `tk956-ext2` (C step 2 data) | 18 982 CPU-s = 5,3 CPU-h for 160–165 / 558 coin-days; cap 50 %; executor: 177 s per coin-day | ≈ 19 h → ≈ 20:10 UTC 09.12 |
| `tk956-pipe` (C step 1) | 4 492 CPU-s; old pool spent 4,7 h on 2 % (fixed 00:49); pool ≈ 02:10 UTC; fit + lomo on ≈ 30 M rows at 50 % not measured | fit + lomo: tens of hours at 50 % (estimate, unmeasured) |
| `tk956-long` (C step 3 data) | 0 / 22 windows, waits for ext2; TK-957 c0z 6–16 s per window | ≈ 4–8 min of engine, ≈ 19 h of waiting |
| `p42-fwdbot` / `collect-binance` | 0,51 core avg over 37,8 h (quota 200 %, weight 1000) / 0,39 core (weight 1000) | keep priority (weights already 1000) |
| critic rounds | TK-968 prereg 1 round (7 FIX); TK-965 reached amendment 14 | ≈ 3–4 h per round per line (estimate) |
| executor context clears | TK-968 1 (09.12 04:40), TK-955 1, TK-956 1 (v1 → v2) | ≈ 0,5–1 h re-read each |

No offload: Sofia = builds / checks only, Deck = thread host (no runs, no downloads); srv is the only compute.

### Speedups ranked by hours saved (all «estimate»)

1. **S1 — TK-956 caps at the end of `tk968-feat` (≈ 15–25 h).** ext2 50 % → 300 %: 19 h → ≈ 3–4 h (≈ 115 CPU-s per coin-day, CPU-bound: 46 s per job at 250 % earlier); pipe 50 % → 200 %: fit + lomo ×4. Keep 2 cores for A's q1 / q2 and the bot / collector (weights 1000 already).
2. **S2 — TK-956 step 3 now, decoupled from ext2 (step-3 verdict ≈ 19 h earlier, ≈ 0 CPU).** Step 3 needs only `tk956-long` (≈ 4–8 min engine, the engine lock is idle) → `outcome_rows` → `outcome.py` (small LightGBM). The chain waits for ext2 only by its order in `pipeline.sh`. After the critic's code gate (v2 card item 4), not before. Add the C5 cell in the same batch.
3. **S3 — TK-956 step 1 sample-first fit (≈ 5–20 h).** Measure one fit month first; train on 1 / 4 of the pooled negatives (weight × 4; min_data_in_leaf 2 000 on ≈ 30 M rows saturates far earlier) and drop lomo (secondary, «not time-causal») → −60–80 % of fit + lomo. An amendment before any model read (allowed: no result read yet).
4. **S4 — keep the 2025 days until the batches that need them have run (avoids ≈ 3–6 h void batch + re-plan; protects 4–5 months of data).** `tk966-fut` deletes days < 28.06.2025 as soon as tk956-long / ext / ext2 end (≈ 20:10 UTC); TK-956 `run_x.sh` runs y03–y06 (gate `/data/tk904/run/hist`), and y07's warm-up starts 11.06.2025 (`P42_WT0`) — TK-968's y07 too (its card: «re-run the gate first»). Make `del-fut.sh` also wait for the TK-956 `run_x` / TK-968 engine batches, or run those first.
5. **S5 — result briefs carry the missing checks above (≈ 6–8 h).** One result critic round instead of two on A and C: ≈ 3–4 h each.
6. **S6 — merge TK-955 with ARIA / HOME open (≈ 2–3 h executor + ≈ 0,3 h on feat).** 4 of 6 are explained (B3); stopping the diagnosis frees ≈ 0,8–1,7 cores while `tk968-feat` runs (feat at 4,45 of its 5-core cap).
7. **S7 — numba the park only if A's features are recomputed (≈ 2,5 h per re-run).** 12 CPU-h → ≈ 1 CPU-h (TK-956 walls got × 30–40). Do not touch the running pass.
8. **S8 — collector gap now (0 h on the critical path; frees a queue slot).** Minutes of CPU at Nice 19.

Wall to verdicts at current caps vs after S1–S5 (estimate): A ≈ 12–16 h → ≈ 9–11 h; C step 3 ≈ 30 h+ → ≈ 6–8 h; C steps 1–2 ≈ 2–3 days → ≈ 1 day.

## Review 2 — TK-956 amendment PS-1269 (branch @ 41ae6a716), 09.12.2026 ≈ 01:30 UTC

**Verdict: FIX (4 items, all in step 3 / `outcome.py`; none touches step 1).** The step-1 fit may run on the amended `model.py` now; `fit.json` is not read before PASS. `tk956-s3` starts only after the 4 items are in.

Checks asked by the coordinator:

| check | finding |
|---|---|
| windows ≥ 28.06.2025 (В-266), nothing reads older data | OK. `run_long.sh` / `run_x.sh` / `run_x0.sh`: y08 … y12 + 2026 (y08 warm-up `P42_WT0` 12.07.2025); `outcome_rows.py` WINS t0 ≥ 2025-06-28; `outcome.py` T0 2025-09; `analyze_x.py` reads only existing dirs; pool sample from 2025-08-01; ext2 setups from 2025-08. `age_d` reads `contracts.csv` / `tk898/list/files.tsv` (listings, not dated files). `tk966-fut` still waits for ext2 — after it, no TK-956 step reads a deleted day. Outside TK-956: TK-968's engine windows still include y07 (warm-up from 11.06.2025) — drop y07 or run before `tk966-fut`. |
| C5 defined with stops n·$ / small n·$ by year and month | Lines yes (`metrics()`: stops n·$, small n·$, wins n·$, перехай, WR, Sharpe, runs, R:R per year and month; `analyze_x.py` the same for x0). **No verdict rule** for C5, and the comparison is not like-for-like → FIX 1, FIX 2. |
| 2025 = Sep–Dec enough? | Step 1: yes for AUC (906 test coin-days in 2025; 3 of 4 months for the 75 % rule), mark «2025 = Sep–Dec, flat». Step 3: Sep is trained on the Aug c0z rows only (≈ 90 short + long), and K5N Sep–Dec has ≈ 23 stops → a q 10 % skip holds ≈ 2–3 stops at random → 2025 cannot resolve a stop cut → FIX 3. |
| dropping family selection and lomo | No best-of-N hole: both drops remove looks (selection was train-only; lomo was secondary). The only new looks are C5's 8 (step 3 best-of-16); q 10 ⊂ q 20 and skip / half share flags, so the effective N is ≈ 4. |
| vectorised pool labeller, 3 coin-days | Enough. The change is a pure id → value join (sorted ids + `searchsorted`, exact equality check, same int64 casts); 9 output arrays byte-identical on 32 / 1 045 / 5 140 episodes. No ordering or tie logic changed. |
| 29 of 3 000 jobs missing | No bias: strata 7 / 9 / 8 / 5 vs ≈ 7,3 each expected (776 / 755 / 721 / 748 in 3 000); 27 coins; 22 of 29 are consecutive job ids (2336–2357) = a time outage in a random job order. Months: 2026-01 8 of 170 (4,7 %), others ≤ 2. State it, no action. |
| fit before the verdict | Allowed: none of the FIX items changes `model.py`; outputs unread until PASS. |

FIX items (to the executor `thr_yvrexf6fh3`):

1. **C5 verdict rule, written before any read.** «K0z + model skip replaces the levers» per year if vs K5N: Sharpe ≥, перехай ≤, stops n per 100 trades ≤ and small minuses n per 100 trades ≤, AND the line ≥ p95 of the same-count random skip on K0z; both years → «работает», one → «не ясно»; the levers themselves (K5N vs a random K0z skip of the same count per month) reported beside as the reference.
2. **Like-for-like count.** The levers cut ≈ 71 % of K0z in 2025 (K5N 242 vs c0z 823 trades, y08–y12) and ≈ 77 % in 2026 (325 vs 1 390); q 10 / 20 % leaves K0z with ≈ 3× K5N's trades, so stops n / Σ / Sharpe vs K5N compare different exposure. Add q_lev = 1 − n(K5N) / n(K0z) of the training months (counts only, causal) for both labels; read C5 at q_lev; q 10 / 20 % stay beside.
3. **Few stops / null on the cost lines.** In `uses()` add null percentiles for stops n and small minuses n (same draws, 0 cost) next to Σ; report fired stops n and fired small n per year for every line; fired stops < 5 in a year → «мало стопов», no stop-cut claim for that year (expected for 2025); a 2025 line Oct–Dec beside (Sep trained on 1 month).
4. **Opposite direction and the second cost line, beside (no decision).** ×1,5 on the bottom q (10 / 20 %) of P(stop) for c5n and k0z (post-multiplication, offline, no engine); label «small» (small vs win) next to stop / minus. Required by В-264 before any «не работает».

Still open from review 1 (step 2, not this gate): C2 transfer check on TK-968's eat frames; C4 one binary across A and C (x0 / x3 use md5 8a9ce172, gated byte-equal to TK-957 / TK-951 — comparable within C).

## Review 3 — TK-956 amendment PS-1270 (branch @ 87ed1efd5), 09.12.2026

**Verdict: PASS** (FIX 1–4 of review 2 applied as written). `tk956-s3` may start; `fit.json` / `report.json` may be read by the PS-1240 / PS-1242 / PS-1269 / PS-1270 rules.

- FIX 1: `c5_verdict()`: `k0z-skip-{stop,minus}-qlev` vs K5N per year. It requires Sharpe ≥, перехай ≤, stops / 100 ≤, small / 100 ≤ and Σ ≥ p95 of a same-count random K0z skip. Both years → «работает», one → «не ясно»; `levers_vs_random` is beside. ✔
- FIX 2: q_lev = 1 − n K5N / n K0z short, from the entries before the month (counts only, causal); xk cells 613 / 623 (engine `xk` is a u16, any id). ✔
- FIX 3: `null_cmp()` on Σ, stops n / $, small n / $; `fired` gives n / stops / small / wins per year with `few_stops` < 5; the year key `2025oct` exists. ✔
- FIX 4: `boost-stop-q10/20` (×1,5 on the bottom q, θ_low from the last train month) and label «small» (small vs win, non-stop rows) — beside, no xk rows. ✔

Conditions for the reading (no code change needed):

1. θ at q_lev is a quantile of the last train month's c0z scores on **both sides**, applied to the short K0z rows. The realised skip share can therefore differ from q_lev. State the realised share per year next to q_lev (`fired.n` / k0z n). If it is off by more than 10 percentage points, C5 is «не ясно» (not like-for-like).
2. The 2026 universes differ: K0z m01–m06 = the TK-947 rebuilt trees, while K5N (`tk903/gate/hist`) = the old universe (≈ +4–5 trades 2026 per TK-947). Put one line about this in the C5 verdict.

## Review 4 — TK-956 step 3 result (`docs/findings/tk956-step3-outcome-2026-12-09.md` @ fd345eeb2), 09.12.2026

**Verdict: FIX (4 items; no new engine run is needed for items 2–4; item 1 needs an x0 rerun or a stated bound).** The filed verdicts mostly stand, but two of them are framed wrongly and one is not a verdict.

### 4 cells per claim

| claim in the note | cell | why |
|---|---|---|
| K5N + skip top P(stop) q 10 / 20 % — «не работает» | **true−** | 2026: the fired trades are wins (34 fired = 1 stop · 9 small · 24 wins; Sharpe 3,65 → 3,41 / 3,35, перехай 39 → 55 / 68 d). The 2025 gain (+183 → +239 / +241 $, Sharpe 1,28 → 1,67 / 1,70) is inside the null: pct 74–79, only 2 / 3 fired stops. |
| K5N + skip P(minus) — «не работает (nothing fires)» | **not a verdict → «не ясно, мало сделок»** | 1–11 fired trades per year. This is by construction: θ = the top q of the K0z scores, and K5N trades are already filtered by the levers, so they sit below it. The promising label was never tested on K5N (item 2). |
| C5 K0z + skip P(minus) at q_lev — «не работает», «≈ 1/3 of the levers' edge» | **true− by the rule; the «1/3» is false framing** | Engine x0 2026 keeps 733 trades, but the offline line keeps 359 (1 106 − 747 fired). So ≈ 374 trades are freed-slot setups the model never scored — xk rows exist only for the base K0z trades. The engine line is biased against the model by construction. Offline, the model closes **≈ 95 %** of the K0z → K5N Σ gap in 2026 (+205 → +1 018 vs +1 058 $; Sharpe 3,43 vs 3,65; перехай 70 vs 39 d; stops 20 · −752 vs 18 · −701; small 130 · −351 vs 108 · −295; R:R 1,38 vs 1,31). In 2025 it closes ≈ 74 % (−1 031 → −129 vs +183 $; Sharpe −1,02 vs 1,28). The rule still fails: all 2025 criteria fail, and 2026 fails narrowly on Sharpe, перехай, stops / 100 5,57 vs 5,54 and small / 100 36,2 vs 33,2. |
| C5 K0z + skip P(stop) at q_lev | 2025 «не ясно» (+12,6 pp off target), 2026 **true−** (null pct 35) | — |
| «the P(minus) model beats a same-count random K0z skip in 2026 (pct 100)» | **false+ risk: one year only** | Labels flip by year. P(minus) on K0z: pct 99 / 100 / 100 in 2026, but 79 / 63 / 91 in 2025. P(stop) on K0z: pct 96 / 98 in 2025 (q 10 / 20), but 28 / 47 in 2026. Neither label carries information in both years (the TK-960 / TK-964 regime split). About 30 null rows were read; the pct-100 rows are the best of them. |
| ×1,5 on the bottom q of P(stop) (beside) — «adds Σ by construction» | **open: no null** | K5N: +31 / +49 $ in 2025 and +98 / +124 $ in 2026, vs the same exposure spread uniformly: +9 / +18 and +53 / +106 $. Sharpe 2025 1,28 → 1,48 / 1,54; 2026 3,65 → 3,54 / 3,50; перехай 2026 39 → 44 d. The opposite direction (В-264) is neither dismissed nor confirmed without a same-count random ×1,5 null. |

### FIX items (to the executor `thr_yvrexf6fh3`)

1. **Freed-slot refill in x0.** Either re-run x0 with xk rows for every K0z signal the monthly model flags (score all K0z setups at the signal, not only the traded rows), or read C5 on the offline line and state the engine line as the unscored-refill bound. Replace «≈ 1/3 of the levers' edge» with the offline numbers above (2026 ≈ 95 %, 2025 ≈ 74 % of the Σ gap, plus the key metrics). The verdict stays «не работает» by the filed rule.
2. **K5N + P(minus) / P(small) with a K5N-calibrated θ.** θ = the top q of the K5N training-month scores (causal), q 10 / 20 %. Skip and ×0,5, offline, with the same-count null. Mark it post-hoc, beside, «найдено на этих данных» if it passes. Relabel the filed cell «не ясно (мало сделок, θ from K0z)».
3. **One-year qualifier.** Every «beats random» line gets its year and the other year's pct (P(minus) 2026 only, P(stop) 2025 only), plus the count of null rows read (≈ 30).
4. **Boost null.** A same-count random ×1,5 per month (1 000 draws, offline) for boost-stop-q10 / q20 on K5N and K0z. Report the boost lines in key metrics (Sharpe, перехай, stops n · $, small n · $), not «by construction».

## Review 5 — TK-956 amendment 4 rerun (PS-1272 / PS-1273, branch @ 924ac4e3c), 09.12.2026

**Verdict: PASS** — FIX 1–4 of review 4 are applied, and the verdicts are classified correctly. The executor may finalise (chron verdict, card done).

- FIX 1 ✔: x0all scores every K0z candidate (the signal-mode run with reentry=2, 4 742 candidates); 0 of 931 / 791 traded keys lie outside the candidate set. The refills were re-signals on levels a skip left unused, not freed slots; the wording is corrected. C5 P(minus) at q_lev: the trade count kept is 36 % vs a target of 31 % (2026) and 44 % vs 39 % (2025) — within 10 pp. The gap closed is 90 % / 65 % (engine), 95 % / 74 % (offline). It fails the rule in both years → **true−** (2025 fails every criterion; 2026 fails Sharpe 3,12 vs 3,65, перехай 66 vs 39 d, stops / 100 6,2 vs 5,5, small / 100 36,0 vs 33,2).
- FIX 2 ✔: K5N + P(minus) with θ from K0z is relabelled «не ясно, мало сделок». The K5N-calibrated θ lines (≈ 12 looks) have no pct ≥ 95. The best line, skip P(small) q10 in 2026, has Sharpe 3,87 vs 3,65 and перехай 35 vs 39 d at equal Σ (pct 78), but 2025 is worse (+138 vs +183 $, Sharpe 1,02 vs 1,28) → one year only, **true−**.
- FIX 3 ✔: one-year qualifiers are stated (P(minus) works in 2026 only, P(stop) in 2025 only; ≈ 90 null cells were read).
- FIX 4 ✔: boost vs a same-count random ×1,5 is pct 44–83 on K5N, with Sharpe 2026 pct 25–28 → **true−** for the opposite direction. K0z q10 2026 alone is pct 98 (one year, beside).
- Deviation (the filed nulls iterated a hash-ordered set; now sorted, pcts move ≤ 4 pp): accepted. No decision cell is within 4 pp of 95, so no verdict flips.

Still untested (fine as «не проверено» lines in the card): the model + a subset of the levers, the long side on K5N, book / tape features at the level (the TK-968 park).

Critic thread state (handoff): reviews 1–5 done in this file; no open critic items on TK-956 step 3. TK-956 step 1 (eat model) and step 2 not yet reviewed — next critic pass when the executor reports them.

## Review 6 — TK-956 amendment 5 PS-1274 (В-267 for step 2 and the C5 re-read; branch @ 2a3841b3f), 09.12.2026

**Verdict: FIX (4 items, protocol text only; no run is affected yet).** Point by point against В-267 (master 697272f0a):

| В-267 point | PS-1274 | status |
|---|---|---|
| affected = engine diff incl. knock-on / refills | §1 explicit; §2 «exactly as in §1» | ✔ (add the identity check, item 4) |
| null: same action, same count, 400 draws, month-stratified, through the engine | §1 and §2: 400 engine draws per month | ✔ main lines; **levers null «through the engine if affected.py requires it»** ✗ (item 3) |
| delay from the action's own delay distribution; eligible setups only | §1: delay from the action's fire-delay distribution (same year); eligible = frames + delay ≤ last eligible moment | **partial** — the null mixes two different actions (item 1) |
| per year and month: affected Δ, stops / small / wins n · $ separately, p50 / p95, day-block CI | §1 | ✔ |
| selection on one year, checked on the other | «none» (θ, scorers fixed by step 1) | ✔ step 2; C5 is a re-read of known lines (item 4) |
| «работает» / «кандидат» / «мало сделок» < 20 / «не работает»; months ≥ 3; drop best month / coin; guards перехай ≤ ×1,25, stops in a row ≤ +1 | §1 «exactly as В-267», listed | ✔ step 2; **C5 guards are vs c0z, not K5N** (item 2) |
| equal risk + family P(pass by chance) beside | §1 | ✔ |

### FIX items (to the executor `thr_yvrexf6fh3`)

1. **Step-2 null strata (false+ by construction).** xe / x2 at a fire on a setup the base trades = an earlier entry; on a base no-fill = an added trade. Most eligible setups are no-fills, so a month-only random draw is mostly «add a random trade», while the model may fire mostly on traded setups (or the reverse). The null then sits on a different action, and the model passes p95 by mix alone. Fix: stratify by month × base state (traded / no-fill), with the model's fire count per cell; draw the delay from the action's fire-delay distribution of the same year × base state; then draw the setup uniformly among that cell's setups with frames and last eligible moment ≥ signal + delay. Report the model's traded / no-fill split per year.
2. **C5 «заменяет рычаги» guards vs K5N.** The В-267 guards are vs the action's base (c0z). That lets a line with перехай 66 d vs K5N 39 d pass «replaces the levers». The affected Δ ≥ levers Δ already equals Σ ≥ K5N Σ (affected Δ = full-line Δ). Add for «заменяет рычаги»: full-line перехай ≤ K5N × 1,25 and max stops in a row ≤ K5N + 1, in both years.
3. **Levers beside line: the null goes through the engine, unconditionally.** A skip changes slots (В-267); drop «if affected.py requires it». Otherwise the levers' p95 and the model's p95 are not comparable.
4. **Wording and checks.** (a) Mark the C5 re-read post-hoc: the lines are already read (reviews 4–5, L-848; P(minus) pct 100 in 2026), and both labels are reported with no label choice. (b) Report per year Σ affected Δ = full-line Δ $ (it must be exact) and the count of affected keys outside the setup / candidate set (expected 0).

### Speed (advisory, no FIX)

The nulls are ≈ 2 actions × 400 × 15 windows ≈ 12 000 engine cells for step 2, and the same for C5. At the measured 6–16 s per c0z window cell, that is ≈ 20–55 core-hours per part. Before launch, time one window with all 400 null cells in one batch (one data load per window, if `run_x.sh` / affected.py supports multi-cell batches), and put the measured ETA in the card. Run the C5 nulls now (x0all exists), and the step-2 nulls only after the fires exist.

Critic thread state (handoff): review 6 = FIX on PS-1274; the next pass is the executor's amendment 6 (or the corrected PS-1274 text), then TK-956 steps 1 and 2.

## Review 7 — TK-956 amendment 6 PS-1276 + `tools/p42/tk956/null_c5.py` (branch @ b1d71efb8), 09.12.2026

**Verdict: PASS for the decision lines; 1 FIX on the levers beside null, to apply before the n5 launch (no re-review needed).**

- Item 1 ✔: the step-2 null is stratified by month × base state (traded / no-fill), with the delay drawn per year × state and the setup uniformly among eligible ones, without replacement; shortfall logged; split reported.
- Item 2 ✔: «заменяет рычаги» guards vs K5N (перехай ≤ ×1,25, stops in a row ≤ +1, both years); the В-267 guards vs c0z stay for the action.
- Item 3 ✔ in text: nlev_000 … 399 go through the engine in the n5 batch. Item 4 ✔: post-hoc marked, both labels, identity Σ affected Δ = full-line Δ and keys outside the set, with a read stop on a mismatch.
- Code: the n623 / n613 counts = the model's flagged candidates per month (the same unit as the action, candidate keys `sig_abs` = xk0all `sig_ms`, as in x0all); months ≥ 2025-09; rng 1274, sorted months; the skip at the signal as xk0all. ✔

**FIX (levers beside null, intensity).** `nlev` count = c0z traded keys absent from c5n (Σ 1 461), but the draw is from all K0z candidates (≈ 4 700, about half never traded by c0z). The levers skip *candidates*. A random skip of 1 461 candidates removes only ≈ half as many c0z trades as the levers do. The null is then about half as intense, so the levers look better than random by construction (false+ on the beside line, and «levers vs random» feeds the model-vs-levers reading). Fix: count per month = the lever-skipped candidates = cand(c0z, signal mode) minus cand(c5n, the same signal-mode run `p=1000 busy=0 c=0 mm=0 ww=0`, minutes of engine). If that run is not done, state the nlev line as a lower-intensity bound and give its realised removed-trade count next to 1 461. Put the per-month counts in `counts.json` and the card.

Speed: the n5 batch is 1 201 cells × 15 windows; one window is timed first (PS-1276 §5). ✔

Critic thread state (handoff): review 7 = PASS (PS-1276) with the nlev count fix before the n5 launch; next = the C5 re-read result, then TK-956 steps 1 and 2.

## Open items carried from the Fable re-review (`docs/research/reviews/tk956-fable-rereview-2026-12-09.md`, branch bb/tk-956-fable-v1-thr_7h4v5denu7), 09.12.2026

Check these in the executor's next amendment / result before any PASS:

1. **The n5 C5 null is void as built.** Model flags cover whole level chains, while uniform draws break the chains and refill from unflagged re-touches. Before any read: n trades of the action line vs the null p5 / p50 / p95 per year. Rebuild the null as a permutation of the model's per-chain flag patterns among chains of equal length within a month (chain = window + sym + level).
2. **Levers set L** = the direct rejections + every later candidate of a chain after its first fa-rejected candidate. Validation: c0z + xk(L) reproduces the K5N traded keys. The nlev null = a chain-pattern permutation of L.
3. **null_c5.py:** one month definition (signal month vs entry-day month).
4. **L-848 wording:** «не заменяет рычаги» true−; the 2026 P(minus) skip itself = a candidate (stops 94 → 20, offline pct 100). The levers are in-sample, the model is walk-forward; 2025 is a cold start.
5. **Not-tested list:** ×1,5 on low P(minus); the opposite direction inside K5N; a model trained on K5N-like rows.
6. **Step-1 read:** the tk950-only reference first; beating the rule is by construction (no partial-eat term; th_rule = 0 in 2025-09 / 10). Step-2 fires per month, before / after the eat, wall at L vs none.

Critic note: review 7's nlev fix is superseded by item 2 (the direct cand(c0z) − cand(c5n) count misses chain kills, and xk keeps the level alive).

## Review 8 — TK-956 amendments 7 / 7b (PS-1278, PS-1280) + null_c5.py v2, read_c5.py, run_cand.sh (branch @ 20099ab27), 09.12.2026

**Verdict: PASS with 3 reading conditions.** The n5 batch may be read by PS-1278 / PS-1280. Agrees with the Fable second pass (PASS on the same code).

Carried items (Fable first pass): 1 ✔ (chain-pattern permutation per (first-candidate month, chain length), 400 draws, through the engine; n check |n − p50| > 10 % → void). 2 ✔ closed as «L = direct rejections» — the chain-kill term is 15 keys (Fable measured that the levers reject whole chains, so my carried note was wrong in size). 3 ✔ (entry-day month everywhere). 4 ✔ (§5: two questions, in-sample levers, cold start). 5 ✔ (§6). 6 ✔ (§7). PS-1280 ✔: the excess = Δ − null p50 per line; «заменяет рычаги» needs both Δ and excess ≥ the levers; «работает» / «кандидат» need Δ > 0 in both years (affected.py ≥ c30349968).

Code checked: the candidate keys are absolute (`t0 + sig_ms`), the same as the xk0all keys; one owned window per key (assert); x0all c0z == n5 c0z (assert in read_c5); the identity check and the keys outside the candidate set per line; the guards vs K5N use n5 c5n (same trees).

Reading conditions:
1. **Levers line = c5n (fu = 1), but its null = xk(L) on c0z**, a different mechanism. The validation bounds the mismatch at ≤ 5 % (Fable expects 0,9 % / 3,4 %). Also print the `lev` cell (c0z + xk(L)) by the same rule, as the like-for-like line vs nlev. If the c5n and `lev` verdicts differ, the levers verdict is «не ясно». The model-vs-levers comparison uses c5n (the real K5N), as filed.
2. **2025 cold start (PS-1278 §5).** The 2025 row always shows its numbers and the train counts (72 / 152 / 337 / 596). The «не ясно, мало обучения» label applies to a 2025 fail only; a 2025 pass gets no extra weight. `affected.verdict` prints «не работает» — relabel it in the card / chronicle only, not in code.
3. **Fable second-pass FIX 1 (2025 book without snapshots, 63 % of 2025 coin-days have a chain gap)** applies to the step-1 / step-2 reads, not to C5 (no book data). Before the step-1 / step-2 verdict: the gap replay on ≈ 10 gap-bearing 2026 coin-days with snapshots ignored (the K ≥ 3 wall episodes that differ). Until then, any 2025-vs-2026 difference in step 1 / step 2 is «не ясно: данные», stated in the verdict.

Critic thread state (handoff): review 8 = PASS (PS-1278 / PS-1280) with 3 conditions; next = the C5 re-read output (read_c5.py on n5), then the step-1 read and step 2.

## Review 9 — TK-956 C5 re-read by В-267 (post-hoc) + gap check / amendment 8 PS-1284 (branch @ b74badbd3), 09.12.2026

**Verdict: PASS on the numbers and the rule application; 5 wording / reporting fixes before the chronicle entry (no re-review needed).**

Checked: the pre-read checks (n within 10 % of the null p50 on all 6 lines; `lev` == c5n keys exactly; identity; 0 outside the candidates) are as reported. P(minus) = «кандидат» follows from В-267: 2026 Δ +764 > p95 +296; 2025 Δ +787 > p50 +523 but < p95 +870; Δ > 0 in both years; CI lower < 0 in both years, so not «работает». Full-line Δ cross-check: 2026 +969 − 205 = +764, 2025 −244 + 1 031 = +787 ✔. Drop best month / coin: 2026 +570 / +658, 2025 +339 / +721 (`c5read.json`). The P(minus) CI upper bounds (+1 763,8 / +1 763,9) are nearly equal in the two years, so I re-ran `boot_ci` on srv with seeds 1–3. It gives 2025 [−44 … −84, +1 761 … +1 799] and 2026 [−120 … −144, +1 765 … +1 815]: the match is a coincidence, not a bug, and the lower bound is < 0 under every seed.

4 cells:
- P(minus) skip on K0z «кандидат»: false+ risks = post-hoc (the rule was written after this line was seen at pct 100), 1 of 2 labels, 2025 only > p50 (excess +264, cold start), CI includes 0 in both years. It stays a candidate, not a result.
- «Не заменяет рычаги»: true− on these data, with a false− risk — the levers are fitted in-sample, the model is walk-forward.
- P(stop) skip: true− (2026 Δ −262, drop best month / coin < 0).
- Levers: work, reference only (in-sample).

Fixes (findings + card + chronicle text):
1. **Trading framing first.** «Кандидат» is vs K0z only. As a trading line, K0z + skip P(minus) is below K5N on every key metric in both years: 2026 Sharpe 3,14 vs 3,77, перехай 66 vs 39 d; 2025 Σ −244 vs +183 $. So В-267's «→ forward days» has no object here: no forward for this line alone. The tradable next step would be the model on top of the levers, but K5N + P(minus) with K5N θ was run and does not work (max pct 78). Say this in one line above the table.
2. **Stops count.** The text says «−74 stops removed», but the table's net is −69 (74 = fired stops). Use «69 net (74 skipped, 5 added by re-signals)» or whatever the split shows.
3. **Owner's key metrics (В-264 (2)).** The full-line table needs win rate, stops n · $, small n · $ and R:R per year for all 4 lines. For the «кандидат» line, add the per-month split: stops / small / wins n · $ per month (only the monthly Δ is shown now). Print the side lines that В-267 requires: equal risk (the `eqr` dd / SD scalings are in the json, not in the md) and the family's P(pass by chance) for 2 labels.
4. **«не заменяет рычаги»** → «true− on these data; false− risk: the levers are in-sample».
5. **PS-1284 (gap-clean subset): time-of-day confound.** «Before the first unrepaired gap + 30 min» keeps the early part of each coin-day: ≈ 53 % of 2025 episodes but ≈ 96 % of 2026. A clean-2025 vs 2026 comparison then mixes year with hour of day. Read the year comparison with 2026 restricted (or reweighted) to the clean-2025 hour-of-day distribution, and give the Jun–Nov 2026 block as filed. Also add «training on gap-exposed rows (47 % of 2025, part of every 2026 model's training set)» to the not-tested list. This is a reading condition and needs no new amendment if the executor adds it to the step-1 / step-2 read plan in the card.

Critic thread state (handoff): review 9 = PASS on the C5 re-read with 5 fixes (the chronicle verdict may be filed after them); next = the step-1 read (fit still running), then step 2.

## Review 10 — Fable all-tasks review § 4 (TK-956; `docs/research/reviews/fable-all-2026-12-09.md` @ 01eadf807): checked, 09.12.2026

**Step 2 as filed is degenerate — FIX (agree with Fable 956-A), measured by me.**
- srv `/data/tk956/set/setups.csv` (567 setups): ent_abs − sig_abs p0 / p10 / p50 / p90 = 4 / 4 / 4 / 4 ms, p99 5,3 ms, max 1 469 ms; 99,8 % ≤ 250 ms. The fire window [signal, base entry] of PS-1240 holds 0–1 frame (frames every 250 ms / 2 s), so the model has nothing to act on before the entry.
- `src/breakout/params.rs:1965-1983`: `xe` refuses `e2` (two lots), and C5N has `e2=0.05` → the xe cells of `build_x.py` on c5n are refused by the engine.
- My reviews 6–8 checked the step-2 null design but missed the 4-ms window. The null strata of PS-1276 / PS-1278 §8 stand only for a redefined step 2.

FIX (to the executor, before any `apply` run or `tk956-ext2` resume): an amendment that redefines step 2, either (a) a fire window after the entry ((entry, exit]: lot 2 `x2m=3` add-on or an exit, on a cell the engine accepts — the TK-968 eat-entry family, so check the overlap with TK-968 first), or (b) the step-1 model score at the signal as a skip / size feature (no fire window). Do not resume ext2 for the step as filed. The В-267 null design (month × base state, engine, 400) carries over to (a). For (b) the null is a same-count month-stratified skip.

**C5 (adds to review 9):**
- Use the engine numbers, not the offline ones: stops 94 → 25 (net −69), trades 1 106 → 403 (−64 %), Σ 92 % of the levers. The «94 → 20» figure is offline.
- Add Fable's reading beside «не заменяет рычаги»: the walk-forward model on the levers' own inputs recovers 90 % (2026) / 65 % (2025) of the K0z → K5N gap. That is out-of-sample support for the levers, which are themselves in-sample.

**P-1 «un-skip» (Fable proposal): a new direction → the coordinator / owner decides.** It is a 2026-only offline hint found on these data; 2025 is negative at every q (−235 / −144 $). If run, the rescue null must keep the chain structure (the levers reject whole chains): rescue patterns permuted among the L chains of equal length within the month, as in n5, not uniform keys. Also pre-register q 10 / 20 / 30 as 3 looks.

Critic thread state (handoff): review 10 = FIX on step 2 (redefine before apply / ext2); C5 wording adds; the step-1 read is still pending.

## Review 11 — TK-956 amendment 9 PS-1286 (step 2 = the step-1 score at the signal, skip on K5N), 09.12.2026

**Verdict: FIX (1 item + 1 reading condition); speed advisory.**

Accepted: step 2 as filed is void (4-ms window, `xe` refused with e2); option (a) is left to TK-968 (cells 261–278) and stated as not tested here. Option (b) is well posed: a causal setup-level θ (earlier months, ≥ 30 scored), both directions × q 20 / 30 = 4 looks, the rule beside, В-267 + excess + identity, gap-clean reading, frame age / distance / wall at τ reported, the distribution shift stated.

**FIX 1 — unscored refills + the chain null (the C5 lesson, reviews 4 and Fable D2).** `xk` skips a K5N setup but keeps its level alive (reentry = 0), so a later re-touch of the same level trades. PS-1286 scores only the 567 `setups.csv` keys and lets an unscored setup «trade as base». Every refill after a skip therefore trades unscored, and the model's skip partly moves trades onto refills — the x0-vs-x0all bias of C5 again. Measured on srv: the c5n signal-mode candidate run (`/data/tk956/cand5`) has 1 159 keys. All 567 setups are among them, plus 592 more (incl. warm-up duplicates and pre-Sep 2025, to be trimmed to owned windows and read months). These sit on 573 coin-days vs 558 for the setups (+15), so scoring them costs almost no extra extraction. Fix:
- (a) Score every owned K5N candidate of cand5 at its signal (same `apply.py sig`) and write xk rows for every flagged candidate. θ = the quantile over earlier months' scored candidates, or the traded setups only — one definition, stated.
- (b) The null = the chain-pattern permutation of the line's per-chain flag pattern among chains of equal length within the month, as n5 (chain = window + sym + level), not uniform setups.
- (c) An n check before the read: per year the line's n vs the null p5 / p50 / p95; |n − p50| > 10 % → that null is void.
- (d) Report the count of line trades outside the scored set (expected 0).

**Reading condition.** At the signal the price is ≈ 28 bps from L, where the w2 label is almost never positive. The score is then a wall / flow state ranker, not an eat predictor. Report the score distribution at the signal (p10 / p50 / p90) next to the step-1 test-month distribution at 25–30 bps. If the acting quantiles fall inside the model's flat region (ties / near-constant scores), say so: the skip is then near-random by construction (a false− risk, not a result).

**Speed (advisory).** Only [signal − 30 min, signal] is used. ext2 has 168 of 348 coin-days left at ≈ 166–248 s each, so ≈ 8–12 h. A per-candidate extraction of [signal − 90 min, signal] (60 min of book warm-up + 30 min of episode; the 2025 books are warm-only anyway) is ≈ 6 % of a coin-day. That would cut the remaining extraction to well under an hour, if the extractor can start mid-day (re-anchor rows). This is the coordinator's call. Measure one coin-day both ways before switching.

Critic thread state (handoff): review 11 = FIX on PS-1286 (score every K5N candidate + chain-pattern null + n check); then the code review (`apply.py sig`, `build_x.py`, the null builder) before any apply / batch.

## Review 12 — TK-956 PS-1287 (P-1 un-skip) + unskip.py / read_p1.py, and PS-1288 (amendment 9b) + sigjobs.py / extract.py windows / apply.py sig / sigcheck.py (branch @ df60363f7), 09.12.2026

**P-1 (PS-1287): PASS — the p1 batch may be read.**
- The action c0z + xk(L − R_q) uses base `lev` (validated == c5n), the same candidates / chains / L as n5 (refactor rebuilt n5 byte-identical), a causal θ (earlier months, ≥ 30), and unscored L members stay skipped.
- The null permutes the rescue patterns among the L-subchains of the same (first-member month, length), 400 per q. The n check, identity, outside-cand, key metrics vs K5N, per-month split, pick by excess both ways, and chance per line + family are all there. Post-hoc in direction is marked.
- Reading notes:
  - (1) The family chance 1 − Π(1 − p) treats the 3 nested lines (R10 ⊂ R20 ⊂ R30) as independent, so it overstates the family chance (conservative) — say so.
  - (2) 2026 q10 rescues only 27 → expect «мало сделок» there. The 2025 rescues (71 / 122 / 149 in Oct–Dec) come from a θ over 1–3 earlier months (cold start).
  - (3) Fable's offline 2026 q20 / q30 groups (258 / 479) are not this action (dedup + own θ): do not quote them as support.

**PS-1288: PASS on the protocol; 1 condition on the windowed extraction; the step-2 cells / null builder still need review before the batch.**
- Every owned cand5 candidate is scored, with one θ over earlier months' owned scored candidates, the n5-style chain null (rng 1288), the n check, outside-set, and the flat-θ condition ✔.
- `apply.py sig`: the last frame in [sig − 60 s, sig] of a forced bid episode opened at sig − 30 min; no store / no frame / no model are counted as statuses ✔.
- `store_file`: the latest window with h0 ≤ sig − 90 min; windows of a coin are merged, so this is the window that holds the signal ✔.
- **Condition (windowed vs full-day store).** A window starts its book at h_from with 30 min of warm-up and no snapshot (2025 never has one; 2026 has them only sporadically). A wall resting since before h_from with no update is missing, so the windowed book can lack levels that the full-day replay has (the full day is also warm-only, but has up to 23 h more history). The §7 check on 3 candidates is too small and may hit only 2026. Run `sigcheck.py` on ≥ 20 candidates per year (2025 and 2026, incl. late-day signals). Use windows only for a year where the scored frame's features are identical (or differ only on a stated set and the score Δ is ≈ 0); otherwise use the full coin-day store for that year. Put the per-year result in the card.

Critic thread state (handoff): review 12 = P-1 PASS (read p1); PS-1288 PASS with the windowed-store condition; next = the P-1 result, then the step-2 cells / null builder code.

## Review 13 — TK-956 step-2 builder `build_sig.py` (+ apply.py sig, sigjobs.py; branch @ cb475cddb), 09.12.2026

**Verdict: PASS with 2 conditions (1 at build time, 1 at read time).** Windowed extraction rejected on the check (16–17 of 59 features differ) → full coin-days both years: accepted.

Checked: 8 lines (wf / rule × low / high × q 20 / 30); θ(m) over the scorer's scores of all candidates with entry month < m, ≥ 30; unscored never flagged; chain = w + sym + level of cand5, strata (first month, length), 400 per line, rng 1288, xk ids 71000 + 1000·i + d (no clash with 711–742); c5n first (gate tk951); flags.csv / counts.json written ✔. Synthetic: null counts = action counts ✔.

1. **Build time — unscored candidates in the null.** The action never flags an unscored candidate (no store / no frame / no model), but the null permutes the flag patterns among all chains. Its flags then land on unscored positions, which are not random (e.g. «no frame» = price > 30 bps from L in the last 60 s). If unscored > 5 % of the read-month candidates, add the chain's scored mask (the tuple of scored / unscored per position) to the stratum key, so flags only move between chains of the same scored layout. Either way, put the status counts per month in counts.json and the card.
2. **Read time — ties / flat θ (PS-1288 §6).** `v <= θ` / `v >= θ` with tied scores can flag far more than q. This is near-certain for the rule: at ≈ 28 bps from L almost no candidate is within k ≤ 3 ticks, so `rule_score` is the floor for nearly all, and both rule tails flag ≈ everything. Per line × month, report the realised flagged share vs q. If a line's realised share is off by > 10 pp in a year, that line is «θ в плоской зоне — вырождена», no verdict (a false− risk, not a result). The rule lines are beside anyway, but say it in the verdict. The same check covers wf.

Critic thread state (handoff): review 13 = PASS on build_sig.py with 2 conditions; next = the step-2 reader (gap-clean, flat-θ, frame age) before any read; the P-1 result pending.

## Review 14 — TK-956 P-1 un-skip result (findings § «P-1 un-skip» @ b9de4ccf1; `/data/tk956/p1/p1read.md`; chron L-851), 09.12.2026

**Verdict: PASS on «не работает» (true−); 1 correction entry for L-851 (wording, no number changes).**

Checked in p1read.md: lev == c5n (0 / 0 unmatched both years); n check within 1 % (e.g. u30 2026 458 vs null p50 458); identity ok; 0 outside; 2025 Δ −179 / −259 / −143 < 0 → «не работает» by `affected.verdict` (Δ > 0 needed in both years).

Attack on false−:
- **2025 is the cold start** (θ over 1–3 earlier months; PS-1278 §5, review 8 condition 2), so a 2025 fail is «не ясно, мало обучения», not a negative. The verdict must not rest on 2025.
- **2026 alone still fails.** q10 +98 > p95 +93, but only 19 affected = «мало сделок». q20 +76 < p95 +84 and q30 +109 < p95 +145 (both > p50, so not even a one-year pass). Month share 0,60 / 0,70; drop best coin q20 −8. So «не работает» holds on 2026 alone → **true−**.
- What it does show: the excess is > 0 in 4 of 6 cells (2026 +99 / +144 / +184; 2025 q30 +124). The model ranks the rejected candidates better than a random rescue, but the rescued trades bring stops (2026 q30: +11 stops · −348 $, +52 small · −131 $ vs +66 wins · +588 $), so the money stays inside the null. This is consistent with C5: the model learns the levers' direction, not more than the levers.
- Key metrics 2026 (full line vs K5N): q10 Sharpe 3,93 vs 3,77, перехай 35 vs 39 d, stops 20 · −765 vs 18 · −701 — a small, within-null shift on 19 setups. Not a candidate.

Correction entry for L-851 (a new chron entry):
- (a) The 2025 row is «не ясно, мало обучения (cold start)».
- (b) The verdict stands on 2026 alone: no line > p95 with ≥ 20 affected.
- (c) Excess > 0 in 4 of 6 cells: better-than-random ranking, no money above chance.
- (d) Not tested: θ over L only (more rescues of the low tail), ×0,5 size on the rescued trades, P(stop) un-skip.
- Process: L-851 was filed before the critic's read review. That is a deviation — next time file after the PASS.

Critic thread state (handoff): review 14 = P-1 «не работает» PASS + the L-851 correction; next = the step-2 reader (gap-clean, flat-θ share, frame age) before any step-2 read.

## Review 15 — TK-956 step-2 reader `read_sig.py` (branch @ c797139b1), 09.12.2026

**Verdict: PASS with 3 small fixes before the read (no re-review needed if done as written).** L-852 (the correction to L-851) is accepted.

Checked:
- The flat-θ check per line × month: the realised flagged share of the scored candidates vs q; > 10 pp in a year → «degenerate», no verdict (review 13). The n check per subset. Identity on the full set. Model vs rule on Δ and excess in both years.
- The gap-clean set from the store meta: the first unverified span that starts at a gap and lasts ≥ 30 min, i.e. unrepaired, + 30 min (PS-1284). The key metrics vs K5N, the chance per line, the status per month, and the description of the score / frame age / distance / P_norm ≥ 3 share.

Fixes:
1. **The hour-of-day matched 2026 read is missing.** Read-plan item 2 in the card / review 9 item 5 asks for it: the clean subset keeps ≈ 53 % of 2025 vs ≈ 96 % of 2026, mostly early-day. Add the 2026 clean line re-weighted (or restricted) to the clean-2025 hour-of-day mix, with the same weights on the action and the null deltas. Print the hour-of-day histogram of the clean subsets per year. With no matched read, a 2025-vs-2026 statement = «не ясно: данные».
2. **The outside-set check must stop the read.** `traded_outside_cand` is only recorded; > 0 must override the verdict («стоп: ключи вне набора») and print in the md.
3. **PS-1284 §2 as a computed field:** a full-set «работает» / «кандидат» that does not hold on the clean subset → «не ясно: данные». Also, the Jun–Nov 2026 block has no 2025, so `affected.verdict` will print «мало сделок»: mark it a 2026-only block (Δ, excess, p95, CI), with no two-year verdict.

Critic thread state (handoff): review 15 = read_sig.py PASS with 3 fixes; next = the step-2 result (after ext2 → apply sig → build_sig → batch), and the step-1 read.

## Review 16 — TK-956 step-1 reader `read_s1.py` + eps_t0.py + sigcond.py (branch @ d34c0985c), 09.12.2026

**Verdict: PASS with 3 reporting fixes (no re-review needed if done as written).** read_sig.py review-15 fixes (81d528ef4) noted.

Checked:
- The scores reproduce the fit.json AUCs (|Δ| ≤ 1e-12, else exit); the full-set year line must equal fit.json `years` (rng 956, year order).
- Every pooled frame is mapped to its episode t0 (the eps_t0 key: sym · 32768 + day, then · 2^23 + ep; no overflow, < 8,4 M episodes per coin-day) and to a store-meta coin-day (else exit).
- Clean = t0 < the first unrepaired gap + 30 min (the PS-1284 / gapexp definition). 2026 clean is re-weighted to the clean-2025 hour-of-day mix via frame weights. The Jun–Nov 2026 block is 2026-only.
- Final = full «работает» only if clean also «работает», else «не ясно: данные». sigcond.py reports the signal scores vs the 25–30 bps step-1 frames, plus tie counts. The tk950 refit uses the same code / params (diff 0 on synthetic).

Fixes:
1. **Headline per PS-1278 §7:** the TK-950-family model first, then the all-features model. The reader prints the AUCs per year and the Δ per month, but no interval for model − tk950. Add a day-block bootstrap ΔAUC CI of (model − tk950) per year (full, clean, clean 2026 hour-w) and print it in the verdict line before the PS-1240 rule verdict. Label the PS-1240 verdict «vs the simple rule — beaten by construction (no partial-eat term)».
2. **th_rule = 0 months** (2025-09 / 10: the rule = a touch rule there): flag them in the month table and in the «months model > rule» count.
3. **The PS-1240 per-month metrics for w2:** recall at θ, precision / recall at the month's top 2 %, base rate and n positives (all in the fit.json rows). Print them next to prec@θ, as the secondary-label table already does.

Critic thread state (handoff): review 16 = read_s1.py PASS with 3 fixes; next = the step-1 result (fit merge ETA ≈ 18 UTC), then the step-2 result.

## Review 17 — Fable third pass on TK-956 (`tk956-fable-rereview-2026-12-09.md` § «Third pass»), checked, 09.12.2026

**Verdict: I endorse T1–T7 and the order changes; FIX to the executor before any step-1 read / step-2 output.** Two of them are my misses: T2 in review 13 and T4 in review 16.

Checked in code (branch HEAD):
- **T1** `s2chain.sh`: after the waits there is only `systemctl is-failed`; a stopped (inactive, not failed) ext2 passes, so `apply.py sig` runs on a partial setstore. Gate before apply: every (sym, day) of `set/jobs.csv` is in `setstore/meta.jsonl` with status ok, else FAIL.
- **T2** `build_sig.py:52-57`: θ(m) = a quantile of `s_wf` over earlier months' candidates, each scored by its OWN month's model. The scales differ by month (base rate 0,35 → 4,3 %, step-1 θ 0,04 → 0,40), so month m's model is compared with other models' scores. The flat-θ check (review 13) would mostly void such lines rather than fix them. Fix: θ(m) = the quantile of model m's scores on the earlier months' candidate frames (`sigX.npz` keeps them), the same model scale. For the rule the scale is fixed, so its θ is unchanged.
- **T4** `read_s1.py`: clean is episode-level (t0 < gap + 30 min), so the post-gap frames of long-lived walls count as clean. Make it frame-level (τ < the first unrepaired gap start + 30 min, the PS-1284 time rule applied per frame) and report the weight that moves.
- T3 (no label support at 17–30 bps), T5 (Kish effective n; < 30 trades → «мало сделок»), T6 (one-feature baselines −dist_bps / −ZL_P; name the best trivial one in the verdict line), T7 (max |Δ| of refit950 vs the logged auc_950): all agreed. T3 extends my review-11 reading condition; T6 extends review 16 fix 1.

Order / compute (speed axis), agreed:
- Run `read_s1.py read` without s950 first; refit950 (≈ 16 re-trainings) after, adding the tk950 line.
- Drop the rule lines xk731–742 and their nulls (1 604 of 3 209 cells) when the rule's tie share at the signal is > 90 % (known from sigscores before `build_sig`, a pre-set rule). Report the tie share.

T2 and T4 change a filed rule (θ definition; clean definition), so they need an amendment before any output.

Critic thread state (handoff): review 17 = Fable T1–T7 endorsed, FIX to the executor; next = the amendment for T2 / T4 + the gate, then the step-1 result.

## Review 18 — TK-956 amendment 11 PS-1294 + code (branch @ 04d6d94aa): T1–T7 applied, 09.12.2026

**Verdict: PASS — GO1 (step-1 read) and GO2 (build_sig) may be set.**

- T1 `s2chain.sh`: the gate takes the last meta line per (sym, day) of `set/jobs.csv`. missing / download / errors other than FileNotFoundError → FAIL; nobook / empty / source missing are listed and stay unscored. apply.py sig runs only after the gate. ✔
- T2 `build_sig.py`: the wf θ(m) = the quantile of model m's scores on the `sigX.npz` frames of candidates with month < m (≥ 30, else no act); the rule θ is unchanged; `theta_scale` is recorded. Causal (earlier frames only, model m exists at month m). ✔ Minor, no fix: earlier candidate coin-days that also sit in model m's training pool get in-sample scores — report their share in counts.json if it is cheap.
- Rule-tie drop > 90 % (most-frequent-value share) decided before any output; dropped lines removed from cells and nulls; read_sig reads `dropped_lines` and says «rule line dropped (ties)». ✔
- T4 `read_s1.py`: clean = τ < the first unrepaired gap + 30 min (frame level); the episode-level share that moves is reported per month and year; the hour is taken from τ. ✔
- T3: distance bins (base rate, AUC model / rule / −ZL_P), full and clean, plus the step-2 wording line. T5: Kish n on the step-1 lines and on the step-2 hour-weighted lines (< 30 → мало сделок), base rate, frames per coin-day-hour. T6: −dist_bps / −ZL_P AUCs, the best trivial one named in the verdict line. T7: refit950 max |diff|. Order: read → refit950 → re-read, behind GO1. ✔

Critic thread state (handoff): review 18 = PASS on PS-1294; next = the step-1 result (read.md, then r950), then the step-2 result.
