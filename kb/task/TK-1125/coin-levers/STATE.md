# TK-1125 coin levers: executor state (round 4, 18.12.2026)

Branch `t3/tk1125-coin-stop-shortlist-levers`. Protocol: `kb/task/TK-1125/coin-levers-prereg.md` = Chronicle PS-1420 (text fixed, do not edit).

Done: master d7d5817a6 merged (c7d82f19b, module order 88ec5a62b); the coin gate sits on G128's multi-file `walk` (`walk_one` takes `pols`, `lev`).
Running in background on srv (logs in `kb/task/TK-1125/data/wick-only/coin-levers/logs/`): `check-test-wickwalk.log`, `check-clippy.log`, `check-fmt.log`, `check-lint.log`, then builds `build-alpha-wick.log` (-> `/data/tk1125/wickwalk/alpha-wick-coin3`), `build-alpha-wickfit.log` (-> `alpha-wickfit-coin3`).

Next (in order):
1. Read the logs; commit them (subject without fix/perf/speed/быстр/pgo).
2. Add to `blocknull` (Rust): per-cell label inputs + `labels.csv` + the family sum (V1 not run, charged 0.05; `--unrun 1`) per prereg § 5 order.
3. srv: `alpha-wickfit-coin3 watch --out /data/tk1125/watch`; glue writes cells file (G56 S row repeated under the names) and coin-cells file; walk the 8 parts (`--coin-cells --watch`, 3 threads, under `flock /data/p42-engine.lock`, systemd-run); controls first: S+off == stored G56 (`cmp`, eq_max_diff 0 on 8 parts), S+never == S with 0 pauses and empty blocks.f64, S+A2-1M refuses 0; floor pre-count Q1/Q2 from gate.f64 counts.
4. `blocknull` ONE call over the 12 lever cells (V1 = «not run: needs month B fills»), 1 000 draws; labels.
5. README `kb/task/TK-1125/coin-levers/README.md`; `python tools/chron.py add --kind result --task TK-1125` with an EMPTY verdict; kb check; commit; report (<= 5 lines, per item N: done <SHA>, Wall:, Pre-check:, v/s with variant count, wall, cores).
Hook pitfalls: no `| head` after ssh; one ssh per call; never `ls /data/tk1125/` (huge); never name the LAND records file.

## Update (context 265k reached)
- srv `test wickwalk` on the merged tree: exit 0 (`logs/check-test-wickwalk.log`; pass count line to read). `check-clippy.log`: ssh timed out (exit 255) - RERUN `vps-check.sh <tree> clippy`; `fmt`, `lint` were running when this was written (logs `check-fmt.log`, `check-lint.log`; if absent or red, rerun).
- Binaries built from the merged tree WITHOUT the label rule: `/data/tk1125/wickwalk/alpha-wick-coin3` md5 ca52dfcdd070fe7810f292ae83e16181 (use for `walk`), `/data/tk1125/wickwalk/alpha-wickfit-coin3` md5 d399e7190cd2574f5f58a0fbf3b4bdf0 (use for `watch`).
- The label rule + family sum (`CellSummary`, `label_of`, `write_labels`, `--unrun`, `labels.csv`) is in the tree (blocknull.rs, alpha-wick.rs, coin_tests.rs) but NOT yet built or tested on srv: run `test wickwalk` + `lint` + `clippy` on it, then `binrel` build `alpha-wick` -> `/data/tk1125/wickwalk/alpha-wick-coin4` and use that one for `blocknull`.
- Not started: items 3 (month run) and 4 (README, chron add with an empty verdict).
- Older binary `alpha-wick-coin2` md5 0b0731d09b2a8ed103ea5c84c3ef4fec is the pre-merge tree (timing only).

## Update 2
- Merged tree (before the label code): `test wickwalk` 44 passed (exit 0); `fmt` exit 0; `clippy` and `lint` failed on ssh (timeout / scp closed): rerun both on the CURRENT tree (with the label code) with `CHECK_HOST=srv VPS_TAG=<tag> bash tools/vps-check.sh "$(pwd)" clippy` and `... lint`, one at a time, logs to `logs/check-clippy.log`, `logs/check-lint.log` (budget: lint <= 8). Then `test wickwalk` once more (label test), then `binrel` -> `alpha-wick-coin4`.
