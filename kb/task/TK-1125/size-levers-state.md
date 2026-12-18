# TK-1125 size levers: state for the next executor (rewritten 18.12.2026; resume from here)

Branch `t3/tk1125-size-levers-nulls` (new branch from master 5df1fd6cd; the old `t3/tk1125-size-levers` @ 21b21a810 is superseded, its conflicting merge was dropped). Critic record: `git show 3d77f0317:docs/research/reviews/tk1125-critic-2026-12-18-size-levers.md` (branch `t3/tk1125-size-levers-critic`).

## Done
- Master merged by re-application: the three kb/tools commits cherry-picked, the code patch of `5a16c6bf2` + `074b49486` applied with `git apply --3way` on master's rewritten walker files (clean, no conflicts).
- S1–S9 applied to `size-levers-prereg.md` (commit e548a021f): § 1 readings, § 2 decision, § 3 thesis only with SIGNAL-BY-COUNT, § 6 unit R + causality of the trigger capital and K, § 7 bar q_c ≤ 0.003, § 8 the two nulls, § 10 / § 11 labels (`NULL-NOMINAL`, `MIXED`, `MORE-SIZE`, $-seconds), § 12.
- Code (this branch): `kernel::Ext` (`scut_at` external cut triggers, `lives` stack-life record), `stack_walk_ext`; `run::WalkExt`, `walk_coin_ext`, `Causal` (`--natr-k`, `--cut-caps`), `size-coin.tsv`, `size.tsv` columns `cut_stacks`, `dollar_seconds` (every cell); `selnull::resident` (the resident preparation shared with the nulls); `sizenull.rs` (`alpha-wick sizenull`: permutation null, random-cut null, block draws keyed by fill / stack identity, `counts` rule with `w5`, q_c); 6 new unit tests; glue `tools/p42/tk1125/run_size_null.sh`.

## Status (18.12.2026, executor 3; branch `t3/tk1125-size-levers-nulls-2` = `t3/tk1125-size-levers-nulls` fast-forwarded + this log)
- Tests (srv, `test wickwalk`): 36 passed, 0 failed. Gate (srv): exit 0, 1 251 passed, 0 failed, 7 ignored (fmt, clippy -D warnings, lint budget 8, `--features r2` too). Binary `/data/tk1125/size/bin2/alpha-wick`, md5 58a24751d845. All measured.
- Identity `eq g56` (shared lock, `/data/tk1125/size/eq-run.log`): 32 of 32 SAME, differing=0.
- Timing `sizenull`, cell `ctrl-live-scut1-f0.5` (Cut), 1 000 draws x 8 parts, 3 threads, srv load 8.6 of 8 cores: wall 3 788.9 s, user 10 597 s, 8 000 variants = 2.15 variants / s, 319 000 coin walks = 85.7 / s (out `/data/tk1125/size/null-time/`, log `null-time.log`). The run printed the cell's own count: k_cell 0 of 8, q_c 1.0 (disclosed in prereg § 13; no dd or money seen).
- Prereg § 13 rewritten (build state, timing, blocker). Glue on srv: `/data/tk1125/size/code3/` (copy of `tools/p42/tk1125/*.sh` + `tools/p42/tk1054/engine-lock.sh`, `engine_lock.py`). A shared engine run needs `-p MemoryMax=20G` (40G is refused).

## Next
1. BLOCKER of the month run (critic S2): month B's cut capital file (`--cut-caps`; R7 rule; `r7-inputs.md` says none prepared, the capital count is not in Rust, the R7 Rust capital executor owns it) and K for `--natr-k` (harmonic mean over month B's window NATR; no Rust command computes it). Build both before the run, or the coordinator accepts the labels of § 6.
2. Speed of the null: 2.15 variants / s means about 63 min per Cut cell on a loaded host. Lever to build and prove byte-equal against the full re-walk: re-walk only the coins on which the cell cut a stack (`cut_stacks` > 0), the rest equal the host in every draw. The permutation kind (natrsz, rwF, rwB) is not timed yet.
3. STOP before the month run; the critic re-reads S1 – S4.
4. No commit subject may contain fix, perf, speed, быстр or pgo.
