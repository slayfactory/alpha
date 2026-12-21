# TK-1125 Equiv record: `t3/engine-dump-loud-fail` @ 07e7a3ac5 (master 53309a3ae merged in) against master 53309a3ae (land.sh speed gate)

Equiv: 07e7a3ac5 d7055c554560d1785ad399056506235b

Why: `tools/land.sh` gate 3 refuses the branch because its commit subjects carry «speed» and the diff holds `.rs` files. The branch is the loud-failure hardening of the landed dump-site pool (owner words «ну один движок за раз а почему он не загружает машину»): a panicking dump / marks / pool job stops the run naming its cell or coin, and the cell count is checked. A normal run must not change by one byte. The diff of 07e7a3ac5 against master 53309a3ae is `src/wickentry/retune/driver.rs` and `pool_tests.rs` only (+336 / -82 before the merge; the merge itself was clean).

The merge: master 53309a3ae merged into 00ae7aba3 as 3abcf78a9 (no textual conflict). One semantic conflict: `pool_tests.rs` builds `RunArgs` by hand and master's coin ban added the field `coin_ban`, so the test target did not compile (CI GC red on 3abcf78a9, E0063). Fix 07e7a3ac5 adds `coin_ban: None` to that initializer (test file only). The release binaries of 3abcf78a9 and 07e7a3ac5 are byte-identical (md5 a28f50d3e7d70fa9fe967681feeefc3d); `cargo fmt --check` and `kb.py check` clean; CI GC and Quality are success on 07e7a3ac5.

How (measured on srv, 21.12.2026, 18:09 – 18:17 UTC):
- Check 1: `guard.py equiv`, scope `wickentry-retune`, private ledger `REG_DIR=/data/tk1125/equiv-probe/reg`; the live ledger is not written.
- Old: `/data/tk1125/equiv-probe/bin/alpha-wickentry-master.53309a3ae.eq` (copy of `...master.53309a3ae`), md5 15116b7440e9db9dcfe9f9967baa044d, built from a clean tree of master 53309a3ae.
- New: `/data/tk1125/equiv-probe/bin/alpha-wickentry-loudfail.07e7a3ac5`, md5 a28f50d3e7d70fa9fe967681feeefc3d, built from 07e7a3ac5.
- Build: `CHECK_HOST=srv BIN_NAME=alpha-wickentry bash tools/vps-check.sh <tree> binrel` for each commit, both at once in the two runner slots (cold targets: master 7 m 57 s, 3abcf78a9 9 m 52 s; `ALPHA_COMMIT` at its default).
- Driver: `/data/tk1125/equiv-probe/heads/equiv_heads.sh`, md5 78781d17458c08953a457d927eb59737, the same as in `tk1125-equiv-2026-12-21-rule-p-merged.md`; `equiv_heads.sh m53309=<old> loudfail=<new>`.
- Every run: `alpha-wickentry retune run --stage equiv`, the 12 coins of `probe.sh`, 4 phases (0, 250, 500, 750 ms), tune blocks Oct / Nov / Dec 2026, ONE thread, `--marks`.
- Probes: j (33 cells of run J), stop (62 cells, `cells-stop.tsv` md5 246d9384c659…), macd (the centre + 8 MACD-exit cells, `cells-macd.tsv` md5 90501b0f6e13…); every new key at its default, as in the rule-P record.
- Lock: all 6 runs in one engine lock hold (`flock /data/p42-engine.lock systemd-run`), taken at once at 18:09:24 (no wait).

Result 1: 24 of 24 files byte-equal (j 8 of 8, stop 8 of 8, macd 8 of 8; `cmp` and `guard.py`). The digest d7055c554560d1785ad399056506235b is the same as for the rule-P record (347860506 against master 47c5a8865), the sabotage-fixes heads, the combos head and the dump-site record. The master output on probe j again equals the stored output of master 45c22f351 (8 of 8).

Files per probe: `book.tsv`, `cells.tsv`, `coin3.tsv`, `endlots.tsv`, `margin-positions.tsv`, `margin.tsv`, `marks.tsv`, `positions.tsv`. Line counts (new = old):
- j: 398 / 34 / 529 / 7 438 / 4 178 / 397 / 397 / 37 906.
- stop: 746 / 63 / 993 / 1 / 1 / 745 / 745 / 7 848.
- macd: 110 / 10 / 145 / 90 / 126 / 109 / 109 / 11 968.

Check 2, the 8-thread dump pass (`kb/task/TK-1125/engine-speed-dumpsite.md` § Equiv item 2, the same pass): `/data/tk1125/dumpsite/run_pass.sh <bin> <label> coinout`, `retune run --stage dump-site --threads 8 --phases 0 --marks --dump-fills --no-overlays --timeout-s 600`, the coin-out set (LYNUSDT and AKEUSDT out), the 39 cells of `retune-macd/bar100/coinout/H-H-p0/cells.tsv` left after dropping the `mr=P` rows and the `;mw=100` suffix (`pass-lf-old/cells.tsv`, 40 lines with the header), each pass under its own engine lock hold, old first. Result: 16 of 16 files byte-equal (`book`, `cells`, `coin3`, `endlots`, `fills`, `macd-shape`, `margin-positions`, `margin`, `marks`, `overlay-kalman`, `overlay-limits`, `overlay-signals`, `positions-all`, `positions`, `risk-days`, `risk`); `sha256sum` of the 16 files (names sorted, `run.json` left out) piped to `sha256sum`: dac69b9f1a534619 for both passes. `run.json` equals after dropping the time / load / rss keys (cell calls 56 004 / 57 525 / 38 415 per block, windows ran / tape missing / dropped at tape end, floor and ladder counters all equal). The digest is not comparable with the 4a2149a32271adce of the older card: another master binary and another listing command.

Wall (measured, shared machine; two passes and the six probe runs ran beside other jobs, so these are flags, not speed numbers): probes at srv load 5.6 at the lock, 271.8 s for the whole driver: j 210.2 / 207.3 s, stop 257.8 / 271.6 s, macd 127.2 / 134.5 s (old / new; two cargo builds of other jobs ran at the same time). Dump pass old 57.2 s at load 6.2, new 43.4 s at load 10.9.

Not covered:
- A failing job itself (the panic path): covered by the unit tests of `pool_tests.rs` in CI, not by this byte check.
- Runs with a new key on (`mr` with `P`, `mw` 100, `ml` / `mt`, `sr` / `sg` / `sp`, `lr` past `ln` 12, `cb` set, the combos tables, `--dump-bars`): not in the probes; they change the output by design on master too.
