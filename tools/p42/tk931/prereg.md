TK-931 H15 liquidations dissection on K0 / K0N / K5N — written 07.12.2026 before any P&L number of this task. Owner 06.12 (В-260): «ликвидации возвращаем в пул гипотез»; 07.12: «там вроде и ликвидации есть». TK-910 had stopped H15 for lack of a source; CryptoHFTData (CHD) `binance_futures` liquidations is the source. No threshold below is chosen after seeing outcomes.

**Data.** Trades: `/data/tk906/trades.csv` (TK-906 join; c0 = K0, cn = K0N, c5n = K5N; 2025 = TK-904 run, 2026 = TK-903 splice to 04.12.2026), entries whose signal minus 60 min is at or after the first CHD-covered hour (≈ 28.06.2025). Periods: **2025 H2** (from the first covered hour to 31.12.2025) and **2026** (01.01–04.12.2026); pooled = both daily series. Money = engine pnl × 3 (1 500 $ position, п. 42); % of the 500 $ margin. Liquidations: CHD `binance_futures/<day>/<hh>/<SYM>_liquidations` (Binance `!forceOrder` as recorded by CHD), USDT symbols only; notional = filled_quantity × average_price. Side SELL = a long position liquidated («long liq», forced selling = fuel for our short); BUY = a short liquidated («short liq», squeeze against us). Binance sends at most one liquidation per symbol per 1 000 ms → every notional is a lower bound; counts = seconds with a liquidation. Causal clock: an event counts «before the signal» only if CHD's receive time ≤ signal time (`sig_abs`) — what a live bot could know.

**Stage-1 splits (12 per base, fixed):**
- C-L5, C-L15, C-L60: the coin had any long liq in the 5 / 15 / 60 min before the signal.
- C-S5, C-S15, C-S60: the coin had any short liq in the 5 / 15 / 60 min before the signal.
- C-LI: coin long-liq notional in 60 min / coin $ turnover in the same 60 min (`qv60`) ≥ the p90 of that ratio on the coin controls (same coin at signal − 1 d and − 7 d; no outcome involved).
- C-SI: the same for short liq.
- M-L15, M-L60: market long-liq notional (all USDT symbols) in 15 / 60 min before the signal ≥ the p80 of the market base-rate sample (300 random covered hours, seed 931, window ending at the end of the sampled hour).
- M-S15, M-S60: the same for market short liq.

**Statistic per split, base, period.** Flagged n and share f; three lines — big stops (exit kind stop) n·$, small minuses (non-stop, pnl ≤ 0) n·$, wins (pnl > 0) n·$ — each beside the expected value f × the base line; hypergeometric P of the stop count (both tails). D = Σ $(flagged) − f · Σ $(all trades) = the group's excess over its fair share (a skip gains −D; a ×1,5 lever gains 0,5·D over random ×1,5 of the same count). Interval: moving-block bootstrap by calendar day, block ⌈n^{1/3}⌉, 10 000 resamples, D recomputed per resample; two-sided p; Holm over the 12 splits per base. Next to it the smallest D the check can see (≈ 2,8 × bootstrap SE, 80 % power) vs a plausible effect (half the flagged group's stop $): if MDE > plausible → «проверка слепа».

**Reading (fixed).** Stage 1 verdict on K0 first, then the same on K5N (current base) and K0N.
- «skip holds»: D < 0 in 2025 H2 AND 2026, pooled Holm-adjusted p < 0,05, stop share of the flagged group above the base in both periods, D < 0 still without the 3 most negative days of the group.
- «boost holds»: D > 0 in both periods, pooled Holm p < 0,05, D > 0 still without the 3 best days.
- same sign both periods but the rest fails → «фрейминг / not shown» (n, expected, the three lines, what it rests on); signs differ → «flips by period»; else «no difference» (with the MDE).
- Stage 2 (each В-259 lever one by one) and stage 3 (combinations) run only for a split that holds on K0 and K5N; otherwise stated as not run with this reason.

**Descriptive (no rule, not a filter — it is not causal):** liquidations during the trade [entry, exit] (exchange trade time): coin long liq («cascade into the take») and coin short liq («squeeze into the stop»), market long / short liq; share of trades with any and notional, by exit kind (stop / rt / trail), per period and base. Base rate of the signal: share of signals with coin long / short liq in 15 / 60 min vs the coin controls (− 1 d, − 7 d). Market short liq after entry next to the TK-924 «alt bounce» misses — only within the trade window (24 h after the signal is not downloaded).

**Microscope (В-261, п. 48).** Per split and period: the three lines vs expected; flagged trade lists (coin, entry UTC, $, exit kind, liquidation values) in `kb/task/TK-931/data/`; months table for K5N; top-3 days out; coin concentration; derived variant base − flagged (and ×1,5) with Σ, Sharpe by day, max dd $ / % of 500 $, longest days to re-high. Static removal: freed slots are not re-simulated (no engine run) — stated; p = 1 column not computed (needs the engine) — deviation.

**Data check first (step 1, no P&L):** hours present / missing per month for `binance_futures` liquidations and trades objects (CHD status counts per hour), files for BTC and the traded coins, and the 1 000 ms cap measured on the downloaded rows (share of same-symbol gaps < 1 000 ms).
