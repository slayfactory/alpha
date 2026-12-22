# TK-1125: the next extreme as an engine key (`wx`), PS-1495

Executor notes. **No $, R or win count of any second lot was printed or read: gate 2 is not passed.** No verdict, no label (PS-1494 point 10 needs the money).

## Code

- Key `wx` (`src/wickentry/blow.rs`, `engine.rs`, `run.rs`): absent / 1 = today; 2 = the next extreme alone; 12 = both in turn. Refused unless `bx=2`, against the move, no `b2`, or on another value.
- `wx=12`: the second lots are a set of their own (ledger, average stop, fill cap), taken after the first lots' exits are final; size never above the first lot's; rung 102 in `fills.tsv`.
- `blow-orders.tsv` of a plan with a `wx` cell: `gone` = `passed` / `new blow`, columns `wx_blow_pct`, `wx_way_pct`.
- Tests: hand tapes in `blow_tests.rs` (`wx_*`, `the_key_wx_*`).

## Choices where the text left room

- «A new counted blow» = the quiet-minute rule, armed or not.
- The stop's size formula is that of the engine (`rq=1`: 5 $ / (distance + both fees), at most 500 $).
- `wx=12` second lots do not pool with first lots: else a later wave's first lot would change and gate 1 could not hold.
- Netting (`np=1`) does nothing in these cells: exits tied to the risk are not netted (engine as it is).

## Runs (srv, `/data/tk1125/next-extreme/`)

| script | what |
|---|---|
| `gate.sh` | cells 401 / 421 + `wx=1` against `line-flight/run`, engine's coin list |
| `run.sh` | 6 cells x 4 grids, 538 coins, `blow-elsewhere/ctx`, `topn=0` |
| `walk.sh` | `book walk --cap-own --discard` (tape cap on by default), 5 % then 4 % |
| `tables.sh` | `book flight` over the four grids, output `out/table.tsv`, unread |
| `gate2.py`, `gate2sub.py` | gate 2, order columns only |

Scripts: `tools/p42/tk1125/next-extreme/`. Build: `BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh /data/tk1125/next-extreme/alpha-wickentry build`. First run: binary md5 `ac95a0f7` (commit `082802e7e`); re-run `8d332bbe` (`7704838bc`, the log fix): `fills.tsv` byte-equal on the four grids.

- Byte gate: `fills.tsv` and `blow-orders.tsv` of `wx=1` equal cells 401 and 421 on all four grids (`gate.log`).
- Run: 101-108 s a grid. Walk: 312 s (5 %, 16 210 lots), 564 s (4 %). Reader pass for gate 2: about 6 min.

## Gate 1: passed

The first lots of `wx=12` are those of `wx=1` in every field on the four grids and both sources (0 lines on either side). Only the running numbers `ep` / `pos` / `lot` and the order of equal rows differ.

## Gate 2: not passed (97 % asked)

Reader: binary `new-highs/bin/alpha-wickentry.a7f45be3` run by me into `next-extreme/reader/` (its branch was not pushed; its source was read in its worktree). Grid 0, source 5 %, (coin, side, ms of arrival, price). Table `macd-exit/next-extreme-gate2.tsv`.

- All: 726 of our 1 404 sent second orders = 51.7 %; 64.5 % of the reader's 1 125.
- Where no order of ours met a flight rule (no resting order of an older extreme, no rejection): 470 of 471 = 99.8 %.
- Cause: the reader's order is the old rule (`bounce_fill`: taken back on a new extreme in flight). The cell (`bx=2`) is post-only and rests at the old extreme. PS-1495 point 1 says «as in the cell».
- Check on the cell itself (no `wx`): the reader's E0 equals the order of cell 401 in 1 787 of 3 328 = 53.7 %; where the cell's order is plain, 1 684 of 1 709 = 98.5 %.
- Open: the reader needs the `bx=2` rule, or the gate's text needs a new amendment. The money is in `out/table.tsv` and `walk-all.tsv`.

## Counts

`macd-exit/next-extreme-counts.tsv`: lots per grid and cell, second lots, share of second lots where the way (not the blow) sets the stop.

## Not done

Item 3's tables of money (MAIN in R with 2.8 SE, `wx=12` by wave, chains, classes, `wave` of PS-1495 9, months, coin lists, without the 329, coarse step). `book flight` covers $, sides, months, drawdown, Sharpe, wins, worst; the rest has no reader yet.
