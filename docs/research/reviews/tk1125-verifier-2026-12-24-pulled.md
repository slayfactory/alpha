# TK-1125 verifier: the money pulled while the order waits (H-542, PS-1552), 24.12.2026

Object: `t3/tk1125-pulled` @ b675050aeba698d25bfab43329cdcaf4352bb919 (17 files, +1 803 / -58 over ef52f9173).
**Verdict: LAND.** The number comes out by own code: 10.4 points [-5.8, 22.9] against the note's 10.9 [-5.8, 24.0], and «not decidable on these days» is the page's own word for it. The note misses what the number is made of: **one hour of 4 December, 167 of the 757 lots, 98 coins at once. Without it 2.7 [-6.1, 13.0]** (section 3, text 1; please paste it with the merge of the card).
Scope vs owner words: «возможно это работает алгос и нужно что то поискать в стакане» - looked for in the book between the send and the fill: the money does go (under a half left in 18.4 % of the lots, 0.9 % in calm). «я думаю что есть смысл порассуждать над отменой сценария» - no rule to take the order back comes from these days; on ordinary days the pull says little about the stop, in the one hour when the whole market fell it says much.
Speed first: the stored rows, small readers side by side, each part under a minute; one coin-hour fetched into memory for one of the three lots (37.5 MB), nothing written to the store, no build, no engine.
CI of the head SHA: GC success, Quality success (read, not rerun).

## 1. Run as registered: yes
- The page in git equals the frozen PS-1552 line for line (06:46 +04). The reader's code is of 07:19, its binary 07:28, the blind tables 07:34:02 and committed 07:34:44, the test 07:35:21. No code changed between the blind part and the test; the head differs by a type alias.
- One test; thirds, groups held, whole coins dealt inside month and side with the four grids of a lot together, 1 000 deals, two bootstraps and the wider kept: as the page.
- The set by own code: 1 317.75 live lots a grid, 156 without `behind`, 400 filled by 24 ms, 761.75 late, 4.5 with no book after the send, 757.25 in the test. All equal. The book at send - 1 equals the stored mark in every lot.
- The exits stand beside dealt marks in the blind part (the noise figure). The page asks for that figure; `left` itself was not joined.
- As in H-541 the page does not name where the ranks are taken; the reader takes them inside month and side. Over all lots 10.1 [-5.9, 22.4], inside the side 10.5 [-5.3, 23.6]: the same word.

## 2. The number, rebuilt
| | note | mine |
|---|---|---|
| **main** | 10.9 [-5.8, 24.0] | **10.4 [-5.8, 22.9]** |
| before the placebo; its mean, sd | 11.0; 0.1, 4.6 | 10.7; 0.3, 4.5 |
| p, marks dealt by coins | 0.014 | 0.025 |
| coin-days, the narrower band | not printed | [2.6, 19.1] |
| fine / rough | 4.0 / 12.0 | 2.5 / 11.5 |
| Oct / Nov / Dec | -5.0 / 8.1 / 22.2 | -5.2 / 9.2 / 21.7 |

The 0.3 before the placebo is a few lots on the very border of a third (the mark turned round gives 11.0).

**Three lots of my own choice, none of the note's ten,** own readers of the book and of the prints:
| lot | $ behind at send - 1 | last look, its age | books | lowest, when | `left` | prints to the look | stop within 1 s |
|---|---|---|---|---|---|---|---|
| HANAUSDT long, 5.33 %, fill +2 579 ms, hour of the store | 363 | 101, 28 ms | 72 | 101 at 987 ms | 0.279 | 51, 3 961 $ | crossed in the fill's ms, yes |
| AGTUSDT short, 5.82 %, +293 ms, hour of the store | 50 556 | 51 563, 8 ms | 11 | 50 001 at 21 ms | 1.020 | 125, 21 054 $ | not crossed, no |
| BLESSUSDT long, 5.08 %, +26 ms, **hour fetched from the vendor by my own request** | 86 305 | 17 454, 16 ms | 1 | 17 454 at 6 ms | 0.202 | 287, 98 594 $, 85 of them at or beyond the extreme | not crossed, no |

