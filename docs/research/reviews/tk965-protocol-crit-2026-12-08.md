# TK-965 protocol critic — PS-1247 + PS-1250 (amend1) + final design (coordinator 08.12) — 2026-12-08

Critic «крит · TK-965 · pump-snowflake · v1». Reviewed: `kb/task/TK-965/protocol.md` (PS-1247), `kb/task/TK-965/amend1.md` (PS-1250), the coordinator's final design (`thread-storage/thr_ty6ae9r46y/tk965-final-design.md`: event-driven decisions + 60 s heartbeat, action menu, shared models, Rust engine), code `tools/pump/{scan,pick,dl.sh,tk965_prep.py}` at `89a94692e`. Amendment 2 text was not yet on the branch at review time: the fixes below are the conditions it must contain.

**Verdict: PASS with fixes.** The core is forward-honest: rolling forward selection (no build / test split) cannot use future outcomes if F1–F6 hold, and the label rule «usable only if exit fill < t» is right. But three items rig the verdict (P1 placebo, P2 drift, P3 death scale) and two are leak holes in the new design (F1 first-touch index, F3 frame scoring on dead runs). Fix all P/F items in amendment 2 before any model run.

## Measured facts used (Binance 1m klines + srv raw, 08.12)

| what | number |
|---|---|
| W price 28.11 22:00 → 03.12 08:00 | 0.002962 → 0.027254; max 1h high 0.029888 at 02.12 08:00 |
| PS-1247 build half / test half | +401 % (σ1m 160 bps) / +84 % (σ1m 106 bps) |
| amend1 «dump» phase 02.12 14:00 → W end | 0.022398 → 0.027254 = **+21.7 %** (a rebound, not a dump); W end is −8.8 % from the max |
| rolling-60 σ1m, bps, p5 / 25 / 50 / 75 / 95 | 11 / 75 / 103 / 146 / 259 |
| SL distance at k_sl 1, H 15 (median σ) | ≈ 400 bps ≈ **$60 per stop** on $1,500; at σ p95 ≈ 1,000 bps ≈ $150 |
| funding | 4 h interval, 0.5 … 31 bps per interval in W |
| metrics.csv `create_time` | 5-min grid with gaps (00:10 missing on 30.11) |
| bookDepth `timestamp` | second resolution, ±1…5 % cumulative depth/notional; −5 % notional ≈ $224k (30.11 00:00) |

## 1. Leaks

- **OK (keep):** PS-1247 §5 assert «label usable at t only if exit fill < t»; `tk965_prep.py:131-175` features from bars < t with `src_max_ms < t_ms` assert (`:371`); metrics row only if `create_time ≤ t − 5 min` (covers both start-of-period and end-of-period semantics of `create_time`); bookDepth snapshot `ts < t`; funding `fundingTime < t`; σ for barriers = rv60 of bars < t. Amend1 §4 «shadow trades with exit fill < τ_k» is strictly forward.
- **F1 — first-touch index (final design §5) is a future-data structure.** It is legitimate only inside the fill engine. Rule to write: (a) only the order simulator queries it, with a query time q, and the answer is ≥ q (assert); (b) the answer changes run state only when the replay clock reaches that time — no decision, feature, event, frame score or label-availability check may read it; (c) unit test: a decision at t gives the same output when every tick ≥ t is replaced by noise.
- **F2 — labels of multi-leg templates.** «Exit fill < t» must mean the LAST fill of the template (partial take 1 filled but runner trailing → label not usable). Split entries (2–3 on pullbacks): the unfilled-leg cancel rule (time / price) fixed in the amendment; template outcome = all legs. Assert in code, unit test with a template whose last leg closes after t.
- **F3 — frame «re-chosen on every death from runs that ended < t» is survivorship-biased.** Only dead runs have ended before W end, so frames that kill runs are over-represented and safe frames are under-scored. Score frames on closed trades < t of each candidate's shadow stream (PS-1250 §4 rule), or on all runs truncated at t using closed trades only. The frame re-choice TIME may stay «at each death» (roguelike), the SCORE may not use only ended runs.
- **F4 — event thresholds and «swing end».** Every event threshold = a number or a causal rolling quantile (< t) written in the amendment; no quantiles of the full W, no tuning on labels or P&L (counting events for a sanity check without outcomes is allowed, stated in §Deviations). «Swing end» = zigzag reversal confirmed at the tick that confirms it (fixed %), never the extreme's time. «Near stop / take» = a fixed distance from the live order, causal.
- **F5 — hindsight anchors in features.** `t_since_w0`, `dist_lo`, `dist_hi`, `t_since_hi` (`tk965_prep.py:157-169`) are anchored at W start = the ex-post pump low found by the scan; «new running high / low» events inherit it. Replace by rolling 24 h windows (causal, transferable to another pump — the owner's frame idea requires it).
- **F6 — shared models.** Fit at refit time T_r on rows whose label exit fill < T_r (assert); K and min batch fixed now; PLACEBO permutes labels only inside the set available at T_r. Book data: use exchange event time; Binance liquidation stream pushes at most one liquidation per symbol per 1 s (snapshot) — say so, clusters are undercounted.

## 2. Selection bias of the menu

- Forward re-selection is ONE procedure: B's prequential P&L is not inflated by the number of candidates (each pick uses only outcomes < t). Trial count for the verdict = evaluated procedures (B, A, C, MOM, MR, RND, PLACEBO + those added below) — correct in PS-1250 §9; state N candidates (menu × frame grid) as a number in the amendment.
- **S1 — the score.** Σ $ of closed trades (PS-1250 §4) on a +820 % window picks the largest long exposure (3 positions, size by confidence, add-on-confirmation) = drift, not skill. Score = $ per exposure-hour (or per R), minimum 20 closed trades, tie rule as in PS-1250. Fixed now.
- **S2 — candidate count vs noise.** With ~1,944 × 144 candidates and few closed trades early, the argmax is noise; restrict the menu × grid to ≤ 64–128 candidates drawn with a fixed seed (as PS-1247), and report the B rank among all candidates' forward streams (report only) = frame value.
- **S3 — skill vs this pump's drift** (the main false+): add **LONG-ALWAYS** and **SHORT-ALWAYS** (same menu and frame schedule as B, only the side fixed) and make RND **side- and hour-matched** (B's long share and trades per hour). Verdict condition (3) becomes: B mean session $ > RND p95 AND > LONG-ALWAYS AND > MOM AND > MR. Report B's long and short sides separately.
- **S4 — transfer.** One pump cannot test «the frame carries to other pumps». Pre-register now EVAAUSDT (67 h, ×17.2) as the transfer arm: the last FIGHT frame carried as the start frame, then the same forward procedure; run right after FIGHT on any outcome (not only «unclear»). A FIGHT «works» is labelled «one pump, design chosen seeing its chart» until EVAA.

## 3. Fill realism

- Taker on both sides, first opposite-aggressor trade ≥ +200 ms, + 2 bps, gaps at the real worse price, fee 3.15 bps / side (п. 12) — conservative, OK. Costs ≈ 10 bps + spread vs barriers ≈ 400 bps: costs do not decide this test.
- **R1 — funding not charged.** Charge / credit funding for every position open at a fundingTime (measured up to 31 bps per 4 h).
- **R2 — size vs margin.** «Up to 3 positions» = $4,500 notional on $500 margin = ×9: liquidation ≈ −10 % adverse, and W has 71 legs ≥ 10 %. Either model liquidation explicitly (isolated margin per position, maintenance margin) or each position carries its own $500 margin and death is per account; fix in the amendment.
- **R3 — fills from L2 now.** With full L2 available, entries / exits walk the book at fill time for the full notional ($1,500, ×3 when stacked) instead of the first aggTrade price (one aggTrade may be < $1,500). Resting take = limit: fill only when a trade prints strictly through the level, maker fee 1.26 bps — or keep taker; one choice, fixed now. Trailing / stop = stop-market on last price.

## 4. Verdict rule — rigged items

- **P1 — PLACEBO condition (4) is rigged against B.** Labels permuted in time keep their mean → the placebo model learns the drift and trades it; on a +820 % window its gross per-trade mean will not cover 0, so «works» becomes impossible whatever B does. Replace with: B − PLACEBO paired mean session $ by start point, 90 % block bootstrap (4-h blocks) lower bound > 0. PLACEBO ≈ LONG-ALWAYS is the expected leak-free result (report). Also «per-trade CI» is a t-statistic over trades (forbidden, `alpha-research`): blocks only.
- **P2 — «phases» are mislabelled** (dump = +21.7 %). Phase condition (6) is fine as «2 of 3 time thirds»; rename to rise / top / rebound or use 3 equal time thirds, fixed now.
- **P3 — death scale.** Death −$100 from peak ≈ 1.7 median stops, < 1 stop at σ p95 (and < 1 stop for any stacked position). Runs die at the first or second stop → «time alive» and «share positive» measure the first trade, not a session. Death = fixed in stops: −5 × the run's SL $ at entry (or −$300 = 60 % margin), fixed now; report the $100 variant as a secondary line.
- **P4 — runs.** Runs to W end have unequal length: report $ per hour alive next to session $; runs with 0 trades counted separately from non-positive runs.
- Conditions (1), (2), (5) — achievable and not rigged.

## 5. Default false− risks

- **N1 — θ in bps** (PS-1247: 0 / 10 / 25 bps) vs labels ±400–1,000 bps: the model never abstains. Entry threshold in R units or as a rolling quantile of the model's own past predictions (all / top 50 % / top 20 %).
- N2 — the 20 bps barrier floor binds only at σ1m < ~10 bps (p5): harmless.
- N3 — L2 regression on net $ with ±1,000 bps tails: use clipped (±3 R) or rank targets as a fixed choice; 150 trees / 15 leaves / min_child 40 on overlapping labels is acceptable while refits are on hundreds+ rows; first refit only after K ≥ 200 closed labels.
- N4 — the decision-event rate: an L2 «depth imbalance shift» can fire many times per second; give each event type a min spacing (e.g. ≥ 1 s) fixed now, otherwise labels are near-duplicates and models see one effective sample per burst.

## Fix list for amendment 2 (all before any model run)

F1 first-touch index only in the fill engine + noise-after-t test · F2 multi-leg label = last fill < t + cancel rule · F3 frame score on closed shadow trades < t, not on dead runs · F4 event thresholds numeric/causal, swing end = confirmation tick · F5 rolling-24 h anchors instead of W start · F6 refit assert + placebo inside T_r set · S1 score per exposure-hour, ≥ 20 trades · S2 ≤ 128 candidates by seed + B rank report · S3 LONG-ALWAYS / SHORT-ALWAYS + side/hour-matched RND in condition (3) · S4 EVAA transfer arm pre-registered, run on any outcome · R1 funding · R2 margin / liquidation for stacked positions · R3 L2 book-walk fills + one take rule · P1 placebo → paired B − PLACEBO, block CI · P2 phase names · P3 death in stops · P4 $/h alive, zero-trade runs · N1 θ in R / quantile · N3 target clip, first refit K ≥ 200 · N4 event min spacing.

