# TK-1125 / H-531: the burst of volume (PS-1539)

Page: `kb/task/TK-1125/volume-burst-draft.md`. Branch `t3/tk1125-volume-burst`. Reader `alpha-wickentry book burst` (`src/wickentry/book/volumeburst.rs`), run by `tools/p42/tk1125/burst.sh`. No engine run. Seen days 1 October - 18 December 2026.

Owner: «также мне кажется можно что то поделать со всплеском объёма» · «а что там по поводу задержек? ты составил нормальную гипотезу?».

## Result (rows; not verified; seen days; 2 marks, 5 borders = 7 tries, said beside every best)

Fine step, one 500 $ deposit a grid.

1. **Live rule 1 009 $ (202 % of 500 $) at a drawdown of 52 $; every take-back by `alive` gives less, 803 - 888 $, at a drawdown of 55 - 63 $.** Best border of 5 by $: 0 (888 $); by $ at the live drawdown: 0.1 (833 $). Clock of 20 ms beside: 829 $ at 30 $. Both gates came out as named.
2. **`alive` beside the clock (223 waiting lots): slope of R from the lowest to the highest `alive`, clock held, -0.11 R [-0.80 .. 0.58]**; halves -0.08 [-0.84 .. 0.90] and -0.43 [-2.20 .. 0.80]. The page's condition for an engine run (band off zero on both halves) is not met. The slope's error is 0.35 R: the test sees about 1.0 R between the lowest and the highest `alive`, not less.
3. **The other way round: the clock with `alive` held -0.53 R [-0.97 .. 0.10].** Waiting lots by thirds of `alive`: 0.25 / 0.25 / 0.20 R a lot; filled at once 0.82 [0.59 .. 1.09].
4. **`burst`, thirds: 0.23 [-0.09 .. 0.46] / 0.75 [0.51 .. 0.99] / 0.51 [0.22 .. 0.84] R a lot**; its slope 0.48 [-0.11 .. 1.12] alone, 0.22 [-0.27 .. 0.78] with the clock held.
5. Row beside, not held against the clock: `back` (other side since the extreme over the stick's $, read at T) 0.71 / 0.56 / 0.21 R by thirds. T moves with the fill, so a longer wait piles more up.

### The take-back, the owner's full set (all sides)
| rule | $ | % of 500 | dd $ | $ at live dd | diff to live [band] | Sharpe | trades | won % | plus/minus | worst $ | МПП R | МПУ R | Oct / Nov / Dec $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| never (live) | 1009 | 202 | 52 | 1009 | - | 10.4 | 406 | 57 | 1.54 | -17.4 | 2.09 | -0.87 | 615 / 277 / 117 |
| alive < 0.5 | 803 | 161 | 56 | 749 | -206 [-418 .. 8] | 10.6 | 223 | 64 | 1.53 | -17.4 | 2.52 | -0.87 | 448 / 246 / 108 |
| alive < 0.2 | 805 | 161 | 61 | 691 | -204 [-434 .. 15] | 10.3 | 239 | 62 | 1.54 | -17.4 | 2.46 | -0.87 | 438 / 268 / 100 |
| alive < 0.1 | 869 | 174 | 55 | 833 | -140 [-323 .. 46] | 10.7 | 252 | 63 | 1.54 | -17.4 | 2.45 | -0.86 | 488 / 272 / 109 |
| alive < 0.05 | 847 | 169 | 61 | 722 | -162 [-353 .. 20] | 10.5 | 259 | 62 | 1.52 | -17.4 | 2.40 | -0.86 | 473 / 261 / 114 |
| alive = 0 | 888 | 178 | 63 | 741 | -122 [-292 .. 48] | 10.8 | 299 | 60 | 1.53 | -17.4 | 2.31 | -0.87 | 515 / 262 / 110 |
| clock 20 ms | 829 | 166 | 30 | 1459 | -180 [-392 .. 21] | 11.2 | 210 | 66 | 1.57 | -13.9 | 2.58 | -0.85 | 458 / 278 / 93 |

Long / short, read out of the joint book (7 tries each):
| rule | long $ / dd / $ at live dd / trades | short $ / dd / $ at live dd / trades |
|---|---|---|
| never | 545 / 34 / 545 / 154 | 464 / 67 / 464 / 252 |
| alive < 0.5 | 374 / 21 / 584 / 78 | 428 / 52 / 547 / 145 |
| alive < 0.2 | 383 / 23 / 551 / 82 | 422 / 53 / 536 / 157 |
| alive < 0.1 | 439 / 21 / 684 / 86 | 430 / 50 / 579 / 166 |
| alive < 0.05 | 435 / 27 / 541 / 89 | 412 / 62 / 442 / 170 |
| alive = 0 | 448 / 31 / 491 / 108 | 440 / 62 / 478 / 191 |
| clock 20 ms | 355 / 21 / 553 / 66 | 474 / 43 / 740 / 144 |

Every contract beside: live 1 334 $ at 151 $; `alive` borders 0.5 .. 0: 920 / 972 / 1 112 / 1 160 / 1 173 $ at 62 / 83 / 93 / 94 / 102 $, at the live drawdown 2 238 / 1 776 / 1 799 / 1 871 / 1 734 $; clock 959 $ at 60 $ (2 422 $). In $ the difference to live is -414 [-777 .. -65] and -362 [-709 .. -41] for 0.5 and 0.2; the other bands cross zero. Here the drawdown falls more than the $, unlike the fine step; both come from one episode each. Without live's fall of 5 - 11 December the borders stand at 0.81 - 1.03 of live's $ at an equal drawdown (every contract); without the night of 23 October at 1.15 - 1.36 (fine step). The $ alone is less in every row.

### Thirds (fine step; R a lot, 3-day blocks, 4 000 draws, seed 1)
| mark, part | lots | R a lot [band] | long / short R | won % | plus/minus | МПП / МПУ R | stopped within 1 s % |
|---|---|---|---|---|---|---|---|
| alive low | 74.5 | 0.25 [-0.14 .. 0.64] | 0.28 / 0.12 | 49 | 1.48 | 1.53 / -0.90 | 27 |
| alive mid | 75 | 0.25 [0.03 .. 0.48] | 0.50 / 0.16 | 51 | 1.49 | 1.53 / -0.84 | 29 |
| alive high | 73.75 | 0.20 [-0.06 .. 0.43] | 0.66 / -0.15 | 49 | 1.40 | 1.95 / -0.92 | 23 |
| at once | 183 | 0.82 [0.59 .. 1.09] | 1.08 / 0.70 | 66 | 1.61 | 2.60 / -0.86 | 28 |
| burst low | 135.25 | 0.23 [-0.09 .. 0.46] | 0.43 / 0.11 | 43 | 1.81 | 1.95 / -1.02 | 34 |
| burst mid | 136.25 | 0.75 [0.51 .. 0.99] | 0.87 / 0.49 | 68 | 1.53 | 2.24 / -0.75 | 17 |
| burst high | 134.75 | 0.51 [0.22 .. 0.84] | 0.83 / 0.51 | 61 | 1.42 | 2.08 / -0.85 | 30 |
| back low / mid / high | 136 / 135 / 135 | 0.71 / 0.56 / 0.21 | 0.84, 1.02, 0.26 / 0.58, 0.56, -0.03 | 63 / 59 / 49 | 1.51 / 1.61 / 1.44 | - | 31 / 21 / 29 |
| alive by count, waiting | 74.5 each | 0.06 / 0.36 / 0.28 | 0.17, 0.62, 0.66 / 0.06, 0.18, -0.10 | 45 / 51 / 53 | 1.32 / 1.69 / 1.35 | - | 33 / 24 / 22 |
| peak past: before / at | 145.5 / 260.75 | 0.56 [0.33 .. 0.76] / 0.46 [0.26 .. 0.70] | 0.84, 0.65 / 0.42, 0.33 | 58 / 57 | 1.64 / 1.49 | 2.03 / -0.81, 2.12 / -0.91 | 25 / 28 |

### The two named trades (short)
| trade | stick | $ of it | `alive` | `burst` | fill after arrival | R (four grids) | a border takes it back |
|---|---|---|---|---|---|---|---|
| FIGHTUSDT 14 Dec 14:32:06 | 17 ms | 657 681 | 0.62 | 1.22 | 6 ms | +2.67 .. +2.79 | none |
| POWERUSDT 11 Dec 10:25:24 | 4 ms | 118 521 | 0.83 (at once) | -0.60 | 1 ms | -2.79 | none |

### Hand check (`burst-hand.txt`: the two above and five a class)
Stick length and the $ in the window recomputed by awk from the printed milliseconds match the reader on every block whose path is printed whole; the stick's $ matches only up to the prints sharing its first or last millisecond (the file is by millisecond; the order inside one is covered by a unit test). Long paths are cut in the middle and were not summed.

### What was not checked
- No verifier, no critic. The take-back is after the fact: nothing replaces a dropped lot, no engine run; a cancel decided at T is taken to beat the fill, with 4 ms flight and no jitter.
- The book, the other venues, the size of the $ at the price of our order.
- `back` against the clock; a window of `alive` other than max(length, 10 ms) (a new try, not counted here).
- Already under the border at the send: 89 of 183, 52 of 167, 38 of 154, 34 of 148, 5 of 108 dropped lots (0.5 .. 0).
- Beside, found on the way: the reader of H-529 (`stillflying.rs`) takes the stick's new extremes from `t_blow`, the 5 % print, so its `pace` (median gap) and `last` see only that part of the move. Not changed here.

Tables: `burst-take.tsv`, `burst-thirds.tsv`, `burst-lines.tsv`, `burst-cross.tsv`, `burst-blind.tsv`, `burst-lost.tsv`, `burst-lots.tsv`.

## Inputs
- Lots: cell 1504 as stored in `/data/tk1125/thin-window/run-db` (four grids), walk with the mended exits `/data/tk1125/zone/read/walk.tsv`; fine step = price step of the day before under 0.01 % of the entry.
- Prints: the tick store. Orders not filled: `blow-orders.tsv` of the same runs.

## How the page was read (choices the page leaves open)
- **The stick starts before the engine's `t_blow`.** `t_blow` is the first print 5 % from the reference, not the start of the move. The stick and the blow are read from the reference print (the last one at or before `t_blow` less 1 s, the engine's window). That print equals the stored `ref_price` on 406 of 406 lots. 336 of 406 sticks start before `t_blow`.
- T = fill less 4 ms; the window of `alive` is (T - D, T], D = max(stick length, 10 ms); `rate` = $ of the side in the stick / its length (at least 1 ms).
- `at once`: fill at or under 4 ms after the order's arrival. No `alive`, never taken back.
- `back` and `alive` by count are read at T. `peak past`: the largest 10 ms by $ of the side from the reference to the extreme holds the extreme's print (`at`) or not (`before`).
- Take-back: the least `alive` over the moments from the send to T; border 0 = the window is empty.
- `burst`: the hour of the norm ends at the reference; a blow in the first hour of 1 October has none.

