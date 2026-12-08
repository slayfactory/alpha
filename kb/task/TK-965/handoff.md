# TK-965 executor handoff (context limit, 08.12 ~02:00 UTC)

## Done
- Protocol: PS-1247 → amend1 PS-1250 → **amend2 PS-1251 (final design, critic PASS @ 7e3c37bf7)** → amend3 PS-1252 (EVAA = «concurrent transfer», POWERUSDT = clean transfer pump). PS-1246 void (PS-1248).
- Data units on srv (CPUQuota 100 %, MemoryMax 4G), chained: `tk965-data` (FIGHT, /data/tk965/raw + /data/tk965/stream) → `tk965-evaa` (/data/tk965/evaa) → `tk965-power` (/data/tk965/power). Logs data.log / evaa.log / power.log. Each: CHFT orderbook, trades, liquidations, open_interest, mark_price, ticker + vision aggTrades/metrics/bookDepth/premium/mark/index klines + REST funding; build → hourly parquet stream + completeness.csv + book_top_hist.json.
- Summary: `python3 /data/tk965/tk965_summary.py <stream> <raw>`.
- Book check on 2 test hours (FIGHT 01.12 12–13): 0 chain breaks, 0 crossed; trade vs top: 51 % equal, 35 % deeper, 14 % better than top — 87 % of those show their level in the very next diff (quote placed and hit inside one ~27 ms diff batch).
- Rust engine drafted, NOT compiled: `src/pump/{evc,book,pass,label}.rs`; converter `tools/pump/tk965_evc.py` (parquet → `.evc.zst`).

## Next (in order)
1. After the data units: run summary for FIGHT, EVAA, POWER; run `tk965_evc.py` on each stream dir.
2. Rust: add `src/pump/mod.rs` (pub mod evc, book, pass, label, runs, cli; tests.rs), `pub mod pump;` in src/lib.rs, `Pump` subcommand in src/main.rs; CLI `alpha pump build --stream --out --w0 --w1 --step-e8 --levels` = Pass::run_dir + labels for every decision × 90 templates × 2 sides (std::thread::scope, 7 threads) → decisions.bin (t, etype, NF=47 feats, σ5) + labels.bin; save Market arrays for runs.
3. Tests (src/pump/tests.rs): book chain/crossed/walk; label < t assert (template with last leg after t); noise-after-t test (decision output identical when ticks ≥ t are noise); first-touch only in label.rs.
4. Python LightGBM per (template, side): first fit at 200 closed labels, refit each +200; rows only with last_ns < T_r (assert); PLACEBO permutes inside the set → preds.bin.
5. Rust `pump runs`: 128 frames (seed 965 of 3,240), shadow streams, lives (death $300; $100 secondary), B / A / C / LONG / SHORT / MOM / MR / RND (side+hour matched, 200 seeds) / PLACEBO, HOLD headline target; per-run equity downsampled, streamed to disk; MemoryMax 8G.
6. Then FIGHT run → EVAA (concurrent transfer) → POWER (clean transfer).

## Deviation to log as amendment 4 before any run
- Split-3 pullback legs at 0.33 R / 0.66 R (a leg at 1 R coincides with the stop), coded in label.rs.
- Book-walk fills use the 50 ms grid state at or before the order arrival (≤ 50 ms stale).
- E8 own-position events are run-local rule triggers (add-on), not model decisions.
- Wall threshold median = median of per-second medians over 10 min.

## New order (08.12, after the handoff) — do first after /clear
Owner (verbatim): «продолжай. памп рл, лайт + рамка, лайт + рамка + рл» · «все вопросы - критику».
Three arms on the same FIGHT stream, menu, costs, death rule, run budget, baselines; HOLD = target for all:
A. RL alone (online through the whole pump; observation = the LightGBM features).
B. LightGBM + frame (current design; run first if ready — do not block on A / C).
C. LightGBM + frame + RL (LightGBM predictions as RL inputs; actions enter / hold / exit / sit out / lot 2; the frame carries both to the next pump).
Report each: share of HOLD captured, key metrics, experience curve (first → last run), transfer to EVAAUSDT.
Write the arms as an amendment (chron psec --prereg) before the run. ALL design questions → critic thr_54iehchbse (bb thread tell); ask the critic to check RL against simulator holes (fills without queue / slippage).
