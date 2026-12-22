# Another list for the blow entry: the tables (PS-1480, PS-1481)

Tables only, no reading. Protocol: `new-list-prereg.md`, `new-list-amend-1.md`. Reader: `alpha-wickentry book elsewhere --lists` (`src/wickentry/book/newlist.rs`), run by `tools/p42/tk1125/read-newlist.sh`; srv `/data/tk1125/new-list/`, binary md5 `876ed102…`, `walk.tsv` md5 `b3cb62ef…`.

## The walk (books of all listed lots, fetched, read, thrown away)

- 6 864 lots, 433 coin-hours asked, 0 without a file at the vendor, wall 31.7 s.
- Unknown book (not in the real sum): X3 34 lots, `a` 27, twin 40. Resting exits at the model price: 66 lots of `a`.
- Exit book holding less than the lot within its deepest band: 0 lots (`beyond_depth`).

## Files

| file | what is in it |
|---|---|
| `new-list-check.tsv`, `new-list-rules.tsv` | the counts of § 5 of the protocol, as sent before the real price |
| `new-list-res-answers.tsv` | MAIN and its parts (`price` = `real less model`; `days` = whole / the stops / the exits by signal / the entry), model and real rows, the cuts without 4 December and the last 72 h of a contract |
| `new-list-res-cells.tsv`, `-splits.tsv`, `-months.tsv` | every list: wins, worst, МПП / МПУ, drawdown; long / short, price step bands, months |
| `new-list-res-fill.tsv`, `-thin.tsv` | the fill rule by list; the exit book by volume band |
| `new-list-res-account.tsv` | trades at the same time |
| `new-list-res-reinvest.tsv` | the 500 $ deposit that reinvests: end, months, drawdown, win share, mean win / loss, profit factor, Sharpe (every day of the window, x sqrt 365), worst trade, median МПП / МПУ, days in plus / minus, loss run, hold; each grid, their mean, the lowest and the highest |
| `new-list-res-displaced.tsv` | lots one list's own deposit takes and the joint deposit of old and added refuses, and the reverse |

`$` = the four grids / 4; every `$` column has its `%` of the 500 $ deposit beside.

## Gate of the reinvest rule

The same function over the map reading's own trades (`book rings`, `out/reinvest.tsv`, run `blow-map`, `walk.tsv` of `map-read`): X3 5 % and more, fixed 363.03 $ on 226 trades; ends 985.17 / 964.90 / 1 040.65 / 1 028.45 $ on grids 0 / 250 / 500 / 750; months of the mean deposit 59.5 / 11.7 / 12.8 %. The reading's `five.tsv`, `tails.tsv`, `rings.tsv` are byte for byte those of `map-read/out`.

That gate selects 5 % at the order mark and takes 0.17 $ off a lot with no book, as the map reading does. The list's own table selects 5 % at the bounce print and takes the volume band's gap, as MAIN does.
