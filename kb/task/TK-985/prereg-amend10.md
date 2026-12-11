# TK-985 amendment 10 — code amendment for arm 3 event rules (PS-1347 + critic notes PS-1348) — written 10.12.2026 BEFORE any count

Implements amendment 9 (12 event rules, price-alone twin) with critic round-11 items C1–C4. No count is read before the critic passes this code.

## 1. Data (all on srv; nothing new downloaded)

| what | source | coverage |
|---|---|---|
| trades of the two lines | base cells `x_e25_cn`, `k5n_e25` of the Part 3 batch: `/data/tk985/p3/run/<w>/<cell>/short-trades.csv`, `short-lots.csv`, `short-orders.csv` (`--keep-orders`) | 16 windows; one row per (sym, sig); a K5N trade that equals a K0N trade (same sym, entry ms) is extracted once |
| tape (price, qty, aggressor) | engine tick store, format v2 (`src/breakout/store.rs`): windows y08–y12 → `$P42_TICKS25` (`/data/tk957/code/windows.sh`; days 28.06–31.12.2025), others → `/data/p42-tk599/tick-store` (12.12.2025–); store proven — no zip cross-check | 2026 read ends 13.11 (days ≥ 14.11 isolated, C4) |
| leader | BTCUSDT from the same stores | same |
| liquidations | `/data/tk931/liq/all/<YYYY-MM-DD_HH>.parquet` (CHD, Binance futures; side SELL = a long liquidated) | 29.06.2025–04.12.2026 |
| L2 at entry (E9) | TK-984 captures `/data/tk984/book/b/<sym>-<sig>.npz` (+ `meta.jsonl` status ok) — the book at the e1 place / fill | trades ≥ 28.06.2025 with status ok; per rule n with / without book printed (C4) |
| open quantity at t | order log `short-orders.csv` / `short-lots.csv` (C2) | — |

E12 (sweep) needs the book at the break moment, which no capture holds → tape-only proxy is NOT substituted; E12 is printed as «no book» (description rule anyway). E1 uses the tape only (volume + price), as defined.

## 2. Code (`tools/p42/tk985/`)

- `ev_tape.py` (srv): per trade, 1-s bars over [sig − 30 min, exit + 15 min]: high, low, last price (e8), taker-buy notional, taker-sell notional, trade count; BTCUSDT 1-min returns over [sig − 60 min, exit]; long / short liquidation notional of the coin per second. Output `ev/<sym>-<sig>.npz` + `ev/meta.jsonl` (missing days, rows). A trade whose base exit is after the last tape bar closes at the last bar, flagged `cut` and counted (C2).
- `ev_rules.py`: E1–E12 as pure functions `(bars, trade, book|None) → (t_fire, state) | None`, states P / F / B from the order log (lot-2 fill ms; break = price 0,1 % beyond the level). Thresholds exactly as PS-1347 §1.
- `ev_twin.py`: price-alone logistic (excursion since entry in bps, seconds in trade, state dummies) for «stop before exit», fitted on the other period (2025 ↔ 2026); per rule and line-period the twin fires at the first second whose score exceeds the threshold that gives the rule's firing count.
- `ev_cf.py`: counterfactual per (trade, rule) and for its twin — exit / cut at the first trade after t + 4 ms, taker fee (Bybit VIP 3); stop moves on the 1-s path from t to the base exit (stop hit = bar high ≥ stop; fill at the stop + 1 bp slippage, as the engine `slip_bps`); E5 add = a third lot of half size at the first trade after t + 4 ms (1,25× of the base max exposure, C1) and also at equal max exposure (all lots × 0,8, C1); E6 half size = the trade × 0,5; E9 skip = 0; first-come slots not refilled.
- `ev_read.py`: tables of PS-1347 §3 per line-period and month, every Δ with MDE = 2 × paired SE (C3), n with / without book per rule (C4), `cut` trades n.
- Tests `tools/p42/tests/test_tk985_ev.py`: each rule fires / does not fire at the defined second on synthetic bars; causality (changing bars after t_fire does not change t_fire); counterfactual of a rule that never fires = the base row exactly; stop-move path test (hit / no hit); twin firing count = the rule's count.

## 3. Columns per (trade, rule)

sym, sig, ent, ext, w, line (K0N / K5N / both), period, month, state_at_t, t_fire, px_fire_e8, exc_bps (since entry, our way +), sec_in_trade, base_cl, base_pnl, cf_pnl, cf_cl, cf_ext, twin_t, twin_cf_pnl, twin_cf_cl, book (ok / none), cut (0 / 1).

## 4. Order

