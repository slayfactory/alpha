# TK-1125 verifier: `t3/tk1125-map-read` (22.12.2026)

Head `30030b4c47a5b6a52befc5f15e7e3165d458f8e9`. Read: only the diff to `t3/tk1125-follow-read`, 9 files, +1 738 −6. **Verdict: LAND. No table is wrong: 873 rows counted again from the raw fills and the walk, 0 off. `--stored-only` ran without any network and gave the same file. Land follow-read first.**

## 1. The diff
- GC and Quality: success on the head SHA. Lint budget 8, 8 counted; `.github` untouched, no `allow` added.
- Only the reader `rings.rs`, its tests, `--stored-only` in `pipeline.rs` with its test, the wiring, one note and `read-map.sh` (17 lines, starts two commands, computes nothing).
- **Stacked on 78aac2c5e, the code of follow-read, not on its last commit bfe5527d2 (the card).** A plain diff of the two heads therefore shows the built card as removed. The merge of both is clean and keeps the card.
- Merge with master: clean, `kb.py check` on the merged tree 0 errors, 5 warnings. `t3/tk1125-touch` conflicts in `src/wickentry/book/mod.rs`.
- Binary 8d201a77 is the head's code: build key b93c41d1 computed again from the executor's files.

## 2. The tables against the raw rows
From `fills.tsv`, `blow-orders.tsv`, `rr-lots.tsv` of the four grids and `walk.tsv`, by § 4 of the specification, without the tool.

| table | rows | off |
|---|---|---|
| `own.tsv`: MAIN 1, union and each neighbour, both sides | 90 | 0 |
| `slow.tsv`: MAIN 2 | 36 | 0 |
| `rings.tsv`: three size rings of each source, the time rings | 153 | 0 |
| `five.tsv`: «5+» beside the centre | 18 | 0 |
| the four together: trades, $, $ a trade, R, wins, win / loss, worst, coins, months, known books | 297 | 0 |
| their bands (own 20 000 draws, same 27 blocks) | 297 | ends within 0.18 SE, median 0.03 |
| `map.tsv`: trades, $, R, wins, worst, difference to the centre, refused, stops, neighbours | 576 | 0 |

- Gates: 123 758 lots, 0 without an order, 0 `q` lots without a stop, 1 783 refused, known books 95.6 - 99.3 % a cell, 12 sides under 40 trades a grid. All as in the note.
- Gate (a), done by `awk` in the note, repeated: `q-be4-w1000` = row 39 and `a-be4-w1000` = row 6 of the pause run, 397 fills a grid, equal in coin, side, times, prices, $, `МПП` / `МПУ` and exit kind on all four grids.
- 2 425 lots leave with `how` 36, a kind the note does not name: `macd_minus`, the MACD exit while in minus, only in `q` cells. The reader counts them right; `exit_stop` is the stop alone.

## 3. Dedup and the order of input
- One row a trade: 1 271 rows in the MAIN 1 union, 1 725 twins dropped, 0 pairs of the same coin, side and grid within 60 s left. The kept twin is always the nearest cell, then the smaller window, then the smaller blow.
- Rows of fills, orders, lots and walk shuffled, cell names reversed, grids in another order: `own`, `slow`, `rings`, `five`, `tails`, `months`, `trades`, `hand` byte-equal; `map` and `gates` hold the same rows in the order of the names.
- Dedup comes before the deposit: for 12 trades the kept twin was refused by its own cell's deposit while a dropped twin was taken. Refused rows out first: long 162.5 -> 163.5 trades a grid, the sum moves by 0.02 SE; short does not change.

## 4. `--stored-only` cannot open a connection
- By the code: with the flag every hour counts as held, the list to fetch stays empty, and `fetch_all`, the only place that builds a client, is not reached. A broken stored file ends as a loud error, not as a fetch.
- By a run: no network (`unshare -n`), no key in the environment: rc 0 in 6 s, `walk.tsv` byte-equal to the one the tables use. The same call without the flag stops with «CRYPTOHFTDATA_API_KEY is not set».

## 5. Mutants (built on srv, one build with switches)
Unbroken: 49 tests of `wickentry::book` pass. Each line broken alone:

| broken line | tests failed |
|---|---|
| `--stored-only` goes to the fetch | 1 (`stored_only_never_downloads`) |
| dedup by window and blow only, without the distance to the centre | **0** |
| every lot taken, no 500 $ deposit | **0** |
| netted lots with money dropped | **0** |
| `a` cells: the planned loss not from 1.5 % | **0** |
| «5+»: above 5.0 instead of from 5.0 | **0** |

The executor's seven broken lines (another set, in CI) each failed a test: read in the note, not repeated.

## 6. Remarks, none stops the landing
1. **The widened band is stricter than two-sided 95 %.** `sup_t` (on master since `read.rs`) takes the upper side alone at 97.5 %: factor 3.54, two-sided 3.31. My own draws give 3.38 - 3.57 by the seed for the same rule, so the number is right. What it changes: no row of the map is above 0 after widening; two-sided, the shorts of `a-be4-w1000` and `q-be4-w1000` would touch it (+3 $ and +1 $ at the low end, now −31 and −23). Read such a row as «at the edge», not as «clearly not».
2. The note should name `how` 36 beside `exit_stop`, and say that the twins are dropped before the deposit (§ 3).
3. Five lines have no test that fails (§ 5). First the dedup rule: in the test both cells stand one step from the centre and the window decides, so the distance is never tested. The tables of today are right on all five (§ 2 - § 3).

## Checks
Not checked: the walk's prices of single books (the walk itself was judged in book-rust and rr-walk; here only its use).

Scope vs owner words: «Почему именно 4% за одну секунду?» - the tables put the neighbours of 4 % in 1 s beside it, by size and by time, longs and shorts apart; «все долэно быть на раст за исключением мелких скриптов» - the reader is Rust, one 17-line start script
Speed first: walk 5 s and tables 9 s for 64 cells x 4 grids from stored files; my recounts 5 - 40 s each; no engine run, the engine lock not touched

LAND t3/tk1125-map-read 30030b4c47a5b6a52befc5f15e7e3165d458f8e9
