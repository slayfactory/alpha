### n1: wall of the timed runs 5.1, 4.8, 4.7 s, median 4.8 s

| phase | wall s | CPU s | cores (CPU/wall) | busy threads (mean) | wall s with <= 2 busy threads | share of wall % | share of CPU % |
|---|---|---|---|---|---|---|---|
| start (exec, args) | 0.00 | 0.0 | 0.0 | 0.0 | 0.05 | 0 | 0 |
| load (graph, minute bars) | 1.65 | 10.9 | 6.6 | 8.0 | 0.05 | 34 | 50 |
| phase 1 (signals) | 1.25 | 7.2 | 5.8 | 5.4 | 0.35 | 26 | 33 |
| phase 2 (table) | 1.54 | 3.5 | 2.3 | 2.2 | 0.95 | 32 | 16 |
| exit (teardown) | 0.35 | 0.3 | 1.0 | 0.9 | 0.30 | 7 | 2 |
| **total (process)** | 4.79 | 21.9 | 4.6 | | 1.70 | 100 | 100 |

busy threads per 100 ms of run t1 (marks at from process start s: load 1.65, phase 1 end 3.06, phase 2 end 4.63, exit 4.98): `1899998888888148888888204723222111101110`

perf (-e cpu-clock 999 Hz, 2 runs, 36526 samples = 36.6 CPU-s sampled; the sampled total is below the kernel CPU time because perf throttles; shares are of the samples):

| bucket (self time) | share % | per phase: start / load / phase / phase / exit (samples %) |
|---|---|---|
| kernel: page zeroing / faults / copy | 27.3 | 0 / 22 / 4 / 2 / 0 |
| other / unknown | 15.4 | 0 / 11 / 3 / 1 / 0 |
| lazy per-coin series (natr, bars_of, tr_prefix, vol, cols) | 14.1 | 0 / 1 / 13 / 0 / 0 |
| zstd (bars + tick .tk blocks) | 12.9 | 0 / 11 / 1 / 1 / 0 |
| minute-bar parse (bars42) | 11.9 | 0 / 12 / 0 / 0 / 0 |
| tick unpack (store::decode) | 5.3 | 0 / 0 / 3 / 2 / 0 |
| signal walk (cursor, candidates) | 5.3 | 0 / 0 / 3 / 3 / 0 |
| table walk (xgrid::table) | 4.0 | 0 / 0 / 0 / 4 / 0 |
| hashing / alloc | 2.3 | 0 / 1 / 2 / 0 / 0 |
| level tables (levels::) | 1.5 | 0 / 0 / 1 / 0 / 0 |

| top functions (self) | samples % | CPU s (share x process CPU) |
|---|---|---|
| `ZSTD_decompressSequences_bmi2.constprop.0` | 9.8 | 2.1 |
| `clear_page_erms` | 8.7 | 1.9 |
| `[unknown]` | 8.1 | 1.8 |
| `bars42::decode_day` | 7.8 | 1.7 |
| `rep_movs_alternative` | 7.2 | 1.6 |
| `std::sync::once::Once::call_once_force::_{{closure}}` | 5.7 | 1.3 |
| `store::decode` | 5.3 | 1.2 |
| `bars42::read_b42` | 4.1 | 0.9 |
| `data::natr_of` | 4.0 | 0.9 |
| `xgrid::table::walk_tape` | 3.4 | 0.8 |
| `tick::sim::Cursor::next_tick` | 2.7 | 0.6 |
| `tick::cands::cands_pass` | 2.6 | 0.6 |

### y08: wall of the timed runs 5.6, 5.0, 5.5 s, median 5.5 s

| phase | wall s | CPU s | cores (CPU/wall) | busy threads (mean) | wall s with <= 2 busy threads | share of wall % | share of CPU % |
|---|---|---|---|---|---|---|---|
| start (exec, args) | 0.00 | 0.0 | 0.0 | 0.0 | 0.05 | 0 | 0 |
| load (graph, minute bars) | 1.67 | 12.0 | 7.2 | 7.6 | 0.10 | 31 | 40 |
| phase 1 (signals) | 1.46 | 9.4 | 6.4 | 6.2 | 0.30 | 27 | 32 |
| phase 2 (table) | 1.93 | 8.0 | 4.1 | 4.2 | 0.70 | 36 | 27 |
| exit (teardown) | 0.27 | 0.2 | 0.9 | 0.8 | 0.25 | 5 | 1 |
| **total (process)** | 5.33 | 29.6 | 5.6 | | 1.40 | 100 | 100 |

