# TK-1125: `book risk`, the reading tables of the risk run (Rust)

**Seconds in minus are not computed: the engine's `rr-*.tsv` do not carry them (holds, wins and losses apart, are given).**

Branch `t3/tk1125-rr-read`, code `src/wickentry/book/risktables.rs` (tests `risktables_tests.rs`). Specification: `macd-exit/risk-reward-prereg.md` § 3 - § 5 (`t3/tk1125-runs`), columns `risk-reward-keys.md` (`t3/tk1125-risk-reward`). Tables only, no verdict; the registered run is not read, no dollar of the gate cells is interpreted.

Owner: «соответствующий риску профит должен быть» · «чтобы например мы тратили при этом стопе 1 или 2% а зарабатывали в два раза больше» · «ведя позициюю таким образом чтобыы в ЛЮБОМ случае ослабить убыток» · «лонги надо отделить от шортов» · «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже» · «все долэно быть на раст за исключением мелких скриптов который не влияют ни на что».

## Command for the full run (srv)

```
/data/tk1125/rr-read/alpha-wickentry book risk \
  --run /data/tk1125/risk-reward/run/p0 /data/tk1125/risk-reward/run/p250 /data/tk1125/risk-reward/run/p500 /data/tk1125/risk-reward/run/p750 \
  --names /data/tk1125/risk-reward/cells-rr.names \
  --pair blow-s2-s1-w0-n0-p0,blow-b2-s1 --need blow-t-s1-k2-q1 \
  --real /data/tk1125/rr-walk/walk-all.tsv /data/tk1125/rr-walk/walk-parts.tsv \
  --out /data/tk1125/rr-read/out
```

`--real` takes the `--out` tables of `book walk` over the same fills, the second pass after the first; a cell a walk lacks counts as unknown exits in gate (e). Without `--real` the tables are at model prices only. `--pair` and `--need` repeat. Output: `read.md`, `cells.tsv`, `months.tsv`, `pair.tsv`, `need.tsv`, `check.tsv` (rows of the engine that differ; empty = the gate).

## How it counts (choices a reader must know)

- A trade is a position; unit = sum of the grids / their number, counts too. A position open at the end of its tape is apart (`open_end`).
- R of a position = $ / (its size x (stop + 0.049 %)); the size is the lots table's. A clean stop is -1 R. «-1 R or worse» = R <= -0.95 (the engine's cut). МПП / МПУ are the engine's `mfe_r` / `mae_r` (price distance / stop distance).
- A win is $ above 0; a position whose net the engine printed as `0.0000` (no minus) was above 0 unrounded and counts as a win (found on the run: one such position in cells 261 and 262 of grid 250).
- `capped`: the engine's rule, positions in the order of `rr-positions.tsv`; the share is recomputed and compared with `granted` on every run.
- Real price: the walk's `real_net_usd` of rows with status `walked`, else its `net_usd`; a lot's parts are summed; `no_answer`, `no_book`, `frozen`, `mixed` are unknown exits and keep the model price. A cell with over 5 % of its exits unknown (all grids, all sides) gets `real_label` = `no` on its real rows: the numbers stand, `passes` is empty (verifier of `book walk`). Several `--real` tables: a (cell, grid) of a later one is taken from it alone (give the second pass after the first); `read.md` names those cells.
- Band: 3-day blocks of the opening time, 4 000 draws; widened = +- sup-t x SE over all cells and the sides all / long / short of the call, one factor per (account, price). The 24 side rows of § 2 are not in this family (no input).
- Bar (§ 5), columns of `cells.tsv`: `bar_wide` (widened band above 0), `bar_ratio` (mean win R / mean loss R >= 1.5), `bar_no_best3`, `bar_neighbours` (all neighbours and the cell above 0), `passes`. Neighbours = next stop lower and higher with the same target, next target with the same stop, same entry / form / MACD / steps; the 5 % row is no neighbour; a cell with none does not pass. They need `--names`.
- Pair: the same fill (grid, coin, side, opening time) in both. The difference is account minus account: a position only one cell has stands in it and in the line «rest» (`only_s`, `only_b`, `only_usd`). On the gate's MAIN 1 twins the lots pair 397 = 397 but `s` has 3 positions more (a later rung opens a new position after `s` left).
- Four lines, in this order, a pair in one only: `b` stopped at -1 R and `s` lost less; `b` broke in plus below +1 R and `s` left later; `b` won 1 R or more and `s` left earlier with less; rest.

## Gate and time (measured)

- `/data/tk1125/risk-reward/out-gate` (md5 `rr-cells.tsv` 8078521838616acc61b78f598802aeae, `rr-lots.tsv` 488621db4b2b9c63425d4d00c8b45027, `rr-positions.tsv` 0fdf7d9e48a0dc07c68aa128b4df96ac): 552 rows of `rr-cells.tsv` (planned and capped, sides, months), 0 differ; shares against `granted`: 0 of 21 009 differ. Wall 0.7 s.
- Walk table joined on the gate fills: 0 positions lacking, 0 model $ differences (books only for the site cells, so its real prices mean nothing).
- The registered run itself, counts only (`run/p{0,250,500,750}`, 297 cells, 763 777 positions; srv load 11 on 8 cores): 28 512 rows of `rr-cells.tsv`, 0 differ; shares against `granted` 0 differ. With `walk-all.tsv` alone: unknown exits 5.01 % (54 of 297 cells over 5 %), 23.1 s. With `walk-parts.tsv` after it: 0.86 %, 0 cells over, 0 positions lacking, 0 model $ differences, **25.6 s**.
- Synthetic set before the run ended (the gate cells copied to 297 cells x 4 grids, 924 396 positions, with `--real`; srv load 13.6 on 8 cores): **24.4 s**, 18.1 s without bands, peak 924 MiB.