## Re-check of amendment 2 (PS-1251, `e84c4691f`) — PASS

All 19 fixes are present and correct (F1–F6, S1–S4, R1–R3, P1–P4, N1, N3, N4); HOLD as a target, not a gate, is fine. One note, not blocking: the EVAA window (28.11 01:00 → 01.12 20:00) starts before FIGHT has any closed shadow trades, and FIGHT is still running throughout EVAA. So EVAA starts with frame A and only picks up FIGHT scores as they accrue at the same clock time. The arm mostly tests EVAA's own forward learning, not a frame carried from a finished pump. Report it under that label.

## Re-check of amendment 4 (PS-1253, `b199ee3c7`, three arms B / RL-A / RL-C) — PASS with 1 fix (RL arms only; B proceeds)

- All 8 critic decisions present. Deltas: (a) names B / RL-A / RL-C — OK; (b) reward in R (risk-normalised, same unit as B's labels) — OK, the verdict stays in $; (c) «sit out» until the first update round — OK: sit-out transitions close at the next decision point, so round 1 comes fast, then ε 0.2 supplies entry data; no deadlock; (d) transition usable only after the close / next decision < T — OK (stricter than mark-to-market, conservative).
- **Fix (before the RL run):** «an update round every 200 newly closed transitions» counts transitions summed over up to ~1,200 parallel lockstep runs, which see the same market. That makes a round almost every decision point, ×1,000 the learning budget of LightGBM (200 labels = 200 decision-point outcomes) and weights the replay by the number of live runs. Count rounds in **200 newly closed unique decision points**, and sample the replay uniformly over decision points (then over runs inside one). That gives equal budget across arms, as the coordinator asked.
- Simulator holes: closed (taker only, worse-of fills vs the stale 50 ms grid, ≥ 1 s between own orders, no shaping, deaths do not reset losses).

## Latency and book grid (08.12, after the owner asked «заявка доходит до биржи через 200 мс? откуда инфа»)

1. Latency base = 240 ms from the decision's trigger to order arrival at the exchange = our data lag 118 ms (measured: srv Binance arrival lag p50 117.8 ms, p99 215 ms, docs/findings/collect-followups-deploy-2026-11-16.md:79) + engine 4 ms (P-42 lat, measured) + order one-way 118 ms (assumption: symmetric path, not measured — label it). Match in EXCHANGE time: arrival = exchange time of the trigger event + 240 ms; fills use book diffs / trades by exchange time ≥ arrival. Do not add 240 ms to the provider receive time (that double-counts or under-counts the provider's own lag).
2. Sensitivity (report only, not the verdict, not selection; +2 looks per arm in the trial count): full chain (labels → fits → runs) at 20 ms (colocated, В-37) and 500 ms (stress, data p99 + order tail), for B, RL-A, RL-C. If the sign differs between 20 and 240 ms → reported as «edge only at colocated latency» (TK-949 precedent).
3. Book: 50 ms grid dropped. Fill = book-walk VWAP on the exact book state = after the last diff with exchange time ≤ arrival (event-level; pending orders queued in the single lockstep pass and filled when the pass reaches arrival — memory does not grow with runs). Keep worse-of with the first opposite-aggressor trade at exchange time ≥ arrival: diffs arrive in ~27 ms batches and 14 % of trades print better than the book top (your check), so the exact book can still be optimistic, and RL would exploit it. Unverified-book stretches: trade price only (as PS-1253 §1.4).

**Superseded (owner 08.12, «задержка 4 мс какие нахуй 200 ебанат блять. не надо втыкать палки в колеса там где не надо ебанат блять»):** arrival = decision + 4 ms, no latency sensitivity, fill = book walk on the exact book state at arrival; the worse-of rule is dropped (with 4 ms latency it would only add a time-lag handicap).

## Audit of fills / costs / latency / clock (08.12, owner «давай ка все что ты пиздишь - через критика»)

1. +1 bps SLIP (label.rs:9, :111, :144, :208): DROP. The book walk on the exact book is the slippage; +1 bps on top has no reason.
2. Take and partial take-1 (label.rs:247-255): now trigger on touch, then a taker market order (3.15 bps + walk). On the exchange a take is a resting reduce-only LIMIT: fill at the take price, maker 1.26 bps (1.4 × 0.9, п. 12), when a trade prints STRICTLY through the level (no queue model → through, not touch). Fix.
3. Split-entry pullback legs (label.rs:200-210): same — resting limit at the leg level, maker 1.26 bps, filled when a trade prints strictly through; not a market order at trigger + latency. Fix.
4. Stop / trailing stop: stop-market, trigger on a trade at or through (touch) → market order at +4 ms, book walk, taker 3.15 bps — correct, keep.
5. Liquidation (label.rs:214): triggered on trade prices; Binance liquidates on MARK price (you have the 1 s mark stream). Use mark; 32 % adverse ≈ 1/3 − MMR — keep.
6. Clock (your point 2): do NOT use provider receive time for book vs trades — different streams have different provider lag, so at +4 ms the receive-ordered book can still show liquidity a trade already took (optimistic) or the reverse. Single clock = exchange transaction time T (trades T, depth-diff T; OI / funding / mark by their exchange timestamps); decision at the trigger event's T, arrival = T + 4 ms (owner), book = after the last diff with T ≤ arrival. If any stream lacks T, fall back to receive time for that stream only and state the measured skew. Re-run your trade-vs-book-top check on T ordering (share of trades better than the top should fall from 14 %).
7. Book-walk storage: exact VWAP is needed for every notional actually used (legs 1/3, 1/2, confidence 0.5 / 1.5, partial halves: $250, $375, $500, $750, $1,125, $1,500, $2,250, $4,500 …). Store the cumulative ladder (enough levels to cover $4,500 per side) per book message, not 5 fixed sizes; ~750 MB-scale is fine under MemoryMax 8G. Binary search by T — OK.
8. Unverified book → first opposite-aggressor trade at T ≥ arrival — OK.
9. RL «≥ 1 s between a run's own orders»: applies only to voluntary RL actions (enter / add / exit now); never to stops, takes, liquidation, death closes.
10. Event spacing (1 s per type, 250 ms global) — keep: it limits near-duplicate training rows, not a cost; state that reason.
11. Correct, keep: fee 3.15 bps taker (п. 12), funding sign and window (label.rs:148-152), R floor 20 bps, second-level skip logic, timeout close.

## Re-check of amendment 5 (PS-1255) and engine `e020e1ad4` — PASS

All 11 audit points are in the text and in `src/pump/label.rs`: LAT 4 ms, no SLIP, maker 1.26 bps limits filled strictly through (`sf*(p-trig)<0`, `sf*(p-take)>0`), stop-market on touch + 4 ms taker, liquidation on the mark price, exchange-time clock, unit notional per size. Nit (no action): limit levels are not rounded to the tick (effect < 1 tick).

## Decisions on the first FIGHT pass (08.12)

1. Rescale: PS-1251 §2 rule counts the RAW firing rate of an event type (not decision points). E1 19/s and E7 5.4/s → ONE ×2 rescale each, now, as written: E1 3× → 6× mean and $2,000 → $4,000; E7 |Δ imbalance| 0.30 → 0.60. Only one rescale is allowed by the rule: if still > 1/s after it, keep it (spacing handles the rest) and report raw rates before/after plus decisions by type.
2. Refit cadence: NOT max(200, 5 % of rows) — late in W 5 % ≈ 9k labels ≈ 6 h without a refit, which breaks «learning never stops» (the model goes stale exactly in the top / rebound). Use: refit when ≥ 200 new closed labels AND ≥ 30 min of clock since the last fit (whichever is later) → ≈ 236 refits per model over 118 h, ≈ ¼ of the 265k fits (~2.5 h on 7 cores, estimate). RL update rounds: the same rule (≥ 200 new closed unique decision points AND ≥ 30 min).
3. Trade vs book top 22 % better on T order: «better than top» and «deeper» do not measure fill bias (a sweep prints deeper by itself; a level added and hit inside one diff batch prints better). Measure the bias directly in the same build pass, before labels: for each real taker order (same ms, same side, aggregated), its VWAP vs the book-walk VWAP of the same notional on the book state just before its T; report the mean signed bps (all orders, and orders inside E3 liquidation windows, and by notional ≤ $5k). Apply nothing if |mean| ≤ 1 bps; if the real fills are worse by > 1 bps, add that measured mean to market fills (a measured reason, not a handicap); if better, note it and add nothing.

Addendum to item 3 (our code first): tk965_data.py:212 lets a trade with T == the diff's T see the book AFTER that diff. A diff stamped with the same T already removed the level the trade consumed, so the trade looks «better than top» — a check artifact, likely the 14→22 % jump. Fix the check: a trade sees the book before every diff with T ≥ its T. Then run the taker-order VWAP-vs-book-walk bias measure (item 3) — that, not the «better than top» share, decides whether fills are biased. Book T = transaction_time and trade T = trade_time are the right fields.

## Re-check of amendment 6 (PS-1256, `ada2d7f17`) — PASS

PS-1256 PASS. Two notes, no new prereg needed if logged in §Deviations before labels: (a) §4 rule — apply the mean of orders ≤ $5k (our orders are ≤ $4,500), not the all-orders mean, which large sweeps dominate; (b) §3 — «the 22 % was the check artifact» stays «likely» until the re-run number is reported.

## Refit speed (08.12)

Decision: no hard cap. N=20k forgets the rise, against the owner's «учиться весь памп и не останавливаться». Faster without dropping data: keep every row of the last 20k closed labels; rows older than that are subsampled 1-in-4 (fixed seed 965, the same rows at every refit, e.g. a hash of the decision id) with sample_weight 4. Neighbouring labels overlap and are near-duplicates, so little information is lost. Fit ≈ 20k + (n−20k)/4 rows ≈ 1.8× faster at your 49k mean. Same rule for PLACEBO and RL replay sampling. Restart now (2/142 done) and log it in Deviations before any model output is read. If it is not < 3 h by measurement, keep full history.

## RND seeds for RL arms (08.12)

Accept 40 RND seeds per RL seed (200 per arm), with one fix to the null. The arm statistic is a MEAN over 5 RL seeds, so the RND null must be a mean over 5 too; per-seed RND series have about √5 more spread, which inflates p95 against the arm. Null: 1,000 draws, each = the mean over the 5 RL seeds of one RND series picked at random (seed 965) from that seed's 40 matched series; arm RND p50 / p95 = over these 1,000 means. Also report per-seed RL vs its own 40 RND (p50 / p95). B keeps 200 RND seeds (one model, no seeds). Log in Deviations.
## Claim audit (08.12, owner «А то что ты в чат сегодня напиздел пока меня не было. Это кто то проверял?») — sources: srv /data/tk965, /root/tk966, sar, git

