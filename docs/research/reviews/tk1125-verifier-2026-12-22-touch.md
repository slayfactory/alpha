# TK-1125 verifier: `t3/tk1125-touch` (22.12.2026)

Head `3fe30efbc70877da3bb31f65af6da77503f23a96` (code of 85bee7272, the last commit is the note), 9 files, +3 859 −1. **Verdict: RETURN with one item: the head conflicts with master in `src/wickentry/book/mod.rs`, so `tools/land.sh` stops on it. No fault in the count or the tables: every touch, every mark but F11 (30 touches), every table counted again, 0 off. No mark sees anything after the touch print.**

## 1. The diff
- GC and Quality: success on the head SHA. Lint budget 8, 8 counted; `.github` untouched. One new `allow` (`clippy::large_enum_variant`, `world.rs`) with its reason beside it; the budget does not count it.
- Only the two commands, their tests, the wiring and the note. No Python.
- **Conflict:** master got `book risk` (rr-read) after the branch was cut. Both sides add a variant and a line of dispatch: keep both. The functions the branch uses (`read_walk`, `trades`, `one_order`, `boot`, `walk`, `price`, `each_bar`) have the same signatures on master. `t3/tk1125-follow-read` and `t3/tk1125-map-read` conflict in the same file: merge once, after they have landed.
- Binary d6f92ddc is the head's code: build key 65edff7b computed again from the executor's files.

## 2. Does a mark see past the touch?
Read, all 14 and the four extra windows:
- F1 - F4, F9, F14: the slices of the coin's tape end at the touch print itself, not at its millisecond. F9 takes closed bars only: a bar closes by a later print, so the bar of the touch is never in.
- F5, F7: the book at touch - 1 ms. Measured: the last message is 1 ms or more before the touch print in all 3 922 known cases (median 14, 95 % at 26).
- F11: the last print of the other coins strictly before the touch millisecond. F13: rows received by the touch, by `recv_ms`. F8 is fixed at the fill. F12, F15, F16: end one second before the blow; F16 loads whole days but takes only the minutes before that end.
- The test moves later prints, book rows and liquidations and has a check that it can fail; four lines broken to look ahead are all caught (§ 6).

## 3. Own recount from `fills.tsv`, the tick store and the book store
30 touches were asked; I took all 3 949 (A 2 995, B 954), with own readers of both stores.

| what | rows | off |
|---|---|---|
| set A by an own 500 $ deposit (free again 100 ms after the exit) | 6 651 lots | 0 |
| touch print at 0.5, 1 and 2 % | 3 x 8 239 lots | 0 |
| sale 100 ms later, the -3 % print, Y3, Y to the stored exit | 3 949 | 0 |
| F1 - F5, F7 - F9, F12 - F16, the extra windows | 3 949 | 0 |
| F11, from the tapes of the day's other coins | 30 | 0 |
| second look (+1 s): sale and F14 | 60 | 0 |
| second look: lots out before it | 713 | 0 |

- **What the bands cost.** The tool prices by 14 depth bands. By the price levels themselves the sale differs by 0.01 $ on average (spread 0.07), and F5 by -6 ... +8 % for half of the touches. 82 of 2 992 touches of A change their half; D of F5 moves by 0.07 $ at most. Not a fault.

## 4. D, its band, the shuffle
From `touch.tsv` (md5 d3aac757, checked), own draws (8 000) and own shuffles (2 000). All 480 rows of `d.tsv`: medians, counts, D 0 off; band ends within 0.19 SE; 2.8 SE ratio 0.97 - 1.04.

| set A, touch of 1 % | D, $ | band | 2.8 SE |
|---|---|---|---|
| F5 long | -0.70 | -1.63 ... 0.28 | 1.36 |
| F5 short | +0.18 | -0.53 ... 0.98 | 1.07 |
| F14 long | -0.04 | -1.00 ... 1.11 | 1.53 |
| F14 short | +0.20 | -0.69 ... 1.08 | 1.27 |

- Level of the largest |D|: 2.105, mine 2.08; at 0.5 % 1.72 / 1.74, at 2 % 2.81 / 2.70, at +1 s 2.25 / 2.25. A blow moves whole and to another 3-day block: in my shuffle 0 blows stayed in their own. Torn into single touches the level would read 1.37, a third too low: the blow rule matters and is in.
- The other tables, 0 off: `rule.tsv` 50 rows (the median of the earlier blocks too), `months.tsv` 150, `worst.tsv` 500, `fifths.tsv` 2 160.

## 5. PARTIUSDT, 29.10 18:45:48: the engine, not `book touch`
- Entry 0.06, stop level 0.0594 exactly. At +4 ms one print stands at 0.0594: 1 % to the last digit, so a touch by the protocol («at or beyond»). The next print beyond it comes at +1 442 ms, the stop order fills at +1 543.
- The engine computes the level as 0.06 x (1 - 0.01) = 0.059399999999999994 and asks `stop - price >= 0` (`src/wickentry/macd.rs:1404`): the print at 0.0594 is missed by the last bit. `book touch` allows 1e-12 and sees it.
- Size: 52 of 954 touches of B stand exactly on the level; 12 of them (3 fills x 4 grids) have the computed level on the far side. Two of the three fills left by the next print of the same sweep, in the same millisecond; only this one lost: out at -2.1 % where about -0.5 % stood. 73 of 412 fill prices have such a level, so other runs with a % stop have cases too.
- **A task of its own for the engine** (the same tolerance in the comparison; stored runs will change in a few lots, so with its own gate). Nothing to change here but the note, which says «not traced further».

