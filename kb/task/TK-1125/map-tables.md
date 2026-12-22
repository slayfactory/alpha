# TK-1125: `book rings`, the tables of the map of the blow (PS-1476)

Branch `t3/tk1125-map-read`, code `src/wickentry/book/rings.rs` (tests `rings_tests.rs`), a child of `followtables.rs` so that band, R, win / loss, МПП / МПУ, months, ten best and three coins are its code. Specification: `macd-exit/blow-map-prereg.md` § 4. Tables and gates only, no verdict here.

Owner: «Почему именно 4% за одну секунду?» · «брат у нас конвенция скорости. все долэно быть на раст за исключением мелких скриптов который не влияют ни на что» · «нет выход может быть любой какой придумаешь но соответствующий риску профит должен быть тогжа».

## Run (srv, 22.12.2026)

`/data/tk1125/map-read/read-map.sh` (`tools/p42/tk1125/read-map.sh`): `book walk --stored-only --threads 6` over the four grids, then `book rings --walk walk.tsv --gap 0.17 --gap-slow 0.30`. Binary md5 8d201a7704c8e81fceb80accfb40516b (code 64428a3c0). Wall, measured: walk 5.2 s, rings 9.3 s (unit 14.9 s, peak 377 MiB). Nothing downloaded; directory 47 MB.

| file in `/data/tk1125/map-read/` | md5 |
|---|---|
| walk.tsv | 1acdd629a2583c4b2875a57a0d0cd1b5 |
| out/own.tsv (MAIN 1: union, each neighbour before dedup, mean of eight) | 0d7396461322ea411ef8df680ef4549c |
| out/slow.tsv (MAIN 2: slow fills, the centre's lost trades) | db4496a4970bcfdd7f93f75328ec8827 |
| out/rings.tsv (size: two sources; time at 4 %) | b15fc83e34c9d0d869603dd05b949950 |
| out/five.tsv (5 % and more, beside the whole centre) | 796fecbddab1d976a6015b81eb7a8320 |
| out/map.tsv (64 cells x 3 prices x 3 sides) | 415938eb3f44bd586b5a3732b8b84ab6 |
| out/tails.tsv (ten best, coins, drawdown, МПП / МПУ of the centre, its 5+ and MAIN 1) | e72ea48419d27ad721e49056a0feb111 |
| out/months.tsv | c3e30c9c42c6243ee8ea74af75282405 |
| out/trades.tsv (ten best and worst by name) | 22b9eb9b2403bdf5f4750b1a3d0507c1 |
| out/gates.tsv | 8aa2e7ba23b75e1f07091ab284ce1a72 |
| out/hand.tsv (own shorts of MAIN 1 with the nearest centre fill) | 0a3e733eaad33982f8e67abe0b1b3c17 |
| out/join.tsv (empty: no misses) | d41d8cd98f00b204e9800998ecf8427e |

## Join and gates (counts)

- 123 758 lots, 64 cells, 4 grids. Fills without an order 0, order price differs 0, orders with two fills 0.
- (a) `q-be4-w1000` against row 39 and `a-be4-w1000` against row 6 of the pause run: coin, side, times and prices equal on all four grids (md5 of the sorted rows; done by `awk`, not by the reader).
- (b) the four `run.json` are there; 64 cells a grid.
- (c) walk: share of known books by cell 95.6 - 99.3 % (netted lots count as known).
- (d) filled orders with a blow under the cell's size: 0.
- (e) `lots_a_grid_*` in `gates.tsv`. Under 40 trades a grid: the short side (22 - 25) and the long side (29 - 34) of the six `be8` cells. **The reader does not grey them: the reader of the tables must.**
- `stop not in rr-lots` 0; phantom netting legs dropped 702 (none in the centre); LYNUSDT lots 0.
- Cross-check with the earlier reader: the centre gives 386 trades (183 long, 203 short) and 399.99 $ at the real price; `spec-v6-reading.md` has X3 at 386 trades, +401 $.

## Choices a reader must know

- A trade is a filled lot. A netting leg without money is in nothing, presence of a fill included.
- One 500 $ deposit a cell and grid, first come, a lot is taken only while its whole size fits (the `fills-only` rule; X3 was read on one deposit). It refuses 1 783 of 123 758 lots. «The centre has a fill» asks every lot, refused ones too. A union of cells takes each trade with its own cell's deposit.
- Size = `net_usd / net_bps`. Stop: `q` cells the engine's `r_pct` of `rr-lots.tsv`, `a` cells 1.5 %. R = $ / (size x (stop + 4.9 bps)).
- The same trade in several cells: the cell fewest grid steps from the centre, then the smaller window, then the smaller blow.
- MAIN 1 neighbours are the eight cells of the brief. Map neighbours are one step of blow or window under the same stop and bounce rule: a `bb2` row looks at `bb2` rows (and the 4 % row); a scaled row at scaled rows; the 4 % row takes `bb2` where there is one.
- Ring union at 1 s: `be2.5-bb2`, `be3-bb2`, `q-be4-w1000`, `be5-bb2`, `be6-bb2` at 1000 ms.
- Prices: `model`; `gap` = model - 0.17 $ a trade (0.30 where `max1s_pct` < 4); `real` = the walk's price, else `gap`. `known_pct` is printed on real rows. A netted lot left as a maker: its model price is the real one.
- `map.tsv` `wide_*`: sup-t over the long and short rows of all 64 cells, one factor a price; `diff_wide_*` the same for the difference to the centre.
- `$` = sum of the grids / 4, counts too; the band of R a trade is the band of the sum of R over the trades.

## Hand check: 5 own shorts traced to `fills.tsv` of `run/p<grid>`

| cell, grid, coin | neighbour row (line) | t_in_ms | $ | nearest centre short of the coin (line) | distance |
|---|---|---|---|---|---|
| 58, 750, UAIUSDT | 28971 | 1790933398888 | -2.3787 | 10655, t_in 1790933312869 | 86.0 s |
| 13, 250, IRYSUSDT | 11201 | 1792784057244 | -2.6842 | 10789, t_in 1792784153498 | 96.3 s |
| 58, 250, QUSDT | 29316 | 1793085399642 | +9.1959 | 10829, t_in 1793061117073 | 24 283 s |
| 58, 250, AGTUSDT | 29400 | 1794387910178 | -3.8053 | 10895, t_in 1794387689796 | 220 s |
| 58, 0, AGTUSDT | 29302 | 1796288304698 | -4.9765 | 10914, t_in 1796281144069 | 7 161 s |

All five are further than 60 s from any centre fill, and `p_in`, side and $ are the rows' own.

## Mutation check

One throwaway branch in CI (GC run 51031901709, deleted after), seven lines broken at once, seven tests failed and 1 999 passed:

| broken line | failed test |
|---|---|
| `near`: `<= NEAR_MS` -> `<` | `own_is_no_centre_fill_on_coin_side_and_grid_within_a_minute` |
| `ring`: `max1s >= lo` -> `>` | `a_ring_holds_its_lower_edge` |
| `Fill::at`: fast and slow gap swapped | `the_gap_by_the_speed_of_the_blow_and_the_walk_where_it_is_known` |
| `dedup`: `k.cell != f.cell` -> `==` | `the_same_trade_of_two_neighbours_counts_once_in_the_nearer_cell` |
| `load_grid`: `*times == 2` -> `3` | `join_misses_are_counted_and_listed` |
| `slow`: `max1s < SLOW_PCT` -> `<=` | `slow_fills_and_the_centres_lost_trades` |
| `from_store_covered`: the cover filter off | `book::tests::stored_only_never_downloads` |
