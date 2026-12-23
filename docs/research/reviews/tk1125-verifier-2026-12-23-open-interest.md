# TK-1125 verifier: the open interest over the blow (PS-1511 B) @ c7a91eb08, 23.12.2026

**LAND. The stamp rule is right on all 633 files, every number I recounted is equal, the word follows from the rule. Three remarks on the text (§ 4), none changes a number or the word.**

Scope vs owner words: «возможно это работает алгос и нужно что то поискать в стакане» · «не забывай проверять себя в спеке на хуйню» - the reason behind the book was looked for in who closed positions; the note says «not told apart» and gives no filter.
Speed first: stored files and lots only, own scripts under 40 s on the PC; no engine, no lock, on srv only files copied.

## 1. The stamp
- **All 633 files, own rule** (mean error of value / open interest against the mark price at 11 shifts from -10 to +10 min, every row, no filter by the move): 591 files fit best at 0, 42 at +5, none elsewhere; the error at the wrong one of the two is at least 8 times the right one in every file. The counts agree with `oi-stamps.tsv` on 79 of 79 days; the early ones lie on 30 Oct - 15 Nov.
- **Without any price:** the last row of an early file (23:55) must be the snapshot of the next file's 00:00. Early then normal: equal to the last digit in 6 of 6 joints; normal then normal: in 0 of 278.
- **By the blow itself:** 124 blows on early files: falls 67 % with the rows moved, 45 % with the stamp as it is; median size of the change 1.45 against 0.51 %.
- Within the minute: 34 260 rows whose minute moved 0.5 %: 99.6 % nearer its open than the next (2 against 88 bps). The note's 2 071 rows and 99.8 % are a sample.
- Missing rows 1 013, off the grid 0, repeated 0: equal.

## 2. Blind
1 344 blows, 1 342 with a value, 13 without a book. Falls: all 69.4, deep 83.3, thin 64.1; the interval before 43.1 / 55.7; the six cells by step and side equal. Row by row against `oi-blows.tsv`: change, interval before and fine step differ in 0 of 1 344.

## 3. MAIN B, own loader, fits and draws
| slope of R on «fell», beside D | lots a grid | mine | note |
|---|---|---|---|
| **MAIN B** | 1 306 | +0.0516 [-0.13..0.28] | +0.05 [-0.14..0.27] |
| ends within 60 s / later | 232 / 1 074 | +0.18 [-0.25..0.67] / +0.02 [-0.18..0.24] | equal |
| the interval before; nothing beside | 1 306 | -0.01 [-0.17..0.14]; +0.09 [-0.10..0.37] | equal |
| long / short / fine / coarse / without BULLAUSDT | | -0.07 / +0.12 / +0.18 / -0.06 / +0.00 | equal |

Thirds +0.07 / +0.41 / +0.20. One deposit: deep and fell 292 lots, +0.60 R, 877 $, 44; deep and rose 58.5, +0.24, 69, 24; thin and fell 612, +0.09, 305, 74; thin and rose 344, +0.15, 190, 174: all equal.

**Attacks of mine, the word stands in each:** snapshot at the blow or before +0.05 [-0.13..0.28]; snapshot up to 30 s late +0.09 [-0.10..0.32]; stamps taken as they are -0.06 [-0.24..0.17]. The note left the first two uncounted.

## 4. Words
- «Not told apart» is the rule's word: the band holds zero and its upper edge 0.27 is over 0.15.
- No sentence sells deep-and-fell: «known only minutes after the send … never a label for the robot». Beside its 877 $ belongs the depth alone, which is known at the send and makes more: 350 lots, +0.54 R, 931 $, drawdown 48.
- **Remark 1, lines 2 and 60: «positions are closed» is not said as «the open interest fell».** The share is over the five minutes that hold the blow, and in 82 % of the lots they end more than 60 s after our entry. Where they end within 60 s: deep 73 %, thin 51 % (56 and 180 blows). The gap stays, but part of the 83 / 64 comes after the entry, and thin shows no excess at all. Better: «the open interest falls over the five minutes that hold the blow in 83 % of deep-book blows against 64 % of thin (73 / 51 where they end within a minute after the entry)».
- **Remark 2, «the gap is not tested» (line 61):** counted now, inside deep books fell less rose +0.36 R [0.07..0.66], 2.8 SE 0.42, inside thin -0.06 [-0.26..0.23]. A pair picked after the look, 58.5 lots on one side: a label, no word, and still known only after the send.
- Remark 3: `openint.rs:9` says «30 Oct - 13 Nov», the files say 15 Nov.

## 5. Code, merge, CI
- `recheck.rs`: `load` is the first seven lines of `run` moved out as they were, `slope` and `Obs` made public; no landed number can move. `thin.rs`, both test files, `thin-book.md` and `recheck-map.md` equal master 32cfd99aa, which is inside the branch.
- Six tables in git equal the srv outputs (md5). 16 files, all of this task.
- No day after 18 December: the last file in all four directories is 2026-12-18; `needed_days` and `oi_mark_rest.py` both stop there, a test holds the first.
- `oi_mark_rest.py` only fetches. `oi_stamp_check.py` counts, but the reader has its own rule and only the sentence with 2 071 rows comes from it; § 1 recounts it.
- Tests are real: border, missing row, day's edge, stamp both ways and mixed. Not covered: the join of lots and blows and the cells; § 3 covers them by count.
- GC 51238570433 (ubuntu, windows, one worker) and Quality 51238570326: success on exactly this SHA, waited in the foreground, read by me.

Not checked: the exchange's files against its live answers; the 12 coin-days of mark price from the REST by another source; the 4 000 shuffles; Holm over A and B (the coordinator's).
LAND t3/tk1125-open-interest c7a91eb08ccbd934c2da9ae4cef4262746c62056