busy threads per 100 ms of run t1 (marks at from process start s: load 1.63, phase 1 end 3.09, phase 2 end 5.22, exit 5.49): `28888888888880888888886204688646683111111111`

perf (-e cpu-clock 999 Hz, 2 runs, 52159 samples = 52.2 CPU-s sampled; the sampled total is below the kernel CPU time because perf throttles; shares are of the samples):

| bucket (self time) | share % | per phase: start / load / phase / phase / exit (samples %) |
|---|---|---|
| kernel: page zeroing / faults / copy | 20.3 | 0 / 14 / 4 / 2 / 0 |
| zstd (bars + tick .tk blocks) | 12.9 | 0 / 10 / 2 / 1 / 0 |
| other / unknown | 11.9 | 0 / 7 / 3 / 1 / 0 |
| lazy per-coin series (natr, bars_of, tr_prefix, vol, cols) | 11.9 | 0 / 1 / 11 / 0 / 0 |
| minute-bar parse (bars42) | 11.6 | 0 / 12 / 0 / 0 / 0 |
| signal walk (cursor, candidates) | 10.8 | 0 / 0 / 4 / 7 / 0 |
| table walk (xgrid::table) | 10.0 | 0 / 0 / 0 / 10 / 0 |
| tick unpack (store::decode) | 6.7 | 0 / 0 / 4 / 2 / 0 |
| hashing / alloc | 2.2 | 0 / 0 / 2 / 0 / 0 |
| level tables (levels::) | 1.8 | 0 / 0 / 2 / 0 / 0 |

| top functions (self) | samples % | CPU s (share x process CPU) |
|---|---|---|
| `ZSTD_decompressSequences_bmi2.constprop.0` | 9.8 | 2.9 |
| `xgrid::table::walk_tape` | 8.6 | 2.6 |
| `bars42::decode_day` | 7.8 | 2.3 |
| `[unknown]` | 6.9 | 2.0 |
| `tick::sim::Cursor::next_tick` | 6.8 | 2.0 |
| `clear_page_erms` | 6.7 | 2.0 |
| `store::decode` | 6.6 | 2.0 |
| `std::sync::once::Once::call_once_force::_{{closure}}` | 5.0 | 1.5 |
| `rep_movs_alternative` | 4.7 | 1.4 |
| `tick::cands::cands_pass` | 3.9 | 1.1 |
| `bars42::read_b42` | 3.8 | 1.1 |
| `data::natr_of` | 3.7 | 1.1 |

### fwd: wall of the timed runs 6.9, 6.7, 7.7 s, median 6.9 s

| phase | wall s | CPU s | cores (CPU/wall) | busy threads (mean) | wall s with <= 2 busy threads | share of wall % | share of CPU % |
|---|---|---|---|---|---|---|---|
| start (exec, args) | 0.00 | 0.0 | 0.0 | 0.0 | 0.05 | 0 | 0 |
| load (graph, minute bars) | 1.29 | 6.8 | 5.3 | 7.3 | 0.10 | 19 | 27 |
| phase 1 (signals) | 1.30 | 8.3 | 6.4 | 6.1 | 0.25 | 19 | 33 |
| phase 2 (table) | 3.72 | 9.8 | 2.6 | 2.3 | 2.10 | 55 | 39 |
| exit (teardown) | 0.45 | 0.5 | 1.0 | 1.0 | 0.40 | 7 | 2 |
| **total (process)** | 6.76 | 25.3 | 3.7 | | 2.90 | 100 | 100 |

busy threads per 100 ms of run t1 (marks at from process start s: load 1.43, phase 1 end 2.70, phase 2 end 6.41, exit 6.80): `2788898888814888888821888563432323211111122210010111111`

