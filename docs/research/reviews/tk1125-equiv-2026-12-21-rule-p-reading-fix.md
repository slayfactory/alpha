# TK-1125 Equiv record: `t3/tk1125-macd-rule-p-reading-fix` @ 9d90b3d9e against master 3f398ab0c (land.sh speed gate)

Equiv: 9d90b3d9e d7055c554560d1785ad399056506235b

Why: `tools/land.sh` gate 3 refuses the branch because a commit subject carries «speed» (a critic record line) and the diff holds `.rs` files (the rule-P exit code, `macd.rs`, `run.rs`, `combos_tables.rs`). This record is the byte-for-byte check of the head binary against the master binary, with every new key at its default: `mr` never holds the new letter `P` (only `R` / `T`), `mw` (the MACD bar length, default 250 ms = the old bucket) is never set, `ml` -1 / `mt` 0 are never set, there is no `sr` / `sg` / `sp`, and `lr` goes only up to `ln` 12. Under these settings nothing may change by design.

The head 9d90b3d9e is the branch head itself: master 3f398ab0c is its ancestor (no master-only commit), so no merge is involved. The code diff against master is `src/wickentry/` only: `macd.rs`, `run.rs`, `mod.rs`, `retune/barsdump.rs`, `retune/combos_tables.rs`, `retune/ladder_mm.rs` and test files (12 files, +1 676 / -123).

How (measured on srv, 21.12.2026, 16:47 – 16:52 UTC):
- Check: `guard.py equiv`, scope `wickentry-retune`, private ledger `REG_DIR=/data/tk1125/equiv-probe/reg`; the live ledger is not written.
- Old: `/data/tk1125/equiv-probe/bin/alpha-wickentry-master.3f398ab0c`, md5 e0ec86368ec14664a74dad0374d6aa9a, built from master 3f398ab0c. The cached binary of master 9faf0e5d3 was not reused: 20 files of `src/` differ since it (the site merge and the fill-realism fix).
- New: `/data/tk1125/equiv-probe/bin/alpha-wickentry-rulep.9d90b3d9e`, md5 d433f176d8c16141d6abe7137052a7a4, built from this head.
- Build: both with `CHECK_HOST=srv BIN_NAME=alpha-wickentry bash tools/vps-check.sh . binrel` from a clean checkout of each commit (`ALPHA_COMMIT` left at its default in both); cargo 6 m 30 s and 6 m 24 s, in the runner queue next to other builds.
- Driver: `/data/tk1125/equiv-probe/heads/equiv_heads.sh`, md5 78781d17458c08953a457d927eb59737, the same as in `tk1125-equiv-2026-12-21-sabotage-fixes.md` and `...-combo-trades-chart-2.md`.
- Every run: `alpha-wickentry retune run --stage equiv`, the 12 coins of `probe.sh`, 4 phases (0, 250, 500, 750 ms), tune blocks Oct / Nov / Dec 2026, ONE thread, `--marks`.
- Probes: j (the 33 cells of run J), stop (62 cells of run K, `heads/cells-stop.tsv`, md5 246d9384c659…), macd (the centre + 8 MACD-exit cells, `heads/cells-macd.tsv`, md5 90501b0f6e13…).
- Lock: all 6 runs in one engine lock hold (`flock /data/p42-engine.lock systemd-run`), taken at once at 16:47:17.

Result: 24 of 24 files byte-equal (j 8 of 8, stop 8 of 8, macd 8 of 8; `cmp` and `guard.py`). The digest is the same as for the sabotage-fixes heads and the combos head. The master output on probe j again equals the stored output of master 45c22f351 (8 of 8).

Files per probe: `book.tsv`, `cells.tsv`, `coin3.tsv`, `endlots.tsv`, `margin-positions.tsv`, `margin.tsv`, `marks.tsv`, `positions.tsv`. Line counts:
- j: 398 / 34 / 529 / 7 438 / 4 178 / 397 / 397 / 37 906.
- stop: 746 / 63 / 993 / 1 / 1 / 745 / 745 / 7 848.
- macd: 110 / 10 / 145 / 90 / 126 / 109 / 109 / 11 968.

Wall (one round, all 6 runs at once, one thread each, on 8 cores; srv load 5.2 at the start; measured):

| probe | master | head |
|---|---|---|
| j | 218.0 s | 214.3 s |
| stop | 274.7 s | 275.9 s |
| macd | 102.1 s | 128.7 s |

The lock was held 276 s. One round with 6 runs sharing the machine: a flag, not a speed number (macd head +26 s; the other two probes are within 2 %).

Not covered:
- Runs with a new key on: `mr` with `P`, `mw` 100, `ml` / `mt` set, `sr` / `sg` / `sp`, `lr` with `ln` past 12, the combos tables; these change the output by design.
- The site's dump stage (`barsdump`, `--stage dump-site`); the engine outputs above do not use it.
