# TK-1125 verifier: version 4's six neighbours on October - December (H-638 item 4) - RETURN, text only

Branch `t3/tk1125-tops-oct` @ f4848777c55bbfdf3bbfe3f3b62a8e2ff9790c38. **The run, the rule, every row and the cut of 0.921 stand.** One number of the launch page was left behind by the last commit: `launch.md:59` still gives the plan with the far stop as 1 130 $, more than the plan itself (1 073 $). That is T1. No run and no code change is needed; T2 - T8 are texts.

Scope vs owner words: «пока собираешь параллельно спеку провалидируй» and «надо доебаться» - the range the three numbers were picked on is now read on version 4 itself; «меня интересует всегда просадка и риск ревард» - in every row. Six cells and the base, nothing chosen, nothing beyond the item.

Speed first: 3 734 s, engine 633 s, idle 83 % (recounted). The cause is named and sized on the page. The crossed list was judged on four cells in place of eight, the lever of the last record.

## What was checked

| # | check | result |
|---|---|---|
| 1 | rule before the run | committed 18:47:41 UTC, on GitHub by 18:47:50 (its CI run), first engine lock 18:48:11. The rule's text is unchanged at the head and applied as written: the smaller of 1 372 and 1 264 |
| 2 | tables | 14 tsv byte-equal to the pack (md5 as on the page); the 56 table rows equal the tsv, laid out again by `table.sh` |
| 2 | own count, all seven cells, from the stored lots | fall, risk-reward, $, won, worst, trades equal in every row, with and without the brake |
| 2 | mean, ratio, lots | 1 263.6 $, 0.9209; $ per 100 $ of lot 0.720 / 1.042 / 1.173; mean lot 415 / 295 / 217; 48.0 % at the full 500 $ |
| 2 | gate of the base | 1 987 lots equal the stored version 4 in every column |
| 3 | sends of the exit cells | 9115, 9135, 9181, 9182 against 9101 in the final pass: 14 556 order rows a cell, equal in coin, side, blow, bounce, arrival, end, price and number of refusals (104 each); 0 of theirs are not 9101's, 0 of 9101's are missing. No refused order is missed |
| 4 | scripts | the scripts that ran are those of the head (md5); see below |
| 5 | the coordinator's figures | 1 165 x 0.921 = 1 073; x 30 / 79 = 407; less 3 % for the far stop 1 041, in 30 days 395. All right; what stays uncut is in T1, T5, T6 |
| 6 | «the most $ of its three on every lever; on February - July, on none» | so in both tables, with and without the brake. The sentence after it is wider: T4 |
| 7 | days | sends 1 October 00:43 - 18 December 19:00 UTC, no LYNUSDT |
| 7 | CI | GC and Quality success on the head SHA |

**Scripts.** The engine and the list reader are the same two binaries as before (389d999c, 86395f9e), read from `/tmp/tk1125-po/bin`. The list step is not literally unchanged on February - July: `tops fj` would now leave out the same four cells too, each time after the count of foreign sends. The list is a union of sends, so it comes out the same; a cell with one send of its own is judged as before. `feb` and `d23` hold none of the four cells. `pack.sh` without the two variables does what it did.

**How firm the cut is** (my redraws, 4 000 by 3-day blocks, the brake not dealt again): the ratio is 0.921 [0.87 .. 1.00]. The base against the better neighbour: stop 1.0 %, exit 3.9 %, window 1.4 %, each inside the noise. The rule asks for no interval, so the plan stands on 1 264.

## Texts

