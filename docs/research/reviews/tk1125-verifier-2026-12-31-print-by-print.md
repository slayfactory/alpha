# TK-1125 verifier: print by print, the robot's rule for a finished ms, 31.12.2026

Branch `t3/tk1125-print-by-print` @ 387930a19fda4af89357b1a564b1b4fd123924c0, base = origin/master 4d05fb006.

**LAND. Every figure of the 1 October - 18 December table comes out of the stored tables again, to the last digit. The critic's texts are in word for word. Three older sentences still say the old thing; none is in the spec or the pre-registration, and they can go with the coming commit of `kb/task/`.**

Scope vs owner words: «слушай а нет тут нигде никакого заглядывания в будущее?» - the one look-ahead of the send (its whole ms) is measured and given a rule a robot can follow; «нужна максимальная правдоподобность движка» - the engine is not changed, its 4 ms row is said to be the row of a robot that waits. No more than that.
Speed first: no engine run; stored tables only, at most 2 threads, nice. The October rows take 3 s a table; the bound table of 3 / 4 / 6 ms 28 and 114 s; the small reader about 1.5 minutes a pass.

## 1. The diff

- 19 files, all of this topic. CI on exactly this SHA: GC success, Quality success (read by me).
- No pinned file moved: `pins.md5` names the engine, the reader, `alpha-rows`, `srv.sh` and `rows.txt`; `double-2025/` of `tools/`, `looks/` and `src/wickentry/` are untouched. No test or script holds a hash of a changed page.
- `prereg.md` gains one paragraph and loses nothing. Its body is not in the Chronicle (PS-1575 is the last section, PS-1576 - PS-1580 do not exist), so an edit is enough and no amendment is owed.
- Nothing of 2025 read: the glue holds four ranges, all of 2026; the marker `read.started` does not exist on srv.
- The glue on srv is the committed one byte for byte, but `build.sh`: one variable has another name there (`B`, now `OUT`). Two scripts of the later ranges (`finish-fj.sh`, `walk-rest.sh`) lie on srv only: they belong to the coming commit. The twin's October table was made by the copy of the reader that prints and goes on; the committed `reader.sh` takes that copy for `p` alone, so a repeat of the twin stops at the 1 366 $ gate.

## 2. The texts

All eight sentences of the critic's section 5 for the spec, the launch page and the pre-registration stand in their places word for word (`≥` for `>=` and escaped bars in table cells are the only differences), and so do the four changes of `print-by-print.md`. Tables A and C equal the critic's in every figure. The paragraph on the slip under 1 165 $ (`launch.md`, section 4) is of his section 2, with its source; the row is not repriced, and that is said.

4 ms = an arrival before 5.0 ms with the wait in it, and a road under 4 ms: said alike in spec 4.2 and 6.1, `launch.md`, `prereg.md` and `print-by-print.md`. The pre-registration's older «from the exchange's stamp of the print» is the same count: both stamps are whole ms.

**Left over, to be put right (T1 - T3):**
- T1 `print-by-print.md:130` old: `It takes the whole ms as read after 1 ms; a ms whose prints reach the robot over more than 1 ms is not covered and is not measured here.` It is measured now, on the same page (table A).
  new: `A ms whose prints stop for more than 1 ms on their way to the robot is cut short: 1.4 | 1.2 of 100 sends differ from the engine's (table A).`
- T2 `print-by-print.md:153` old: `5 ms (W on the middle of a crowd at worst, charged as 4) is not among them: a 2.7 ms road` - the bracket says 5 and the same sentence says 3.7.
  new: `5 ms is not among them and is read on the 6 ms row: a 2.7 ms road`
- T3 `launch.md:73`, step 4 old: `at once if a bounce was seen since it` - spec 6.5 now holds the re-send.
  new: `once ms (arrival + 4) is judged (spec 6.5) if a bounce was seen since it`