1. CONFIRMED with correction: engine + both RL arms built, 8 tests green (commit e277e9689; not re-run, п. 38). 189,318 = the first pass BEFORE the ×2 rescale; 93,774 after the rescale (E7 decisions 129k → 35k); the current build has 90,781 after 15,249 zero-price trade rows were dropped (they made fake swing events: E10 decisions 4,336 → 976).
2. CONFIRMED: E1 19/s and E7 5.4/s raw; one ×2 per the pre-written rule; after it E7 1.3/s, E1 7.5/s (kept, the rule allows one rescale).
3. CONFIRMED: measured fit 8,884 s = 2.5 h (173 fits per model, 142 models, void run); «~6 h without refit» is my estimate, not measured.
4. HALF WRONG: «22 % — likely our check error» — after the same-T fix it is still 21.7 % (2.48M of 11.43M) → a property of batched book diffs, not our error. Bias +0.585 bps on orders ≤ $5k (n 11.4M) — confirmed; < 1 bps → no correction, per the rule.
5. CONFIRMED in part: load 20–28 on 8 cores at 00:30–03:30 UTC (sar); «mostly others» not measured; pump priority = weight 100 vs others 20 — true.
6. WRONG now: the others are thawed (cgroup.freeze 0, tk956 running); now the pump uses ~3 cores (build 2 + RL-A 1), CPU idle 64 % at 08:00 UTC. Full 7 cores only 04:00–06:00 UTC (idle 0.5 %). «7 h» has no source. Collector binance active; the bot was not checked.
7. CONFIRMED in code (tk965_fit.py:17, RECENT 20,000, 1-in-4 old rows, weight 4); not yet run.
8. CONFIRMED as a decision; not yet run in code.
9. WRONG: «станет ~152 GB» — free now 97.0 GB; after the 31.4 GB futures delete ≈ 128 GB (152 ignores +26 GB of new pump data). 31.9 GB ≈ 31.4 + 0.5 — confirmed. «Freed 28.5 GB» — not traceable: the delete plans show 15.0 GB.
10. NOT CONFIRMED: store 7.8 GB ≈ 8 GB true; 2,015 setups / 3,842 coin-hours / 0 mismatches — no log on srv (arch.log, cmp2.txt empty).
11. CONFIRMED: void from zero prices, ≈ 4.5 h lost (03:17–07:49 UTC). ETA 15:00 GMT+4 only without the random-trader baseline (1 h on one thread); full B ≈ 16:00 (estimate).

## Run count and compute order (08.12)

