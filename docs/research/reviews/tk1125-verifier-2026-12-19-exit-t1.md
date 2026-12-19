# TK-1125 verifier: T1 exit floor branch (`t3/tk1125-exit-target-coin-audit` @ 9b0d6c8a1) — RETURN

Owner words: «вот тебе тейки на тесты» (В-345). Read only; tests not rerun (executor: 183 `wickwalk` ok on srv).

Scope vs owner words: in scope — T1 (exit floor at the entry plus fees) is the test of the owner's «тейки»; nothing beyond PS-1430 was added to the label.
Speed first: the R1′ swept table (7c61e1922) is a speed refactor of the registered draw loop; it gives the same numbers (below), but the branch carries no «Equiv:» line and the landing speed gate will fire.

## Items

1. **The branch does not merge cleanly into master**: `git merge-tree master t3/tk1125-exit-target-coin-audit` → CONFLICT (content) in `kb/task/TK-1125.md`. Both sides appended at the end of the card (master: the trades-tab and the v6 paragraphs and the `Equiv: 6f226bb73` line; branch: the exit-and-coin paragraphs). Fix: merge master into the branch and keep both blocks.
2. **An «Equiv:» line is needed**: the subject of f80c37571 holds «Speed first», and the diff holds `.rs` files, so `tools/land.sh` (line 233) needs an anchored `Equiv:` line in the card or the review dir. 7c61e1922 is also a real refactor of the null; put its equivalence in that line (old loop vs swept table: same draws, see item 1 of the checks), anchored to the head after the merge.
3. (minor, fix with 1) `t1/exitt1.csv`: the last two header columns `z_with_bound,above_with_bound` hold the open bound `$` and an empty field (`exitt1.rs` ~line 741 writes `rw.bound` and a trailing comma). Rename the header (e.g. `bound_usd_again`) or write the A5 z and flag there; the md A5 table is right.
4. (minor) README § 6.1: 9 of 24 `z` cells are truncated, not rounded (e.g. `r0-ph500` m 10: −0.5507 → «−0.5»; `W10s10-ph0` m 10: 1.7478 → «1.74», `exitt1.md` A5 says 1.75). No «above» flag changes.

## Checks that passed

* R1′ swept table vs the registered loop (PS-1430: «500 draws nested per (draw, coin, part), fixed seed»): the RNG stream is unchanged (one `splitmix` per touched position, `% pool.len()`, same index); the index is mapped to its rank in the sorted pool and the table holds `r1p_usd` at that delay. The table = the old loop: same exit rule (`order_at` with no floor = `delayed_centre_exit`), same window-then-later-windows search from `t_close + d`, same maker exit `$` (two fees), same open mark (last cached print of the last window with prints, one fee); the reuse shortcut holds because the first exit at or after a start is the same for every start inside `[p0, px]`. Same null distribution → no amendment needed; the test `the_r1p_table_sweeps_the_delays_and_equals_the_single_delay_result` checks table vs single delay only through the new code, so the equivalence above is by reading.
* No look-ahead: the floor reads only COVERED lots (`arrj <= k`) at print k (C4); the centre is the grid at `t − LAT`; the carry reads later windows (`w0 >` base, same month) from `t_close`. Open positions are marked to market at the last cached print, entry fee paid (`walk_tapes`, `r1p_table` `open`).
* The base walk change of 0e4787fa2 (an opposite fill counted in the position's fills) changes no money; the base has 0 reductions (`summary.md`) and the base episodes / fills are `cmp`-identical to the stored walks (README § 6).
* README § 6.1 table vs `t1/exitt1.csv`: touched / forced / open, change `$` and %, bound — 24 of 24 rows equal; § 6.4 R1′ mean / p5 / p95 ranges and 38 of 48 positive equal; QUSDT +14 029.4 of +30 691 = 45.7 %, up 15 of 16 equal (`exitt1-coins.tsv`).
* `kb.py check` on the branch: 0 errors. `chron.py check`: 10 errors, none on PS-1430 / L-1032 (they are links of other branches: В-346, flat-spikes, TK-1111, TK-1108, TK-1123).

## Re-verification at 68213d02d (diff since 9b0d6c8a1) — RETURN

Scope vs owner words: unchanged, in scope. Speed first: the `Equiv:` line for 9dce68a32 is present (equivalence by reading).

Fixed: items 3 and 4 (CSV header `part_bound_usd`, 29 columns; README § 6.1 has 24 of 24 rows equal to `exitt1.csv` with z rounded to 2 places); no conflict markers in `kb docs src tools`; the code diff is two string literals (`exitt1.rs`) and one doc comment (`exitcarry.rs`).

Still open:
1. **The merge with master is not clean again**: master moved to aaf36e749 (`t3/tk1125-flat-spikes-run-2` landed 21:23) after the branch's master merge (4c231dda1). `git merge-tree --write-tree master t3/tk1125-exit-target-coin-audit` → CONFLICT (content) in `kb/task/TK-1125.md` (both sides edit near line 914 and append at the end). Merge master again and keep both blocks.
2. **Re-anchor the `Equiv:` line after that merge**: `land.sh` accepts an ancestor only when the diff from it to the head holds only `docs/research/reviews/` or `kb/task/` files; the new master merge brings `src/` files (e.g. `src/wickfit/regime.rs`), so `Equiv: 9dce68a32 …` will stop matching. Add the same line with the new merge SHA (as the earlier «re-anchored to the master merge» lines do).