perf (-e cpu-clock 999 Hz, 2 runs, 41918 samples = 42.0 CPU-s sampled; the sampled total is below the kernel CPU time because perf throttles; shares are of the samples):

| bucket (self time) | share % | per phase: start / load / phase / phase / exit (samples %) |
|---|---|---|
| kernel: page zeroing / faults / copy | 25.9 | 0 / 17 / 4 / 4 / 0 |
| other / unknown | 18.1 | 0 / 6 / 4 / 8 / 0 |
| lazy per-coin series (natr, bars_of, tr_prefix, vol, cols) | 13.7 | 0 / 1 / 13 / 0 / 0 |
| table walk (xgrid::table) | 11.4 | 0 / 0 / 0 / 11 / 0 |
| signal walk (cursor, candidates) | 10.4 | 0 / 0 / 3 / 8 / 0 |
| hashing / alloc | 8.2 | 0 / 7 / 2 / 0 / 0 |
| tick unpack (store::decode) | 7.2 | 0 / 0 / 5 / 3 / 0 |
| zstd (bars + tick .tk blocks) | 3.6 | 0 / 0 / 2 / 1 / 0 |
| level tables (levels::) | 1.6 | 0 / 0 / 2 / 0 / 0 |
| minute-bar parse (bars42) | 0.0 | 0 / 0 / 0 / 0 / 0 |

| top functions (self) | samples % | CPU s (share x process CPU) |
|---|---|---|
| `xgrid::table::walk_tape` | 9.9 | 2.5 |
| `clear_page_erms` | 9.4 | 2.4 |
| `tick::sim::Cursor::next_tick` | 7.8 | 2.0 |
| `store::decode` | 7.1 | 1.8 |
| `<alloc::vec::Vec<T> as alloc::vec::spec_from_iter_nested::SpecFromIterNested<T,I>>::from_i` | 6.0 | 1.5 |
| `std::sync::once::Once::call_once_force::_{{closure}}` | 5.7 | 1.4 |
| `rep_movs_alternative` | 5.0 | 1.3 |
| `data::natr_of` | 4.1 | 1.1 |
| `tick::src::parse_rows` | 3.7 | 0.9 |
| `[unknown]` | 3.7 | 0.9 |
| `ZSTD_decompressSequences_bmi2.constprop.0` | 3.1 | 0.8 |
| `tick::cands::cands_pass` | 2.6 | 0.7 |

### wb: wall of the timed runs 9.2, 10.3, 11.1 s, median 10.3 s

| phase | wall s | CPU s | cores (CPU/wall) | busy threads (mean) | wall s with <= 2 busy threads | share of wall % | share of CPU % |
|---|---|---|---|---|---|---|---|
| start (exec, args) | 0.00 | 0.0 | 0.0 | 0.0 | 0.05 | 0 | 0 |
| load (graph, minute bars) | 3.10 | 16.8 | 5.4 | 7.1 | 0.10 | 31 | 37 |
| phase 1 (signals) | 2.95 | 16.2 | 5.5 | 6.4 | 0.10 | 30 | 36 |
| phase 2 (table) | 3.49 | 12.0 | 3.4 | 3.9 | 1.40 | 35 | 27 |
| exit (teardown) | 0.43 | 0.4 | 1.0 | 0.9 | 0.40 | 4 | 1 |
| **total (process)** | 9.98 | 45.4 | 4.6 | | 2.05 | 100 | 100 |

busy threads per 100 ms of run t1 (marks at from process start s: load 3.14, phase 1 end 6.08, phase 2 end 8.56, exit 9.16): `18788667568786788788887882558888788878876888644317888868888652111111111110`

perf (-e cpu-clock 999 Hz, 2 runs, 75253 samples = 75.3 CPU-s sampled; the sampled total is below the kernel CPU time because perf throttles; shares are of the samples):

