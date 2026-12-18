# TK-1125 size levers: state for the next executor (rewritten 18.12.2026; resume from here)

Branch `t3/tk1125-size-levers-nulls` (new branch from master 5df1fd6cd; the old `t3/tk1125-size-levers` @ 21b21a810 is superseded, its conflicting merge was dropped). Critic record: `git show 3d77f0317:docs/research/reviews/tk1125-critic-2026-12-18-size-levers.md` (branch `t3/tk1125-size-levers-critic`).

## Done
- Master merged by re-application: the three kb/tools commits cherry-picked, the code patch of `5a16c6bf2` + `074b49486` applied with `git apply --3way` on master's rewritten walker files (clean, no conflicts).
- S1–S9 applied to `size-levers-prereg.md` (commit e548a021f): § 1 readings, § 2 decision, § 3 thesis only with SIGNAL-BY-COUNT, § 6 unit R + causality of the trigger capital and K, § 7 bar q_c ≤ 0.003, § 8 the two nulls, § 10 / § 11 labels (`NULL-NOMINAL`, `MIXED`, `MORE-SIZE`, $-seconds), § 12.
- Code (this branch): `kernel::Ext` (`scut_at` external cut triggers, `lives` stack-life record), `stack_walk_ext`; `run::WalkExt`, `walk_coin_ext`, `Causal` (`--natr-k`, `--cut-caps`), `size-coin.tsv`, `size.tsv` columns `cut_stacks`, `dollar_seconds` (every cell); `selnull::resident` (the resident preparation shared with the nulls); `sizenull.rs` (`alpha-wick sizenull`: permutation null, random-cut null, block draws keyed by fill / stack identity, `counts` rule with `w5`, q_c); 6 new unit tests; glue `tools/p42/tk1125/run_size_null.sh`.

## Status at context 265k (18.12.2026)
- srv `vps-check.sh . test wickwalk` on this tree: compiled; 35 passed, 1 failed = my fixture (`random_cut_null_realises...`: the fixture host had a 1 % stop that closes the stack with the cut order; test fixed to a host with no stop, NOT yet re-run on srv). The random-cut eligibility was then tightened (arrival strictly before the stack's last print; not yet run on srv).
- `binrel` of alpha-wick (BIN_OUT=/data/tk1125/size/bin2/alpha-wick) failed with an ssh timeout (srv banner), resubmit.
- srv queue was long (3 builds ahead, two slots busy); submit `test wickwalk`, then `gate`, and `binrel` in parallel, then wait with `until grep -q '^rc=' log` in a background shell.

## Not done / next
0. Re-run `CHECK_HOST=srv bash tools/vps-check.sh . test wickwalk`, then `gate` (fmt, clippy -D warnings, lint budget ≤ 8, suite); fix what clippy says in `sizenull.rs` / `run.rs` / `kernel.rs`.
1. srv checks of this tree (`vps-check.sh . test wickwalk`, then `gate`), the default identity (`wick_lintci_verify.sh <alpha-wick> <alpha-wicknull> eq g56 selnull`, expect differing=0), the timing of one cell × 8 parts × 1 000 draws (`run_size_null.sh`), results into prereg § 13.
2. S2 inputs not yet existing: the month-B capital file (`--cut-caps`, R7 capital task) and K from month B's window NATR (`--natr-k`, no Rust command to compute it yet). Until then the labels «trigger on hindsight capital» / «K from the month itself» apply (prereg § 6).
3. STOP before the month run; the critic re-reads S1–S4.
4. No commit subject may contain fix, perf, speed, быстр or pgo.

## Executor 3 log (18.12.2026, branch `t3/tk1125-size-levers-nulls-2` = `t3/tk1125-size-levers-nulls` @ 1106d5fa6 fast-forwarded)
- Item 1 (wickwalk tests, srv, `vps-check.sh . test wickwalk`): 36 passed, 0 failed (the fixture failure of the last run is gone). Measured.
- Pitfall: a `&`-subshell started inside one Bash call outlives the call and its twin submitted later doubles the srv requests; submit each `vps-check.sh` as its own background command with its own log, and cancel strays with `bash /opt/rbuild/cancel.sh <id>` (queue ids are printed on the first log line).
- Item 2 (gate, srv, `vps-check.sh . gate`, id 61441): exit 0 = cargo fmt --check, clippy -D warnings (all targets), `tools/lint-gate.sh` within the budget 8, suite in release with debug asserts, then the same with `--features r2`; the default suite 1 251 passed, 0 failed, 7 ignored. `binrel` of `alpha-wick` (id 61307) built: `/data/tk1125/size/bin2/alpha-wick`, md5 58a24751d845… (this tree). Measured.
- Pitfall: a shared engine run is refused above `MemoryMax=20G` (`engine-lock.sh` admission); the glue headers said 40G, `run_size_null.sh` is corrected, use `-p MemoryMax=20G`. The glue lives next to `engine-lock.sh` / `engine_lock.py` (copy `tools/p42/tk1054/*` beside it): on srv `/data/tk1125/size/code3/`.
- Item 3 (default identity, srv, `wick_lintci_verify.sh <alpha-wick md5 58a24751d845> <alpha-wicknull> eq g56`, shared lock, 3 threads, log `/data/tk1125/size/eq-run.log`, outputs `/data/tk1125/size/eq-run/`): 32 SAME, 0 DIFFER, `RESULT differing=0` (107 cells on r3-ph0, 47 cells on 8 base-phases, rows.f64 / m.f64 / cells.txt, tables.csv / tables.md against the stored outputs of the earlier binaries). The walker default is byte-identical with the size kernel hooks in. Measured.
- Item 5 (interim): prereg § 13 rewritten for this branch (tests 36/0, gate exit 0 and 1 251 passed, identity 32 of 32, md5 58a24751d845); the S2 blocker named there: month B's cut capital (`--cut-caps`, R7 rule, `r7-inputs.md`: «none prepared», the capital count is not in Rust) and K (`--natr-k`, harmonic mean over month B's window NATR, no Rust command) do not exist, so the month run waits for them or for an accepted label (§ 6).
- Item 4 (running): `tk1125-sizenull-t` on srv, cell `ctrl-live-scut1-f0.5` on host `ctrl-live`, 1 000 draws, 8 parts, 3 threads, shared lock, out `/data/tk1125/size/null-time/`, log `/data/tk1125/size/null-time.log`. Part r3-ph0: 39 000 coin walks (39 coins x 1 000 draws), null_s 486.4, walk_s 2.0, host load 7 of 8 cores (loaded, not a clean wall).