## 6. Broken lines (built on srv, one build with switches)
Unbroken: 12 tests of `book::touch` pass. Each line broken alone, 7 of 15 fail a test:

| broken line | tests failed |
|---|---|
| the tape one print past the touch | 2 |
| the book 100 ms after the touch, not 1 ms before | 2 |
| liquidations received 1 ms after the touch | 2 |
| the other coins' print in the touch millisecond | 1 |
| the -3 % stop sold at its print, without the 100 ms | 2 |
| F5 without taking off the depth before the touch price | 1 |
| the rule sells the other half | 1 |
| **F14 (MAIN 2): the base of 1 s instead of 2 s** | **0** |
| the shuffle tears blows into single touches | **0** |
| the shuffle leaves a blow in its own 3-day block | **0** |
| the rule may win at one of the two sizes only | **0** |
| the median of the «earlier blocks» takes all blocks | **0** |
| the held half of a mark with «less» as its direction | **0** |
| F16: the 24 h run up to the touch, the blow inside | **0** |
| the 1e-12 of a print exactly on the level taken off | **0** |

All four lines that look past the touch are caught: gate (d) holds.

## 7. To fix, and remarks
**To fix: 1. Merge master into the branch (after follow-read and map-read have landed), keep both sides in `mod.rs`, CI green on the new head.**

Remarks, none is a condition:
2. The sentence in `read.md` names 2.1 $ as the smallest D that could be seen. For the two mains it is 2.8 SE, 1.1 - 1.5 $: say both.
3. A mark of the map is named by |D|, also against the expected direction, and its rule then turns round. The protocol counts D «in the expected direction». No such row at 1 %; the reader of another run should know.
4. `book_old` prints 0 where the book is unknown (27 touches): empty would be honest. No table uses it there.
5. Eight lines have no test that fails (§ 6). First F14: on the test's tape the 1 s and the 2 s base give the same 4.0, move one print. The PARTIUSDT print (0.06, 0.0594) is a ready test for the last line. The tables of today are right on all eight (§ 3 - § 4).

## Checks
Not checked: the marks of the second look other than F14; F11 beyond 30 touches; the bands in `verdicts.tsv` (one mark at the 2 % touch, no main reads it).

Scope vs owner words: «нет тут надо конкретно разобраться как убрать лавины» - the count answers whether 14 marks tell a dip from an avalanche at the touch; it changes no stop. «все долэно быть на раст за исключением мелких скриптов» - both commands are Rust, no Python in the branch
Speed first: 90 s for the count and 7 s for the tables from stored files; my recount 5 min in four parallel parts; no engine run, the engine lock not touched, nothing downloaded

RETURN t3/tk1125-touch 3fe30efbc70877da3bb31f65af6da77503f23a96

# Re-check: `b88d16190` (22.12.2026)

Head `b88d16190f184b8c31c4b0fb91b52a590c9d4360`: two merges on top of `3fe30efbc`, 468742d03 (origin/master 56a2bf9d0) and b88d16190 (map-read 30030b4c4). **Verdict: LAND. The one item is done.** No number was counted again (the brief: only the merge).

- **Nothing lost, nothing added.** Each merge commit differs from the automatic merge of its two parents only by the removed conflict marks in `src/wickentry/book/mod.rs` (6 and 3 lines); both sides are kept.
- `src/wickentry/book/touch/` and `touch-count.md` are byte-equal to `3fe30efbc`, the state §§ 1 - 6 were counted on. Against master with map-read in it the code of the head is the seven files of `touch/` and 9 lines of `mod.rs`, nothing else.
- **CI on exactly this head:** GC success, Quality success.
- **Merge:** without a conflict on origin/master 56a2bf9d0. map-read had not landed at the time of this check, so its landing was built locally (master + 30030b4c4): the merge is clean and its tree equals the tree of this head.

Remark, no condition: the comment at the top of `mod.rs` lists the commands without `risk` and `rings`.

Scope vs owner words: «нет тут надо конкретно разобраться как убрать лавины» - only the merge was asked and only the merge was made; the count and its tables are unchanged
Speed first: n/a - nothing was run; differences of stored trees and the CI result

LAND t3/tk1125-touch b88d16190f184b8c31c4b0fb91b52a590c9d4360

**Repeated on request (22.12.2026, no record had been written for the head):** the head is unchanged, GC and Quality success on it, the merge with master 6ad665f7c (map-read landed) is clean. The verdict stands.

LAND t3/tk1125-touch b88d16190f184b8c31c4b0fb91b52a590c9d4360
