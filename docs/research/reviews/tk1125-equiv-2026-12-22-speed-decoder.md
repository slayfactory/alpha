# TK-1125 Equiv record: `t3/tk1125-speed-decoder` @ 266675ea3 (engine speed L3 + L7) against master 379a1d898

Equiv: 266675ea3 07b955cd4ee5df34ed976a3ecfc7bb6b

Why: a speed change (owner «прокачать движок так чтобы все считалось супер быстро»), so no output byte may change. Code diff: `src/breakout/xgrid/xcols.rs` (new `read_day_into`, `read_day_file` untouched), `src/wickwalk/tape.rs` (day cache on the new reader), `src/wickentry/grid.rs` (`roll` without a queue), tests.

How (measured on srv, 21.12.2026 UTC):
- `guard.py equiv`, scope `wickentry-retune`, private ledger `REG_DIR=/data/tk1125/equiv-probe/reg`; the live ledger is not written.
- Old: `/data/tk1125/speed-l3/bin/base`, md5 597961d329b942da54aeb2a61e3e0169 (379a1d898). New: `/data/tk1125/speed-l3/bin/new`, md5 74430b340856d1c5c5ae7cc01d5b00dd (266675ea3). Both built by `tools/p42/build-srv.sh`.
- Driver: `equiv-probe/heads/equiv_heads2.sh l3base=<old> l3new=<new>`; one engine lock hold, `systemd-run -p MemoryMax=40G`; 12 coins, 4 phases, blocks Oct / Nov / Dec 2026, one thread, `--marks`.

Result 1: 32 of 32 files byte-equal (probes j, stop, macd, macd2; 8 files each); digest 07b955cd4ee5df34ed976a3ecfc7bb6b. Master on probe j equals the stored output of master 45c22f351 (8 of 8). The same four probes also passed on the L3-only binary (17c30cc13, md5 1b03c275a79a973b5b401a8cd5a6d35e).

Result 2, the stored 4-cell dump (`retune-macd/combos-smoke/smoke-H-J-p0`, `--stage dump-site --threads 8 --marks --dump-fills`): 16 of 16 tsv byte-equal in both rounds (`speed-l3/meas.sh`).

Result 3, the readers on the real store (`cargo test --release --lib the_lean_reader_on_the_store -- --ignored`): 1 556 coin-days of the windows of blocks Oct - Dec 2026 (one day of margin each side): 1 539 equal in `t`, `p`, `bm`, `v` bits, 17 without a file, 0 refused. Truncated (every length), flipped (every byte) and broken-stream files: unit tests in `xcols_tests.rs`, both readers refuse the same.

Result 4, `roll` (L7): the old deque and the new blocks give the same bits on 11 000 random values, widths 5 / 10 / 30 / 60 / 120; unit test `sparse_features_equal_the_full_ones_at_armed_seconds` now covers widths 1 ... longer than the grid.

Result 5, the path that reads the notionals (`slice_usd_bm`, none of the four probes takes it): the 9 cells of `cells-macd.tsv` with `;fc=100` / `;fs=1` added in turn (`speed-l3/fc.sh`, 4 phases, 12 coins, 8 threads): 8 of 8 files byte-equal (`positions.tsv` 11 966 lines against 11 968 without the fill rules); `md5sum` of the 8 files concatenated: 8e2623855699178cf37f68791deee418.

Not covered: `mr=P`, `mw=100` cells (they do not touch the reader or `roll`).