**T1, a number left uncut** (`launch.md:59`; the page's line 7 already uses the cut one: 395).
- old: `about 3 720 | 1 130 $, and risk / reward`
- new: `about 3 720 | 1 040 $ (October - December with the cut of 0.921; 1 130 as run), and risk / reward`

**T2, no longer true: «not read on February - July»** (`spec-v10.md:171`, the window).
- old: `a top on October - December, version 1 (300 ms 858, 3 s 972, 1 s 1 039 $); not read on February - July`
- new: `300 ms / 1 s / 3 s: October - December a top, version 1 858 / 1 039 / 972 $, version 4 with the brake 1 113 / 1 372 / 1 353; February - July no top, version 4 4 320 / 4 366 / 4 572`

**T3, the same** (`spec-v10.md:181`, the exit).
- old: `a top on October - December, version 1 (nearest sets 922 and 919 against 1 039 $); not read on February - July.`
- new: `8/70/28, ours, 18/156/63: October - December a top, version 1 1 039 $ against 922 and 919, version 4 with the brake 1 264 / 1 372 / 1 320; February - July no top, version 4 4 350 / 4 366 / 4 477.`

**T4, wider than its count** (`neighbours.md`, item 4).
- old: `This is the mark of the choice: the numbers were picked here (with version 1).`
- new: `So a choice made here would look (the numbers were picked here, with version 1); it is not a proof of one: the base leads the better neighbour by 1.0, 3.9 and 1.4 %, each inside the noise, and the ratio is 0.921 [0.87 .. 1.00] (verifier, redraws by 3-day blocks).`

**T5, overtaken** (`neighbours.md:162`, item 2).
- old: `(model: the six neighbours' mean there is 0.864 of the base).`
- new: `(model: the six neighbours' mean there is 0.864 of the base); counted since on version 4 itself: 1 264 $, 0.921 (item 4).`

**T6, overtaken** (`neighbours.md:71`, item 3).
- old: `(about 4 000 | 1 170 $)`
- new: `(about 4 000 | 1 170 $ as run; October - December is planned at about 1 070, item 4)`

**T7, R5 is not named** (`neighbours.md:297`). The page says only «built before the merge of master».
- old: `built before the merge of master)`
- new: `built before the merge of master, so without the charge repair of R5: the base reads 1 372 $ here and 1 366 after it)`

**T8, where the ratio comes from.** `launch.md:38` says it well enough («arithmetic», «at 4 ms»); the headline and the spec do not.
- `launch.md:7` old: `for the choice made on it (`neighbours.md`, item 4)`
- `launch.md:7` new: `for the choice made on it (`neighbours.md`, item 4; the ratio is of the 4 ms rows, carried over by arithmetic: the neighbours were not run as in life)`
- `spec-v10.md:119` old: `their six neighbours give 0.921 of the base (`neighbours.md`, item 4)`
- `spec-v10.md:119` new: `their six neighbours give 0.921 of the base at 4 ms (`neighbours.md`, item 4), carried over by arithmetic`

Optional: `spec-v10.md:176` can take version 4's own October - December beside version 1's: 0.15 1 358, 0.25 1 372, 0.35 1 175 $. The card's bullet of 29.12 still says «about 1 190 $» and names this run as next; the new section below it says the rest.

## Not checked

- The engine was not run again, and the February - July mode of `chain.sh` was read, not run.
- The neighbours after R5: the repair moves the base by 6 $, theirs was not counted.
- Whether the ratio of 4 ms holds as in life: no cell of a neighbour exists there.

RETURN t3/tk1125-tops-oct f4848777c55bbfdf3bbfe3f3b62a8e2ff9790c38

# Second reading, 30.12.2026: @ 5d5af357d5aeaec7edf493aedb51c6ed90272edf - LAND

Scope vs owner words: «Почему по 18 декабря?» - the launch page now gives the poorer range with the days to 28 December in it; «пока собираешь параллельно спеку провалидируй» - the spec's rows of the window, the exit and the stop hold both ranges.

Speed first: n/a, a text diff.

- **Only texts since the first reading:** the card, three pages and this record (byte-equal to 027f2e0a5). No code, no table.
- **T1 - T8:** each old text is gone, each new one stands once on its page, letter for letter. The optional row of the stop is in with the right figures (1 358 / 1 372 / 1 175). The card's bullet agrees with the pages.
- **The new sentence** (`launch.md:7`): 57.4 $ is the row of `week-dec28.md` (19 - 28 December, brake, four grids, 4 ms). 57.4 x 1 165 / 1 372 = 48.7; 1 073 + 49 = 1 122 $; 1 October - 28 December = 89 days; x 30 / 89 = 378, «about 380». The cut of 0.921 is on the first 79 days only, as it should be. It calls itself arithmetic.
- **«Nothing was picked on those days»:** so by `week-dec28.md` and by the data lines of `assembly.md` and `brake.md` (both end on 18 December). 19 - 25 December had been seen since 26.12 (`В-380`), before version 4 was put together on 27.12: not picked on, but not unseen. The sentence does not claim unseen.
- **How much of it is one coin** (my sum of the trade table, grid 0, brake): MAGMAUSDT is 40.8 of 56.1 $, 14 of 32 trades. Without it the 89 days give about 366 $ in 30 days, so «about 380» does not hang on it. The ten days alone run at about 146 $ in 30 days.

Optional, no condition of the landing (`launch.md:7`): after `1 122 $ in 89 days, arithmetic` add `; MAGMAUSDT alone is 41 of the 56 $ of grid 0, without it about 366`.

CI: GC and Quality success on the head SHA. Not checked: the 57.4 $ was not counted again from lots (its own record: `tk1125-verifier-2026-12-29-dec28.md`); no lot of 19 - 28 December was run as in life.

LAND t3/tk1125-tops-oct 5d5af357d5aeaec7edf493aedb51c6ed90272edf
