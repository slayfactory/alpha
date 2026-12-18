# TK-1125 R7 month B run: DONE 18.12.2026 (label L4, README.md, Chronicle L-1016, verdict empty, the critic reads next)

(The text below is the state of the first executor at context 265k, kept for the record.)

Branch `t3/tk1125-r7-month-b-prereg-run`, HEAD dc098cedd (+ this card). Protocol: PS-1418 + PS-1419 (`kb/task/TK-1125/r7-prereg.md`). Owner words in the brief: «зачем ждать моего да?» · «всё в раст» · «нельзя просто взять и написать нужно соблюдать конвенцию скорости».

## Done (committed)
1. Capital-count branch merged (969f38259); conflicts in `src/bin/alpha-wick.rs`, `src/wickwalk/tests.rs` resolved, both test sets kept.
2. `alpha-wick reading` (`src/wickwalk/reading.rs`): a / b / c and L0-L4 by code, cross-checked against the null's own row; beside: a0, w5, money all, rung stop on the worst coin, coins that move, per-coin metric rows, the alternative b (own dd under the test cell below the base cell). Check on the stored base month (G56 runs + `mtm-null.csv`): a 5 of 8, c 6 of 8, a0 8 of 8, n 24 / 29 / 20 / 22 = the G56 record; b 3 (AGTUSDT, PTBUSDT, UAIUSDT) by the literal «worst coin of ctrl-live», label L1 — the record's «one coin, PTBUSDT» is the worst coin of `stk-rgk0.25`: say so in the README and give both b.
3. `alpha-wickentry run --cut-end` (prereg blocker 2: fills with an entry at or after 14.10.2026 00:00 UTC dropped, counted in the JSON line `month`).
4. Driver `tools/p42/tk1125/run_wick_r7b.sh` (stages cells, check, entries1, capital, entries, walk, null, reading, chain).
Gates (srv, tree dc098cedd): `vps-check all wickwalk` exit 0 (1 249+ tests, 0 failed), lint budget 8 against 8 (tree d2136a92c), fmt clean.
Binaries (srv `/data/tk1125/r7-month-b/`): `bin/alpha-wickentry` md5 1691a6d037b51059d19099c745703069, `bin/alpha-wick` md5 06bfedfb68ceb7633c04547353cc902f (tree d2136a92c, run binary); `bin-reading/alpha-wick` md5 a793dff4329de0fae3e233e6b7deaaeb (tree dc098cedd, only the reading differs: use it for the final reading, `BIN=/data/tk1125/r7-month-b/bin-reading`).

## Running on srv (do not restart)
systemd unit `tk1125-r7b-chain`: `flock -w 36000 /data/p42-engine.lock bash run_wick_r7b.sh chain` (THREADS=8) in `/data/tk1125/r7-month-b/`. It waits for another child's `sizenull` run to free the engine lock (held since before 18:30 srv time); then runs under one hold: check (base month through the same binaries: entries body byte for byte vs `wick-entries/out7`, three cells' tables vs stored G56 tables) -> entries1 -> capital -> entries (real capitals; the two passes may differ in the `cap` column only) -> walk -> null (200 draws, seed 7) -> reading. It stops on a mismatch (`CHAIN STOP` in `logs/wall.txt`, `logs/chain-<stage>.out`, `check/check.txt`).
If the unit is gone and `logs/wall.txt` has no `CHAIN` line: re-queue it with the same command (systemd-run --unit=tk1125-r7b-chain --working-directory=/data/tk1125/r7-month-b ...).

## Next
1. Read `logs/wall.txt` (CHAIN lines, walls), `check/check.txt` (EQ / DIFF), `run/capital/` (capitals.csv, no-capital.txt), `run/null/mtm-null.csv`, `run/reading/reading.md` (rerun `reading` with `bin-reading` for the alternative-b line: `BIN=/data/tk1125/r7-month-b/bin-reading bash run_wick_r7b.sh reading`).
2. Write `kb/task/TK-1125/r7/README.md` (labels by PS-1418/1419: L-label, a / b / c, the coins carrying the hits, «the rung stop executed on the worst coin of ctrl-live at k of 8 parts», the per-coin table rule of the executor file, speed: v/s with variants and draws, wall, cores, md5 of the binaries, the engine-lock wait named as the reason for the wall) and enter it: `python tools/chron.py add --kind result --task TK-1125 --title ... --body-file ...` with no verdict column.
3. Copy `check/check.txt`, the capitals, `mtm-null.csv`, `reading.md` into `kb/task/TK-1125/r7/`, `python tools/kb.py check`, commit; final report with `Wall:`, `Pre-check:`, per-item lines.
