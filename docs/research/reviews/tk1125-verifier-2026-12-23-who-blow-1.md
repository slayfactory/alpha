# TK-1125 verifier: `t3/tk1125-who-blow` @ 3d69db410, who makes the blow, tape marks (H-490, PS-1496 / PS-1497)

RETURN for the merge and three places of words. The marks, the prices and the four tests are clear: «not seen» holds, 0 of 4. The re-check reads the merge and the words only.

Scope vs owner words: «возможно это работает алгос и нужно что то поискать в стакане» - only the tape half is here, the note says so in its first lines. «почему там именно 5%» - the size rows answer with medians: no step at 5 %.
Speed first: own marks of 1 550 blows from raw prints in 119 s on 3 cores, the tests in 3 s from stored files; no engine lock, no build, no download.

## 1. To repair
1. **Merge of master 49f3e9776: conflicts** in `kb/task/TK-1125.md`, `src/wickentry/blow.rs`, `blow_tests.rs`, `book/flight.rs`, `retune/driver.rs`. All four Rust files belong to the `wx` and line-wait code under this branch, not to its own 15 files. Land line-wait, then next-extreme, then merge master here.
2. **The column is named wrongly** (note, «Money of the object»): «last-print cap (`tape_px` of the walk)». The code reads `real_px`, the walk capped at the last print, and that is the right one (+1 499 $). `tape_px` is the bare last print, no size walked: it would give +2 337 $. The brief carries the same slip.
3. **«Everything read is at or before E»** (`whoblow.rs`, head comment) is not true to the print. The loop takes the whole millisecond of E, so on 43 of 1 550 filled blows (2.8 %) `one` also counts prints beyond E of that millisecond, which come after our 2 % bounce (43 of 43 looked up). AIAUSDT short 15.12: `one` 1.057, more than the whole way; cut at E it is 0.327. Cut the last millisecond at E, or say it in the note with the numbers of section 3. No word changes.
4. **The card says more than the test**: «a blow made in one millisecond earns less (rises -0.30 R, Holm 0.14)». `one` is the share of the way in the largest millisecond, the top third starts at 0.41, and the difference is not seen. Write: «the third with the larger `one` has -0.30 R on rises, not seen (Holm 0.14)».

CI: GC and Quality are a success on the head (read by me). Own files: the task's only; computing in Rust, 183 lines of tests beside the code, no Python. The seven tables on srv equal the committed ones (md5).

## 2. Prices (from `walk401.tsv`, one 500 $ book)
| price of the exit | rises $ | falls $ | both $ | note |
|---|---|---|---|---|
| walk, own-side cap (`own_px`) | 528 | 548 | 1 077 | equal |
| first book after the exit (`after_px`) | 491 | 665 | 1 156 | equal |
| walk, last-print cap (`real_px`) | 719 | 780 | 1 499 | equal |
| engine model | 1 264 | 1 094 | 2 358 | equal |
| bare last print (`tape_px`) | 1 099 | 1 238 | 2 337 | not in the note |
| walk without a cap (`old_px`) | 2 360 | 2 843 | 5 203 | named as the old slip |

No capped sum is above the model's, on the 6 034 walked lots alone too (1 482 / 1 060 / 1 139 against 2 341). The 61 trades without a walk carry 17 $. One row by hand: TAIKOUSDT short, in 0.07117, out 0.068213496, 146.51 $: +410.51 bps, equal; AGTUSDT short -22.65 bps, equal.
For rises alone the lowest price is the after-book (491 $), not the own-side one: `one` there is -0.30 [-0.61..+0.00], Holm 0.20, also not seen.

## 3. The four tests, my own marks against the stored ones
Marks: `one` equal on 1 507 of 1 550 (the 43 of point 3), prints of the minute 1 550, `twins` 1 473 and 77 unknown on both sides. 6 095 trades joined, coins and coin-days equal.

| test, own-side cap | note: diff R, Holm | stored marks, my code | marks cut at E | Holm, cut at E |
|---|---|---|---|---|
| `one` rises | -0.30 [-0.61..-0.02], 0.14 | -0.304 [-0.61..-0.01] | -0.28 [-0.57..+0.02] | 0.28 |
| `one` falls | -0.15 [-0.43..+0.15], 0.80 | -0.147 [-0.44..+0.14] | -0.13 [-0.43..+0.16] | 0.77 |
| `twins` rises | +0.04 [-0.28..+0.37], 0.84 | +0.038 [-0.28..+0.36] | the same marks | 0.85 |
| `twins` falls | +0.18 [-0.14..+0.49], 0.80 | +0.181 [-0.13..+0.49] | the same marks | 0.77 |

- Thirds of `one` rises, stored marks: +0.35 R, +419 $ and +0.05 R, -9 $; borders 0.188 / 0.406; 2.8 SE 0.42: equal. The cut moves 16 of 2 986 trades to another third.
- The raw p of `one` rises stands at the edge: 0.035 in the table, 0.041 with my draws, 0.059 with the cut. The unadjusted band «off zero» is no support for the mark.
- Months and without the best coin keep the sign (-0.48 / -0.17; -0.23). `one` goes with the price step (rank 0.35) and against the number of prints (-0.44): the note's «not clean of the coin» is right.
- First moving print after E set unknown: -0.32 and -0.21 with the stored marks, equal to the note.
- At the last-print cap, the after-book and the model price none is seen either (smallest Holm 0.17).

## 4. Rows
Size bins (20 417 blows, `marks25e.tsv`): all eight rows equal in count, `one`, `orders`, `twins`, `place`. `clock`: equal on both lists. `place` by thirds: equal within 0.01 R. «No step at 5 %» holds for these medians.

Not checked: the class and `wave` rows, the critic's own rows of gate (a), the walk's books, the `m1` / `h1` columns.

RETURN t3/tk1125-who-blow 3d69db4104043f22d9f6b699f88a487d0523464a
