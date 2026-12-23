# TK-1125 critic: the draft amendment to PS-1508 (`recheck-amend-draft.md` @ 7317675d2), 23.12.2026

**Verdict: FIX, 4 texts. A: 3b as written leaves the queue, a direct test of the book takes its place. B: P30 is not run, the stored lots already hold its answer. C: right in substance, by cell and not by pass. D: the missing lines.**

Scope vs owner words: «рост с обычным импульсным подходом / рост со зверским импульсным подходом» is a question on R of two kinds of rises; B asks another one (the daily mean/SD of a book with the falls cut too).
Speed first: stored lots, two scripts under 40 s (`/data/tk1125/critic-recheck/f1.py`, `f2.py`), no prints read; B saves an engine turn of about 16 min.
Drop basis: `bq=600` (ours) drops 70 of 408 fine lots, 25 of them falls at +0.72 R; the 1 000 prints (ours, never checked) drop about 4 lots a grid.
False positive: 84 % of the change in the spread of the day comes from three days.
False negative: the falls that repeat, +0.50 R on 107 lots, would be cut.

## A. The point is sound, the door is shut
- Read by the point the word is safe: 2 - 4 % when the book is not the reason, 22 % when it carries a third, 98 % when it carries all (model).
- But 3a does not carry with the step known before the blow, and «read only if 3a carries» is in the protocol. Taking the step of the day because it passes is choosing the ruler. The useful question needs no step at all.
- → **text A:** "3b is not read: with the step of the day before 3a is not told apart. In its place one test of its own, the thin book. S = log10 of the $ within 2 % of the best price on the side the blow eats, in the last book at least 1 s before the print of the blow, less log10 of the $ of the day before. MAIN: the slope of R on S beside the $ of the day before, on the 798 lots of 3 - 4 %, 3-day blocks; 2.8 SE first (about 0.15 R for one SD of S, model). «A thin book pays»: below zero by its band and below zero as a point on the lots of the base. Refuted: at or above zero as a point on both sets. Else «not told apart». Labels: the step of the day before, price and age beside S; the share of the step's slope, by the point. More than 15 % of books unknown = not read."
- Worth it: the same 7 min of the server, a yes gives a mark for every contract; it tests the thesis of the entry itself.

## B. P30 is known before it runs
- The quiet rule replayed on the base's stored orders repeats cell 1710 (300 s): 357 lots against 356, D -7.9 R in both, book 997 $ and 41 in both. **At 600 s:** fine step 338 of 408 lots, D -16.5 R [-40..6], 957 $, drawdown 32, mean/SD +0.030 [-0.050..0.086]; every contract D -33 [-81..17], +0.008 [-0.111..0.102]. By the draft's rule «not told apart». My advice to run it (`...-recheck-map.md` § 6, 3) is withdrawn.
- **Power:** if repeated rises truly make 0.42 R less, «helps» comes in 12 % of the draws; at 0.58 R in 16 %, at 1.1 R in 42 %. The double condition is not the trouble, the first half alone cannot be met.
- **Wrong in a known way:** cutting only the repeated rises (44 lots, -0.03 R) moves mean/SD by -0.020; cutting only the repeated falls (25 lots, +0.72 R) by +0.025. «Helps» would come from the lots that earn, against the thesis.
- `bq` counts from the blow that opened the quiet, a blow inside does not start it anew (`take_quiet`, blow.rs:362); the draft says the opposite (330 lots). And it takes only 44 of the 82 rises that are repeated by any 4 % blow; the 37 it keeps make +0.02 R.
- → **text B:** "P30 is not run: the stored orders give it (method checked on cell 1710). Row in the note with the numbers above, look 30, word «not told apart». For the honest look one label is frozen: repeated = a move of 4 % within 1 s, either way, from 600 s to 1.5 s before the blow (`blew`, book/meta/calm.rs). One number: R a lot of the first less the repeated, rises of the fine step (step of the day before); «the two rises differ» = above zero by its band. Falls, both sides, after a bounce / in one run: beside it, no word. No measure of the book carries this word."
- On 181 days that sees 0.57 R in about 89 % of the draws, 0.42 in 66 %, 0.28 in 35 % (model, from the stored band).

## C. Thin windows
- «No minimum» is right. Counting only the prints before the window looks back, but a live robot has no such rule and it would still drop lots without a ground (В-350).
- **By pass is wrong:** the same cell would have other lots in other company. **The gate as written fails on a good change:** the running numbers shift, and a new blow can silence a stored lot of the next minute.
- → **text C, change and gate:** "A cell that reads no ladder (`ba=1`) has no minimum of prints; the other cells of the pass skip the window as now (as with `no_floor`, driver.rs:1462). Gate: every stored lot in every column but `ep`, `pos`, `lot`; a stored lot may go only if a new blow of its coin and side stands within the quiet time before it, named one by one; new lots closed by the end of the tape (`how` 3) are named. A test: a window with fewer than ten prints gives no panic."
- **What else depends on later prints:** (1) `run.json` counts 6 more windows dropped «at the tape's end»: one on 18 December and five in November; the five whose tail crosses into 1 December hold no order of the 3 % cell (grid 0), though the files of that day are there. The cause is not found; name them, count their blows. (2) The engine's own price step is that of the whole day (`tick_on(w.d)`, driver.rs:1501); 24 of 3 194 lots have another one the day before. Say it, or give it the day before. (3) The tail does not cut the base: all its lots leave by the stop or the MACD.

## D. What is missing
- → **text D:** "Self-deception, if any of these is left out: (1) the thesis was written for rises after the look; a hole that closes once should spoil repeated falls too, and they make +0.50 R. (2) The label was chosen after about 36 differences (3 marks, 2 steps, 2 sets, 3 sides). (3) His own example does not follow it: POWERUSDT rises -0.18 R first, -0.05 repeated. (4) The 3 - 4 % blows are used up for the marks, only S is unread on them. (5) A word on the seen days changes no live rule and no line of the frozen book."

Development: what works is the first blow on the fine step (+0.58 R on rises, seen); next the thin book as its own test, then the honest look with one label; outsider to keep: repeated falls.
