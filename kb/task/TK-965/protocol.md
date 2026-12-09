# П-TK965 · Pump «snowflake»: forward replay inside one volatile pump, LightGBM online + a learned start frame (roguelike runs)

**Status:** prereg (written 08.12.2026 before any model run). Owner words (08.12, verbatim): «например я беру какой нибудь памп на монете который длится какое то время. волатильный памп натраливаю на него lightgbm с условием найти любые рычаги … увеличить не прибыль а матожидание всей сессии из нуля в какой то плюс» · «допустим каждый памп это снежинка … движение свеч или тиков никогда не назад а как будто unseen просто ускоренное» · «… эту модель как входящий порог можно перекладывать на другие пампы, именно как входящий фрейм» · «нет не надо прогона по всем пампам. надо найти вообще любой главное длительный и волатильный за последнее время» · «мне это видится игрофикационным подходом аля опыт через смерть как в дед селз, как в рогаликах».

## 1. Question and decision
- Question: inside ONE long volatile pump, replayed strictly forward on ticks, can an online LightGBM (learning only from the pump's own past) plus a start frame learned on earlier runs make the **session expectancy** after costs > 0, better than simple rules and random?
- Yes → next step: the same frame transferred to other pumps (owner's meta-frame idea, a new protocol). No → list of what was not tried (§12 weak points), no all-pumps run. Unclear → second pump (EVAAUSDT) as replication.

## 2. Mechanism
A pump is driven by trapped shorts, late longs and liquidation cascades; inside it swings (±10 % legs) alternate. If the order flow of the last minutes (taker imbalance, acceleration, distance to the running high, OI change) carries the next swing's sign within the same pump, a model refit every few minutes on that pump's own past can trade it. No mechanism guarantees this survives fees on 5–30 min holds: expectation «no edge» is legitimate.

## 3. Pump (fixed; found by scan, `tools/pump/scan.py` + `pick.py`, Binance USDT-M, last 21 days, 1h/1m klines)
- Scan rule: per symbol the window low→high (6–96 h) with the largest rise; top-9 by rise checked at 1m (zigzag legs ≥ 10 %).
- Chosen: **FIGHTUSDT**, low 28.11 22:00 UTC → high 02.12 08:00 UTC = **82 h, ×10.2 (low→high)**, 71 zigzag legs ≥ 10 % (35 down), 1-min vol ≈ 10 %/h, quote volume $2.34 B in the window. Rule: the longest of the top-2 by rise (EVAAUSDT: 67 h, ×17.2, 78 legs — kept as the replication pump). Listed 23.01.2026 (not a listing pump).
- Session window W = **28.11 22:00 → 03.12 08:00 UTC (106 h)**, includes 24 h after the high (the dump is part of the pump). Feature lead-in from 28.11 10:00 (features only, no trades, no labels).
- Data: Binance `aggTrades` (tick tape), `bookDepth` (±1…5 % depth snapshots ≈ 30 s), `metrics` (OI 5 min), funding REST — data.binance.vision, downloaded on srv to `/data/tk965/raw` (`tools/pump/dl.sh`).

## 4. Split (no frame selection on the test)
- **Build segment** 28.11 22:00 → 01.12 06:00 UTC (56 h, rise phase).
- **Test segment** 01.12 06:00 → 03.12 08:00 UTC (50 h: last 26 h of the rise, the top, 24 h of the dump). The frame never sees a test run. Online models in the test may train on all ticks < t (the pump's real past, including the build segment) — that is forward, not memorisation.

## 5. Replay mechanics (identical for all variants)
- Clock: decision only at whole minutes t, only when flat; one position at a time; size $1,500 (margin $500 × 3).
- Features at t use only ticks / snapshots / metric rows with timestamp < t (**assert in code**: max source ts < t; metrics row only if create_time ≤ t − 5 min; bookDepth snapshot ts < t).
- Entry fill: first aggTrade with the needed aggressor side (long = taker buy = ask, short = taker sell = bid) with time ≥ t + 200 ms, at its price, + 2 bps slippage.
- Exit = first of: take TP, stop SL (triggered by the first trade crossing the level at τ), timeout H. Fill: first opposite-aggressor trade with time ≥ τ + 200 ms (timeout: ≥ t_entry + H + 200 ms), at its price, + 2 bps slippage. A gap fills at the real worse price.
- Fees: taker 3.5 bps × 0.9 = **3.15 bps per side** (п. 12). Round trip cost ≈ 6.3 bps + 4 bps slippage + spread from the aggressor-side fills.
- Barriers: σ = std of 1-min log returns of the last 60 min (from trades < t); TP = k_tp·σ·√H, SL = k_sl·σ·√H, each floored at 20 bps.
- Trade classes: **stop** = SL exit; **small minus** = loss on TP/timeout exit; win = P&L > 0.
- Labels: for every minute u the exact net return (bps) of a long and of a short under the same rules. A label is usable at t only if its exit fill time < t (**assert**).
- Model: two LGBMRegressor (long, short), target = net bps; fixed settings: n_estimators 150, learning_rate 0.05, num_leaves 15, min_child_samples 40, subsample 0.8 (freq 1), colsample_bytree 0.8, reg_lambda 1, seed 965. Action: side with the larger prediction if > θ, else flat.
- Features (fixed list): tape — log returns 1/5/15/60 min, realized vol 5/15/60 min, taker-buy share of volume 1/5/15 min, trade count 1/5 min vs 60-min mean, volume 1/5 min vs 60-min mean, VWAP deviation 15/60 min, share of trades ≥ $10k over 5 min; pump state — time since W start, distance to running high and running low since W start (bps), time since running high; book — depth imbalance at ±1 %, ±2 %, ±5 %, depth ±1 % vs its 60-min mean; derivatives — OI change 5/60 min, last funding rate, taker long/short vol ratio (metrics row).
- **Run (roguelike):** start point s; session P&L starts at 0; the run dies when the session drawdown from its peak reaches **$100 (20 % of margin)**, or ends at the segment end. Death closes nothing extra (checked after each trade exit, with the open trade's mark at stop). Start points every 30 min: build 29.11 01:00 → 01.12 04:00 (≈ 103 runs); test 01.12 06:00 → 03.12 06:00 (97 runs). Trading begins at max(s, W start + warm-up).

## 6. Variants (all fixed now)
| label | what | frame | learns online inside the run |
|---|---|---|---|
| A — pure snowflake | defaults: k_tp 1.5, k_sl 1, H 15, θ 0, train = all past, retrain 30 min, features all, warm-up 120 min | none | yes |
| F1…F64 — frame candidates | random 64 of the grid (seed 965): k_tp {1, 1.5, 2} × k_sl {0.75, 1, 1.5} × H {5, 15, 30} × θ {0, 10, 25} bps × train {all past, last 6 h} × retrain {10, 30} min × features {tape, tape+book, all} × warm-up {60, 180} min (1,944 cells) | — | yes |
| B — frame + online | F* = the candidate with the best mean session $ over **build** runs (tie → share of positive runs) | F* | yes |
| C — frame frozen | F*, model fit once at s on labels < s, no retrain | F* | no |
| MOM | direction = sign of the last 15-min return, F* barriers, trades whenever flat | — | — |
| MR | the opposite of MOM | — | — |
| RND | coin-flip side, trade probability per flat minute = B's test rate; 200 seeds → distribution | — | — |
| PLACEBO | B with training labels permuted in time inside each training set (seed 965) | F* | yes |

Meta-progress (does the frame improve later runs): candidates tried in random order 1…64; best-so-far on build after n ∈ {1, 2, 4, 8, 16, 32, 64}; each checkpoint's frame run on the test (report only, 7 looks; the verdict uses n = 64 = B).

## 7. Metrics (per variant, test segment)
- Runs: n, deaths n, mean time alive (h) + its distribution (deciles listed), mean session $ and % of margin, **share of runs positive**.
- Immortal stream (one run from the test start, no death): trades n, win rate, Sharpe (hourly P&L, not annualised), wins n·$, **stops n·$, small minuses n·$ (separate lines)**, max stops in a row, max minuses in a row, R:R (mean win / mean loss), перехай = longest time between new P&L highs (h), trade-by-trade list on disk.
- Months: the whole study is 28.11–03.12 → no monthly table (one pump); stated, not hidden.

## 8. Verdict rule (test segment, before the run)
- **Works** iff all: (1) B mean session $ > 0 AND share of positive runs > 50 %; (2) B immortal stream: 90 % block bootstrap by 1-h blocks of P&L, lower bound > 0; (3) B mean session $ > RND p95 and > MOM and > MR; (4) PLACEBO gross per-trade mean: 90 % CI covers 0; (5) stream without its top-3 trades > 0.
- **Does not work** iff B mean session $ ≤ 0 or ≤ RND p50.
- Otherwise **unclear**.
- Frame value: B vs A (same test runs, paired by start point) and B vs C — reported with the paired mean difference and bootstrap CI by start points blocks of 4 h; informative, not a verdict condition.
- Memorisation flag: B build mean vs test mean; a build ≫ test gap is reported as «fit to the build path».

## 9. Trial count
64 frame candidates (build only) + A, C, MOM, MR, RND, PLACEBO on the test + 7 meta checkpoints = 64 build looks, 13 test looks. Nothing re-selected after the test is seen.

## 10. Cost
srv, one systemd unit, CPUQuota 200 %, MemoryMax 8G; estimate ≈ 1–2 h compute.

## 11. Deviations
(filled during the run)
