# TK-1125 Equiv record 2: `t3/engine-dump-loud-fail` @ 54e3a12e6 (master 4ad35c9b0 merged in) against master 4ad35c9b0 (land.sh speed gate)

Equiv: 54e3a12e6 d7055c554560d1785ad399056506235b

Why: the first record (`tk1125-equiv-2026-12-21-engine-loud-fail.md`, 07e7a3ac5 against master 53309a3ae) went stale when master moved to 4ad35c9b0 (the fill cap landed). This is the same byte check for the loud-failure branch merged with that master. A normal run must not change by one byte.

The merge: master 4ad35c9b0 merged into 3bcec4d5c as 1797a205d. One textual conflict, `src/wickentry/retune/driver.rs`: master moved the dump cell into `dump_cell(..., want_shape, want_cap)` and added the `cap` text of `fills-cap.tsv`; the branch runs the cells through `par_each` and checks that merged cells = scheduled cells. Kept both: the `par_each` loop with the count check, `CellDump.cap`, and the formatter closure of `write_dump_with` taking `want_cap` as well (`cell(k, data, want_shape, want_cap)`); the two test closures in `pool_tests.rs` take one more `_`. One semantic duplicate: master's own merge fix and the branch's earlier fix both added `coin_ban` to the `RunArgs` initializer of `pool_tests.rs` (CI E0062 on 1797a205d); 54e3a12e6 drops the second one (test file only, `#[cfg(test)] mod pool_tests`). `cargo fmt --check` and `kb.py check` clean; CI GC and Quality are success on 54e3a12e6.

The release binary of the final head equals the tested one: built 54e3a12e6 on srv, md5 597961d329b942da54aeb2a61e3e0169 = the md5 of the binary built from 1797a205d (the one Equiv ran). So the Equiv result holds for 54e3a12e6.

How (measured on srv, 21.12.2026, 18:43 – 18:53 UTC):
- Check 1: `guard.py equiv`, scope `wickentry-retune`, private ledger `REG_DIR=/data/tk1125/equiv-probe/reg`; the live ledger is not written.
- Old: `/data/tk1125/equiv-probe/bin/alpha-wickentry-master.4ad35c9b0`, md5 28b2c5e534cb6636b7d45e868c855db6, built from a clean export of master 4ad35c9b0 (`git archive`).
- New: `/data/tk1125/equiv-probe/bin/alpha-wickentry-loudfail.1797a205d`, md5 597961d329b942da54aeb2a61e3e0169 (= `...loudfail.54e3a12e6`).
- Build: `CHECK_HOST=srv BIN_NAME=alpha-wickentry bash tools/vps-check.sh <tree> binrel`, both at once in the two runner slots (master 10 m 03 s, merge head 6 m 26 s, final head 11 m 01 s; the slot target was reset, free disk 12 G < 14 G).
- Driver: `/data/tk1125/equiv-probe/heads/equiv_heads.sh`, md5 78781d17458c08953a457d927eb59737, the same as in the first record; `equiv_heads.sh m4ad=<old> lf1797=<new>`; the chain `lf2_chain.sh` ran under `systemd-run`.
- Every run: `alpha-wickentry retune run --stage equiv`, the 12 coins of `probe.sh`, 4 phases (0, 250, 500, 750 ms), tune blocks Oct / Nov / Dec 2026, ONE thread, `--marks`.
- Probes: j (33 cells of run J), stop (62 cells, `cells-stop.tsv` md5 246d9384c659), macd (the centre + 8 MACD-exit cells, `cells-macd.tsv` md5 90501b0f6e13); every new key at its default.
- Lock: the 6 runs in one engine lock hold (`flock /data/p42-engine.lock systemd-run`), taken at once at 18:43:02 (no wait, load 3.42).

Result 1: 24 of 24 files byte-equal (j 8 of 8, stop 8 of 8, macd 8 of 8; `cmp` and `guard.py`). The digest d7055c554560d1785ad399056506235b is the same as for the first loud-fail record, the rule-P record and the dump-site record. The master output on probe j again equals the stored output of master 45c22f351 (8 of 8): the fill cap at its default changes nothing.

Line counts (new = old), files `book`, `cells`, `coin3`, `endlots`, `margin-positions`, `margin`, `marks`, `positions`:
- j: 398 / 34 / 529 / 7 438 / 4 178 / 397 / 397 / 37 906.
- stop: 746 / 63 / 993 / 1 / 1 / 745 / 745 / 7 848.
- macd: 110 / 10 / 145 / 90 / 126 / 109 / 109 / 11 968.

Check 2, the 8-thread dump pass (`kb/task/TK-1125/engine-speed-dumpsite.md` § Equiv item 2): `/data/tk1125/dumpsite/run_pass.sh <bin> lf2-old|lf2-new coinout`, `retune run --stage dump-site --threads 8 --phases 0 --marks --dump-fills --no-overlays --timeout-s 600`, coin-out set (LYNUSDT, AKEUSDT out), 39 cells of `retune-macd/bar100/coinout/H-H-p0/cells.tsv` after dropping the `mr=P` rows and the `;mw=100` suffix, each pass under its own engine lock hold, old first. Result: 16 of 16 files byte-equal (`book`, `cells`, `coin3`, `endlots`, `fills`, `macd-shape`, `margin-positions`, `margin`, `marks`, `overlay-kalman`, `overlay-limits`, `overlay-signals`, `positions-all`, `positions`, `risk-days`, `risk`); `sha256sum` of the 16 files (names in that order, `run.json` left out) piped to `sha256sum`: dac69b9f1a534619 for both passes, the same as in the first record.

Wall (measured, shared machine, srv load 3.4 at the lock; flags, not speed numbers): driver 197.5 s for all 6 runs; probes old / new: j 140.9 / 141.2 s, stop 197.2 / 188.0 s, macd 79.2 / 78.6 s. Dump pass old 28.5 s (load 1.6), new 29.2 s (load 1.7).

Not covered:
- A failing job itself (the panic path): covered by the unit tests of `pool_tests.rs` in CI, not by this byte check.
- Runs with a new key on (`fc` / `fs` of the fill cap, `mr` with `P`, `mw` 100, `ml` / `mt`, `sr` / `sg` / `sp`, `lr` past `ln` 12, `cb` set, the combos tables, `--dump-bars`): not in the probes; they change the output by design on master too. The `fills-cap.tsv` writer (`want_cap`) is therefore not exercised by the byte check; its `CellDump.cap` merge is by the same loop as the other files.