Code + tests (PC: tests only, synthetic) → smoke on srv on ≤ 5 trades per store (reader proof, no counts) → critic → extraction (`systemd-run`, ≤ 2 cores, no engine lock needed) → counts → read.

## Amendment 13 (V1–V7) — critic round 13 («is each arm-3 rule an event?»), code only, written 11.12.2026 BEFORE any count

Source: `docs/research/reviews/tk985-critic-2026-12-10.md` section «Round 13» (owner: «ты проверил событийность? ну или критик.»). One value each, no grid, no data read; synthetic tests only (`tools/p42/tests/test_tk985_ev.py`, 99 tests). What changed, exactly:

**V1 — classes.** `ev_rules.CLASS`: EVENT = E3, E8, E11, E12; INDICATOR = E1, E4, E5, E7; TIMER-FILTER = E2, E6, E9, E10. Column `cls` of `rows.csv`. `ev_read` prints «Event family (E3, E8, E11; E12 no book)» first, then «Indicators and timers / filters (not events)»; the verdict table has a class column and a claim column; «event-driven» is claimed only for an EVENT row.

**V2 — trade-length control.** `ev_rules.earliest_s`, column `t_min_s` = the earliest possible firing second after the entry, from the rule definition: E1 / E6 / E7 / E8 / E9 / E12 = 0; E2 = 30 (its 30-s window lies after the entry); E5 = 30 (the 30 s after the break, the break at the entry bar at the earliest); E10 = 530; E11 = 1 (the bar after the break); E3 = the first hard-stop trigger of the trade (per trade; nan = no hard-stop exit = cannot fire); E4 = the first BTC minute end after the entry (per trade, 0–60 s). `ev_read` prints, per line-period, b_t = the stop / minus / plus shares (minus = stop + small, plus = win) among the ELIGIBLE trades still open then (base exit strictly after entry + `t_min_s`) beside the eligible base rate, and «alive at t_min»: n and % of the eligible stops vs the eligible rest.

