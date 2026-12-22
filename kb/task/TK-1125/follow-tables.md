# TK-1125: `book risk` over fills, the reading tables of the entry WITH the blow (PS-1473) - built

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

## Built (22.12): `book risk --fills-only` (`src/wickentry/book/followtables.rs`)

Command, srv, `/data/tk1125/follow-read/` (the binary `alpha-wickentry`):

```
./alpha-wickentry book risk --fills-only --run ../blow-follow/run/p0 ../blow-follow/run/p500 \
  --cells ../blow-follow/cells-follow-p0.tsv ../blow-follow/cells-follow-p500.tsv --names ../blow-follow/cells-follow.names --out full-out
```

Step 2 (only when `walk-cells.txt` is not empty: an empty `--cells` walks every cell). The walk is the binary of `t3/tk1125-blow-follow`:

```
<blow-follow binary> book walk --entry taker --risk 5 --stops full-out/stops.tsv --exit-deeper 500 --cells "$(cat full-out/walk-cells.txt)" \
  --fills ../blow-follow/run/p0/fills.tsv ../blow-follow/run/p500/fills.tsv --store /data/tk1125/book-store --out walk.tsv
```
then the first command with `--real walk.tsv`.

Out: `read.md` (gates, main cells, delay, `r12` against `e12`, map cells walked or labelled), `cells.tsv` (price, cell, side: every § 4 column), `delay.tsv`, `gates.tsv`, `pair.tsv`, `months.tsv`, `trades.tsv` (ten worst and best, GMT+4), `stops.tsv`, `walk-cells.txt`. stdout: gates and counts.

Wall 8.3 s for 222 cells x 2 grids, 385 609 lots (measured; base of `book risk` 25.6 s).

## Choices (ours, where § 2 - § 4 do not say)

- A trade = a lot; netting legs (`how` 21 with one moment in and out: 0 $) are left out. One deposit a (cell, grid), shared by longs and shorts, in the order of the fills.
- A lot the volume cap filled in part keeps its smaller size and the row's planned loss (5 $ / 2.85 $); counted in `gates.tsv` `partial`.
- 3-day blocks by the fill, months by the exit (GMT+4). Widened band: sup-t over the 216 map cells x long / short at the model price, the same factor at the book's.
- `r12` against `e12`: all filled entries of both that stand at the same (grid, coin, side, fill moment), no deposit.
- Gate (c): the loss of a stopped lot twice, the price move alone and after the 7 bps; the 1.5 x stop flag reads the price move. All filled lots, refused ones too.
- Messages: entries sent (filled and `no print`) and the stop / MACD exits; a netting order is counted once, as its entry.
- Holm: two-sided normal p from the block standard error over the six main sides.

## Counts of the full run (no $ or R read)

385 609 lots, 3 053 netting legs, 15 868 LYNUSDT out; (b) 0 fills later than 1 s, 0 before the order, 0 lots without an order. «A print of its own taker side or worse» and «no fill at the trigger's price» are not in the tables: they rest on the engine's tests.

| main cell | lots a grid | behind the extreme | median, % | bounce to break p10/50/90, ms | stopped, mean price loss % (stop 1) |
|---|---|---|---|---|---|
| `a1` | 560.5 | 46 % | +0.03 | 304 / 1 158 / 4 149 | 1.08 |
| `n` | 1 601.5 | 54 % | -0.10 | - | 1.05 |
| `o1` | 272 (floor 150) | 5 % | +1.07 | 458 / 2 015 / 5 765 | 1.04 |

The summary of this run also prints `cells to walk 0`.

## Next

Coordinator: read `full-out/read.md` on srv; the branch is not merged and has no verifier.
