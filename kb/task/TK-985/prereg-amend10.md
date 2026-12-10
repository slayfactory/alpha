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
