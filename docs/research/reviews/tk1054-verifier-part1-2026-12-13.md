# TK-1054 part 1 — verifier record (2026-12-13)

Branch `worktree-agent-a05c2b226872bc2e4`, SHA `0fee3deeb`. Scope: `breakout tick --jobs <file>` (a campaign in one process). Code only, no trading result (Row: n/a).
Owner words: «надо ульра быстро на сколько вохможно чтобюы не ебаться с теастами»; «скорость не цель а аксиома блять».

## Verdict: LAND

## Points checked

1. **Default path unchanged (code reading).** With one job, `tick_cli::run` (src/breakout/tick_cli.rs:126-178) does no reset (`k == 0`), passes `sigmem: None` (`(jobs.len() > 1).then_some(..)`, line 154, the same `None` as before) and returns the error of `compute` as before (line 171). The only other change on that path: `reset_counters` lost `#[cfg(unix)]` (line 263), no effect on output. `--variants/--out` resolve to one `Job` through `jobs_of` (cli.rs:429). The 921 tests of the executor cover this path; no rerun.
2. **Byte identity of multi-job output.** No test runs `tick_cli::run` / `compute` in process (none existed before either, also not for `serve`); the new tests (tick_tests.rs:7207-7270) cover only parsing and clap exclusivity. The proof is the srv run: 4 pairs (old cold/warm × new cold/warm), 0 of 292 and 0 of 150 files differ (`kb/task/TK-1054/proof-a-4batches.log`, `proof-b-2batches.log`). The leak-sensitive path was exercised: `new2.log` on srv shows jobs 2-4 with `фаза 1 готова за 0.0-0.1 с; файлов 0` (phase 1 signals taken from `SigMem`, the same `SigCfg` in every batch).
3. **State between jobs.** From job 2 on, `run` does exactly the reset sequence of a `serve` request (TK-778, serve.rs:317-321): `src.reset_run(MoveMemo::of(env))` (fresh move memo, load stats, `lru.evicted`, timers), `reset_counters` (the 4 global level counters), `Sym::clear_cols`. Kept across jobs: parsed trade days (LRU), GCD steps, the loaded window — pure data of the same window. `SigMem` is keyed by `(SigCfg, Side)`; everything else that shapes phase 1 (`P42_T0`, `P42_SIDES`, `P42_SIGS*`, `P42_EXC`) is process-constant `RunEnv`, so a key cannot meet a different context inside one process. On a hit the per-run `diag` is zeroed (compute.rs:500-503), as in `serve`. Modes with per-run global state (`P42_FUNNEL`, `P42_SW`, `P42_UNIVERSE`, `P42_WATCH`, `--ext-entries`) are refused with > 1 job (tick_cli.rs:56-69) — stricter than `serve`, which refuses none of them.
4. **Memory.** Peak RSS 3.9-4.1 GB in all runs, new ≤ old. Bounds: parsed days by `--cap-gb`, `SigMem` cleared at 10 000 entries (compute.rs:645, count not bytes — the existing `serve` guard). A campaign with many distinct `SigCfg` grows `SigMem` by one signal set per config; not measured (all proof batches had 1 config). Under 40G for campaigns of a few configs per window; a campaign of hundreds of configs per process is an open point, not a blocker.
5. **Hot path.** The change is per-call setup in `run` plus a CLI parser; `compute`, the event loop and `breakout::tick` are untouched. No allocation, lock or clock added on the event path.
6. **Engine lock.** The proof script takes `/data/p42-engine.lock` for its whole duration (`proof-part1.sh:10`) and waits for no foreign `breakout tick` (`idle`). TK-1053 (registered run) was active: its chain holds the same lock per call (`/data/tk1053/code/run53.sh:2`), so the proof slotted between TK-1053 engine calls — no engine overlap. Not idle: the TK-1053 reader `tk1053-read2.service` (python, 12.6 s CPU) ran 14:51:49-14:52:02 UTC, overlapping old1 b3-b4 and new1 of the 4-batch proof (journal). Wall seconds carry this noise (one run per cell); the ratio is the claim, and old2/new2 (14:52:17-14:52:59) ran after the reader ended: 32.9 → 8.3 s.
7. **Binary.** `/data/tk1054p1/alpha-p1` md5 `334bdac9…` matches the card.

## Minor (no RETURN)

- `parse_jobs` splits on whitespace: a path with a space is refused (two-field check), not misread. Fine for srv paths.
- A failed job leaves partial output on disk and the exit is non-zero only at the end (stated in the card).
- `--jobs` + `--sig-cache` (disk cache in front of `SigMem`; `serve` refuses this combination) is not proven by a run; the code path reads the disk cache first and fills memory only for computed jobs (compute.rs:630-652), consistent.

## Not checked

- Tests not rerun (AGENTS.md «Checks»); clippy/fmt taken from the executor's gate.
- That `alpha-p1` was built from `0fee3deeb` (md5 only matches the card's own claim).
- `--jobs` with ≥ 2 distinct `SigCfg`, with `--sig-cache`, on another window; noise of the wall times.
- Card conflict with part 2 at merge (expected by the executor).
