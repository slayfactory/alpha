### list build, per window (time pass; wall s / CPU s / wall s with <= 2 busy threads)

| window | start (exec, args) | load (graph, minute bars) | phase 1 (signals) | phase 2 (table) | exit (teardown) | total wall |
|---|---|---|---|---|---|---|
| y08 | 0.00 / 0.0 / 0.05 | 2.01 / 12.4 / 0.10 | 0.33 / 1.1 / 0.20 | 1.35 / 6.3 / 0.40 | 0.27 / 0.2 / 0.25 | 3.96 |
| y09 | 0.00 / 0.0 / 0.05 | 2.43 / 13.0 / 0.10 | 0.67 / 2.6 / 0.25 | 4.27 / 14.4 / 1.70 | 0.31 / 0.2 / 0.30 | 7.68 |
| y10 | 0.00 / 0.0 / 0.05 | 2.97 / 13.3 / 0.15 | 1.20 / 5.4 / 0.35 | 9.31 / 35.1 / 3.10 | 0.35 / 0.3 / 0.30 | 13.84 |
| y11 | 0.00 / 0.0 / 0.05 | 2.64 / 14.0 / 0.10 | 0.93 / 3.9 / 0.30 | 6.53 / 24.1 / 2.35 | 0.36 / 0.3 / 0.30 | 10.46 |
| y12 | 0.00 / 0.0 / 0.05 | 2.38 / 14.2 / 0.05 | 0.81 / 2.9 / 0.45 | 3.23 / 15.1 / 0.90 | 0.35 / 0.3 / 0.30 | 6.76 |
| m01 | 0.00 / 0.0 / 0.05 | 2.22 / 13.1 / 0.05 | 0.58 / 2.2 / 0.30 | 3.48 / 13.5 / 1.40 | 0.27 / 0.2 / 0.25 | 6.55 |
| m02 | 0.00 / 0.0 / 0.05 | 2.15 / 13.1 / 0.05 | 0.45 / 2.0 / 0.20 | 2.65 / 11.4 / 0.90 | 0.27 / 0.2 / 0.25 | 5.51 |
| m03 | 0.00 / 0.0 / 0.05 | 2.22 / 13.9 / 0.10 | 1.04 / 2.5 / 0.70 | 3.24 / 12.0 / 1.10 | 0.31 / 0.3 / 0.25 | 6.80 |
| m04 | 0.00 / 0.0 / 0.05 | 2.06 / 14.7 / 0.10 | 0.56 / 2.6 / 0.30 | 5.54 / 19.3 / 2.30 | 0.31 / 0.3 / 0.25 | 8.47 |
| m05 | 0.00 / 0.0 / 0.05 | 1.96 / 13.8 / 0.05 | 0.91 / 2.4 / 0.65 | 4.20 / 12.4 / 2.35 | 0.31 / 0.3 / 0.25 | 7.37 |
| m06 | 0.00 / 0.0 / 0.05 | 2.04 / 14.3 / 0.10 | 0.40 / 2.1 / 0.20 | 4.98 / 14.3 / 2.90 | 0.31 / 0.3 / 0.25 | 7.73 |
| wa | 0.00 / 0.0 / 0.05 | 2.18 / 16.5 / 0.10 | 0.58 / 2.7 / 0.20 | 2.64 / 11.7 / 0.95 | 0.35 / 0.3 / 0.30 | 5.75 |
| wb | 0.00 / 0.0 / 0.05 | 2.41 / 17.7 / 0.05 | 0.44 / 2.5 / 0.10 | 2.43 / 10.0 / 1.05 | 0.35 / 0.3 / 0.30 | 5.63 |
| wc | 0.00 / 0.0 / 0.05 | 2.67 / 18.5 / 0.05 | 0.61 / 2.2 / 0.35 | 3.18 / 13.8 / 1.10 | 0.43 / 0.4 / 0.35 | 6.89 |
| n1 | 0.00 / 0.0 / 0.05 | 1.68 / 11.2 / 0.10 | 0.32 / 0.8 / 0.20 | 0.90 / 2.5 / 0.50 | 0.21 / 0.2 / 0.20 | 3.10 |
| fwd | 0.00 / 0.0 / 0.05 | 1.43 / 6.6 / 0.10 | 0.70 / 1.7 / 0.40 | 4.29 / 9.5 / 2.75 | 0.27 / 0.2 / 0.25 | 6.69 |
| **sum of 16 windows** | 0.0 / 0.0 / 0.8 | 35.4 / 220.2 / 1.4 | 10.5 / 39.7 / 5.2 | 62.2 / 225.3 / 25.8 | 5.0 / 4.4 / 4.3 | 113.2 (CPU 489.7, low-parallel 37.4) |