**V3 — unconditional rate.** `ev_rules.uncond_counts`: the state-free part of each condition on every second k of the 30-min pre-signal window (bars 0 … ks − 1; the windows lie fully inside it; unreadable seconds not evaluated): E1 = sell 30 s ≥ 2 × the median of the rolling 30-s sums and calm (no lower low by > 1 bp); E2 = sell 30 s < ⅓ × the 30 s before it (the state-free analogue of «⅓ of the 30 s before the entry», the item lists no reason for E2); E4 = the BTC minute condition (3 σ or short-liquidation burst) on the minute ends of the window, unit = minutes; E5 = the long-liquidation 30-s sum > 0 and ≥ its median over the window; E7 = taker-buy share of the last 30 s ≥ 60 % (the MFE clause is our position's); E8 = a cluster in the 60 s ending 30 s ago and 30 quiet seconds. Pooled per line-period from `uncond.csv` (per trade, line, rule: `n_eval`, `n_hold`; written by `ev_twin.run`); > 10 % prints «not an event (holds on N % of seconds)» beside the rule. No state-free condition, the reason is printed: E3 «needs our hard stop», E6 «entry-time filter», E9 «entry-time (the book at the entry)», E10 «timer, no market condition», E11 «needs our level break», E12 «no book».

**V4 — E3 comparator.** `ev_cf.e3_comparator`, columns `e3nb_pnl`, `e3nb_cl` on the E3 rows (nan / empty on the others): every hard stop of the trade held on the 5-s VWAP with the 4 % cap exactly as `act_e3`, from the FIRST hard-stop trigger of the trade, flow ignored (a trade without a hard-stop exit = the base row). `ev_read` reads E3 as Δ vs the comparator (paired SE, MDE = 2 SE, own table); the «real» test of E3 is against the comparator, not the twin; the E3 hit rate is printed as 100 % by definition.

**V5 — redefinitions (the old definitions are gone).**
- E4: BTC 1-min return ≥ 3 σ (σ = std, ddof 1, of the previous ≤ 60 minute returns, ≥ 30 required; was > 1 σ) OR a BTC short-liquidation burst: the minute's BTCUSDT short-liquidation notional (side BUY = a forced buyer) > 0 and ≥ the 95th pct (linear) of the per-minute notional of the previous ≤ 60 minutes (≥ 30 minutes with data required). `ev_tape` stores `btc_liq_short` (per minute of the `btc_c` grid) and `btc_liq_ok` (the hour file of the minute exists and has rows), read from `/data/tk931/liq/all/<YYYY-MM-DD_HH>.parquet` with the same reader as the coin (`liq_arrays('BTCUSDT')` summed per minute).
- E5: fuel = the coin's long-liquidation notional (side SELL) in the 30 s AFTER the break bar (bars kb + 1 … kb + 30) > 0 and ≥ the median of the rolling 30-s long-liquidation sums over the 30-min pre-signal window (the median may be 0); one decision at the end of bar kb + 30; the volume clause (sell 30 s ≥ 2 × median) is removed.
- E8: start = a cluster in the 60 s ending 30 s before the decision: ≥ 3 long-liquidation prints OR (notional > 0 AND notional ≥ the coin's 95th pct of the rolling 60-s long-liquidation notional over the 30-min pre-signal window); end = then 0 for 30 s (as before). `ev_tape` stores the per-second print count `liq_long_n`. «Notional > 0» is added to the literal «≥ 95th pct»: with no liquidation in the reference window the 95th pct is 0 and «≥ 0» would hold on every second.
- E1: calm = no lower low by > 1 bp over the 30-s window (the lowest bar low of the window vs the low of its first bar; was: endpoints ±1 bp) while sell 30 s ≥ 2 × median (as before); action = every lot's stop → the window's highest bar high × (1 + 1 bp), only where tighter than the base stop in force, same path / fill as `act_caps` (was: lot entry × 1,01).
- E7: trigger unchanged; action = stop behind the flip window's (the last 30 s) highest bar high × (1 + 1 bp), only where tighter (was: break-even at entry × (1 − 2 × 3,15 bp)); exit kind `flipstop`, class by the sign of the pnl.

**V6 — E11.** `ev_read` prints the number of trades where E11 fires before the base exit per line-period; < 20 → «no read» for E11 in that line-period (no Action / metrics tables for it; the verdict says «no read»).

**V7 — liquidation coverage.** Rows carry `liq` (the coin's files over the whole tape up to the base exit, i.e. the pre-signal reference window plus the trade; was: the trade only) and `btc_liq`. `ev_read` prints «with / without data (all · fired)» from `btc_liq` for E4, from `liq` for E5 and E8, from the book for the others.

Smoke on srv (reader proof, ≤ 5 trades per store) has to be repeated for the new arrays (`liq_long_n`, `btc_liq_short`, `btc_liq_ok`) before the extraction.

## Amendment 14 (critic rounds 17–18 A) — code only, written 11.12.2026 BEFORE any count

Source: `docs/research/reviews/tk985-critic-2026-12-10.md` sections «Round 17» and «Round 18 A» (PASS; the TK-986 audit item on the liquidation clock). One value each, no grid, no data read of the rules; synthetic tests (`tools/p42/tests/test_tk985_ev.py`) + one srv smoke of 10 trades (reader proof, no counts). What changed, exactly:

**Round 17.** (1) E8: the notional clause («≥ the 95th pct») applies only where the reference 95th percentile is > 0; else «≥ 3 long-liquidation prints» alone. (2) E4: the BTC short-liquidation burst = the minute's notional > 0 AND ≥ the MAX of the previous ≤ 60 minutes with data (≥ 30 required; was «≥ 95th pct»). (3) `ev_read`: `b_fire` = the share among the eligible trades still open at each firing's age, averaged over the firings, and «hit − b_fire»; b_t beside. (4) `ev_cf.cf_class`: `stop` / `e3cap` / `vwap` = the hard-stop family; exits by a stop the RULE placed (`capstop`, `flipstop`) = class `evstop`, an own line and column, never a stop; `ylds` folds an evstop into win / small by its sign. Note (a): E3 label + horizon closes of E3 and its comparator. Note (b): E4 / E5 / E8 are read only in a line-period where ≥ 50 % of the trades have the liquidation data and the rule fires on ≥ 20 trades, else «no read».

**Round 18 A.** (1) The liquidation clock: `ev_tape.py` and `s1b.py` place a print on its own publication time `event_time` E (was `trade_time` T; from 14.04.2026 E = T + 1.0 s median, before E ≈ T). Test: a print with T in bar k and E in bar k + 1 lands in bar k + 1. `ev_read` prints E4 / E5 / E8 split at 14.04.2026 (`SWITCH_MS`, line-periods «1 Jan–13 Apr 2026» / «14 Apr–13 Nov 2026»; no notional statistic across the switch). (2) The evstop column carries «n a month · n · Σ % a month». (3) The coverage line says «ALL trades of the line-period» (was «eligible»). Anchor fix found by the smoke on real data: the anchor (exit at −x from the entry) ignores the bar BEFORE the entry (`act_caps(skip_now=True)`; a last price of that bar cancelled all lots and crashed `max()`); test added.

Smoke on srv with this code: `/data/tk985/ev-smoke/out4` (tape) → `out5` (twin + read): no crash, split rows and evstop column present, reconstruction error ≤ 2e-6 $ per trade. The extraction waits for stage 1b (b) (one core).
