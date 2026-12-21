# TK-1125 Equiv record: `t3/tk1125-macd-sabotage-fixes` @ 5daab65a5 against master 3d04f14a6 (land.sh speed gate)

Equiv: 5daab65a5 d7055c554560d1785ad399056506235b

Why: `tools/land.sh` gate 3 refuses the branch because the merged-in subjects carry «speed» and the diff holds `.rs` files. This record is the byte-for-byte check of the head binary against the master binary, with every new key at its default: `ml` -1 / `mt` 0 are never set, there is no `sr` / `sg` / `sp`, and `lr` goes only up to `ln` 12, as in run K. Under these settings nothing may change by design.

How (measured on srv, 21.12.2026, 12:08 – 12:12 UTC):
- Check: `guard.py equiv`, scope `wickentry-retune`, private ledger `REG_DIR=/data/tk1125/equiv-probe/reg`; the live ledger is not written.
- Old: `/data/tk1125/equiv-probe/bin/alpha-wickentry-master.3d04f14a6`, md5 129b6fb0c032517cdbe995e360bb86a0, built from master.
- New: `/data/tk1125/equiv-probe/bin/alpha-wickentry-sab.5daab65a5`, md5 c03c8aec324343d3c1e045750c264e5b, built from this head.
- Build: both with `CHECK_HOST=srv BIN_NAME=alpha-wickentry bash tools/vps-check.sh . binrel` from a clean detached checkout of each commit.
- Driver: `/data/tk1125/equiv-probe/heads/equiv_heads.sh`, md5 78781d17458c08953a457d927eb59737.
- Every run: `alpha-wickentry retune run --stage equiv`, the 12 coins of `probe.sh`, 4 phases (0, 250, 500, 750 ms), tune blocks Oct / Nov / Dec 2026, ONE thread, `--marks`.
- Lock: all 6 runs in one engine lock hold (`flock /data/p42-engine.lock systemd-run`).

| probe | cells | what it covers | files byte-equal |
|---|---|---|---|
| j | the 33 cells of run J (`cells-j.tsv`), the probe of the earlier Equiv lines | the base walk and ladder, no stop, no MACD | 8 of 8 |
| stop | 62 cells of run K (`heads/cells-stop.tsv`, md5 246d9384c659f6fa071da51dc8ede064): `ihs` 0.1 / 0.2, `lr` on (40) / off (22) | the stop exit, the path the sabotage fixes turned into a taker order | 8 of 8 |
| macd | the centre + 8 MACD-exit cells of combos-grid2 H-J without `ihs` / `sg` (`heads/cells-macd.tsv`, md5 90501b0f6e138f41835f4c40d664f487): `mx` 1 / 2, `mr` R / T, two signal sets | the MACD signal exit at the default delay and slippage | 8 of 8 |

Files per probe: `book.tsv`, `cells.tsv`, `coin3.tsv`, `endlots.tsv`, `margin-positions.tsv`, `margin.tsv`, `marks.tsv`, `positions.tsv`. Line counts:
- j: 398 / 34 / 529 / 7 438 / 4 178 / 397 / 397 / 37 906.
- stop: 746 / 63 / 993 / 1 / 1 / 745 / 745 / 7 848; the stop cells hold no end lots.
- macd: 110 / 10 / 145 / 90 / 126 / 109 / 109 / 11 968.

`cmp` and `guard.py` agree: 24 files, digest above. The master output on probe j also equals the stored output of master 45c22f351 (8 of 8), which carries digest 3062117fbfaf2209aec62ee14cdf0182 of the earlier Equiv lines.

Wall (one round, all 6 runs at once, one thread each, on 8 cores; measured):

| probe | master | head |
|---|---|---|
| j | 91.8 s | 147.0 s |
| stop | 98.9 s | 207.8 s |
| macd | 50.3 s | 66.7 s |

The lock was held 208.0 s. The head is slower on every probe. That is one round with 6 runs sharing the machine, so it is a flag, not a speed number.

Not covered:
- Runs with a new key on (`ml` / `mt` set, `sr` / `sg` / `sp`, `lr` with `ln` past 12, the combos tables); these change the output by design.
- The merge result with master: this is the branch head, as `land.sh` anchors it.

## Re-anchored to the master merge (21.12.2026, 12:48 – 12:53 UTC)

Equiv: 7f9b4225b d7055c554560d1785ad399056506235b

Why: `land.sh` refused the merge of 5daab65a5 with a conflict, so master was merged into the branch (7f9b4225b). The only conflict was this card: both sides had appended a block, and both blocks are kept. The code auto-merged: master's run M ladder (`ladder_m`, `lr` up to `ln` 16) and the branch's stop fill (`sr` / `sg` / `sp`, `TakerFill`).

Gate on 7f9b4225b:
- `vps-check . all wickentry`: rc 0; lint-gate 8 hits, budget 8; 1 782 passed, 0 failed.
- `vps-check . clippy` (`-D warnings`): rc 0.
- `cargo fmt --check`: rc 0.

How: the same driver, cells and settings as above.
- Old: the same master binary, md5 129b6fb0c032517cdbe995e360bb86a0 from master 3d04f14a6, which is still `origin/master`.
- New: `/data/tk1125/equiv-probe/bin/alpha-wickentry-sab.7f9b4225b`, md5 ff11c5c8f6dedd0cc2d16cb79bdf7dd8, built from the merge commit.

Result: 24 of 24 files byte-equal (j 8 of 8, stop 8 of 8, macd 8 of 8), and the digest is the same as for 5daab65a5. The master output on probe j again equals the stored output of master 45c22f351 (8 of 8).

Wall (one round, measured): srv load was 6.1 at the start because another build was running.

| probe | master | head |
|---|---|---|
| j | 170.0 s | 229.5 s |
| stop | 175.1 s | 279.2 s |
| macd | 96.8 s | 127.6 s |

The lock was held 279.4 s. The head is again slower on every probe (1.3 – 1.6×). It is a flag, not a speed number.
