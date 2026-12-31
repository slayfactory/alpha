# TK-1129 M8 executor: state (31.12, context 362k)

Branch `t3/tk1129-tape` (worktree of the coordinator thread `t3-48c26e2a-...`). `bot/replay` drives `main_loop::Core`; engine, run, diff and market subcommands exist.

Running: background task `btoysukb3` (commit of the new difference names pushed, replay tests, srv build, `bot/replay/compare.sh` on the OLD core; output `/root/tk1129-tape/out/diff-<day>.txt`).

## Next
1. Read that run's differences (before the new names, grid 0: unexplained 28.12 = 0, 14.04 = 18, 04.12 = 8); explain the rest to the print. Known: BULLA 14.04 (exact 2 % blow, engine 2 ms late) and PORTAL 04.12 (exact 5 %, engine takes the later stick) are the engine's faults by spec R1.
2. Save the old-core diffs, merge `origin/t3/tk1129-loop` @ 4a7e664ee (repaired core; types add `Act::Ask`, `Said::State`/`Unknown`, `Note::Alarm`, OUT_MAX 32; my `depth()` accessor in `main_loop.rs`), run the three days again. Both tables on the page, new first.
3. `market` subcommand (speed of one day, one core) under systemd-run: written, never run.
4. Page `kb/task/TK-1129/replay.md` (English, at most two screens, best number first).
5. CI (GC, Quality) on the head SHA; lint budget; Cargo.lock.
6. One final report for both briefs, at most 5 lines.

Grids 250/500/750: engine lots in `sfv/ref/v4-*.tsv`, no stored sends table found for them.