**Optional, before 2025 is read:** `prereg.md` does not say whether the as-in-life rows (news + 0.6 / 1.5 / 3 ms) hold the wait. They were built without one. My reading, not a measurement: the 3 ms holds it (0.6 of the order, up to 1 of waiting, 1.4 of own work), the 0.6 does not. One sentence would settle it.
**Optional, step (a) of `launch.md`:** a send that differs because a print of its ms was heard after it should be named as an explained difference. About 1 of the first 100 sends will be one.

## 3. The numbers

`alpha-rows` on the stored tables, my own run; output equal to the stored and to the committed files byte for byte (present, P, twin).

| fall % / risk-reward / $ / lots a grid | present | P |
|---|---|---|
| version 4 | 7.14 / 2.15 / 1 370.2 / 473.5 | 11.22 / 1.97 / 853.4 / 574.5 |
| C | 5.88 / 2.04 / 1 701.1 / 877.8 | 8.61 / 1.88 / 791.2 / 1 309.8 |

Long, short and months are as on the page. P is 62 | 47 % of the present $, and its fall is higher too.

- The two modes' cells differ by `br=w` alone, on all four grids.
- Raw sums from the lots: 1 534.0 -> 1 064.8 and 1 450.6 -> 1 027.8, as written. The class table comes out of `diff.sh` again, the same lines. It sums $ in awk under a line that says it computes no result; the thesis does not rest on it (`alpha-rows` is Rust), so this is a remark.
- The caveat of the orders already passed: 532 of 1 615 (32.9 %) and 320 of 1 082 (29.6 %); without them 1 975.0 against 2 453.3 $. As written.
- The bound of 3 / 4 / 6 ms: February - July and October - December run again, equal byte for byte; the other ranges read from the stored rows, equal to the page.

**The twin's one order.** `CTUSDT` short, blow at 1792395601175, price 0.36492. The offer stays crossed for tens of ms, so the engine is refused and sends again every 8 ms, and each pass adds one more refusal to the list.

| | send | arrival | size | fill | result |
|---|---|---|---|---|---|
| present table | ...603064 | ...603068, refused by its own judge, not applied | 76.36 $ | ...604033 | -6.77 % |
| twin | ...603080 | ...603084, refused too, not applied | 93.52 $ | the same | the same |

- **It is one, by count:** of 16 757 order lines a grid only this blow's differ (one line in each of the two cells; in the sticks' cell it is no stick, the blow is 20.7 %). All 4 619 - 4 626 fills a grid are equal. The judge read every send with a book picture in each of three passes and found one new refusal each time, always this order's next send.
- **What it moves:** the lot itself 1.16 $ (17.16 $ x 6.77 %), the row 3.7 $ (1 370.2 -> 1 366.5); the other 2.5 $ go through the brake and the dealing after it. C 1.1 $.
- **It cannot grow by more passes:** the chain is not closed at this order, but its size has a ceiling of 95.65 $ (5 / (0.0518 + 0.00049)), so a further pass moves the lot by at most 0.14 $ while it arrives before the same fill.
- 19 - 29 December: the twin's table equals the stored one byte for byte (compared by me).

## 4. `tk1125-next-print.rs`

It reads what the page says.
- `gaps`: the exchange's stamps, from the send's ms to the next print with a later stamp; «runs on» = a print of the send's own ms strictly beyond the order's extreme. Run again: version 4 3 339 sends, 71.8 / 79.7 / 86.2 %, runs on 34.7 %; sticks 10 116, 70.2 / 79.4 / 86.1 %, 30.4 %.
- `fills`: the first print after the arrival's ms strictly beyond the price, and the last print up to the arrival. Run again on P's 1 615 lines: the same output, 1 604 agree.
- `show`: the hand example holds (`BTWUSDT`: sent under 1.352, the same ms climbs to 1.3619, filled 5 ms later).
- It knows the send's ms, not the send's print, and the page claims no more. Its 72 % is by stamps and over P's sends, not over the robot's.

## Not checked

The engine passes themselves; the critic's own counts (tables A and C are compared with his record, not made again); the twin on February - July and August - September (not run by anyone); the nine hand lots but one; the tables of rule P on the other ranges, which come later. Nothing of 2025 was read.

LAND t3/tk1125-print-by-print 387930a19fda4af89357b1a564b1b4fd123924c0
