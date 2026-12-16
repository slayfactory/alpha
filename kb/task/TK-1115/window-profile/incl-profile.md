
### y08, call-chain classes (innermost marker; perf dwarf run, 8287 samples; shares of the phase samples, and of all)

| class | load | phase 1 | phase 2 | exit | all % |
|---|---|---|---|---|---|
| minute-bar file (read + zstd + bars42 decode) | 90 | 0 | 0 | 0 | 39.1 |
| table walk (xgrid::table::walk_*) | 0 | 0 | 65 | 0 | 15.4 |
| tick store read (.tk file read + zstd + unpack) | 0 | 28 | 23 | 0 | 14.7 |
| lazy per-coin series (natr, bars_of, tr_prefix, vol) | 3 | 26 | 0 | 0 | 9.7 |
| level tables (levels::) | 0 | 29 | 0 | 0 | 9.5 |
| candidates (cands::) | 0 | 13 | 0 | 0 | 4.3 |
| threads start / exit, allocator, drop | 3 | 1 | 1 | 100 | 2.6 |
| other (leaf: [unknown]) | 3 | 2 | 2 | 0 | 2.6 |
| table write / lot index | 0 | 0 | 5 | 0 | 1.3 |
| other (leaf: smp_call_function_many_cond) | 0 | 0 | 1 | 0 | 0.3 |
| tick cursor (sim::Cursor) | 0 | 0 | 0 | 0 | 0.1 |
| other (leaf: tick::pos::Pos::on_trade) | 0 | 0 | 0 | 0 | 0.1 |
| other (leaf: tick::sim::sim_fill::_$u7b$$u7b$closure$) | 0 | 0 | 0 | 0 | 0.1 |
| other (leaf: clear_page_erms) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: tick::sim::sim_tail) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: mas_walk) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: try_charge_memcg) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: tick::pos::Pos::fill_takes) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: set_pte_range) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: __mmap_region) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: folio_add_new_anon_rmap) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: finish_task_switch.isra.0) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: __perf_event_read_size) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: show_mountinfo) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: __lruvec_stat_mod_folio) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: __rcu_read_lock) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: __rcu_read_unlock) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: __pte_offset_map_lock) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: __pte_offset_map) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: do_user_addr_fault) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: cpu_clock_event_init) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: tick::pos::Pos::new) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: lru_add_drain_cpu) | 0 | 0 | 0 | 0 | 0.0 |

### fwd, call-chain classes (innermost marker; perf dwarf run, 6444 samples; shares of the phase samples, and of all)

| class | load | phase 1 | phase 2 | exit | all % |
|---|---|---|---|---|---|
| minute-bar file (read + zstd + bars42 decode) | 82 | 0 | 0 | 0 | 24.2 |
| table walk (xgrid::table::walk_*) | 0 | 0 | 54 | 0 | 18.9 |
| tick store read (.tk file read + zstd + unpack) | 0 | 31 | 18 | 0 | 17.1 |
| lazy per-coin series (natr, bars_of, tr_prefix, vol) | 5 | 28 | 0 | 0 | 11.2 |
| raw trades CSV (unzip + parse_rows, one thread per coin-day) | 0 | 4 | 23 | 0 | 9.2 |
| level tables (levels::) | 0 | 25 | 0 | 0 | 8.8 |
| threads start / exit, allocator, drop | 13 | 1 | 1 | 100 | 5.1 |
| candidates (cands::) | 0 | 8 | 0 | 0 | 2.9 |
| table write / lot index | 0 | 0 | 4 | 0 | 1.3 |
| other (leaf: [unknown]) | 0 | 2 | 1 | 0 | 0.9 |
| other (leaf: do_user_addr_fault) | 0 | 0 | 0 | 0 | 0.1 |
| other (leaf: smp_call_function_many_cond) | 0 | 0 | 0 | 0 | 0.1 |
| other (leaf: clear_page_erms) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: tick::sim::sim_fill::_$u7b$$u7b$closure$) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: tick::pos::Pos::on_trade) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: count_memcg_events.constprop.0) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: params::Params::set) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: data::cache_files) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: readdir64) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: kernel_clone) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: get_mem_cgroup_from_mm) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: finish_task_switch.isra.0) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: mod_memcg_state) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: __x64_sys_rt_sigprocmask) | 0 | 0 | 0 | 0 | 0.0 |
| other (leaf: tick::sim::sim_tail) | 0 | 0 | 0 | 0 | 0.0 |
| tick cursor (sim::Cursor) | 0 | 0 | 0 | 0 | 0.0 |
