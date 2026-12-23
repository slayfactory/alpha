# TK-1125 verifier: `t3/tk1125-blow-elsewhere` (22.12.2026)

Head `329aea8fd9b4ab4aa7a6061351d703119f8a3535` (the note; code = 65cdcb525, the binary of the run), 12 files, +1 653 -20. **Verdict: LAND.**

No $ of an outside trade was printed or loaded: from the run files only the columns of the entry and of the orders, exits only for lots the old run has.

## 1. No future in the entry
- **Own list from the tape** (own reader, own search, 56 coin-months drawn by chance beside 1000000BOBUSDT, BULLAUSDT, IRYSUSDT, AGTUSDT, XPINUSDT; October, November, December):

| | own | file | equal |
|---|---|---|---|
| blows of 2.5 % and more (side, second, window, price, reference) | 2 938 | 2 938 | **2 938** |
| windows (start, end) | 1 465 | 1 465 | **1 465** |
| X3's orders: blow, last bounce print, extreme, order = bounce + 50 ms | 675 | 675 | **675** |
| of them filled: the print of the fill | 142 | 142 | **142** |

- My orders come from a loop that reads each print once and nothing after it, so blow, moving extreme, bounce and fill know only the past. The quiet minute is carried over the windows of a coin and block: my loop runs over the whole tape and gives the same blows.
- A window opens 10 s before its first moving print, but the engine reads 2 h of tape before it and takes a blow only from its own prints. No blow of 4 % in 1 s lies outside a window.
- **Two things do read later prints; both are in the note, neither moves the result:** the price step of the whole day, and the skip of a window under 1 000 prints (§ 3).
- `max1s_pct` of the orders' table runs until the order is in the book, 50 ms past the bounce print. By the bounce print 9 fills of 5 % and more fall under 5 % (AINUSDT, AWEUSDT, BTWUSDT, BULLAUSDT, COAIUSDT, DOSUSDT, FHEUSDT, GUAUSDT, UAIUSDT). The registered page says «1 - 2 % fewer» and reads the bounce print: right, but the column alone is not the rule.

## 2. The gate and the old cells
- **397 of 397** again from the files: entry time and price, exit time, price and code. 1 078 others: 52 inside an old window and not armed (rank of the hour outside 1..25 in all 52; the same formula arms all 397 old lots), 1 026 outside.
- Engine change against the stored run `blow-map/run/p0 .. p750`, old context, X3: 21 tables on each of four grids equal as text. Only X3 was compared by the branch.
- **All six cells of the run itself, four grids** (old lots only; 396 - 397 of X3, 269 - 544 of the others): every old lot is in the new run with its entry, exit time and code, but five lots a grid whose entry price moved by the step (§ 4). X3's orders of the run = those of the gate, 6 456 lines.
- The other fault: a window the range gate leaves empty. A cell without the blow entry returns before the changed line, so ladders are not touched.

## 3. The skip under 1 000 prints
32 windows, as the note says: GUAUSDT 26, AGLDUSDT 2, AWEUSDT, AZTECUSDT, COWUSDT, GASUSDT. In them 28 blows of 4 %, 18 orders, about 8 fills X3 does not get, all on GUAUSDT in its last two days. No trade is added by it.

## 4. The price step
- 1 363 coin-days of the 56 coin-months, listed and not listed coins: all equal to my own step by the 80 % rule. `ticks.tsv` = `days.tsv`. Of 41 759 coin-days one has a step that is not a power of ten (AGTUSDT 22.10, 0.000002).
- 55 coins change their step, nearly always on days the exchange changes many at once. **Two days are wrong:** AGTUSDT 22.10 (the change comes inside the day, true 0.000001 then 0.00001) and GUAUSDT 17.12 (23 % settlement prints, 0.0000001 for 0.00001). 8 and 21 windows, 2 fills and none of X3 (grid 0); only the slippage of 2 steps is too small there.
- **The note's sentence «No entry changes» is false.** BULLAUSDT 27.10, long, one lot of X3 on every grid: entry 0.058 before, **0.058003 now**. A print off the step made the extreme, the next one at 0.058 is less than half a step beyond it, so the order stays at a price the exchange does not take. Two of 1 475 fills stand off the step (BULLAUSDT, KGENUSDT), at most 1.9 bps from it. Two more lots in `q-be3-w1000-bb2`. No fault that moves the run.

## 5. Broken lines
Seven lines broken one by one, all 485 wickentry tests each time (0 fail unbroken):

| broken line | caught by |
|---|---|
| list: only a print outside the quiet minute opens a window | `the_list_has_the_blows_of_the_engine` |
| list: no room for the tail before a missing day (the merge and its cut) | `a_window_stays_inside_its_block_and_the_days_the_run_reads` |
| engine: a window the range gate leaves empty is dropped again | `a_blow_is_taken_in_a_window_the_range_gate_leaves_empty` |
| step: 99 % of the prints in place of 80 % | `a_few_prints_off_the_grid_leave_the_days_step` |
| list: the last print before the widest look-back at midnight dropped | **nothing** |
| skip: no floor of 1 000 prints | **nothing** |
| step: the driver does not read `ticks.tsv` | **nothing** |

The three silent lines are right in this run by the files: 2 938 blows and 1 465 windows equal (§ 1), 32 skipped windows found (§ 3), entry prices of five old lots a grid moved by the file's step (§ 4). A later edit could break them unseen.

## 6. CI, lint, merge
GC and Quality success on the head, the lint budget job too; no new `allow`, no `unwrap` outside tests, `.github` untouched, no Python. Merge without a conflict on master 443ad35af (stop-level is in it), then `t3/tk1125-regs` 12eef5714; `kb.py check` on that tree: 0 errors, 5 warnings. (`t3/tk1125-event-bars` and `t3/tk1125-regs` conflict with each other in `book/mod.rs`, not with this branch.)

## Remarks, none is a condition
1. § 4: correct «No entry changes» in the note; name the two wrong days.
2. **33 of the 1 078 outside fills fall in the last 72 hours of a contract that is taken off the exchange** (GUAUSDT 12, PUMPBTCUSDT 8, 1000000BOBUSDT 7, PNUTUSDT, EPICUSDT, PTBUSDT, HEIUSDT), 26 of them of 5 % and more. The end is announced before, so a bot can leave them out. The page cuts the first day of a listing, not the last ones: print them apart.
3. The binary of the run does not have the stop's repair of `t3/tk1125-stop-level`: a print exactly on the level can be missed by the last bit. None of the 1 588 seen lots of X3 was decided by it; on the outside lots nobody has looked. One more run after the merge settles it (about 2 minutes a grid).
4. `list.log` counts «4 % or more within 1 s» at the first print of 2.5 %: 103 / 45 / 87. It is not the number of X3's blows; the line misleads.
5. `io.rs`: the comment of `ban` now stands above `ticks`.
6. Three tests are missing (§ 5): the print before midnight, the floor of 1 000 prints, the step file read by the driver.

Scope vs owner words: «искать взлом рынка в другом месте» - every blow of 538 contracts is in the list, not only of the engine's coins; «Почему именно 4% за одну секунду?» - the list starts at 2.5 % and 0.25 - 5 s; «проверь еще с ебаным шагом цены монеты» - one step a coin and day, right on all but two days
Speed first: 56 coin-months from the tape in 20 - 34 s a batch, 3 - 6 parallel parts; no engine run, the lock not taken, nothing downloaded

LAND t3/tk1125-blow-elsewhere 329aea8fd9b4ab4aa7a6061351d703119f8a3535
