# TK-1125 Equiv record: `t3/macd-combo-trades-chart-2` merged with master 9faf0e5d3 (land.sh speed gate)

Equiv: 904c59d24 d7055c554560d1785ad399056506235b

Why: the branch carries the combos code, whose commit subjects say «speed», and its diff holds `.rs` files, so `tools/land.sh` gate 3 needs this record. The check is byte for byte: the merged head binary against the master binary, with every new key at its default. `ml` -1 / `mt` 0 are never set, there is no `sr` / `sg` / `sp`, and `lr` goes only up to `ln` 12. The site's own Rust (`retune/barsdump.rs`, the `driver.rs` dump stage, `macd::push_full`) must leave the engine's outputs unchanged.

The merge (904c59d24 = 71ba29fe0 + master 9faf0e5d3), resolved as follows:
- `src/wickentry/engine.rs`: the conflict was one import line; master's `use crate::wickwalk::num::f64_from_i64;` is kept because it is used.
- `kb/task/TK-1125.md`: both appended blocks are kept.
- The combos code (`combos_tables.rs`, `risk.rs`, `walk.rs`, `run.rs`, `engine.rs`) is now byte-equal to master's.
- `retune/barsdump_tests.rs`: master's `walk::Exit` gained the field `kt`, so the site test's initializer gets `kt: last` (= `kx`, no delayed stop). Without it the test build fails (E0063); it is a test-only file.

Gate on 904c59d24: `vps-check . all wickentry` rc 0 (check, lint-gate, test; the separate `vps-check . lint`: 8 hits, budget 8), `vps-check . clippy` (`-D warnings`) rc 0, `cargo fmt --check` rc 0. The first gate on 8705a6c8e failed on the `kt` line above (E0063, rc 101); 904c59d24 is the merge amended with it, never pushed before.

How (measured on srv, 21.12.2026, 13:29 – 13:33 UTC):
- Check: `guard.py equiv`, scope `wickentry-retune`, private ledger `REG_DIR=/data/tk1125/equiv-probe/reg`.
- Old: `/data/tk1125/equiv-probe/bin/alpha-wickentry-master.9faf0e5d3`, md5 ff11c5c8f6dedd0cc2d16cb79bdf7dd8, built from master 9faf0e5d3. Its source equals 7f9b4225b, and the build is the same md5 as that binary.
- New: `/data/tk1125/equiv-probe/bin/alpha-wickentry-site.8705a6c8e`, md5 de6749dd8f8ed986588acb3849a98a85. 8705a6c8e was the merge before the test-only `kt` line; the binary rebuilt from 904c59d24 (`alpha-wickentry-site.904c59d24`) has the same md5 de6749dd…, so the measured binary is the head's.
- Build: `CHECK_HOST=srv BIN_NAME=alpha-wickentry bash tools/vps-check.sh . binrel`.
- Driver, cells and settings: the same as `tk1125-equiv-2026-12-21-sabotage-fixes.md` (`heads/equiv_heads.sh`, probes j / stop / macd, 12 coins, 4 phases, tune blocks Oct / Nov / Dec 2026, ONE thread, `--marks`, one engine lock hold).

Result: 24 of 24 files byte-equal (j 8 of 8, stop 8 of 8, macd 8 of 8; `cmp` and `guard.py`). The digest is the same as for the sabotage-fixes heads, and the master output on probe j again equals the stored output of master 45c22f351 (8 of 8).

Wall (one round, srv load 4.5 at the start; measured):

| probe | master | head |
|---|---|---|
| j | 161.5 s | 162.9 s |
| stop | 207.6 s | 219.7 s |
| macd | 80.6 s | 80.5 s |

Lock held 219.9 s.

Served site files: the merge brings only `src/`, `kb/`, `docs/` and run M glue (`tools/p42/tk1125/retune/*`) from master. No file of `tools/p42/trades-app/` or of the export scripts changes, so no republish.

Not covered:
- Runs with a new key on, which change the output by design.
- The site's dump stage itself (`barsdump`, `--stage dump-site`); the engine's outputs above do not use it.
