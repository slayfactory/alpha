# TK-1125 verifier, H-603 the exit split and H-617 a sign in time

`t3/tk1125-exit-split` @ 42e07c7a700457400cdb2289821870d470406c52, pages `exit-split.md`, `early-sign.md`, reader `looks/src/riskset/split.rs`, `exitwalk.rs`, `early.rs`, `early_money.rs`.

**Verdict: RETURN, for texts only. The headline rows come out of my own count to the dollar, the code reads clean and the merge is clean. Three things to repair: neither page says its $ stand on the old post-only rule; «a second limit at half the stick does as much» counts only the first print of that limit's fill; the card still tells the story from before the critic.**

Scope vs owner words: «попробуй потестить разные места» (ten places), «первый выход на треть, твой вариант и мой» (a third, a half, two thirds) and «там где 0 по гистограмме» are all read; «13% просадка мне не нравится»: the fall goes from 13.6 to 9.9 % and from 10.5 to 8.0 % of the deposit.
Speed first: stored lots and stored part fills, three passes a range on one thread, minutes; no engine run, no lock, no build, no closed day.

## My count

Own script on `walk-news.tsv` (cell 3404), the usual ruler, one 500 $ deposit a grid, a part's $ at its own ms, two parts of a lot counted once. Fall in brackets = % of 500 $; RR = mean winning lot over mean losing one.

| row | February - July: $ / fall, RR, won | October - 18 December |
|---|---|---|
| no part | 2 141 / 68.1 (13.6 %), 1.57, 54 % | 954 / 52.4 (10.5 %), 1.53, 56 % |
| limit at +2.5 % on a half (H-617's reference) | 2 250 / 58.5 (11.7 %), 1.36, 60 % | 954 / 42.4 (8.5 %), 1.30, 62 % |
| long half 1.5 R, short two thirds 2.5 % (H-603's row) | 2 300 / 49.7 (9.9 %), 1.29, 62 % | 962 / 40.1 (8.0 %), 1.19, 65 % |
| + the rest post-only at the turn on 100 ms after +2 % | 2 443 / 49.8 (9.9 %), 1.31, 62 % | 998 / 38.1 (7.6 %), 1.20, 65 % |

All equal the pages. Long and short alone equal `exit-split.md` too. The parts' price and result, recomputed from the entry, the stop and the price step: 40 559 stored fills, 0 apart; none before fill + 8 ms, none at or after the exit, none over the part's size. Which prints fill a part is the reader's own; I read that rule in the code and did not read the tape again.

## To repair

1. **The old post-only rule is on neither page** nor in the card's two lines. The lots are the engine's: it refuses a send by the last print, an exchange by the quote (H-621 repairs it). Put `assembly.md:7`'s sentence under both headings: the $ of every row will move, the order of the rows is not recounted.
2. **`early-sign.md:5`, `:40`, `:113`: the second limit.** `early-sign-critic/g4.py`, `fixed`, takes `P[0]`: the first print of the limit's fill, the rest of the order goes to the colour. The sign's row beside it takes the whole fill. With all its fills:

| second limit at half the stick, on the limit part | February - July | October - December |
|---|---|---|
| the page (first print only; I get the same) | 2 437 / 50 | 973 / 39 |
| all its fills, sized to what the first part leaves | 2 461 / 50 | 938 / 38 |
| less the limit part, 95 % band by 3-day blocks | +161 [+32 .. +300] | -24 [-107 .. +52] |
| less the row with the sign | +18 [-109 .. +141] | -60 [-219 .. +51] |

   So it does as much on February - July only; on October - December it makes less than the limit part, inside the noise. The set's 3 453 / 46 and 1 311 / 31 come from the same line and are not recounted. The next step «two limits, the rest at half the stick» stays a step, with these numbers beside it.
3. **`TK-1125.md:19`, `:20` (the card).** `:20` says walked «the live book's largest fall is not cut» and «Next: verifier and critic»; the page now says 68 to 50 and 52 to 40 on the usual ruler, critic in. `:19` says «none pays» and «Next: a sign that stands only from +1.5 … 2 % ours»; the critic counted that step (no row on both ranges) and the page's lead is the post-only rest.
4. **`exit-split.md`, one way to count the October - December fall.** `:59` - `:61` show 41 / 41 / 41 by the lot's close beside 40 for the mix by the part's ms: write 42 / 42 / 42. `:80` «-8 and -3» is -9 and -2. `:134` «from 52 to 38» is 52 to 40.
5. **`exit-split.md:52`** says 6 long/short mixes were read; the tables hold 3. Add the other three or say where they are.
6. **`early-sign.md:42`:** «A sign finds lots still alive …» stands between «a side count:» and its table; give it its own line.

## The critics' texts

Exit split: 9 of 9 stand and say what was meant (text 3's 38 is now 40, point 4). Early sign: 7 of 7 stand; text 1 carries the number of point 2, which is the critic's own.

## The code

- **No look ahead.** A bar's sign is used from the bar's end + 4 ms, an event bar's from its last print, the give-back from the print itself; a limit fills from fill + 8 ms to the exit's print; a stop triggered before the bar's end takes the lot. The sticks' size and the stop's distance are known at the send.
- **A lot of two parts is one trade** in won %, the ratio and the worst lot; the fall and the deposit take each part at its own ms.
- **No engine code is touched:** under `src/` only a test is added. In `riskset/` the old stages change by visibility, one function moved out of a closure and one new constructor; nothing they compute.

## CI and merge

GC and Quality: success on 42e07c7a7. With master 201959427 it merges without a conflict; every command of master (Assembly, BounceGrid, BuildLeave included) and the stages `split` and `early` are there; the functions the branch calls have the same signatures. The merged tree was not built.

## Files

103 files; the tables and scripts under `kb/` are 1.5 MB, half of it the four tables of `exit-split/`, which the page cites. Critic scripts and patches stand beside other pages on master the same way. Not blocking: `early-sign-critic/g3.txt.gz` (135 KB of raw output, read by `g3sum.txt` alone) can go; the split's `run.sh` lives on the server only.

To weigh, not blocking (В-367): the lead row of `early-sign.md` and the set columns come from Python over the reader's dump; the rows no part, half and mix are in the Rust reader. If the post-only rest goes further, it belongs in `early_money.rs`.

Not checked: the set's columns, the arrival and page's-walk columns, 6 and 8 ms, the share of signs per lot. Scripts: srv `/data/tk1125/exit-split-verify/`.
