# TK-1125 verifier: `t3/tk1125-new-list` (22.12.2026)

Head `d3eb1b5ab20f252ea749eb4b2ba475ad2183f81d`, against master 7577d09db: 41 files, +8 900 −19. Protocols PS-1480 (`kb/task/TK-1125/macd-exit/new-list-prereg.md`) and PS-1481 (`new-list-amend-1.md`), note `new-list-results.md`. **Verdict: RETURN**, one fault: the fill rule starts 50 ms after the arrival, and MAIN takes the lots filled in those 50 ms as not filled. Everything else counted here holds.

No verdict on the money, that is the critic's.

## 1. The fault: the flight of 50 ms is taken twice
PS-1480 § 3.1: the prints count «From the arrival of the order until it is taken away or the lot is closed».
- `src/wickentry/blow.rs` (the `Filled` branch): `o.t_order = o.t_bounce + cfg.flight_ms`. So `t_order_ms` is the arrival already; order less bounce is 50 ms in all 14 515 orders, and fills start 0 ms after it.
- `src/wickentry/book/newlist.rs:467`: `let from = i.fill.stamp.t_order + FLIGHT_MS;`
- `src/wickentry/book/entry.rs:125` (`level`): `t: o.t_order + FLIGHT_MS`; the head of the same file says the order «comes to stand» at `t_order_ms`, and its other columns read the book there.

41 of 538 walked X3 lots a grid fill within these 50 ms. Their fill print is not counted, so the best ones (the price runs through and turns) are read as not filled.

My own count over the tape, every walked lot of the added list, a grid:

| cell | not filled, the reader | not filled from the arrival | turned | their model $ |
|---|---|---|---|---|
| X3 | 12.25 | 7.25 | 5.00 | +62.2 |
| `a` | 18.00 | 12.00 | 6.00 | +145.0 |
| twin | 18.25 | 10.25 | 8.00 | +80.8 |

No lot turns the other way. All turned lots of X3 and `a` are filled by the $ beyond the price alone, so the book at the arrival does not matter for them (twin: 7 of 8). The old list does not move (2.25 a grid both ways).

Example: NAORISUSDT, buy at 0.02138, arrival 1796425659109, fill 6 ms later, lot 262 $; 831 $ printed beyond the price from the arrival, 0 $ from +50 ms; read as not filled, model +17.50 $, real +16.24 $.

What it does to the answers, account by the first order sent, added list. X3's and the twin's `+50 ms` rows give the committed numbers back:

| cell, start | MAIN $ a grid | the entry part | MAIN a trade | real by the fill rule, a trade |
|---|---|---|---|---|
| X3, +50 ms (committed) | −87.1 | −50.3 | −0.374 [−0.85..0.00] | +158.5 $ on 231.75: +0.684 [−0.07..1.53] |
| **X3, the arrival** | **−55.5** | **−18.1** | −0.238 [−0.52..0.01] | **+190.1 $ on 234.25: +0.812 [0.02..1.62]** |
| `a`, +50 ms | −187.4 | −74.9 | −0.799 [−1.49..−0.25] | +142.7 $ on 230.00: +0.620 [−0.63..2.18] |
| **`a`, the arrival** | **−148.1** | **−35.1** | −0.632 [−1.07..−0.25] | **+182.0 $ on 232.00: +0.784 [−0.42..2.25]** |
| twin, +50 ms | −94.8 | −52.0 | −0.366 [−0.66..−0.09] | +126.4 $ on 256.75: +0.492 [−0.15..1.24] |
| **twin, the arrival** | **−63.1** | **−20.4** | −0.244 [−0.47..−0.04] | **+158.0 $ on 260.00: +0.608 [−0.04..1.32]** |

Intervals: my own 3-day blocks, 4 000 draws. My account takes 5 % at the order mark; on X3 and the twin that is the same trades, on `a` the committed bounce row is −192.5 / −84.1. The resting $ at the price are those of +50 ms (the only ones stored).

The sum of the added trades is above 0 on X3 and `a` either way, so the stop line's label does not turn. MAIN, its entry part, `new-list-res-fill.tsv` and every row «by the fill rule» of the added lists do, and X3's lower edge moves from −0.07 to +0.02.

**Repair:**
1. `newlist.rs:467`: `let from = i.fill.stamp.t_order;` and drop the import of `FLIGHT_MS`.
2. `entry.rs:125`: `t: o.t_order,`; `FLIGHT_MS` there goes, its comment too.
3. A test with a fill inside the first 50 ms. In `the_lists_their_counts_and_the_fills_for_the_walk` every fill comes 150 ms after the order, and `the_prints_are_counted_from_the_arrival…` hands the moments to `printed` itself, so no test sees the start.
4. Walk again (`entry_at_usd` changes its moment; 31.7 s) and print the tables again. Rows without the fill rule must stay as they are.

