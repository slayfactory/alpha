# TK-1112 part A — checks (измерено; srv, 16 K0N windows `x_e25_cn`, 1 589 signals, tables of `/data/tk1108/run7/tables`)

Binary `/data/tk1112/alpha-xgrid-a1` (md5 `b3af6fd2…`, release build of this branch), script `tools/p42/tk1112/plug_check.sh` (not an engine run: `breakout xcols` and the loader of `breakout xgrid`, no engine lock), full output `plug_check.log` beside this file, unit tests `tests.log`.

| check | result |
|---|---|
| 1 `xcols.bin` of every window after the split into families against the one beside the source table (the producer that wrote it was the unsplit `compute`) | 16 of 16 md5 equal (list in the log); `xcols --check`: rows key ok, native columns equal the registry, 357 columns (12 value + 115 fire × 3), 101 fire columns not compared with the engine, 1 589 rows |
| 1b cost of the split, window y10 (201 rows), 1 thread, `perf stat` instructions, two pairs back to back | master rung-7 binary 76.70e9 and 76.70e9, registry binary 75.20e9 and 75.21e9 (−2.0 %); wall 28.5 / 28.8 s against 25.5 / 30.0 s on a loaded server (load 5–7, not a timing result); same md5 |
| 2 engine external-exit file (`xgrid --xe-cols`, the 14 checked columns, 14 434 rows over the 16 windows) imported back with `xcols --from-xe` (`imp_x=x`) | 16 windows × 14 columns = 224 of 224 imported columns equal to the native ones (the three arrays `ms`, `fill_ms`, `fill_p`, every row); file rows matched per window 849 … 2 274, asof absent, beyond scan 0 |
| 2b negative control: cell 1 (`bc5m_ms`) moved 5 s later in the file | `bc5m_ms`: 131 rows equal (rows that never fire), 1 458 different; the other 13 columns 0 different on every window — the comparison can say «different» |
| 3 three value columns (`pre_atr1m_bps`, `pre_flow15_kusd`, `age_lt_L_ms`) exported with `--ftab-cols` as engine ftab files, imported back with `--from-ftab` (`imp_x=x:scale:class`) | 48 of 48 imported columns (16 windows × 3) equal, 0 rows different; the engine's own `FeatTab::parse` + `ftab::passes` and the grid's `ValTab::drop_mask` drop the same rows on a unit table (test `the_engines_own_ftab_reader_drops_what_the_mask_drops`) |
| 4 ledger: `xgrid` over `xr = none timer_sig_60s timer_sig_30s imp_bc5m_ms` × `s` × `c`, `--verify-boxes 1`, `P42_XLEDGER` | `run.json` ledger equals the appended line; cells_written 16, cells 16, walks 8, `distinct_result_vectors` null (stated why), columns used by family `timers` 2 and `import:xert` 1, unchecked columns used 2 (`timer_sig_30s`, `imp_bc5m_ms`), imported columns used 1 without `asof` 1; 8 cells re-walked, 0 different |
| `n_ref_after_sig` of the native meta | 0 in 16 of 16 windows (the two reference columns stay `signal`; a file with a larger count reads them as `entry`) |
| `test xgrid` | 78 passed, 0 failed, 2 ignored (58 before this part: +20 tests in `xcols_tests.rs` and `plug_tests.rs`) |
| clippy `-D warnings --all-targets` | clean |
| lint budget (`tools/lint-gate.sh`) | 8 hits against 8 (no new hit) |
| `cargo fmt --check` (local) | clean |

Round 2 (after the master merge, default ledger file): `test xgrid` 94 passed, 0 failed, 2 ignored; clippy clean; lint 8 of 8; fmt clean; plug_check on y10 and y11 with the new binary: round trips unchanged, the ledger default file written beside `run.json`, the override path honoured (`plug_check_ledger_default.log`).