Every figure equals the row of the table. In BLESSUSDT prints reached the extreme before the look, so part of the money may have been eaten, not pulled; the note's row without such lots (11.4) covers this.

## 3. The word, and what the number is made of
- By the page: the band holds zero and reaches past 12, so reading 3, second half. **«Not decidable on these days» is right**, reading 2 was rightly not run.
- **One hour carries it (my look, after the numbers, no word):**

| lots | lots a grid | lower less upper, less placebo | band |
|---|---|---|---|
| all | 757.25 | 10.4 | -5.8 .. 22.9 |
| 4 December 22:40 - 23:15 UTC, 98 coins | 167 | 37.0 | one hour, no band of days |
| without that hour | 590.25 | 2.7 | -6.1 .. 13.0 (coin-days, the wider; p 0.60) |
| December without 3 - 5 December | 130.25 | 2.1 | -7.6 .. 30.0 |

  Raw thirds without the hour: 25.9 / 28.3 / 25.4 % stopped. Inside the hour the difference stands with the minute held (37 - 41 points), so it is not the clock of the fall. Of the 27 blocks this one pushes the number by 9.8 points, the next by 2.7.
- **Which band is right:** the 3-day blocks, because the sentence is about other days, and the deal by coins counts 98 coins that fell in one hour as 98 witnesses of the same thing. For marks that know nothing the two agree (4.5 and 4.5 points); they part only because the link is not the same from block to block. Dealt by 3-day blocks p is 0.06.
- **What the days could have seen:** the standard error by blocks is 7.6 points, so 21 points in 80 of 100, 12 points in 35, a true 10.9 in 30. The 12.7 of the blind part holds for a link that is the same on every day. By lots the 27 blocks weigh as 9.6 even ones.
- **Where it points, one line:** the pull tells in an hour when the whole market falls; these 79 days hold one hour with ten coins and more in ten minutes, so the question needs other such hours, not another cut of these. The money behind itself does not hang on that hour: 35.8 / 24.0 / 19.6 % stopped by thirds without it.

## 4. The diff
- `store.rs`: 95 lines added, none removed; `band_states` and `look` are new, nothing existing calls them. `behind.rs`, `spent.rs`: visibility and one small method. `main.rs`: a new command.
- `spent/stats.rs` is the one landed file whose body moved (the deal and the frame taken out as functions). **`spent` by the branch's binary: all six tables equal the stored ones byte for byte.** `fill-cap-tables` by both binaries on three stored dumps: 15 files equal.
- `behind` was not run again (its book hours would have to be fetched): by reading only.
- The five tables in git equal srv's.
- **The card conflicts with master f72f1afc3 and later** in `kb/task/TK-1125.md`, one place: item 33 (master) and item 34 (here) both follow item 32. Keep both, 33 before 34; everything else merges clean.

## 5. Texts for `pulled.md` and the card
1. «What contradicts it», a new first point: «One hour carries the number: 4 December 22:40 - 23:15 UTC, 167 of the 757 lots a grid, 98 coins. In it alone 37 points, without it 2.7 [-6.1, 13.0], raw thirds 25.9 / 28.3 / 25.4 % (verifier, a look after the numbers).»
2. «Result», after «p 0.014»: «That deal takes the coins as separate witnesses, and in one hour 98 of them fell together; dealt by 3-day blocks p is 0.06 (verifier). The 3-day band is the one for a sentence about other days.»
3. «Blind», the last point, add: «It holds for a link that is the same on every day. By the band the test got (standard error 7.6) it sees 21 points in 80 of 100, 12 in 35.»
4. «What contradicts it», the point on October and December, add: «December without 3 - 5 December: 2.1.»
5. Card item 34, add before «No rule»: «One hour of 4 December (167 lots, 98 coins) carries it: 37 points there, 2.7 without it.»

## 6. Not checked
The rows of the fetched hours beyond BLESSUSDT (354 hours, one redone); the 10 s row, the row without a print at the extreme and the one without the three best coins; the critic's stored-285 figures; whether other hours like the one of 4 December behave the same.
