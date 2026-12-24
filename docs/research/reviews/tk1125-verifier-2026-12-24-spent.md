# TK-1125 verifier: the dollars the stick has spent (H-541, PS-1551), 24.12.2026

Object: `t3/tk1125-spent` @ ef52f9173d153db3d294bb9351ba5e03901fb329 (15 files, +1 708 / -2).
**Verdict: LAND.** The number comes out by own code: 7.6 points [-5.1, 18.0] against the note's 7.4 [-5.1, 18.2], and «not decidable on these days» is the page's own word for it. One figure to mend: the sample sees 16.6 points in 80 of 100, not 12.5 (section 3, text 1).
Scope vs owner words: «как взять палку ближе к ее концу, иссяканию ее инерции» - asked, no answer on these days: the test shows neither that a spent stick is stopped less nor that it is stopped more. «также мне кажется можно что то поделать со всплеском объёма» - the stick's own dollars are one reading of the burst; no rule comes from it.
Speed first: stored tables, books and prints only, small readers side by side, each under two minutes; no build (the branch's own binary was used), no engine, no fetch.
CI of the head SHA: GC success, Quality success (read, not rerun).

## 1. Run as registered: yes
- The page in git equals the frozen PS-1551 line for line (06:34 +04). The first reader binary on srv is of 06:56.
- One test. The reader ran three times; the line of the test is the same in all three. Between them only the hand check's print and the 1 ms share of the blind table changed.
- The set: A 498, B 1 161.75, out 129.75 lots of B sent up to 60 s after a lot of A on the same grid, coin and side, main 1 530. A lot of B sent before the lot of A stays. All equal by own code.
- Held as the page lists: `behind`, the depth, side, set, blow class, month, time to the fill. The deal is by whole coins inside month and side, the four grids of a lot together, 1 000 deals.
- **One choice the page does not name:** the thirds and ranks are taken inside month and side. Other places give 11.7 [-2.3, 23.6] (all lots together) and 12.0 [-1.7, 23.5] (inside the side). The word is the same in all three.

## 2. The number, rebuilt
| | note | mine |
|---|---|---|
| **main** | 7.4 [-5.1, 18.2] | **7.6 [-5.1, 18.0]** |
| before the placebo; its mean, sd | 9.0; 1.6, 4.8 | 9.0; 1.4, 4.8 |
| p | 0.13 | 0.12 |
| coin-days, the narrower band | not printed | [-0.5, 16.6] |
| A | 6.1 [-13.3, 24.8] | 5.7 [-14.2, 25.7] |
| B | 6.4 [-5.9, 14.7] | 7.0 [-5.4, 15.2] |
| `pace` | 8.0 [0.2, 16.4] | 8.1 [0.3, 16.5] |
| raw thirds, stopped % | 40.5 / 37.2 / 33.3 | 40.5 / 37.2 / 33.3 |

**Where the sign turns.** Upper less lower third: -8.5 with the groups alone, +10.1 once `behind` is held, -4.5 with the depth alone, +9.0 with both. The turn is `behind`'s: it goes with `spent` (0.83) and parts the stop itself, 43.1 / 36.8 / 31.1 %. Stopped, % (lots a grid):
| `behind` | little spent | middle | much spent |
|---|---|---|---|
| little | 43.7 (376) | 42.9 (122) | 23.8 (10.5) |
| middle | 34.3 (114.5) | 36.1 (278.5) | 40.8 (118) |
| much | 15.2 (20) | 33.5 (108) | 31.2 (382) |

Two corners hold 30 lots a grid together, so the +9 rests on the middle row and on the groups' levels, not on a like-for-like pair.

**Raw prints, own reader of the day file.** 77 lots drawn at random: start, number of prints, $ and «stopped within 1 s» equal in all 77. Three more in full, none of the note's five:
| lot | start before the send | $ of the stick | $ in its way in the book before the start | `behind` | rank: spent / told by the book / left | stop within 1 s |
|---|---|---|---|---|---|---|
| QUSDT short, A, 3.47 % | 9 ms | 111 503, 660 prints | 201 303 (x0.55) | 49 651 | 0.37 / 0.45 / -0.08 | no |
| PORTALUSDT long, B, 6.61 % | 119 ms | 142 033, 220 prints | 277 166 (x0.51) | 102 734 | 0.39 / 0.58 / -0.20 | yes, 322 ms |
| PUMPBTCUSDT short, B, 5.84 % | 17 ms | 19 693, 56 prints | 20 018 (x0.98) | 21 497 | 0.08 / 0.19 / -0.11 | no |

Dollars, prints, start and `behind` equal the tables (`behind` within 3 $). In two of the three the stick paid for half of what stood in its way: the rest had left the book. Three lots, an observation, not a count.

## 3. The word
- By the page: reading 1 is not met (the band holds zero), the upper end 18.2 is over 12.5, so reading 3, second half. **«Not decidable on these days» is right**, and the R row was rightly not run.
- **What these days could see.** The wider band has a standard error of 5.9 points. So 16.6 points are seen in 80 of 100, 12.5 in 56 of 100, a true 7.4 in 24 of 100. The 12.5 of the page fits the narrower band (4.3 by coin-days). To see 7.4 in 80 of 100 takes about five times these lots (model: the error falls with the root of the lots).
- **Where it points, one line:** the pace of the dollars on the live 5 % lots, 10.7 [0.4, 18.4], the same sign on the 3 - 5 % lots (7.4), but 3.9 on the fine step and -0.1 in November; it is one of 17 rows beside the test and in part the stick's length, so one question for new days, not another try on these.

## 4. The diff
- `behind.rs`: two functions become visible inside the crate, no body changes. `main.rs`: a new command, the old two untouched.
- `fill-cap-tables` by the landed binary and by the branch's: equal bytes on three stored dumps, five files each. `behind` was not run again (303 of its book hours would have to be fetched).
- The six tables in git equal srv's. The code of the last run is the code of the head.
- Into master the branch merges clean. **With `t3/tk1125-site-one-clock` (item 33) it conflicts in `kb/task/TK-1125.md`**, both add after item 31: whichever lands second merges master and keeps both, 32 before 33.

## 5. Texts for `spent.md`, not blocking
1. «What contradicts it», the last point. Now: «A test with no power under 12.5 points: by the critic's count it sees 12.5 in 80 of 100.» Put: «By the band the test got (standard error 5.9 points) it sees 16.6 points in 80 of 100, 12.5 in 56, a true 7.4 in 24. The critic's 12.5 fits the narrower band. A smaller addition is not refused.»
2. «The test and the rows beside», under the heading: «Thirds and ranks are taken inside month and side; the page does not name the place. Over all lots the difference is 11.7 [-2.3, 23.6], inside the side 12.0 [-1.7, 23.5]: the same word (verifier).»
3. «What contradicts it», the first point, add: «It is `behind` that turns it: -8.5 with the groups alone, +10.1 with `behind` held, -4.5 with the depth held. Much spent before little money is 10.5 lots a grid, little spent before much money 20.»

## 6. Not checked
The stored `behind` and depth beyond the three lots here (181 lots of A were redone in the H-540 record); the walk's exits beyond the 77 stops; the rows by month, side and coin, the 0.1 and 10 s rows; the critic's 12.5 itself.