A reading on `t3/tk1125-new-list-read` that quotes MAIN or a row «by the fill rule» needs the new numbers.

## 2. The rest of the protocol against the code
- Lists A / B: my own flags from the stored wicks (last wick known at the blow: at most 24 h old; none or older than 30 days) and my own arming give the reader's lists: X3 237.0 added and 222.25 old trades a grid.
- 5 % at the bounce print: `move_pct`; +248 $ on 237 trades as registered.
- Main account: the first order sent holds the one deposit (`by_order`), whatever the lot's size.
- Unknown book: the model less the mean of the worst quarter of its volume band's gaps, 68.0 / 60.7 / 36.0 / 27.4 / 11.6 bps by my count; 34 / 27 / 40 lots.
- Remark: «An order that is not filled by this rule holds the deposit until it is taken away»; the code holds it to the model's exit of the lot. A sentence in the note is enough.

## 3. The reinvesting account
Own recount from `walk.tsv`, own code: the lot is taken at its fill while its size fits into 500 $ (an X3 lot is 264 $ in the mean, so two can stand together), sized by the deposit booked at the entry, booked at the exit, Sharpe over all 79 days.

| X3 old and added, grid 0 | mine | the file |
|---|---|---|
| trades, fixed $ | 490, 588.9837 | 490, 588.9837 |
| end of 500 $ | 1 538.7227 | 1 538.7227 |
| drawdown | 10.0678 % | 10.0678 % |
| Sharpe | 8.1051 | 8.1051 |
| worst trade | −3.4195 % | −3.4195 % |
| win share, win / loss, profit factor | 52.0408 %, 1.3834, 1.5008 | the same |

All four grids of X3 and of `a` (old and added), and grid 0 of old and of added alone, are equal too: 12 rows, 11 columns, 0 off. These rows take every trade as filled, so the fault of § 1 does not touch them; the rows «by the fill rule» of the same table it does.

Gate: `five.tsv`, `tails.tsv`, `rings.tsv` of the gate run equal those of `map-read/out` by md5.

## 4. The note's numbers; 230 against 223.5
- Nine `new-list-res-*.tsv` and `new-list-rules.tsv` equal `/data/tk1125/new-list/read/`, `new-list-check.tsv` equals `counts/`, by md5; `walk.tsv` b3cb62ef, binary 876ed102; 6 864 lots, 433 coin-hours, 0 without a file, 34 / 27 / 40 unknown, 66 resting exits: as in the walk's own log.
- `new-list-rules.tsv` is the later print, not the one sent before the real price: one cell differs (2 275.25 against `-`, the grid count of the twin's row). The note calls both files «as sent before the real price».
- 230 against 223.5 is explained by three steps, a grid of X3 old: 230.0 filled lots with 5 % at the order mark; 228.75 with 5 % at the bounce print; 225.75 fit the deposit; 223.5 by the fill rule. The note does not say it, nor that the reinvest table (first fill, lots that fit) and MAIN (first order sent: 222.25) are two accounts. One sentence is owed.

## 5. Tests, merge, CI
- Mutant branch c46a37db9 (never land): 15 tests red, 2 110 green; every broken function has a red test. In two of them (the A / B flags, the last 72 h) two broken lines share one test, so one line of each pair is proven. No mutant touches the start of § 1.
- `book/mod.rs`: `Events`, `Rings` and `Elsewhere` all stand with their arms. The merge with master is clean (tree 7ec016af3); `kb.py check` on it: 0 errors.
- GC and Quality are green on the head. The branch's own files are only `src/wickentry/`, `tools/p42/tk1125/`, `kb/task/TK-1125/`; no new Python.
- Removed files on srv: the old binaries I saw at 14:23 - 14:45 UTC lay in the task's own directory `/data/tk1125/new-list/`, made by its own runs. `read-old`, `lists-old.log` and the two worktrees are gone and the card says nothing of them: not checked.

Scope vs owner words: «если сджелки реально охуевше приносят»: the lists, the fill rule and the book are there, but the fill rule drops good trades that did fill. «почему метрики не написал основные?»: the metrics are in the table and equal my recount. «все долэно быть на раст»: all computing is Rust.
Speed first: the walk took 31.7 s, so the repair and the new tables are minutes; no engine run is needed.

RETURN t3/tk1125-new-list d3eb1b5ab20f252ea749eb4b2ba475ad2183f81d
