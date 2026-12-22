# Another list for the blow entry: the tables (PS-1480, PS-1481)

Tables only, no reading. Protocol: `new-list-prereg.md`, `new-list-amend-1.md`. Reader: `alpha-wickentry book elsewhere --lists` (`src/wickentry/book/newlist.rs`), run by `tools/p42/tk1125/read-newlist.sh`; srv `/data/tk1125/new-list/`, binary md5 `9f7956b3…`, `walk.tsv` md5 `15878c1c…`.

## The fault of the first tables (verifier's RETURN of d3eb1b5ab)

The fill rule counted prints from the arrival plus 50 ms, the order's flight added twice (`t_order_ms` is already the arrival), so lots filled in those 50 ms read as not filled: MAIN whole of the added went from −87.12 to −55.50 $ on X3 and from −192.52 to −144.00 $ on `a`; by the fill rule the added real is +190.15 $ on 234.25 trades (was +158.53 on 231.75) on X3 and +200.91 on 231.25 (was +152.39 on 229) on `a`, at the bounce print (at the order mark `a` is +182.0 on 232). The 1 770 rows without the fill rule are byte for byte the old ones. Line by line: `new-list-res-changes.tsv`.

## The walk (books of all listed lots, fetched, read, thrown away)

- 6 864 lots, 433 coin-hours asked, 0 without a file at the vendor, wall 62 s (the hours fetched again); only the column `entry_at_usd` of `walk.tsv` differs from the first walk.
- Unknown book (not in the real sum): X3 34 lots, `a` 27, twin 40. Resting exits at the model price: 66 lots of `a`.
- Exit book holding less than the lot within its deepest band: 0 lots (`beyond_depth`).

## Files

| file | what is in it |
|---|---|
| `new-list-check.tsv` | the counts of § 5 of the protocol, as sent before the real price |
| `new-list-rules.tsv` | the rules of the same section, a print made later: one cell, the grid count of the twin's row, reads `-` where the one sent before the real price had 2 275.25 |
| `new-list-res-answers.tsv` | MAIN and its parts (`price` = `real less model`; `days` = whole / the stops / the exits by signal / the entry), model and real rows, the cuts without 4 December and the last 72 h of a contract |
| `new-list-res-cells.tsv`, `-splits.tsv`, `-months.tsv` | every list: wins, worst, МПП / МПУ, drawdown; long / short, price step bands, months |
| `new-list-res-fill.tsv`, `-thin.tsv` | the fill rule by list; the exit book by volume band |
| `new-list-res-account.tsv` | trades at the same time |
| `new-list-res-reinvest.tsv` | the 500 $ deposit that reinvests: end, months, drawdown, win share, mean win / loss, profit factor, Sharpe (every day of the window, x sqrt 365), worst trade, median МПП / МПУ, days in plus / minus, loss run, hold; each grid, their mean, the lowest and the highest |
| `new-list-res-displaced.tsv` | lots one list's own deposit takes and the joint deposit of old and added refuses, and the reverse |
| `new-list-res-changes.tsv` | the lines of the reading (branch `t3/tk1125-new-list-read`) that the repair changes |

`$` = the four grids / 4; every `$` column has its `%` of the 500 $ deposit beside.

## Two accounts, and the counts of one list

- The reinvest table and MAIN are two accounts: the table takes lots in the order of the first fill, those that fit the deposit; MAIN in the order of the first order sent (X3 old there: 222.25 trades).
- 230 against 223.5 on X3 old, a grid: 230.0 filled lots with 5 % at the order mark, 228.75 with 5 % at the bounce print, 225.75 fit the deposit, 223.5 by the fill rule.
- A lot not filled holds the deposit up to the model's exit of that lot.

## Gate of the reinvest rule

The same function over the map reading's own trades (`book rings`, `out/reinvest.tsv`, run `blow-map`, `walk.tsv` of `map-read`): X3 5 % and more, fixed 363.03 $ on 226 trades; ends 985.17 / 964.90 / 1 040.65 / 1 028.45 $ on grids 0 / 250 / 500 / 750; months of the mean deposit 59.5 / 11.7 / 12.8 %. The reading's `five.tsv`, `tails.tsv`, `rings.tsv` are byte for byte those of `map-read/out`.

That gate selects 5 % at the order mark and takes 0.17 $ off a lot with no book, as the map reading does. The list's own table selects 5 % at the bounce print and takes the volume band's gap, as MAIN does.

## Left-overs

`read-old`, `lists-old.log` and the two worktrees that are gone were the executor's own, of this task.
