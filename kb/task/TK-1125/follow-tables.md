# TK-1125: `book risk` over fills, the reading tables of the entry WITH the blow (PS-1473) - not started

Branch `t3/tk1125-follow-read` from `t3/tk1125-rr-read` @ 6a770d87c (leave that head: the verifier has it). The executor of `book risk` stopped here at 274k context; no code of this task is written. Type: edit. Split: none, one mode of `src/wickentry/book/risktables.rs`. Speed: base 25.6 s for 297 cells x 4 grids by `book risk` (measured); lever: the same parallel read by cell and grid, bands shared a cell.

Owner: «искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «но соответствующий риску профит должен быть тогжа» · «лонги надо отделить от шортов».

## Task (coordinator's brief, 22.12)

Specification: `kb/task/TK-1125/macd-exit/blow-follow-prereg.md` on `origin/t3/tk1125-runs` @ 490bff1bb. Its cells have no `rx`, so there is no `rr-*.tsv`: positions come from `fills.tsv` (222 cells, grids 0 and 500, `/data/tk1125/blow-follow/run/p{0,500}/`, names in `cells-follow.names`, stop from the key `ihs`).

1. A fills mode (e.g. `--fills-only`): § 2 as it stands: size = 5 $ / (stop % + both fees), at most 500 $; one deposit of 500 $, first come, a second position only while both sizes fit; R = result / planned loss of that row; sum of grids / 2; LYNUSDT out; both fees 3.5 bps are already in the engine's net. A side is the ORDER's side.
2. § 4 step 1 in full: 2.8 SE first, band and widened band (sup-t over the 216 map cells and 2 sides), R a trade with its band, label 0 a side of each main cell by the ordered rules, delay rows, share of wins, mean win / mean loss in $, share of trades of 3 R and more, the pair `r12` against `e12` on the same entries, without the best ten, months, best three coins, longest run of losses, drawdown in % of 500 $, МПП / МПУ, exits by kind, ten best and ten worst by name in GMT+4, the same trades at a fixed 500 $. Step 2 = the same with `--real` = the table of `book walk --entry taker` (branch `t3/tk1125-blow-follow` has the flag; take its columns, do not copy its code).
3. § 3 gates (b), (c), (d) as counts: fills later than 1 s after the flight; mean loss of the stopped lots in % beside the stop (all, stopped within 0.25 s, within 1 s, later); share filled behind the extreme and the median distance; quantiles of bounce to break; `o` trades a grid.
4. Tests with hand fills and known answers (size, one deposit, R, label order), CI green, this card: command, choices, wall time.

Rules: no $ or R of the run is printed, read or reported (gates and counts only); no Rust build on the PC; srv build `BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh /data/tk1125/follow-read/alpha-wickentry build` (tests: `test risktables` instead of `build`; run it in the background with a timeout over 30 min, the srv slots queue); no engine run, no lock; final report at most 5 lines with wall, md5, `Pre-check:` = CI of the head SHA; do not merge.

## What `risktables.rs` already gives

- Reuse: `Ctx` (3-day blocks, `band`), `View` (account, price), `Pos`, `level`, `months`, `par_map`, `read.rs::{boot, sup_t, drawdown_of, quantile}`, `read_walk` (position key cell / phase / job / coin / pos; a later table takes its (cell, grid) alone), `walk.rs::read_fills` (fills as `Lot`s: size, `how`, `p_in`, `p_out`, `mfe_bps`, `mae_bps`).
- Different here: the account rule is «only while BOTH sizes fit» (no cut to what is left, unlike `grant`); R's planned loss is 5 $ / row as § 2 says; `Pos.sd` must be the order's side; `level` takes mfe / mae in R (`fills.tsv` has them in bps); `FEES` there is 4.9 bps (maker + taker) and here both ends are taker 3.5.
- Pitfall found on the run: the engine's tables print a tiny positive net as `0.0000`; from `fills.tsv` `net_usd` is unrounded.
- A fresh full run of `book risk` costs about 25 s; `synth`-like timing before a run exists is in `risk-tables.md`.

## Next

Start at item 1: read § 2 - § 4 of the protocol and one `fills.tsv` head on srv, then the fills loader.
