# TK-1125 verifier: `t3/tk1125-follow-read` (22.12.2026)

Head `bfe5527d26b04a5926c1c4d4abb07533513fca65` (code of 78aac2c5e; the last commit is the card), 5 files, +2 141 −11. **Verdict: LAND. No table is wrong: every row of all 222 cells and 3 sides was counted again from the raw fills. One path can give a wrong number in silence: `--real` with a walk made without `--entry taker`. Nothing uses it today; guard it before the first `--real` (remark 1).**

## 1. The diff
- GC and Quality: success on the head SHA. Lint budget 8 before and after, 8 counted; no `allow` added.
- Only the reader `followtables.rs`, its tests, the wiring in `mod.rs`, one module line in `risktables.rs` and one note. `risk-tables.md` and `book risk` itself came with rr-read, already on master.
- Merge with master: clean, `kb.py check` on the merged tree 0 errors, 5 warnings. No conflict with `t3/tk1125-map-read`; **`t3/tk1125-touch` conflicts in `src/wickentry/book/mod.rs`**: the second one to land needs a merge.
- Binary 8a8a6007 is the head's code (build key computed again from the executor's files). Its tables (`full-final/`) equal those the reading used (`step1/`, md5 29587eda) in every file but `gates.tsv`, which got two columns.

## 2. The tables against the raw rows
From `fills.tsv` and `blow-orders.tsv` of grids 0 and 500 by the protocol, without the tool. Six cells x 2 sides were asked; I took all.

| table | rows | off |
|---|---|---|
| `cells.tsv`: trades, $, R a trade, wins, win / loss, 3 R, ten best, best coins, `МПП`, `МПУ`, exits, drawdown, fixed 500 $, loss run, neighbours | 666 | 0 |
| band, 2.8 SE (own 20 000 draws, same 27 blocks; 7 cells x 2 sides) | 14 | ends within 0.11 SE, 2.8 SE ratio 0.98 - 1.01 |
| `months.tsv` | 1 998 | 0 |
| ten worst and ten best | 180 | 0 |
| `pair.tsv`, `delay.tsv`, Holm, words of the main sides | 9 + 6 + 6 + 6 | 0 |
| `gates.tsv`: extreme, bounce, late, stops by time, orders, peak a second | 222 | 0 |

385 609 lots, 338 refused by the one deposit. Join keys are unique (0 double of 404 530 orders, 0 of 401 477 lots).

**The two figures of the critic. Neither side is wrong and neither figure stands in a table; the reading derived them, with another denominator and another grouping.**
- Largest loss a trade, `be6-o2-s2-e12` long: **1.40 % of the planned lot** ($ of the table / trades / 241.55 $; also the table's R x 2.07 %). 1.36 % is the column `usd_fixed500` / trades / 500 $. The plain mean of the lots is 1.66 %. They part because the volume cap fills some lots in part, and each denominator weighs those differently.
- Medians: **0.32 - 0.44 %** by form, blow and stop with both sides together, planned lot. 0.30 - 0.48 % is the same with longs and shorts apart. Both come from the table.
- The reading on `t3/tk1125-runs` already has the critic's pair, with its denominator named. That is the right form.

## 3. R and netted lots
- **`book risk` on the PS-1471 rows** (`spec6`, 4 grids, 11 cells, 20 942 positions): R = $ / (own size x (stop + 0.049 %)), not 5 $ flat. 1 925 positions are cut below 4.95 $ of planned loss. 66 rows x 9 columns equal my recount; three capped sums differ by up to 0.006 $, the rounding of the printed `granted`. With 5 $ flat the mean loss of the cut positions would read 0.68 R instead of 4.36.
- **Netted lots.** The PS-1471 cells with a stop in risk units have none: all 21 324 fills of the 11 cells stand in `rr-lots.tsv`, none with `how` 21. The other 6 cells of that run have no `rr-*` rows and are not in `book risk`. In the fills mode 2 990 netted lots with money are in, only the legs of 0 $ are out.
- **The fills mode defines R otherwise for a cut lot:** the planned loss stays the row's 5 $ (protocol § 2, the note says so). 7.8 % of the lots are cut by the volume cap. With each lot's own planned loss the main sides would read −0.24 ... −0.36 R instead of −0.25 ... −0.38; `a1` long moves most, −0.37 to −0.30. 0 of 444 sides is above zero either way.

## 4. The executor's deviations: can they be wrong in silence?
- **`--real`: the arithmetic is right, the input is not checked.** I walked the three main cells and `be4-o1-s1-e12` with the critic's stored answers and gave the table to the reader: 192 values equal my recount, a cell with too many unknown books is refused loudly, model rows do not move. Then the same walk without `--entry taker`: **accepted without a word**, R 0.04 - 0.12 better on all eight sides, one label changed. See remark 1.
- **Print side and trigger price: not in the tables, so the tool cannot see such an error, and says so only in the note.** Counted by me on the raw tape for all 4 868 lots of MAIN 1 - 3: every fill has a print of its own taker side in its own millisecond; none is better than all of them; none passed over an earlier own-side print. Gate (b) holds for this run. A new run needs the count again.

## 5. Mutants (built on srv, one build with switches)
Unbroken: 49 tests of `wickentry::book` pass. Each line broken alone:

| broken line | tests failed |
|---|---|
| the volume cap of a lot's size taken off | 1 |
| planned loss 5 $ for the 0.5 % stop too (not 2.85 $) | 2 |
| every lot taken, no 500 $ deposit | 2 |
| `book risk`: R on 5 $ flat, not on the lot's own planned risk | **0** |
| fills mode: netted lots with money dropped | **0** |
| month by the entry, not by the exit | **0** |
| `--real`: an unknown book counted as known | **0** |

## 6. Remarks, none stops the landing
1. **Before the first `--real`:** `read_walk` should refuse a walk table without the column `entry_status` (only `--entry taker` writes it), and compare the walk's `net_bps` with the fill's, as `book risk` does with its model $. Three lines and a test.
2. Four lines have no test that fails (§ 5): own planned risk, netted lots with money, month by the exit, unknown book in `--real`. The tables of today are right on all four (§ 2 - § 4); the next edit is not guarded.
3. The note `follow-tables.md` still opens with «no code of this task is written» and names `full-out`, not the tables of the head (`full-final/`), nor the md5 of the binary.

## Checks
Not checked: grids 250 and 750 (not run); step 2 on fresh books (no cell is open for it); the widened band's factor 3.393 (the same `sup_t` as in rr-read, one factor confirmed there).

Scope vs owner words: «соответствующий риску профит должен быть тогжа» - R a trade, mean win against mean loss, longs and shorts apart; «все долэно быть на раст за исключением мелких скриптов» - the reader is Rust, no Python in the branch
Speed first: the tables take 8 s for 222 cells x 2 grids; my recounts 5 - 40 s each; no engine run, the engine lock not touched

LAND t3/tk1125-follow-read bfe5527d26b04a5926c1c4d4abb07533513fca65