## Blind step (no R). Fine step, all, a grid
| row | value |
|---|---|
| lots / with a mark / coins | 406.25 / 406.25 / 53 |
| at once | 183 |
| stick length ms, p25 / 50 / 75 / 90 | 5 / 12 / 25 / 637 |
| sticks under 10 ms (of them 1 ms) | 167 (20) |
| `alive` p25 / 50 / 75 / 90 (223 lots not at once) | 0.002 / 0.024 / 0.378 / 0.826 |
| `burst` p25 / 50 / 75 (log10) | -0.36 / 0.09 / 0.59 |
| signal to fill ms, p25 / 50 / 75 | 5 / 14 / 978 |
| rank corr `alive` x time from signal to fill | -0.32 |
| rank corr `alive` x stick length | 0.74 |
| rank corr `alive` x `alive` by count | 0.97 |
| rank corr `burst` x $ of the blow / depth / day volume | 0.17 / 0.23 / -0.25 |
| rank corr `burst` x time from signal to fill | -0.27 |
| lots a take-back drops, border 0.5 / 0.2 / 0.1 / 0.05 / 0 | 183.25 / 167.25 / 154.5 / 147.75 / 107.5 |
| lots the clock of 20 ms drops | 196.25 |
| latest print read by a mark, ms over T / by `burst` over the send | 0 / 0 |

`alive` third against the clock (lots a grid, fill within 20 ms / 21 ms - 1 s / over 1 s): low 0 / 34 / 40.5; mid 6 / 33 / 36; high 19 / 32.5 / 22.25; at once 183 / 0 / 0.

Orders sent and not filled, fine step (466.5 a grid), `alive` at the end of their life by the lots' thirds: low 320.5, mid 97.75, high 48.25.

**Seen blind, before any R:** `alive` goes with the length of the stick (0.74). A stick under 10 ms read over 10 ms can hold at most length / 10 of its own rate, so without new $ it starts low; the borders take out short sticks first.
