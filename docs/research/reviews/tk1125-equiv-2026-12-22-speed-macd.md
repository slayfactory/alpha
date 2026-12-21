# TK-1125 Equiv record: `t3/tk1125-speed-macd` @ 696e0997f against `t3/tk1125-macd-two-set` @ d2e3afbcb (shared series of the MACD exit)

Equiv: 696e0997f e292e3ed03b1374b91c53ad6aec342bf

Why: the commit subjects and the card name a speed-up and the diff holds `.rs` files. The base is the two-set branch the head was built on (its `md` / `zf` / `zs` / `zg` / `zx` / `rn` keys do not exist on master); the head merges it. Only the way the MACD histogram is read changes, so nothing may change by design.

How (measured on srv, 21.12.2026 UTC, `guard.py equiv`, scope `wickentry-retune`, private ledger `REG_DIR=/data/tk1125/equiv-probe/reg`; the live ledger is not written):
- Old: `alpha-wickentry-macdbase.d2e3afbcb.3a840690`, md5 3a84069031d64e38dcaea2f470582172. New: `alpha-wickentry-macdmemo.696e0997f.118d88cb`, md5 118d88cb7e2de41a4351c7daec69ffaf (both in `/data/tk1125/equiv-probe/bin/`, built with `tools/p42/build-srv.sh`, `BIN_NAME=alpha-wickentry`).
- Driver: `/data/tk1125/speed-macd/equiv.sh` (md5 2214c9fd369d), a copy of `equiv_heads2.sh` with its own output directory and one more probe. The 12 coins of `probe.sh`, 4 phases, tune blocks Oct / Nov / Dec 2026, one thread, `--marks`; one engine lock hold.
- Probes: j (33 cells of run J), stop (62 cells of run K), macd (8 MACD cells + centre), macd2 (rule P, `mw=100`, stop + grace, fill cap), macd3 (`cells-macd3.tsv`, md5 e316b6a615c9: two-set `zf/zs/zg/zx`, `rn=1`, `ml` / `mt`, stop).
- Result: 40 of 40 files byte-equal (`book`, `cells`, `coin3`, `endlots`, `margin-positions`, `margin`, `marks`, `positions` per probe). Probe j of the old binary also equals the stored master 45c22f351 output (8 of 8).
- `md` / Z probe (`equiv-md.sh`, `cells-md.tsv` md5 cd9be8e30e10: rule P alone and with `zx` 0 / 1, `md` 250 / 500 / 1000, `ml`, `mt`, `mw=100`, `rn`, stop): 8 of 8 byte-equal, digest ba3f0b4ec07ca5061a284bb46579da62.
- An earlier round on the pair before the H-465 verifier fixes (00f6ff70f against 1b081a429): 40 of 40, same digest.

Bit proof in the tests: `src/wickentry/macd_shared_tests.rs` compares every field of `Exit` and `Shape` by bits against the verbatim print-by-print copy (`macd_ref.rs`) on random tapes: rules R G T P and unions, two-set `zx` 0 / 1, `Only` / `OrTake`, `mw` 100 / 250, `mo`, `mb`, `md`, `ml`, `mt`, `bm`, stop with and without a disarm time; `mi=1`, timer and first-lower-close stay on the old path.

Not covered: `mk=p` on real tape; `mi=1` on real tape (its code is not changed).
