# TK-1125 wk-rh overlays: the engine's Kalman centre, burst signal and resting limits per trade (executor state)

Branch `t3/tk1125-wkrh-overlays` from master 9ed7b547c (the wk-rh layer, `#trades/wk-rh/0`). Owner words: «я не вижу калмана» · «я не понимаю где срабатывает сигнал и где лимитки установлены». Split 2 of 2 by layer: this executor does the data; `t3/tk1125-trades-ux` draws the keys below. A display of what the engine did, no trading claim; every trade is kept (Drops: none).

## What is written (item 1, Rust, `alpha-wickentry retune run --marks --dump-fills`)
New files beside `fills.tsv` / `positions-all.tsv` in the dump dir, one row per position `ep` of the (cell, phase), times UTC ms:
- `overlay-kalman.tsv`: `cell phase ep t_ms price` - `Scan::gc`, the live centre the entry reads (the `centre` column of a fill is `gc[s]` of its decision second `s`), one point per second at `u_s = w0 + 1000 s`.
- `overlay-signals.tsv`: `cell phase ep t_ms side kind` - the changes of `Scan::act`, the armed mask the scan reads (selector AND 1-s range gate AND the share mask of an R2 cell). The mask is one array for both ladders, so every change is written twice (side +1 buy / -1 sell). A rise that still holds at the first kept second is written at its true time (before the window).
- `overlay-limits.tsv`: `cell phase ep t_from_ms t_to_ms price side rung filled_t_ms` - the scans the engine ran (`engine::gen_counted_traced`, one `Seg` per scan of a rung) replayed second by second with `msgs::wanted` (the conditions of `Scan::next_entry`, without the reach of the second's prints); seconds at the same level are one order, live `LAT` (4 ms) after the decision second; a filled order ends at the fill print (`filled_t_ms` = `t_in`, price = the fill's `level`). `rung` = the engine's `Fill::rung` index. One order per price is NOT merged: two rungs at one level are two rows.
- Kept around each window run's fills only: 300 s before the first entry .. 120 s after the last exit (the page's tick window), merged where they touch; a position that spans several window runs takes the centre of the run that walked each lot (so the centre at every fill is the engine's own, bit for bit).
Code: `src/wickentry/retune/overlay.rs` (new), `driver.rs` (`run_cell_with`, `CoinCp.ov`, `CpData.ov`, `write_dump`), `engine.rs` (`gen_counted_traced`: the fills and counters equal `gen_counted` bit for bit, tested), `msgs.rs` (`wanted` is `pub(crate)`). Test: `overlay_centre_at_a_fill_is_the_engines_centre_and_every_fill_has_its_limit` (`retune/tests.rs`).

## Keys of each trade file (item 2, `wick_trades_export.py`, glue only)
`trades/<i>.json` of a lot of the layer `rh` gets, clipped to the lot's window `[t_in - 5 min, t_out + 2 min]`:
- `kalman: [[t_ms, price], ...]`
- `signals: [{t_ms, side: "buy"|"sell", kind: "arm"|"disarm"}]` (the rise that still holds at the window's start is in, with its true time before the window)
- `limits: [{t_from_ms, t_to_ms, price, side: "buy"|"sell", rung, filled_t_ms: int|null}]` (every order that overlaps the window, true times, not clipped)
Check (hard, gated; `check.json` -> `overlay`): per lot exactly one limit with `filled_t_ms == t_in`, the same price (exact float), side and rung; the centre at the fill's decision second equals the lot's stored centre (exact); the armed mask is on at the fill.

## State (21.12.2026, measured)
- srv `vps-check test retune`: 58 passed, 0 failed (the new test failed once on a wrong COUNT, 15 filled rows vs 7 fills: a neighbour position's window repeats an order; the per-fill centre / limit / arm assertions had passed; the assertion now checks every filled row against a fill).
- Dump (`wick_trades_rh.sh dump`, new binary `alpha-wickentry.f61b98b6`): engine blocks 15.2 + 13.9 + 5.3 s (base 44 s for the whole step); 1681 lots / 871 positions as before. Overlay files: kalman 878 973 rows (37.9 MB), limits 484 334 rows (26.9 MB), signals 100 967 rows (3.1 MB); most rows of one position: kalman 3056, limits 2905.
- Export (`wick_trades_rh.sh export`, 102 s): `check.json` -> `overlay`: lots 1681, with overlay 1681, fill has its limit 1681, centre at the fill equals the engine's 1681, armed at the fill 1681, lots with kalman / signals / limits 1681 / 1681 / 1681; kalman points 1 738 878, signals 200 956, limits 948 538 (counted per lot file, a position's rows repeat in each of its lots). The per-coin $ reconcile is unchanged (max 0.000284 $).
- Served (http://5.231.25.224:8090/data/runs/wk-rh/trades/): trade 100 (TAUSDT, buy rung 0 at 0.06433, fill print 1791388964599): `kalman` 502 points, `signals` 60, `limits` 331, one limit with `filled_t_ms` 1791388964599 at the fill's price; `side` is "buy" / "sell". The layer dir is 235 MB (1681 trade files, the largest ~0.3 MB); the data are static files, no app change, no publish step beyond the exporter's own move into `/data/pages/ml/data/runs/wk-rh`.
- Not drawn here: the exit order (the target at the live exit centre `gx`, kg 0.035 / taux 228.6 s) and the gate-merged duplicate rungs; the burst signal is the whole armed mask (selector AND range gate), not the 1-s range alone.

Next: the frontend branch `t3/tk1125-trades-ux` draws the keys; a verifier (LAND) before any merge of this branch.
