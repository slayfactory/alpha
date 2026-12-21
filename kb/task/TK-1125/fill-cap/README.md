# TK-1125 per-lot fill cap (the turbo-critic's P / S1): Rust, tests, state

Branch `t3/tk1125-fill-cap` (master e1d0d37ae + `t3/tk1125-liquidity-coin-ban-rust-2` 3d6630198, merged; the design record `docs/research/reviews/tk1125-turbo-critic-2026-12-21-liquidity-bar.md`). The main task card [[TK-1125]] is untouched.

Owner words (21.12): «щас делай» (after: the coin ban does not catch the impossible lots, the per-lot cap does) · «ненене. есть монеты в которые в целом нелльзхя заливаться потому что есть риски огромных проскальзываний и неоткрытий и незакрытий по тем ценам по которым нам надо» · «пусть супер критик перепридумает порог по ликвидности чтобы у нас не было такой ебанутой статистики и невозможной как по аке и лин».

## State (context 265k reached: written, not run)

DONE in code (not yet compiled green: srv build `bash tools/p42/build-srv.sh /data/tk1125/fill-cap/bin/alpha-wickentry build` was queued; CI on the pushed head is the gate):
- `src/wickentry/fillcap.rs`: `FillView` (v, bm, cap, lot_usd), `matches_at` (the ONE predicate; `fillreal::matches` calls it), `matching_usd`, `ms_has_match`, `CapBook::grant` (Hall's condition: the fills of one side that only the same prints can fill share `cap x M`; price priority = the engine's order), `e8`.
- Cell keys (`run.rs` `Extras`): `fc` = cap in % (100 = P, 25 = S1; 0 off), `fs=1` = the side rules alone (no cap); both off = the stored engine byte for byte (no key printed, `Scan::fill` None, `Fill.w` 1.0 multiplies to the same bits). The old entry engine (`run_inner`) refuses them.
- `walk.rs`: `exit_side_ok`, `taker_fill_at_bm`, `walk_centre_stop_fill_bm` / `walk_centre_stop_secs_fill_bm` (the critic's F1: a stop, a target-through-at-arrival and a MACD signal exit fill at the first print of their own aggressor side; `start` = the walk of the rest of a part-filled lot from print `start` with that second's target); `macd.rs` `PosIn.bm`.
- `engine.rs`: `Scan.fill`; `gen_core`: refusal 5 (the touch's millisecond holds no print that could trade against the order: the scan goes on after it), 6 (nothing granted: re-armed next second), the entry granted `w = grant / lot_usd` of its lot (`Fill.w`, `Fill.m_in`); `cap_exit`: a maker exit (`how` 0) is granted the matching $ of its second (shared by `CapBook` with the entries of the same side), the share granted leaves, the rest is walked on from the first print of the next second; the lot stays ONE row (net and p_out = blend by share, t_out / how = the last piece, `Fill.parts` = number of splits). `WalkMemo` key has `fill.is_some()`.
- `retune/driver.rs`: tape loaded with `slice_usd_bm` only when a cell has `fc` / `fs` (`TapeWin.fill`); `account`, `lot_usd`, `MarkFill.w` scale every $ by `w` (marks, realised, dd, dump `net_usd`); `fills-cap.tsv` (cell, phase, job, ep, coin, pos, lot, w, m_in_usd, parts) written beside `fills.tsv` (format unchanged) when a cell has the keys.
- Tests `src/wickentry/fillcap_tests.rs` (hand tapes: predicate, matching $ half-open / other aggressor / zero volume, 500 $ against 45.2 $ -> 0.0904, seven lots on one print share what traded, Hall's later fill, side-only keeps the whole lot, side-aware touch, zero-volume touch, exit in two pieces with the blended net, stop exit side, rest-walk start). Existing tests got `w: 1.0`, `fill: None`, `bm: None`, `coin_ban: None` at their literals.

## Not done (next executor, in this order)

1. Compile + CI green on the head (`git push -u origin t3/tk1125-fill-cap`; fix what the build or the tests show; `cargo fmt` is already run).
2. Tables module `src/wickentry/fillcap_tables.rs` (copy the structure of `coinban_tables.rs`: `read_lots`, books by month, LYN / AKE rows) + CLI `alpha-wickentry retune fill-cap-tables --dir <dump> --out`: per book and row (none / `fs` side-only / cap 100 % / cap 25 % / cap 100 % + coin ban P): lots (rows with w > 0), filled $ (sum w x 500), net $ (fills.tsv `net_usd` is already weighted), DD $ (book rows `dd` / `dd_mtm_close_usd`, worst month), by month Oct / Nov / Dec (counts and net), LYN and AKE rows, the top 10 coins by net $ cut vs the no-cap cell.
3. Driver `tools/p42/tk1125/fill_cap.sh` (copy `coin_ban.sh`): cells = the four books (`off` 0, `stop` 1001, `c2` 26, `c4` 52) x rows `;fs=1`, `;fc=100`, `;fc=25`, `;fc=100;cb=1` (cell id = k x 100000 + book cell), one pass under `flock /data/p42-engine.lock` (base 58 s for 72 cells), `--coin-ban-file /data/tk1125/coin-ban-rust/table/ban.tsv`.
4. Byte-equal gate: the no-key cells of the new dump = the stored site dump `/data/tk1125/retune-site-macd/dump/fills.tsv` (md5 per cell, 17 657 lots), and the `cb=1` cell of the coin-ban dump (`/data/tk1125/coin-ban-rust/dump`).
5. Acceptance: `retune fill-real` on the capped dump shows 0 maker fills over the cap (fillreal must read `fills-cap.tsv`: entry usd = lot_usd x w; the exit pieces of a blended row are not in the dump: the check is by entries; say so).
6. Cross-check of the cap-100 % net against the landed fill-realism `scaled net` column (`kb/task/TK-1125/fill-realism/`, `off` 12 306, `stop` 5 027, `c2` 5 193, `c4` 4 878): the `fs` row separates the F1 / F2 effect (taker price, side-aware touch) from the cap.
7. Notes here with the numbers; «Next»: critic on the reading (design § 7: capped / uncapped label, LYN December rule, S1 sign).

## Deviations from the design (stated)

- A maker exit split is ONE row with a blended net, not a Fill row per part (realised $ of the early piece is booked at the lot's last exit; the marks keep the full size open until then, so the marked DD is conservative).
- Hall's pool = entries and maker exits of one side together (as `fillreal` groups them: book, coin, side, role); the stop-restart re-walk of an earlier lot (`scfg.restart`) is not capped; `how` 33 (maker target) is not capped; netting (`how` 21) counts rows; `endlots.tsv` and the margin labels are not weighted.
- The refusal counters `fill_zero` / `fill_part` / `exit_part` of the design § 6 item 6 are not in `Drops` (they would add book columns); `fills-cap.tsv` carries `w`, `m_in_usd`, `parts` per lot instead.
- An extra row `fs=1` (side rules without the cap) beside the four asked, so that the cap and the F1 / F2 effect can be told apart in the cross-check.