| phase | wall s (sum) | share of window wall % | CPU s (sum) | share of CPU % | cores | wall s with <= 2 busy threads |
|---|---|---|---|---|---|---|
| start (exec, args) | 0.0 | 0 | 0.0 | 0 | 0.0 | 0.8 |
| load (graph, minute bars) | 35.4 | 31 | 220.2 | 45 | 6.2 | 1.4 |
| phase 1 (signals) | 10.5 | 9 | 39.7 | 8 | 3.8 | 5.2 |
| phase 2 (table) | 62.2 | 55 | 225.3 | 46 | 3.6 | 25.8 |
| exit (teardown) | 5.0 | 4 | 4.4 | 1 | 0.9 | 4.3 |

### native columns (breakout xcols), the three tick-root families at once

| family | wall s | CPU s | cores | mean busy threads | wall s with <= 2 busy threads |
|---|---|---|---|---|---|
| y | 39.4 | 104.8 | 2.7 | 2.8 | 3.9 |
| m | 41.8 | 109.9 | 2.6 | 2.7 | 5.1 |
| o | 31.3 | 72.4 | 2.3 | 2.5 | 7.9 |

perf self time, batch-ext windows (426544 samples = 427.0 CPU-s sampled):

| bucket | share % |
|---|---|
| kernel: page zeroing / faults / copy | 22.9 |
| table walk (xgrid::table) | 16.8 |
| zstd (bars + tick .tk blocks) | 14.1 |
| other / unknown | 12.2 |
| minute-bar parse (bars42) | 12.0 |
| signal walk (cursor, candidates) | 11.4 |
| tick unpack (store::decode) | 8.5 |
| lazy per-coin series (natr, bars_of, tr_prefix, vol, cols) | 1.3 |
| hashing / alloc | 0.8 |

| top functions (self) | share % |
|---|---|
| `xgrid::table::walk_tape` | 14.5 |
| `tick::sim::Cursor::next_tick` | 11.4 |
| `ZSTD_decompressSequences_bmi2.constprop.0` | 10.9 |
| `store::decode` | 8.5 |
| `clear_page_erms` | 8.0 |
| `bars42::decode_day` | 7.8 |
| `[unknown]` | 5.9 |
| `rep_movs_alternative` | 5.1 |
| `bars42::read_b42` | 4.2 |
| `handle_softirqs` | 2.2 |
| `xgrid::table::walk_lot::_$u7b$$u7b$closure$u7d$$u7d$` | 1.8 |
| `_raw_spin_unlock_irqrestore` | 1.8 |

perf self time, xcols (241894 samples = 242.1 CPU-s sampled):

| bucket | share % |
|---|---|
| other / unknown | 59.3 |
| tick unpack (store::decode) | 15.4 |
| kernel: page zeroing / faults / copy | 15.2 |
| zstd (bars + tick .tk blocks) | 10.0 |
| hashing / alloc | 0.1 |
| table walk (xgrid::table) | 0.0 |

| top functions (self) | share % |
|---|---|
| `xgrid::xcols::read_day_file` | 31.6 |
| `store::decode` | 15.2 |
| `[unknown]` | 11.0 |
| `clear_page_erms` | 9.3 |
| `ZSTD_decompressSequences_bmi2.constprop.0` | 8.6 |
| `xgrid::xcols::compute_with` | 4.5 |
| `xgrid::xcols::agg` | 3.5 |
| `xgrid::xcols::win_fill` | 3.0 |
| `handle_softirqs` | 1.4 |
| `rep_movs_alternative` | 1.1 |
| `finish_task_switch.isra.0` | 0.9 |
| `smp_call_function_many_cond` | 0.9 |