| bucket (self time) | share % | per phase: start / load / phase / phase / exit (samples %) |
|---|---|---|
| kernel: page zeroing / faults / copy | 18.3 | 0 / 11 / 4 / 2 / 0 |
| zstd (bars + tick .tk blocks) | 13.4 | 0 / 9 / 3 / 1 / 0 |
| minute-bar parse (bars42) | 11.5 | 0 / 11 / 0 / 0 / 0 |
| signal walk (cursor, candidates) | 11.4 | 0 / 0 / 6 / 6 / 0 |
| lazy per-coin series (natr, bars_of, tr_prefix, vol, cols) | 11.2 | 0 / 0 / 11 / 0 / 0 |
| other / unknown | 11.0 | 0 / 7 / 3 / 1 / 0 |
| tick unpack (store::decode) | 9.1 | 0 / 0 / 6 / 3 / 0 |
| table walk (xgrid::table) | 8.8 | 0 / 0 / 0 / 9 / 0 |
| level tables (levels::) | 2.7 | 0 / 0 / 3 / 0 / 0 |
| hashing / alloc | 2.6 | 0 / 0 / 2 / 0 / 0 |

| top functions (self) | samples % | CPU s (share x process CPU) |
|---|---|---|
| `ZSTD_decompressSequences_bmi2.constprop.0` | 10.2 | 4.6 |
| `store::decode` | 9.1 | 4.1 |
| `xgrid::table::walk_tape` | 7.5 | 3.4 |
| `bars42::decode_day` | 7.3 | 3.3 |
| `clear_page_erms` | 6.5 | 2.9 |
| `[unknown]` | 6.0 | 2.7 |
| `tick::sim::Cursor::next_tick` | 5.9 | 2.7 |
| `tick::cands::cands_pass` | 5.4 | 2.5 |
| `std::sync::once::Once::call_once_force::_{{closure}}` | 4.8 | 2.2 |
| `bars42::read_b42` | 4.2 | 1.9 |
| `data::natr_of` | 3.8 | 1.7 |
| `rep_movs_alternative` | 3.5 | 1.6 |

top 10 functions by self time, all windows together (205856 perf samples):

| function | share % |
|---|---|
| `ZSTD_decompressSequences_bmi2.constprop.0` | 8.6 |
| `xgrid::table::walk_tape` | 7.6 |
| `clear_page_erms` | 7.5 |
| `store::decode` | 7.4 |
| `[unknown]` | 6.1 |
| `bars42::decode_day` | 6.0 |
| `tick::sim::Cursor::next_tick` | 5.9 |
| `std::sync::once::Once::call_once_force::_{{closure}}` | 5.2 |
| `rep_movs_alternative` | 4.8 |
| `tick::cands::cands_pass` | 4.0 |

| bucket | share % |
|---|---|
| kernel: page zeroing / faults / copy | 22.0 |
| other / unknown | 13.4 |
| lazy per-coin series (natr, bars_of, tr_prefix, vol, cols) | 12.4 |
| zstd (bars + tick .tk blocks) | 11.2 |
| signal walk (cursor, candidates) | 9.9 |
| minute-bar parse (bars42) | 9.3 |
| table walk (xgrid::table) | 8.8 |
| tick unpack (store::decode) | 7.4 |
| hashing / alloc | 3.6 |
| level tables (levels::) | 2.0 |

| phase | n1 wall s (CPU s; wall with <= 2 busy) | y08 wall s (CPU s; wall with <= 2 busy) | fwd wall s (CPU s; wall with <= 2 busy) | wb wall s (CPU s; wall with <= 2 busy) |
|---|---|---|---|---|
| start (exec, args) | 0.00 (0.0; 0.05) | 0.00 (0.0; 0.05) | 0.00 (0.0; 0.05) | 0.00 (0.0; 0.05) |
| load (graph, minute bars) | 1.65 (10.9; 0.05) | 1.67 (12.0; 0.10) | 1.29 (6.8; 0.10) | 3.10 (16.8; 0.10) |
| phase 1 (signals) | 1.25 (7.2; 0.35) | 1.46 (9.4; 0.30) | 1.30 (8.3; 0.25) | 2.95 (16.2; 0.10) |
| phase 2 (table) | 1.54 (3.5; 0.95) | 1.93 (8.0; 0.70) | 3.72 (9.8; 2.10) | 3.49 (12.0; 1.40) |
| exit (teardown) | 0.35 (0.3; 0.30) | 0.27 (0.2; 0.25) | 0.45 (0.5; 0.40) | 0.43 (0.4; 0.40) |
