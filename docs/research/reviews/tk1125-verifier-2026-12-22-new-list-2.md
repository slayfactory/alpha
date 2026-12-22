# TK-1125 verifier: `t3/tk1125-new-list` repaired, `t3/tk1125-line-check`, `t3/tk1125-delay` (22.12.2026)

**Verdict: LAND for all three.** No verdict on the money, that is the critic's. GC and Quality are green on the three heads; each merges clean with master 7577d09db, and `kb.py check` on the three merged together gives 0 errors. `chron.py check` names 6 broken links, all of old entries (L-979, L-980, L-992, L-1008), none of these pages.

## 1. `t3/tk1125-new-list` @ 6ab2ead0492e1b11a8bba7bbde123e3d7257ba63
Read: the diff since d3eb1b5ab (4 commits).

- **The start.** `newlist.rs` counts from `t_order`, `entry.rs::level` asks the resting $ at `t_order`, and both use the constant no more: it is gone from `entry.rs`. The one left in `outside.rs` counts from the bounce print, which is right.
- **The test.** One print 10 ms after the arrival must fill the old list's lot. On the old lines (29c43ed31, branch `t3/tk1125-new-list-red`, never land) exactly this test is red in the three jobs, all others pass.
- **Rows without the fill rule.** Compared row by row: 372 of 2 437 rows changed (answers 141, cells 90, reinvest 126, the fill table 15) and none without the rule. The 1 770 equal rows are right. The committed tables equal `/data/tk1125/new-list/read/` by md5, `walk.tsv` is 15878c1c, the binary 9f7956b3. That only `entry_at_usd` moved in `walk.tsv` is not checked directly: the first file is gone.

**My recount** (own tape reader, own 5 % mark at the bounce print for all 40 552 orders, own account by the first order sent, the new resting $), old / added / A / B of X3 and `a`, old and added of the twin:

| added list, 5 % at the bounce print | MAIN = stops, signal, entry | real by the fill rule |
|---|---|---|
| X3, mine and the file | −55.50 = −33.92 −3.45 −18.13 | +190.15 $ on 234.25 |
| `a`, mine and the file | −144.00 = −93.67 −15.19 −35.13 | +200.91 $ on 231.25 |
| twin, mine and the file | −80.92 = −39.42 −3.29 −38.21 | +140.26 $ on 259.00 |

Every MAIN part, trade count, $ and fill share equals the file to its last printed digit.
- **`a`: +200.91 on 231.25 against my +182.0 on 232.** Yes, it is the mark. My account with 5 % at the order's mark gives +181.97 on 232.00, at the bounce print +200.91 on 231.25. X3 and the twin have the same trades under both.
- **The twin** stood at −63.1 in my last record; that used the $ resting 50 ms late. With the $ at the arrival it is −80.9.
- **Reinvest rows by the fill rule**, both lists on X3: 484.75 trades, end 1 474.7 $, drawdown 10.85 %, Sharpe 7.558, worst −3.42 %: mine equal on all four grids. X3, `a` and the twin, three lists each: 7 of 9 rows equal, two of `a` differ by one lot on two grids (next point).
- **Remark, a tie of rounding.** Where the engine cuts a lot to the $ traded against it, the $ beyond the price equal the lot exactly. `pr.beyond >= lot` then hangs on the last bit: GRIFFAIN (22:46 on 4 December) reads as filled on grids 0 / 750 and as part on 250 / 500. Six such moments. With a tolerance of 1e-9 X3 added is +194.6 $ on 235.0 (MAIN −51.1), `a` +202.6 on 231.75, twin +143.4 on 259.5. No sentence turns; the committed numbers are the careful side. Repair with the next touch of the file: `pr.beyond >= lot * (1.0 - 1e-9)`, the same for the queue.
- **Remark.** The new moment in `entry.rs::level` has no test of its own.
- **The price step.** The fault of `t3/tk1125-line-run` is not here: the bands take `step_e8` of the day table (`grid_step`), no `day_tick` in `newlist.rs`, `elsewhere.rs`, `outside.rs`.
- **The note.** The owed sentences are in and right: two accounts, 230 → 228.75 → 225.75 → 223.5, the unfilled lot holds the deposit to the model's exit, `new-list-rules.tsv` is a later print, the left-overs were the executor's own (his word).
- **`new-list-res-changes.tsv`**: lines 10, 11, 15 – 19, 35, 36, 39, 40, 47 against the tables: equal (not checked: the 64.5 refused fills of line 17). X3's lower edge is +0.02 $ a trade, `a` still crosses zero. Line 52 rightly says that the count of trades has to be made again.
- Landing: `book/mod.rs` collides with `t3/tk1125-line-run`; whoever comes second keeps both sides.

## 2. `t3/tk1125-line-check` @ 8696bb749d85d0f84b381b007d5b21eb6886f7b3
Two documents. The protocol equals PS-1482 of the Chronicle word for word (registered 19:30 +04, before the cell files of 19:35). The critic's nine edits are all in with their text; the coordinator's own addition (his first count of the half exits) says whose it is. The owner's words are verbatim, found in his messages of 21 and 22 December, «перепроверь спеку заодно» typed in the other layout as the page says. Its 50 ms and 100 ms are what was run; `В-372` changes them from now on, not this page.

## 3. `t3/tk1125-delay` @ ebeba1c42091db4b95dd36b476e41a46aff278d2
- Both quotes are his, letter for letter (16:36 and 16:45 UTC). The reading stands under its own head, «not his words». The number `В-372` is free on master and on every TK-1125 branch; the RULEBOOK line adds only the MACD line and its two keys.
- His second sentence gives the reason for 4 ms, his first allows a thought about 2 ms: the card says no more than that. «Against `В-168`» is right; `В-157` names entries and exits together and could stand in the links.
- The three sums are real, from `/data/tk1125/line-lat/`: 387.6 / 709.1 / 998.5 $. **They are base L**, one deposit at the fill, and the card does not say so. Base M, which PS-1482 calls the form a robot runs, gives 377 / 768 / 1 388.
- The entry carries it: 4 / 100 gives 722 on L, 50 / 4 gives 415. Right.
- Not in the card, but needed beside the 998: 0 / 0 gives only 415 on L, so the curve has a peak at 2 ms and is no plain gain of speed; and PS-1484 counts about half of the gain on M (186 of 388 $) as fills in the very millisecond our order arrives, a tie the engine gives to us. One line when the card is next touched.

Scope vs owner words: «почему метрики не написал основные?»: the metrics stand in the reinvest rows and equal my recount; «не забывай проверять себя в спеке на хуйню»: the fault is named at the top of the note with old and new numbers; «и 4мс даже длинная задержка для колокации»: recorded verbatim, the reading apart.
Speed first: the repair cost one walk of 62 s and one read, no engine run; my recount ran under a minute a script.

LAND t3/tk1125-new-list 6ab2ead0492e1b11a8bba7bbde123e3d7257ba63
LAND t3/tk1125-line-check 8696bb749d85d0f84b381b007d5b21eb6886f7b3
LAND t3/tk1125-delay ebeba1c42091db4b95dd36b476e41a46aff278d2
