# TK-1125 Equiv record: `t3/tk1125-macd-rule-p-reading-fix` @ 347860506 (master 47c5a8865 merged in) against master 47c5a8865 (land.sh speed gate)

Equiv: 347860506 d7055c554560d1785ad399056506235b

Why: `tools/land.sh` gate 3 refuses the branch because a commit subject carries «speed» (a critic record line) and the diff holds `.rs` files. The earlier record `tk1125-equiv-2026-12-21-rule-p-reading-fix.md` was taken at 9d90b3d9e against master 3f398ab0c; since then master moved to 47c5a8865 (the coin ban, `cb`), and the branch conflicted with it in `src/wickentry/run.rs` (the extras key list: `cb` against `mw`). This record is the byte-for-byte check of the merged head against the new master binary, with every new key at its default: `mr` never holds the letter `P`, `mw` (default 250 ms = the old bucket) and `cb` (0 = off) are never set, no `ml` / `mt` / `sr` / `sg` / `sp`, `lr` only up to `ln` 12. Under these settings nothing may change by design.

The merge: master 47c5a8865 merged into bb1f0f097 as 347860506; the one conflict (`run.rs`, the unknown-key error text) keeps both keys (`mw` … `mi, cb`); `cargo fmt --check` and `kb.py check` clean; CI GC and Quality are success on 347860506. The code diff of 347860506 against master 47c5a8865 is `src/wickentry/` only: 12 files, +1 676 / -123 (the same rule-P diff as before; the coin-ban files are master's own).

How (measured on srv, 21.12.2026, 17:07 – 17:13 UTC):
- Check: `guard.py equiv`, scope `wickentry-retune`, private ledger `REG_DIR=/data/tk1125/equiv-probe/reg`; the live ledger is not written.
- Old: `/data/tk1125/equiv-probe/bin/alpha-wickentry-master.47c5a8865`, md5 06d17e3d80a5cc052cba74acab392720, built from master 47c5a8865.
- New: `/data/tk1125/equiv-probe/bin/alpha-wickentry-rulep-merged.347860506`, md5 18c33e44e9d100c863ec2e69e81d3d9c, built from 347860506.
- Build: `CHECK_HOST=srv BIN_NAME=alpha-wickentry bash tools/vps-check.sh <clean tree> binrel` for each commit, both at once in the two runner slots (cargo 6 m 53 s head, 7 m 20 s master; `ALPHA_COMMIT` at its default).
- Driver: `/data/tk1125/equiv-probe/heads/equiv_heads.sh`, md5 78781d17458c08953a457d927eb59737, the same as in `tk1125-equiv-2026-12-21-rule-p-reading-fix.md`.
- Every run: `alpha-wickentry retune run --stage equiv`, the 12 coins of `probe.sh`, 4 phases (0, 250, 500, 750 ms), tune blocks Oct / Nov / Dec 2026, ONE thread, `--marks`.
- Probes: j (33 cells of run J), stop (62 cells of run K, `cells-stop.tsv` md5 246d9384c659…), macd (the centre + 8 MACD-exit cells, `cells-macd.tsv` md5 90501b0f6e13…).
- Lock: all 6 runs in one engine lock hold (`flock /data/p42-engine.lock systemd-run`), waited from 17:07:31, taken at 17:09:59.

Result: 24 of 24 files byte-equal (j 8 of 8, stop 8 of 8, macd 8 of 8; `cmp` and `guard.py`). The digest d7055c554560d1785ad399056506235b is the same as for the previous rule-P record (9d90b3d9e against master 3f398ab0c), the sabotage-fixes heads and the combos head. The master output on probe j again equals the stored output of master 45c22f351 (8 of 8).

Files per probe: `book.tsv`, `cells.tsv`, `coin3.tsv`, `endlots.tsv`, `margin-positions.tsv`, `margin.tsv`, `marks.tsv`, `positions.tsv`. Line counts:
- j: 398 / 34 / 529 / 7 438 / 4 178 / 397 / 397 / 37 906.
- stop: 746 / 63 / 993 / 1 / 1 / 745 / 745 / 7 848.
- macd: 110 / 10 / 145 / 90 / 126 / 109 / 109 / 11 968.

Wall (one round, 6 runs at once, one thread each, 8 cores; srv load 4.2 at the lock; measured):

| probe | master 47c5a8865 | head 347860506 |
|---|---|---|
| j | 151.8 s | 144.1 s |
| stop | 201.1 s | 206.0 s |
| macd | 69.9 s | 83.3 s |

The service ran 206 s; the lock wait was 148 s (another executor's offstop pass was on the machine). Runs share the machine: a flag, not a speed number (macd head +13 s; j and stop within 4 %). The driver's `cat out-*/wall` also prints three older `site` wall lines left in the directory; they belong to an earlier head, not to this round.

Not covered:
- Runs with a new key on: `mr` with `P`, `mw` 100, `ml` / `mt` set, `sr` / `sg` / `sp`, `lr` with `ln` past 12, `cb` set, the combos tables; these change the output by design.
- The site's dump stage (`barsdump`, `--stage dump-site`); the engine outputs above do not use it.