1. Start points: every decision point (≈ 90,781 on FIGHT), not every 5 min (1,214). Runs: B, A and each of the 128 frame candidates from every start point → ≈ 11.7 M roguelike runs on FIGHT (the owner's «несколько милионов прогонов»); RL arms: every decision point × 5 seeds. RND / PLACEBO nulls stay at the 1,214 start points (a null does not need density). Report the run counts.
2. Engine speed is the gate: now 1,214 runs / 19.5 s ≈ 16 ms per run (each run walks the stream). A run must be jumps between its own trades (label lookup per trade + death / peak bookkeeping) → target ≤ 100 µs per run, i.e. 11.7 M runs ≈ 20 min on 1 core. Measure on 10k runs first; if > 100 µs, send the number before the full launch.
3. Statistics, said plainly in the report: the learning already uses 90,781 decision points × 180 template-sides ≈ 16.3 M simulated trades. Dense start points give smooth run distributions and the experience curve; the verdict CIs stay on 4-h blocks of time.
4. Order: B first on all cores — tk965-build / fit / B runs with CPUWeight 1000, --threads 7 / --procs 7; RND over 7 threads (1 h → ~9 min). RL arms only on idle cores: set tk965-rla to CPUWeight 10 now (systemctl set-property --runtime), never above B; after B finishes, RL gets all cores.

## RL dense evaluation (08.12)

1. Learning: keep the lockstep learner on the 1,214 five-minute envs (per seed, as now). Equal budget holds: B also does not learn from its runs, only from decision-point outcomes; uniform replay by decision point (PS-1254) is unchanged.
2. Dense evaluation (same density as B): from every decision point, a run uses the policy version active at its clock time (the round trained on transitions closed < t) — a time-indexed schedule of ~173 small nets per seed. Forward-only by construction (noise-after-t test on the schedule); the dense runs add no transitions to learning.
3. Cost: Σ alive ≈ 4·10⁹ policy evaluations per seed is ~3·10¹³ MACs — feasible when BATCHED: per decision point one matmul over all live runs (alive × 47 → 64 → 64 → 5, f32 SIMD) ≈ 10 min per seed per core (estimate). Measure on a 10k-start sample first. If the projection is > 1 h per arm on 7 cores, report RL on the 1,214 starts and state it as a deviation.
4. Order unchanged: B / A / 128 candidates dense first; RL after B or on idle cores only.

## RL dense learning (08.12, replaces the previous section)

1. RL learns from every decision-point start: lockstep envs start at every decision point (≈ 90,781 starts, with lives = millions of sessions per seed). The same envs are the dense evaluation runs, so one pass gives both learning and evaluation.
2. Equal learning budget still holds in unique decision points: an update round fires when ≥ 200 new unique decision points have closed transitions AND ≥ 30 min of clock have passed (= the LightGBM refit rule), 50 gradient steps per round, so the round and step counts do not grow with the env count. Replay: uniform over closed decision points, then uniform over the runs at that point. The learner SEES millions of sessions (diverse own states: position, drawdown, life); the budget is the same as B's.
3. Memory: do not store 4·10⁹ transitions. Per decision point, keep the shared market features once + a reservoir of K = 64 transitions (own state, action, reward, next-point id), filled by reservoir sampling across runs (= uniform over runs at that point) ≈ 90k × 64 × ~40 B ≈ 0.25 GB per seed.
4. Compute: batched policy forward per decision point over all live envs (alive × 47 → 64 → 64 → 5, f32 SIMD). No scale-down fallback: measure on a 10k-start sample; if the full projection is too slow, the fix is engine speed — send the measured numbers (µs per env-step, projected hours) to the coordinator and me.
5. Leak guard unchanged: a transition enters the reservoir only once its reward is realised < T; noise-after-t test on the policy.

## Checklist vs owner words (from now on the first item of every review)

- 1 millions of runs: CONFLICT. I kept the RND / PLACEBO nulls at 1,214 start points («a few thousand»). Fixed: the nulls run from every decision point too (RND 200 seeds × ≈ 90.8k ≈ 18 M runs ≈ 30 min on one core at the 100 µs target, a few minutes on 7 cores). B, A and the 128 candidates were already dense.
- 2 never forget: OK. Old rows are subsampled 1-in-4 with weight 4, not dropped; the 20k cap was rejected.
- 3 speed = fix the engine: OK. Run-speed gate ≤ 100 µs; no scale-down fallback (the RL fallback was withdrawn).
- 4 all cores: OK. B runs with --threads / --procs 7.
- 5 one direction: OK. RL paused; no RL reviews.
- 6 no handicaps: OK. 4 ms, exact book, no +1 bps, no worse-of; measured fill bias 0.58 bps not applied. The event spacing (1 s per type, 250 ms global) limits decision count, not fills; kept.
- 7 HOLD target, not a gate: OK.
- 8 questions to the critic: OK.
- 9 data checked before heavy compute: OK. Fill-bias and event counts in the build pass, 10k-run speed sample before the full launch. Add: the executor's sanity table + smoke before the fit.

## Re-decisions after the coordinator checklist check (09:03 UTC)

(a) Fit subsample WITHDRAWN (rule 3: speed from the engine, never by cutting data). Every refit uses ALL closed rows < T_r, weight 1; remove RECENT / 1-in-4 from tk965_fit.py and log it in Deviations. Engine levers that leave the data intact: keep 7 processes × n_jobs 1 (measured best); build each refit's Dataset with reference = the previous fit's Dataset (bin edges from rows < T_prev < T_r, leak-safe, no re-binning); start fits per model as soon as its labels exist. Measured full-history cost ≈ 2.2 s / fit → ≈ 4 h on 7 cores; report the measured time.
(b) The ×2 event rescale STAYS: it is needed for correctness, it is not a cut. At 0.30, E7 fired 2.30 M times in 425k s = 5.4 / s, i.e. in every second of the pump; after the 1 s spacing it became a 3.3-s clock that made 68 % of all decisions (129k). That is a timer, not «a significant event» (the owner's «ивент дривен»). Neighbouring E7 points 3.3 s apart with holds of 5–60 min share > 98 % of their label path, so 129k near-duplicates carry no more information than the ≈ 1,400 independent 5-min windows of 118 h. The rule was pre-registered and applied before any outcome. Rule 1 holds: 90.8k start points × (B, A, 128 candidates) ≈ 11.8 M runs.
(c) Dense nulls: your handoff @ 584917893 still says RND / PLACEBO at 1,214 starts. Update the plan: nulls from every decision point (RND 200 seeds ≈ 18 M runs), per my checklist message.

## Fit scheme ×10 (08.12, owner «почему так долго?»)

1. Continue boosting, not refit from scratch: first fit = 150 trees on the first 200 closed labels (unchanged); each refit = init_model = the previous booster, +m = 10 new trees trained on ALL closed rows < T_r (full history, weight 1, same lr 0.05 / leaves 15 / min_child 40 / subsample 0.8 / colsample 0.8 / λ 1 / seed 965). The ensemble grows (≈ 150 + 10 × 172 trees at W end): learning never stops, nothing is dropped. Cost per refit ≈ 10/150 of a scratch fit → ≈ ×12 (estimate).
2. Binning once: each refit's Dataset uses reference = the previous refit's Dataset (bin edges from rows < T_prev, leak-safe); free_raw_data=False; no re-binning. The 142 models share one feature matrix X per refit time: build the X slice once and pass a label vector + row mask per model (rows whose label for that template closed < T_r).
3. Parallelism unchanged: 7 processes × n_jobs 1 (measured best). PLACEBO uses the same scheme on permuted labels.
4. Gate before use, measured on FIGHT (data already there): refit ONE model (the A template, long) both ways over the whole FIGHT schedule. Report (a) seconds per refit scratch vs warm; (b) Spearman of warm vs scratch predictions on the decision points of each refit interval (median and min over intervals); (c) prequential error (MSE of predicted vs realised R on the next interval) warm vs scratch. Accept if speed ≥ ×10 AND prequential MSE not worse than scratch by > 2 %; else m = 20 and re-measure. Then refit all FIGHT models with the warm scheme too (≈ 30 min, estimate), so the FIGHT end state carried to EVAA / POWER comes from the same algorithm; the FIGHT verdict stays on the scratch fit per the protocol, and the warm FIGHT is reported next to it.
5. Log as an amendment (prereg) before any EVAA / POWER fit.

Update to my fit-scheme message (coordinator / owner order «ты даун?»): the scheme applies to FIGHT NOW, not only to EVAA / POWER. Same learning content: full-pump history, weight 1, same cadence (≥ 200 new closed labels AND ≥ 30 min), same hyper-parameters; only refit-from-scratch → continue boosting (+10 trees on all closed rows < T_r per refit) + Dataset reference reuse + one shared X slice for the 142 models.
Measure on the 4 h smoke slice: seconds per refit scratch vs warm for all 142 models (+ placebo); Spearman of predictions warm vs scratch per interval. Projection to FIGHT: cost per refit ∝ rows × trees, so FIGHT warm ≈ (measured warm/scratch ratio) × the running fit's measured total; add the Dataset build per refit (∝ rows) separately from your smoke timing. If projection + build ends before the running fit (≈ 14:20 UTC), stop tk965-fit and run warm; write the amendment (prereg; no B outcome has been seen) before the warm fit starts. The FIGHT verdict then uses the warm fit. Speed numbers to the coordinator and to me.

## Fit at maximum speed (owner «нужно не в 10 а максимально»)

Stage 1 (now): continue boosting (+10 trees per refit on all closed rows < T_r) + one binned X per refit shared by all 142 models + PLACEBO (Dataset reference reuse, free_raw_data=False). Pick m by the gate (Spearman vs scratch, prequential MSE within 2 %). Use the LightGBM C API or keep the Booster in process across refits (no per-fit process spawn, no Dataset rebuild from pandas). Measure seconds per refit and project FIGHT wall time; if it ends before ≈ 14:20 UTC, switch.
Stage 2 (engine, after stage 1 ships): Rust GBM inside src/pump (one modular system): the binned u8 matrix stored once and appended as labels close («compute only what changed» = bin only new rows); ONE pass over rows per tree level builds the gradient histograms of ALL 284 models at once (memory read once instead of 284×), histogram subtraction, row chunks over 7 cores; same algorithm (leaf-wise, 15 leaves, min_child 40, λ 1, bagging 0.8 / colsample 0.8 seeded, lr 0.05). Gate: on the smoke slice, Rust vs LightGBM predictions Spearman ≥ 0.99 per model and prequential MSE within 1 %. Report µs per tree per model and FIGHT wall time.
Not allowed (changes content): row caps, subsampling of old rows, GOSS, fewer models by merging templates.

## Equivalence gates for the fast fit / fast runs (08.12)

FIT, stage 1 (continue boosting vs scratch LightGBM), on the smoke slice or the first ≥ 20 refits of FIGHT, 3 models (A long, A short, one trailing template) + their PLACEBO: per refit interval, Spearman of predictions warm vs scratch (median, min) and prequential MSE warm / scratch. PASS if median Spearman ≥ 0.9 and MSE ratio ≤ 1.02.
FIT, stage 2 (own all-models engine vs LightGBM with identical trees config): same 3 models, Spearman ≥ 0.99 median (≥ 0.97 min), MSE ratio ≤ 1.01; plus the predictions file is complete (every decision × model has a value from a fit < t — assert count).
RUNS (fast session engine vs the current runs code): on the same decisions + predictions, the 1,214 five-minute starts for B and A: trade lists identical (entry / exit time, price, kind, $ to 1e-6) and per-run $ identical; then µs per session on 100k dense starts. PASS = 0 mismatches.
Speed numbers in the same message: per stage before → after, measured, and the projected FIGHT wall time for fit + 11.8 M sessions.

## Fit stage-1 gate (fbf6c1a9d) — FAIL

1. Now (exact, no gate needed beyond the completeness assert): in-process LightGBM scratch fits with Dataset reference reuse — your measured 2.0 s/refit (vs ~5 s in the stopped fit). Projection: 284 models × 173 refits × 2.0 s / 7 cores ≈ 3.9 h — report it.
2. Exact model-count cut: models whose label vectors are IDENTICAL on every decision point (e.g. k_tp only matters for the bracket) are fitted once. Count the distinct label vectors among the 142 (+ placebo) and report.
3. Stage 2 = the own all-models engine (scratch semantics: fresh 150 trees per refit, bins shared, one row pass for all models' histograms, 7 cores). Gate as fixed: Spearman ≥ 0.99 median vs LightGBM, MSE ratio ≤ 1.01. Report µs per tree per model and the FIGHT projection.
No long run before the 12:00 UTC numbers (owner).

Critic note on the coordinator's quick win (one binned Dataset built once + subset): bin edges built on ALL FIGHT rows use the future distribution (a leak, mild but real), and the result is not identical to the scratch fit, whose edges come from rows < T_r. Allowed variants: (a) edges fixed from rows < T_0 (first fit) and every later row binned with them — leak-free; or (b) edges recomputed from rows < T_r every 10th refit, subset in between — leak-free. Either one is judged by the stage-2 bar (Spearman ≥ 0.99 median, MSE ratio ≤ 1.01 vs the current scratch), not by «identical». Long-lived worker per core, no per-call construction — fine.

Critic: exact scratch PASS (predictions identical, diff 0) but the gain is ~2 % (2.07 → 2.03 s/refit): the per-call fixed cost was not the bottleneck; tree building on ~49k rows is. No exact dedup possible (142/142 distinct). Projection 3.6 h stands. The only lever left within equal content is the stage-2 own engine (all models per row pass, shared bins). Bar unchanged: Spearman ≥ 0.99 median, MSE ratio ≤ 1.01.

Critic check of «×10 only via Rust GBM»: NOT supported — realistic ×2–4 (reasoned, not measured). A tree on ~49k × 0.8 rows × 38 cols with 14 leaf-wise splits is ≈ 3 M histogram adds, 150 trees ≈ 0.45 G adds ≈ 0.4–0.5 s of raw work vs 2.0 s measured, so ~×4 is the ceiling from removing LightGBM overhead on small data. Multi-model sharing helps only the root histogram (after the first split each model's partitions differ; 284 gradients per row SIMD) → ≈ ×1.3–1.5 on top. Incremental histograms across refits do not hold: gradients change every tree. Exact levers: (1) force_row_wise / force_col_wise = true — same model, skips LightGBM's per-call auto-test, try now (minutes); (2) more cores: Sofia's 8 cores would give ≈ ×2 (3.6 h → ~1.8 h), but it is a build box (В-101) — owner's call; (3) nothing else exact (142/142 distinct label vectors, cadence and history fixed).

Correction to my lever (1): force_row_wise is already in (c94b60f18, measured −18 %, identical), so it is inside the 2.03 s/refit. Exact levers left: the own engine (≈ ×2–4, reasoned) and more cores (Sofia ≈ ×2, owner's call). Projection now 3.6 h on 7 srv cores.

## Runs gate (75c6cb04b)

Critic, RUNS gate (75c6cb04b): PASS with 2 conditions. 0 mismatches on 1,707 trades and every run-$, dense 40/40; a missing price field is covered by $ to 1e-6. Speed: B ≈ 320 µs and candidates ≈ 250 µs miss my 100 µs target, but the wall time is what counts: 90.8k × (B 320 + A 25 + 128 × 250 µs) ≈ 2,940 s on one core ≈ 7 min on 7 cores for 11.8 M sessions; accepted. Conditions: (1) when the FIGHT predictions exist, repeat the old-vs-new compare on the full 1,214 five-minute starts for B and A (≈ 1 min, covers deaths / frame switches / liquidations at scale) before the dense run is reported; (2) port RND and PLACEBO to the dense engine (≈ 18 M RND sessions ≈ 13 min on 7 cores at ~300 µs) — the nulls must be dense (checklist rule 1).

Correction (critic): my «≈ 7 min» for 11.8 M sessions was wrong. It used smoke µs over 4,901 decisions, but a session runs to W end, so cost ∝ remaining decisions (≈ ×18 on FIGHT) → ≈ 53k core-s ≈ 2.1 h on 7 cores (executor estimate; I agree). The fix is algorithmic and underway: a life is fully set by (start decision, frame chosen at that moment), so each life is computed once (memo) and a session = a chain of memoized lives. Total cost ≈ Σ distinct lives' trades, not sessions × remaining. Ask for the measured µs per session after the memo.

Critic on the fit levers: (b) PLACEBO only for the templates B actually trades. This is not a cut, it is the definition (PS-1250 §5: «placebo series computed for each frame B actually used»; B's frame schedule comes from real shadow scores). Order: real fit → B real runs → the set of templates B used → placebo fits for those only. Dense placebo sessions keep rule 1 (rule 1 counts sessions, not models). A random 20 is NOT valid. Saves up to ~half of the fit time (placebo is ~45 % of it). (c) Lazy real fits — no gain: the 142 real models are exactly the templates of the 128 candidates + A, and every candidate's shadow stream consumes its prediction at every decision. (a) max_bin 63 / 31 changes the model slightly, not the data content; allowed only if the bar passes (Spearman ≥ 0.99 median, MSE ratio ≤ 1.01 vs scratch 255) and logged as an amendment; measure first.

Critic answer (already sent once): (i) valid, (ii) not. PLACEBO follows B's frame schedule (PS-1250 §5: «placebo series computed for each frame B actually used»), so the frame chosen at each life start comes from REAL shadow scores and PLACEBO only swaps that frame's model for its shuffled twin. A PLACEBO session can then never pick a template B did not use, and the B − PLACEBO pair isolates the model signal with the frames held equal. The set = union of templates over ALL lives of ALL dense B sessions (known after the real B runs); fit placebo twins for that union only. If the code re-chooses frames from placebo shadow scores, change it to B's schedule and log the clarification as an amendment. If the union is near 142, there is no saving — report the union size.

## PLACEBO amendment (PS-1257, prereg, 08.12)

Critic wrote Amendment 7 (amends PS-1251 §7, before any B / PLACEBO outcome). Found in code: PLACEBO chose frames from its own placebo shadow scores (`sc_pl`, `src/pump/cli.rs` dense nulls and reference variants) — against PS-1250 §5. Fix: frame at every life start = F*(t) on REAL scores; only the frame's model is swapped for its permuted twin. Placebo fit set S = image of real F*(t) over W ∪ {A}, not the union of B's lives: deaths fire between decision points (`fast.rs` `chooser.pick(te)`), so a PLACEBO life can start at a time no B life started at; S covers every possible pick, and it is known from shadow streams alone (before any B session). Asserts: PLACEBO picks ∈ S; B's union U ⊆ S; placebo file complete for S. Report |S|, |U|, models fitted, time saved.

## Speed levers 2 / 3 / 4 (owner «с критиком все», 08.12)

- 2 own Rust GBM: GO for the gate only (smoke slice, 3 models, Spearman ≥ 0.99 median / ≥ 0.97 min, MSE ratio ≤ 1.01, count assert). The running FIGHT fit is not stopped; FIGHT real and placebo both stay on LightGBM (B − PLACEBO = same engine). PASS → engine for EVAA / POWER (real + placebo), prereg amendment first.
- 3 life memo: GO, exact. Key = (variant preds, exact life start ns incl. deaths between decisions, frame, pause); session outputs (Σ $, lives, first death, max_dd from global peak, eq_hourly) composed from stored life paths; RND memo only with per-(seed, decision) draws. Gate 0 mismatches: 1,214 starts B and A + 10k random dense starts for every variant.
- 4 B runs before the last models: NO-GO for sessions on a partial model set (F* is argmax over all 128 candidates); GO for overlap of model-independent work (pass, labels, tables, shadow streams of final models, A dense) on idle cores, fit keeps CPU priority, srv RSS < 40G.

## RND keyed draws (08.12, executor question after memo 8058108ee)

Allowed as a prereg amendment by the executor: RND draws = splitmix64(seed, decision, tag), separate «enter?» / «side» tags, hour matching unchanged, 200 seeds. Reason: B's dense sessions share one policy's actions and are correlated; per-session RND streams make sessions independent, the per-seed mean too tight and RND p95 too easy to beat (false+ risk). Gates: keyed memo vs keyed no-memo 0 mismatches on 10k; the 1,214-start reference uses the same keyed draws (else realized rate / long share per hour vs target). Memo smoke (0 mismatches) accepted; the 10k gate on srv still due before any dense report.

## Dense projection after the memo (08.12)

The 5–10 min projection for ≈ 14 M sessions comes from smoke µs: not valid for FIGHT. `run_dense` (fast.rs) simulates each session's first life in full; only lives after a death share memo nodes. Cost ≈ Σ first-life work (90.8k distinct per variant) + distinct after-death nodes. On the 4 h smoke slice first lives are cut by the slice end; on FIGHT (118 h) they can be up to ×18 longer. FIGHT number = measured on 10k random FIGHT starts per variant once real preds exist; worst case (rare deaths) ≈ 2.1 h. `run_dense` has no eq_hourly: compose it or state its absence in the report.

## Are the 142 templates relevant to the pump? (owner «ты уверен что эти 142 варианта релевантны?», 08.12)

Measured (`tools/pump/tk965_swings.py`, FIGHT mark 1-min closes, W = 106 h): HOLD +822 % (peak +880 %, end −5.9 % from peak). 1 R (k_sl 1) = σ5: median 2.26 %, p90 4.61 %.

| zigzag | legs | duration median / p90 (min) | size median / p90 | in-leg retrace median / p90 | retrace > 2 R | legs ≤ 60 min |
|---|---|---|---|---|---|---|
| 3 % | 400 | 8 / 33 | 6.1 / 14.2 % | 0.9 / 2.4 % | 5 / 400 | 387 |
| 5 % | 191 | 19 / 66 | 10.5 / 22.0 % | 2.3 / 4.4 % | 11 / 191 | 163 |
| 10 % | 67 | 36 / 221 | 16.9 / 31.8 % | 4.7 / 8.8 % | 19 / 67 | 40 |
| 20 % | 13 | 238 / 727 | 37.9 / 130.6 % | 15.7 / 16.9 % | 12 / 13 | 2 |

Verdict: the 142 are relevant for the 3–10 % swings (legs of 8–36 min; a ≤ 60-min hold covers the whole leg in the median), NOT for the pump's big swings: the 13 legs ≥ 20 % last 4–12 h and retrace 16–17 % inside the leg, so H ≤ 60 min exits them and a 1–2 R stop (2–9 %) is hit in 12 / 13; the label clip ±3 R also caps a 38 % leg at 3 R. Missing: long holds without a fixed take. Add (prereg amendment, before any B outcome): exits trailing / partial / timeout-only × entries full / split-2 / split-3 × k_sl {2, 4, 8} × H {4 h, 12 h, W end} = 81 templates × 2 sides = 162 extra models; label clip ±10 R for them. Extra models only — the running 142 are untouched (independent per-template fits on the same features); labels for the new templates from the pass; candidates: 128 more frames drawn with seed 966 from the new templates' frame space, added to B's pool (one procedure, 256 candidates). Known limits stated in advance: a 12 h label closes 12 h later (first fit and eligibility late, ≈ 9 independent outcomes per 12 h template on W); an 8 R stop (median ≈ 18 %, $270 on a $1,500 unit) is close to the $300 death.

## Redesign to the owner's idea (owner «собрать рычаги с того что есть на пути а не зафреймить говном типа "выход по времени"», 08.12) — proposal, no launch

The 162 long-hold templates are on HOLD (coordinator). Proposal:
1. Label = forward swing from t: from the price at t, follow the path until it reverses by x from its running extreme; label = signed move from t to that extreme, in σ5 units (direction + size), closed at the reversal time (usable at T only if the reversal < T, assert). Scales x = k · σ5, k {1, 2, 4} (σ5 median 2.26 % → ≈ 2.3 / 4.5 / 9 %, matching the measured 3 / 5 / 10 % zigzag; σ-scaling transfers to EVAA / POWER). No time exit, no fixed stop / take.
2. One LightGBM regressor per k (3 models + 3 placebo twins), same features «на пути» (book, trades, liquidations, OI, funding, premium, zigzag state), whole-pump forward: refit at ≥ 200 new closed labels AND ≥ 30 min, all closed rows < T_r, weight 1. Censoring stated: long swings close later, so recent rows lack the longest swings — inherent, reported.
3. Position rule at every decision point: enter / hold / flip / flat by the predicted remaining swing: long if pred ≥ θ_in, short if ≤ −θ_in, exit (or flip) when the prediction for the held side falls below θ_out (hysteresis, θ_out < θ_in, saves round-trip costs). Exit = the model says the remaining swing is gone. Only death ($300 drawdown) stays. Own P&L is not a model feature (the market label does not depend on it and it would make models run-specific); it acts through death and the hysteresis; an own-state policy is the later RL arm.
4. Frame (carried to the next pump) = (k, θ_in, θ_out, size by confidence) — a small grid, e.g. 3 × 3 × 3 × 2 = 54, ALL evaluated as candidates (no draw), chosen forward by the S1 shadow score at each life start as now; nulls, PLACEBO (PS-1257), RND keyed, dense sessions from every decision point (≈ 90.8k × 54 ≈ 4.9 M + nulls; checklist rule 1 holds).
5. The running 142 fit: not needed. Its predictions are forward and leak-safe, so they could later be stacked as features (one more arm), not in the first version; stopping it frees all 7 cores (rule 4) — coordinator's call.
6. Cost: fit 6 models vs 284 (≈ 6 × 173 refits × ~2 s ≈ 35 core-min ≈ 5 min on 7 cores, estimate); labels = one O(n) pass per k; sessions: the position path of a frame depends only on time until a death, so the memo collapses sessions to near one stream per frame. Engine work: a swing-label kind + a prediction-following policy in fast.rs. Needs a prereg amendment replacing the template menu (amend2 §4–5) before any outcome.

## Full action spectrum (owner «мне нужнен вообще весь спект … всё что у нас есть короче и до чего можем дотянуться», 08.12) — proposal, no launch

Principle: every lever = a change of the target position or of a resting order, decided at every decision point. Two layers. (1) Shared MARKET models — labels are market outcomes only (independent of any run), computed once, fitted once per refit for all runs, leak-safe by label close time (< T_r, assert). (2) DECISION layer per frame — for each candidate action the expected value from the market predictions minus costs (fees, slippage, funding carry to the next settlement); pick the best; frame = risk parameters. RL on own state = the later arm (В-265 rule 5).

| lever | decided by | market label (shared, forward) |
|---|---|---|
| enter / flip / flat, direction | EV of the forward swing vs θ_in / θ_out (hysteresis) | forward swing to an x reversal, x = k·σ5, k {1, 2, 4} (3 models) |
| add / reduce, multiple entries and exits | target size = f(EV, confidence), 0–3 units; partial = step down | same + first-touch below |
| trailing stop / trailing take, stop distance | distance with the best EV at each decision, re-set every decision | first touch ±a before ∓b, a, b ∈ {0.5, 1, 2, 4, 8}σ (5 classifiers per side) + adverse excursion before the swing extreme (3) |
| limit vs market, where to rest | EV of rest at δ {0, 0.5, 1}σ until the next decision vs market now | fill before the next decision (trade-through at 4 ms) + move after fill (6) |
| leverage | units × isolated margin: max leverage whose liquidation distance > predicted adverse p90; frame cap | adverse-excursion models |
| funding | feature + carry cost in EV; hold-through-settlement choice | none (rate known before settlement) |
| book, liquidations, OI, trades | features | — |
| own P&L / distance to death | v1: death only; v2: RL arm on own state | — |

Learning forward: same cadence (≥ 200 new closed labels AND ≥ 30 min), all closed rows < T_r, weight 1, PLACEBO twins (PS-1257 logic: frame schedule from real scores). Frame carried to the next pump = the decision parameters (θ_in, θ_out, k-mix, size map, leverage cap, rest δ preference) + the shadow scores as the starting choice; the market models relearn from zero on the new pump (memorised levels are not carried).
Computed once: pass, features, all labels (first-touch index), ≈ 25 market models + 25 placebo, predictions per decision; then per frame an ACTION TABLE over (decision, position level −3…+3). If decisions depend only on (market, position level) and not on life equity, a session = following the table + fills + death → paths merge once flat, memo collapses sessions to ≈ one stream per frame.
Cost (estimate from measured 2 s/refit/model): fits 50 × 173 × 2 s / 7 cores ≈ 25 min (vs 3.6 h for 284); tables 54 frames × 90.8k × 7 levels ≈ 34 M entries, seconds; sessions ≈ 4.9 M + nulls, minutes after the memo (measure on FIGHT, not smoke).
The running 142 fit: their forward predictions are leak-safe → usable as stacked features (one block) if they finish; v1 does not wait for them. The 142-template menu itself is replaced.
Checklist В-265: 1 ✓ (≈ 4.9 M sessions, every decision point); 2 ✓ (no split, whole pump); 3 ✓ (25 models vs 284, tables); 4 ✓; 5 ✓ (EV rule = LightGBM + frame; own-state levers → RL arm later — the owner's «own position P&L» is partly deferred, state it); 6 ✓ (4 ms, exact book; limit fills by trade-through, no extra handicap); 7 ✓; 8 ✓; 9 sanity + smoke on the new labels first; 10 ✓ (no long op before the fits are ≈ 25 min).

## Self-attack of the full-spectrum proposal + redesign without presets (owner «а без заготовок то есть и модель сама должна выяснить все. верно?», «прогоняй критиком выглядит хлипко», 08.12) — proposal, no launch

Answer to the owner's question: yes. A model that itself finds sequences, leverage, trails and adds is a learned policy (value learning / RL) on top of the LightGBM market predictions — the owner's own third arm («лайт + рамка + рл», В-265). The EV-formula arm is dropped: it was a hand-made decision rule with tuned thresholds.

| preset left in the previous proposal | replaced by |
|---|---|
| EV formula for each action | learned action value Q(state, action); reward = Δ session $ after fees, slippage, funding; episode = life until death (undiscounted — the session expectancy IS the owner's goal) |
| θ_in / θ_out hysteresis | none: switching costs are in the reward, Q learns when a flip pays |
| size map, unit caps 0–3 | action = target exposure (fine steps, ±max the margin allows); only the exchange rules and death bound it |
| leverage from a formula | part of the action (margin per position); isolated liquidation simulated exactly |
| σ-grid for trail / stop / rest distances {0.5…8} | continuous distances in the action, chosen from distributional market predictions: quantile LightGBM of forward max favourable / max adverse excursion and of the price range before the next decision (q 0.05…0.95), interpolated → any distance has a predicted hit / fill probability |
| swing scales k {1, 2, 4} | kept only as INPUT features (several horizons; the policy weighs them), never as a decision rule; the decision horizon comes from Q (to death / W end) |
| the frame (54 parameter sets) | the frame = the policy / value weights + the market models' last state at pump end; the next pump starts from them and keeps learning («опыт через смерть»: each death is a terminal transition with its loss) |

Learning forward, no leaks: at clock t the learner trains only on simulated sessions over market data < t, with rewards realised < t (assert); millions of sessions over the past segment = the owner's «несколько милионов прогонов», generated incrementally (each new market segment gets K = 64 fresh trajectories per decision point; old trajectories stay in the replay — nothing forgotten). Update rounds at the existing cadence (≥ 200 new decision points closed AND ≥ 30 min). Dense evaluation: from every decision point, each run uses the policy version active at its clock time.
Computed once: pass, features, labels and ≈ 20 quantile market models (+ placebo twins), predictions per decision. Per run: the policy forward (batched, SIMD) + exact fills + death.
Cost on FIGHT (reasoned at FIGHT scale, measure before launch on a FIGHT-length slice, not smoke): market models ≈ 20 × 173 refits × 2 s / 7 cores ≈ 16 min (measured 2 s/refit/model); dense evaluation ≈ 4·10⁹ policy evaluations per seed ≈ 3·10¹³ MAC ≈ 10 min per seed per core (earlier reasoned figure) → 5 seeds on 7 cores ≈ 10–15 min; training ≈ 200 rounds × 50 steps × batch 4,096 — minutes. Total < 1 h (estimate).
Biggest risks and checks: (1) simulator exploitation — a policy with free limit placement finds fill holes. Limit fills = trade-through of the level AND the queue ahead from the book snapshot at placement consumed by traded volume (this is the exact book, not a handicap; touch fills are forbidden); report the share of P&L from limit fills and from liquidation-edge leverage; audit the top-50 trades by hand against ticks. (2) Too few independent outcomes in one pump (≈ 13 legs ≥ 20 %, 67 ≥ 10 %): forward-only evaluation, PLACEBO (market predictions permuted in time inside each fit set, same RL), keyed RND, block bootstrap by 4 h, RL seed spread (5 seeds — a result only if all seeds agree in sign), and the transfer to EVAA / POWER from the carried frame — FIGHT alone is labelled «one pump». Baseline without presets as the design: greedy on the median predicted forward return (a NULL, not the design) to show what Q adds.
Order: LightGBM market layer first (the 142-template fit is not used: its targets are the preset brackets; its predictions could only be extra inputs), then RL on top — ONE direction (rule 5); RL alone without LightGBM is deferred.
Checklist В-265: 1 ✓ millions of sessions in learning and evaluation; 2 ✓ whole pump, replay keeps all; 3 ✓ < 1 h reasoned, measure first; 4 ✓; 5 ✓ one direction (LightGBM + RL = the owner's design now, «модель сама должна выяснить все»); 6 ✓ 4 ms, exact book, queue from the book (needed against exploitation, not an extra handicap); 7 ✓ HOLD target; 8 ✓; 9 sanity + smoke + exploit audit before any verdict; 10 ✓.

## Amendment 8 draft review (cae8b2d62, 08.12)

Critic on amendment 8 DRAFT (cae8b2d62): PASS WITH 7 FIXES — lock as prereg only after they are in the text.
Checklist В-265 first: 1 ✓ (≈ 29 M training rollouts + dense eval from every decision point) · 2 ✓ (all rows, reservoir keeps the whole pump) · 3 ✓ only with F5 / F6 (no cut of seeds or starts) · 4 ✓ · 5 ✓ (one direction: LightGBM + RL) · 6 ✓ with F2 (the "first opposite trade" fallback is a free fill, a hole) · 7 ✓ · 8 ✓ · 9 ✓ (sanity + smoke + FIGHT-length speed) · 10 ✓.
Rulings: (a) 19 quantile models + 19 twins PASS. (b) policy inputs = 19 preds + 4 context + own state PASS (clean PLACEBO); state the bottleneck; raw features only by a later amendment. (c) Branching Dueling DDQN, γ = 1 per life PASS with F4; exposure cap FAIL → F1. (d) K = 64, 32 steps, ε 0.2 PASS with F4. (e) RND 40 seeds FAIL → F5 (200); greedy-median PASS. (f) ladder $9,000 → F2. (g) no 1 s gap PASS (exchange order-rate limits are not binding at the 250 ms decision spacing; note it).
F1 cap: $4,500 is a preset and makes leverage empty (with a fixed notional, higher L only moves liquidation closer → the policy learns L = 1, «плечи» is not a lever). Bound = account capital ($1,500, the protocol's 3 × $500 margin) × the exchange max leverage of the tier; exposure = a fraction of that bound on a fine grid including small sizes (e.g. 0, ±1/64 … ±1, log-spaced); L = notional / margin is then a real lever. Death $300 unchanged.
F2 fills beyond visible depth: no fill at "the first opposite-aggressor trade" for the remainder. Either the stored ladder covers ≥ the max notional per side, or the unfilled remainder consumes subsequent opposite-aggressor prints by their volume at their prices (no print reused by two of our orders). Report the share of $ filled outside the ladder.
F3 "keep" option in the stop, take and limit dimensions (keep the resting order and its trailing best price). Without it a fixed stop at an entry or breakeven level cannot persist, and a trailing stop's best price resets every decision point.
F4 value propagation: 1-step TD with γ = 1 over lives of thousands of decision points does not propagate in 200 rounds × 50 steps. Targets = n-step returns along each rollout (≤ 32, cut at the first exploratory action — Watkins), bootstrap from the target net; gradient steps per round ≥ one pass over that round's new transitions (≈ 200 points × 64 × 32 ≈ 410k → ≥ 100 steps × 4,096; measure). Sanity adds Q calibration: predicted V vs realised 32-step return on evaluation states, by round.
F5 RND 200 keyed seeds (rule 3: fix the engine, never cut). RND / LONG / SHORT / MOM / MR / greedy-median are state-free target rules: after the first decision all sessions of a seed share the trading path, so compute one stream per seed + an exact per-session death chain (death = stream drawdown from the life's peak, rejoin by the actual fills after the death). Cost ∝ deaths, not sessions × length. Gate: 0 mismatches vs the plain engine on 10k starts.
F6 RL dense-eval cost: my earlier «10–15 min» was too low. 90.8k starts × ≈ 45k remaining decisions × 5 seeds ≈ 2·10¹⁰ policy steps ≈ 45–60 min on 7 cores at ~1 µs/step (reasoned). Measure on a FIGHT-length slice; if > 1 h → engine fix (batched f32 SIMD over all live sessions per decision point), no cut of starts or seeds.
F7 trial count: no hyper-parameter (net, lr, ε, K, rollout length, grids) changes after any outcome of this design; any change = a new amendment and a counted trial.

## PS-1258 §1–§2 implementation rulings (08.12)

Critic on PS-1258 §1–§2 implementation: all three ACCEPTED.
1. Bins per fit on its own rows < T_r (LightGBM default): ACCEPT as a logged deviation. Reason = the constant features 29 / 31 / 35 in the first 200 rows (first-set edges would forbid splits on liquidations and funding forever); leak-free, same for the placebo twins. The smoke pinball (10/19 vs 7/19) is NOT the reason and must not be cited as one. Include the per-fit Dataset build time in the FIGHT fit projection.
2. S_k = first passage of ±k·σ5 from p0 sets the direction, then that side's extreme until a k·σ5 reversal; label p0 → extreme; close = reversal print; no first passage or no reversal by W end = censored: ACCEPT (it is the zigzag leg from t; the symmetric reading is degenerate). State in the card that |S_k| ≥ k·σ5 by construction.
3. U_nd / D_nd = 0 with no print before the next decision (46 / 90,781), flagged; after W end = censored: ACCEPT.
Log 1–3 in Deviations of kb/task/TK-965.md (no new prereg section needed: these are readings of §1–§2, not changes).

## rl2 rulings (c394ef6f9, 08.12)

Critic rulings on rl2 (c394ef6f9), before the full run:
1. VALUE DIVERGENCE = our code / the learner, not the design. Two causes: (i) Q = V + Σ_dims (A_d − mean) with a greedy target over 5 heads adds five max-biases per bootstrap, and with γ = 1 they compound; (ii) my Watkins cut with ε 0.2 on each of 5 dims keeps no exploration on only 0.8⁵ ≈ 33 % of steps, so targets are cut after ≈ 1.5 steps: in effect 1-step TD with γ = 1 — slow propagation that feeds the bias.
   FIX (both): (a) YES — the published BDQ form: per-dimension Q_d = V + A_d − mean(A_d); target y = r_n + mean_d Q_d^target(s', argmax_d Q_d^online(s')); Huber loss per dimension on Q_d(s, a_d) vs y. (b') instead of (b): exploring starts — ε 0.2 per dimension on the FIRST action of each rollout only; steps 2–32 greedy (policy of that round) → full n-step returns to 32 steps or death, bootstrap at 32 / W end, no cut needed. (b) as proposed REJECTED: ending flat does not make the future value 0. (c) REJECTED: the divergence is upward; a lower clip does not touch it.
   Record as amendment 9, prereg, before the full run. Not a counted trial: no full-run outcome exists, the fix restores the named method and is selected by the pre-registered calibration sanity (F4), not by $. State in the report that a 25k-point timing slice with a wrong leverage constant and a diverged learner was seen.
   GATE on the same 25k slice after the fixes, calibration only (do not print or read slice $): per round, mean predicted Q of the taken action vs realised n-step return on evaluation states — |bias| ≤ 0.25 × sd(return) over the last half of the rounds, and mean Q not rising monotonically across rounds. Fail → numbers to me; no tuning by $.
2. Tiers: CONFIRMED. Bound = $10,000 notional (tier 3 needs ≤ 5× → $7,500 max on $1,500, infeasible); L ≤ the tier max of the position notional; isolated liquidation with the tier's mm and cum amount. Rule nulls stay ±$4,500 at L 3 (margin $1,500, feasible); HOLD as locked.
3. Trailing take: your reading is REJECTED (a limit re-priced at best + τ fills only on a jump > τ, almost never — degenerate). Reading: trailing take(τ) is dormant until a print reaches p0 ± τ on the profit side (activation); after that it trails the best price at callback τ and closes the whole position by a reduce-only market order (+4 ms, taker) on a print at or through best ∓ τ (as an exchange trailing order with activation). This keeps it distinct from the trailing stop: it is a profit lock that is never active at a loss.
4. Greedy-median: add the R_60m q0.5 model + its placebo twin (labels already defined in §1; §6 names «median R_60m prediction»); used ONLY by greedy-median, NOT a policy input (the 19 stay). An implementation of the text, logged in Deviations; no amendment. Fit cost ≈ 2 extra models.
5. F5: ACCEPTED as satisfied by the generic exact merge (RND ≈ 4 s per seed on full FIGHT), provided the 0-mismatch gate vs --no-merge covers RND on ≥ 3 seeds × 10k starts.

## Owner «лимит позиции 5000. старт любой» (08.12)

Critic ruling on owner 08.12 «лимит позиции 5000. старт любой»:
1. Bound = $5,000 notional (replaces $10,000). Exposure grid = the same fractions of $5,000 (0, ±1/64 … ±1). $5,000 is inside Binance tier 1 (≤ $5k: max 20×, mm 2.5 %), so L ∈ {1,2,3,5,10,20} stays a real lever; with $1,500 capital, sizes above $1,500 need L ≥ notional / 1,500 (raised to the minimum feasible, counted, as now). Death $300 and capital $1,500 unchanged.
2. «старт любой» = the size of the FIRST entry (and of every later step) is free in 0 … $5,000: no prescribed starting size, no ramp-up, no forced scale-in — the policy picks. This is what the exposure action already does; nothing else changes. The other readings are already covered: start points = every decision point; capital is not «старт» (it is tied to death $300).
3. Rule nulls ±$4,500 at L 3 stay (inside $5,000); HOLD as locked.
4. Record items 1–3 in amendment 9 (prereg, with the BDQ / exploring-starts fix), owner words verbatim, before the calibration gate.

## Market-layer table (08.12): real worse than placebo on 15/19

Critic on the market-model table: real WORSE than its own placebo on 15 of 19 (pinball ratio 1.03–1.84) is not yet a market finding — our code first. Before the RL full run (in parallel with the calibration gate, minutes, no design change, F7 intact):
1. In-sample check: on the LAST fit set of 3 models (D_60m q10, U_60m q50, R_60m q0.5), pinball real vs placebo on their own training rows. Real must win clearly in-sample; if not → pipeline bug.
2. Planted signal: replace one label by a known function of one feature (e.g. label = 2 × feature 5 + noise), run the same fit / predict / next-interval scoring pipeline → next-interval pinball must beat the placebo by a wide margin. Fail → bug in row / feature / prediction alignment.
3. Alignment: for 20 random decision points, print the feature row used by the prediction at d, its fit time T_r, and the label close times of the fit rows (all < T_r) — and confirm the scored «next interval» rows are the ones the prediction file serves at those d.
4. Coverage of the PLACEBO twins (q10, q90). If placebo also under-covers (q10 0.18–0.33, q90 0.77–0.79) → shared cause (σ5 normalisation drifting as volatility grows, censoring of long excursions), not the features; if placebo covers ≈ 0.10 / 0.90 → the real models extrapolate on drifting features — list the top-5 features by gain and their next-interval vs fit-set shift (KS).
Pass 1–3 → the table is a genuine result: the market layer has skill only for the next-decision range (U_nd / D_nd 0.73–0.89), the rest extrapolates badly on one non-stationary pump. RL proceeds as locked (PLACEBO stays the clean null). Report it in the four cells as a false− candidate: 1 pump, whole-history equal weight (owner rule 2), σ5 units. Any fail → fix, rerun the fits, no trial counted.

## Market pipeline checks 1–7 (c4c0ee173): PASS

No bug: in-sample real/placebo 0.71 / 0.38 / 0.39, planted signal 0.554 of placebo (oracle 0.495), alignment bit-exact, σ5 at d exact, placebo assert in code; placebo coverage 0.10–0.125 / 0.87–0.915 vs real 0.18–0.33 / 0.77–0.79. The out-of-sample loss vs placebo is genuine: the real models extrapolate on slow, time-like features (24 h high / low distance and age, funding, time to funding, OI; KS 0.5–0.8). Cause INFERRED, not ablated. RL runs as locked (F7). After the locked run, an ablation without those features is allowed as a diagnostic, declared in advance as a counted trial, to confirm the cause — not to replace the locked result. In the report: market layer = skill only for the next-decision range; the rest = a false− candidate (one non-stationary pump, equal-weight whole history by owner rule 2, slow features).

## Market layer v2 order (08.12)

Critic ORDER (market layer v2 + RL timing), owner wants the run soon:
1. RL v1 (locked PS-1258 + amendment 9/10) starts on srv right after the calibration gate, current inputs — no wait. It stays the pre-registered result.
2. In parallel: market layer v2 as a NEW prereg amendment (write and lock it BEFORE any RL v1 outcome is read). Feature rule by type, not by measured KS (no look at outcomes): every level of a slow quantity → causal trailing-24 h z-score (x − mean₂₄ₕ) / sd₂₄ₕ, NaN until 2 h of history: funding rate, mark − index premium, OI level (if any), depth-vs-30-min ratios stay; distance to the 24 h high / low → in σ5 units (not %), age of the high / low → capped at 24 h and kept; time to next funding stays (cyclic, not drift); returns, flows, imbalances, liquidations unchanged. Same 19 + R_60m models, same params, cadence, all rows < T_r, placebo twins. Fit on Sofia's 3 cores (+ srv cores RL leaves idle).
3. Gate for v2 (pre-declared): next-interval pinball real/placebo median over the 19 < 1 AND q10 / q90 coverage within 0.05 of 0.10 / 0.90 for ≥ 15 of 19. Pass → RL v2 = the same locked RL procedure on v2 inputs (its own PLACEBO on v2 twins). Fail → report, no v3 without the owner.
4. Trial count = 2 RL arms (v1, v2), both reported in full whatever the outcome. With 2 arms, «works» needs condition (4) (RL − PLACEBO, 4-h blocks) at a 95 % lower bound instead of 90 % — for both arms; write this in the v2 amendment.

Correction (08.12): my v2 order put the fit on Sofia — wrong, Sofia was revoked by the owner («софию неберем не надо там прод лежит»). v2 fits on srv only, below RL v1 priority or after it. Checklist item 11 «srv only, Sofia off» added to В-265.

## Amendment 10 draft review (08.12)

Critic on amendment 10 draft: PASS with 1 fix — lock after it.
(a) z-score sampling FIX: decision points cluster in bursts, so an event-sampled mean / sd overweights burst minutes. Use a time grid: the feature's last value at each whole minute in [t − 24 h, t) (strictly before d); NaN until 2 h; sd = 0 (or < 1e-12) → NaN. f35 / f37 only — accepted (no OI level).
(b) f38 / f39 in σ5 units, f40 / f41 capped 1,440: PASS.
(c) coverage read over all quantiles (0.10 / 0.50 / 0.90 ± 0.05), ≥ 15 of 19: PASS.
(d) srv only, Sofia off: PASS.

## Calibration gate FAIL ruling (08.12)

Critic ruling on the PS-1259 calibration FAIL (no $ read; F7 intact):
Diagnosis: with γ = 1 and deaths rare inside 32 steps, Q is defined only up to an additive constant (Q + c satisfies the same Bellman equation; only the rare death terminal pins it). Any optimism left after Double-DQN / BDQ is carried into that free constant at each round → Q drifts upward (+0.47 / round), realised return stays ≈ 0. Syncing the target less often (a, d) only slows the drift; clipping to the realised range (e) is a data patch; γ < 1 (c) contracts only with a short half-life, which is a preset horizon and changes the owner's objective; Monte-Carlo to life / W end (b) is not learnable forward (the return is realised only at death / W end).
FIX = average-reward (relative value) learning — RVI Q-learning, n-step: y = Σ_{k<n} r_k − n·f + Q_tgt(s_n) (death: terminal, its loss in r, no bootstrap), with f = the mean over a reference set of states (4,096 states sampled from transitions closed < T at the round start; resampled each round) of the target net's greedy BDQ value per step — f converges to the average reward per decision point and removes the free constant. Same objective: maximising the average $ per decision point = maximising the session expectancy over the long horizon; no horizon preset, no discount. Everything else as locked (BDQ per-dimension targets, exploring starts, n ≤ 32, rounds, seeds).
New gate (same 25k slice, calibration only, no $): (1) n-step consistency — predicted Q(s, a) − V_tgt(s_n) + n·f vs realised Σ r over the same n steps: |bias| ≤ 0.25 × sd over the last half of the rounds; (2) no drift — the range of mean Q over the last half of the rounds ≤ 1 × sd(realised n-step return); (3) f vs the realised mean reward per decision point of the greedy steps in the round: within 2 × its standard error. Pass → RL v1 full run. Fail → numbers to me, no further change by $.
Record as amendment 11 (prereg) before the rerun, not a counted trial (selected by the pre-registered calibration sanity, no RL outcome read); same fix applies to RL v2 (PS-1261).

## PS-1262 FAIL ruling (08.12)

Critic ruling on PS-1262 FAIL: my text («mean … greedy value per step») was ambiguous — shared error, not only the brief. Proposal ACCEPTED with 1 change:
y = Σ_{k<n} r_k − n·ρ̂ + Q_tgt(s_n) − f_level; ρ̂ = Σ realised n-step returns / Σ n over the 4,096 reference transitions closed < T (rate from data); f_level = mean target-net greedy BDQ value over the same reference states (a shift c cancels for any n). Keeps n-step (F4); 1-step pure RVI rejected.
CHANGE at death: in the average-reward form a death is a RESET, not a terminal — the session continues with a fresh life (owner objective = session expectancy, lives continue). y = Σr (death loss included) − steps·ρ̂ + V_tgt(s_fresh) − f_level, s_fresh = flat, drawdown gap $300, no orders, market state at the death time. The death still costs its full $ loss in r; «no bootstrap» would value death like an average state.
Gate unchanged; (3) uses ρ̂. Add (4): f_level stays within ± 1 sd(realised n-step return) of 0 over the last half of the rounds (level pinned). Record as amendment 11a (prereg), same rerun on the 25k slice, no $ read; applies to v1 and v2.

## PS-1263 gate ruling (09.12)

Critic ruling on PS-1263 gate: LAUNCH v1 now (unit tk965-rl1, as locked, 5 seeds).
- The purpose of the gate (no divergence) is met: f_level pinned (4 PASS), ρ̂ matches realised (3 PASS), shift-invariance tested.
- (2) on raw mean Q is SUPERSEDED by (4) for the relative-value form: Q's level on evaluation states vs the reference states is not pinned by the method and legitimately moves with the market regime (relative values in a non-stationary pump); (4) is the level test. Not a threshold change: the quantity no longer exists in this form.
- (1) FAILS by a small margin (0.30 vs 0.25) — NOT relaxed, recorded as failed. It is a uniform optimistic bias (+0.136 per n-step window, the known residual max-bias), not drift. Launch anyway because the verdict is on realised $ only (sessions, vs PLACEBO with the same learner and bias, RND, rules): a Q bias cannot create a false+ in $; it can only make the policy worse → a false− risk, stated in the report.
- Full-run guard: write calib per round; if |bias|/sd > 1 or f_level leaves ± 1 sd(return) of 0 for 3 rounds in a row in any seed → stop that seed's run and report (no $ read).
- Deviations: (1) 0.30 > 0.25 failed, launched by the critic; (2) superseded by (4). Same rules for v2.

## Interim peek ruling (09.12)

Critic ruling on an interim peek at RL v1 (owner «А щас уже чета посмотреть можно? Предварительно»): ALLOWED. Everything is locked (PS-1258 … PS-1263, v2 = PS-1261), the run goes to the end whatever it shows, and nothing may be stopped, changed or re-launched because of it (only the calibration guard stops a seed). Under those conditions a read does not bias the result.
Numbers (label «interim, not a verdict», clock covered = W start → current clock, mostly the rise): per seed and the mean over 5 seeds, RL and PLACEBO side by side — the immortal stream's $ to the current clock; trades n; win rate; deaths n; stops n·$ and small minuses n·$ on separate lines; max minuses in a row; fills by kind (market / limit / stop / take / liquidation) n·$; plus HOLD over the same clock window. NO session means (sessions are not finished) and no RL − PLACEBO test.

## Guard inactive during stage 1 (09.12)

Critic: accepted — no restart for the guard. The guard is applied post hoc, BEFORE any $ of v1 is read: run it on each seed's calib.csv first. A seed that breaches (|bias|/sd > 1 or f_level outside ± 1 sd for 3 rounds in a row) is VOID — reported with its calib table, excluded from the verdict, its $ still listed as void. Verdict over the remaining seeds (condition 1 «each seed > 0» over those); ≥ 2 void seeds → v1 = unclear (engine), no verdict. This rule is fixed now, before any output lands. For v2: write calib.csv per round during the run (flush each round) so the guard works live.

## Seed 965 void, rerun on rl5 (09.12)

Critic: accepted — seed 965 VOID by the calib rule (10 rounds in a row), rerun of the other 9 arms + rules + RND on alpha-rl5. Conditions:
1. Live guard in rl5 = FLAG only (log the breach), never stop a unit or another arm; the post-hoc rule decides void. One arm per thread keeps the rerun deterministic — state it in the card with the smoke identity check.
2. Symmetric pairing: the guard applies to the PLACEBO seeds too, and a seed void in either arm (RL or PLACEBO) is dropped from BOTH for the RL − PLACEBO comparison and condition (1). Seed 965 PLACEBO is therefore listed but out of the verdict. Remaining: 4 seeds per arm.
3. RND marginals: from the usage of the non-void RL seeds only.
4. Report the void seed's full calib table and its $ marked VOID, after the verdict numbers.

## Death = liquidation ruling (09.12)

Critic ruling on death = liquidation (owner 09.12 «погоди но -300 это необъективно. давай смерть по ликвидации …»):
(2) rl1b: STOP NOW, do not read any of its outputs (archive unread). The owner replaced the death rule; an obsolete arm read now = an extra trial and noise. Cores go to the new rule (rule 4). Same for v2: it runs under the new death only.
(1) Amendment 12 (prereg, written before any output under the new rule; replaces the $300 / $100 death of PS-1251 §6 / PS-1258):
- Margin mode = ISOLATED (as the design already works: the policy picks L and may add / remove isolated margin). Reason: with one symbol, cross makes leverage empty (the liquidation price depends on the wallet, not on L); in isolated, L sets the margin at risk and the liquidation distance — the owner's «плечи» lever — and the loss at a death is the margin the policy itself posted.
- Wallet: $1,500 at each life start; isolated margin of the position = notional / L ≤ the available wallet; add / remove margin at decision points as locked.
- DEATH = Binance liquidation of the position: isolated margin balance (posted margin + unrealised P&L at MARK) ≤ maintenance margin = notional × MMR − maintenance amount of the tier of the position's notional (FIGHTUSDT bracket table, source + date in the card). Checked on every mark update (as the engine's liquidation check now). Also death (bust): wallet + posted margin < the margin of the exchange minimum order at max L.
- Loss at liquidation = the exact Binance rule for USDⓈ-M isolated (executor: quote the doc — whether the whole isolated margin is lost incl. the clearance fee, or the remainder after the clearance fee returns; the clearance-fee rate for FIGHTUSDT). Default if the doc gives «position closed at the bankruptcy price»: loss = the whole posted margin. No fill simulation for the liquidation itself (the exchange takes over); our resting orders on that position are cancelled.
- After a death: a new life, wallet $1,500, flat (RVI reset as PS-1263: the death's $ loss in r, bootstrap from the fresh-life state). The $300 and $100 drawdown deaths are removed; the session drawdown is still reported.
- Unchanged: everything else (actions, $5,000 bound, tiers, fills, RVI learner, seeds, nulls, verdict). Rule nulls ±$4,500 at L 3 (margin $1,500) die by the same liquidation rule.
- Before the full run: calibration gate rerun on the 25k slice under the new death (PS-1262/1263 criteria, no $), because death losses become large and rare (up to the posted margin).

## «Restart from the pump start?» (owner 09.12, Trackmania analogy) — check of the coordinator's answer

Confirmed with 3 precisions: (1) in Trackmania the task IS the fixed track, so restarting at its start is the right training for that task; our task is the next unseen move, so evaluation must never rewind time — a life after death continues from the death moment, flat, fresh wallet, experience kept. (2) The Trackmania-style restart already exists in LEARNING: millions of rollouts replay the already-seen part of FIGHT from every decision point; and the evaluation also «restarts» — one session from every decision point. (3) Valid extra arm (a counted trial, after the forward FIGHT result, same direction LightGBM + RL): multi-epoch replay of the whole FIGHT for learning, policy then frozen, evaluated only on POWER (clean) and EVAA (flagged: concurrent with FIGHT in time); its FIGHT numbers are in-sample and never a result.

## PS-1264 gate ruling (09.12)

Critic ruling on the PS-1264 25k gate: LAUNCH tk965-rl6 as prepared (same reading as 08.12). (1) FAILS and stays recorded as failed (0.501 > 0.25, worse than 0.302 under the $300 death); (2) superseded by (4); (3), (4) PASS — no divergence. The verdict is on realised $ vs PLACEBO (same learner, same bias), RND and rules, so the bias cannot make a false+; it is a false− risk, stated in the report.
Likely source (to report, not a gate): liquidation is now rare and large, so 32-step rollouts rarely see it and Q is optimistic exactly for high-leverage / large-exposure actions. Report from calib.csv + usage: bias by leverage bucket and by |exposure| bucket (last half of rounds), and the share of greedy actions at L ≥ 10. Post-hoc guard unchanged (|bias|/sd > 1 or |f_level| > sd, 3 rounds in a row → seed void, symmetric with PLACEBO).

## Per-seed verdict clarification (09.12)

Critic: prereg clarification (amendment 13, lock BEFORE any rl6 output is read; applies to v1 and v2) — owner «какой смысл смотреть среднее по сидам? чтобы точно убить обучение?»:
1. Unit of result = one seed (one learned policy). Report per seed, best first by mean session $: mean session $, share positive, deaths, trades, WR, stops n·$ and small minuses n·$ (separate lines), max minuses in a row, перехай, stream Sharpe. The mean over seeds and «seeds with mean > 0: m of N» = one line, NOT a gate. PS-1258 §7 (1) «each of the 5 seeds > 0» is replaced by this.
2. FIGHT per-seed bar («passes on FIGHT»): §7 conditions (1)–(3), (5)–(7) for that seed; (4) = seed − BEST PLACEBO seed (max over the same number of non-void PLACEBO seeds, by mean session $), paired by start point, 4-h blocks, 95 % lower bound > 0 — the max-of-N null makes picking the best seed fair.
3. Carried as the frame to POWER / EVAA: every seed that passes on FIGHT; if none passes, the best seed is still carried, labelled «carried without FIGHT pass» (search mode).
4. «Works» is claimed only on POWER (clean): a carried seed works iff it passes §7 (1)–(7) on POWER with POWER's own nulls (PLACEBO twins, RND, rules), bounds at 95 % with Holm over k = the number of carried seeds. EVAA reported, flagged «concurrent with FIGHT». FIGHT alone = «passes on FIGHT, best of N seeds», never «works».
5. Void-seed rule unchanged (symmetric with PLACEBO). The transfer mode (run given weights + market models, learning continues from them) must exist before POWER.

## «Сколько надо прогонов?» (owner 09.12) — critic answer (reasoned, not measured)

Runs are not the bottleneck (millions already); independent market outcomes are. FIGHT = ≈ 13 legs ≥ 20 %, ≈ 67 legs ≥ 10 %. To detect a modest edge per swing (effect 0.2–0.3 sd) at 95 % / power 80 %: n ≈ (1.64 + 0.84)² / d² ≈ 70–150 swings → 1–3 pumps for 10 % swings, 5–12 pumps for the big ones. Seeds: 5 measure learner luck, they add no market data. One clean transfer pump (POWER) has ≈ 13 big legs — a real modest edge passes it only sometimes; confirmation needs ≥ 5 held-out pumps. Next plan after rl6: ≈ 20 recent long volatile Binance pumps chosen by a fixed rule (as FIGHT) from the CryptoHFTData range (from 28.06.2025), chained forward in time — the policy and market models carried pump to pump (learning continues = the roguelike meta-progress), each pump scored BEFORE it is learned on → 20 out-of-sample pump results; «works» iff ≥ 15 of 20 positive (binomial p ≈ 0.02) and the pooled RL − PLACEBO bound > 0. Compute ≈ 1 h per pump on srv → ≈ 20 h (estimate), less after engine speed-ups.

## Amendment 14 draft review (09.12)

Critic on amendment 14 draft: PASS with 2 changes — lock after them.
(1) Carried online + target nets, fresh Adam / replay / RVI refs, acts from POWER's first point, PLACEBO carried symmetrically: PASS (a starting frame, not the FIGHT memory). Add an assert: POWER W start > FIGHT W end (03.12 08:00 UTC), else not a clean transfer.
(2) Market models continue with FIGHT rows in every POWER refit: PASS (more swings per fit, causal: all FIGHT closes < POWER start, asserted). State it as pooled learning across pumps (the direction of the multi-pump chain), not just a frame.
(3) PASS. Bracket table: the current snapshot + source + date; say that the tiers at POWER's time are not known.
(4) Fresh-start control: KEEP (report only). It is the only measure of what the carry adds — the owner's «опыт через смерть» between pumps. Report POWER carried − fresh per seed, paired by start point, next to the verdict, not in it.
(5) EVAA: DROP from this amendment and skip the rebuild. Its W (28.11 01:00 → 01.12 20:00) is entirely BEFORE FIGHT W end and starts before FIGHT W start, so no causal FIGHT state exists at any EVAA clock time: a carried FIGHT net would be trained on EVAA's future. Report «EVAA not run as a transfer: no causal FIGHT state»; EVAA may join the multi-pump chain later as its own pump in time order.
(6) PASS.
