# TK-1129, verifier: the exchange's queue and the send-ahead (`t3/tk1129-stop-limit` over master `b34813bd4`)

**RETURN `t3/tk1129-stop-limit` @ `14a208eccd43d56d39a35b9a20b44bb899bece1d`: one finding, a rule and not a number. The headline of `stop-limit.md` (form A, 4 078 | 1 146 $, 0.94 | 1.12) rests on lots joined by a Python script and a ratio computed in awk; В-339 and В-367 want both in Rust.** I joined the stored lots again by my own script: the $ are the same to the dollar, so the port has known numbers to meet. Everything else passes.

- **Scope vs owner words:** «Больше всего беспокоит очередь на вход и выход конечно» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии»: the branch counts the queue at the entry and the exit and looks for an order that is already inside. It names a best form and the one measurement that decides it, and closes nothing.
- **Speed first:** reading, the CI result and four recounts from stored lots, two spans or four delays at once, each under 80 s, no engine pass.

## The finding (RETURN)

- `docs/research/reviews/tk1129-critic-2027-01-02-send-ahead-2.py.txt` (`r2c.py`) picks and joins the lots: the ordinary order at 4 or 11 ms by the crowd, plus the levels. Only after that does `alpha-rows` deal them. As the critic's own check it is allowed. But `stop-limit.md` takes its rows as the result: the headline, «The wait of the ordinary order by the crowd», «Form A», «Size and point». No Rust reader writes these tables (`xsplit.rs` has `split` and `scale` only).
- `tools/p42/tk1129/stop-limit-cmp.awk` computes «ordinary of equal fall» and the ratio. The choice of g = 1.9 and the word «tie» rest on it, so its `# glue:` line is not true of it.
- **The repair:** two subcommands beside `xstop split | scale`: the join (crowd at the send from `moments.tsv`, cut 294, form A, form B, size K) and the ratio (the awk's interpolation). Then the page cites them. No new run of the tape.
- **Numbers the port must give** (fall % / risk-reward / $ / lots, my join, `alpha-rows --one-deposit`):

| door by the crowd | February - July | 1 October - 18 December |
|---|---|---|
| ordinary order | 7.93 / 1.79 / 3 168.0 / 1 090.8 | 6.43 / 1.96 / 652.7 / 281.8 |
| x1.5 | 9.90 / 1.81 / 4 381.4 / 1 087.0 | 7.20 / 1.97 / 816.5 / 279.5 |
| x4 | 10.39 / 1.82 / 4 960.9 / 1 087.0 | 7.54 / 2.07 / 1 026.5 / 281.2 |
| form A | 9.82 / 1.77 / 4 078.2 / 1 863.5 | 9.93 / 1.86 / 1 146.0 / 588.2 |

Form B, the rows «without one month» and «alive 7» of form A I did not join again.

## 1. The diff against the rules

- 66 files. `bot/` and `src/`: no change. No file of another topic. `git merge-tree` with master: clean.
- The tape is read in Rust only (`xcrowd`, `xent`, `xq`, `xstop` in `looks/`, a workspace member under CI).
- Every `.sh` and `.awk` has a glue line; four of them (`stop-limit-{cmp,md}.awk`, `stop-limit-{eq,ord}.sh`) do not say why nothing rests on it.
- Tables over 100 KB: `stop-limit/rows.tsv` 448 KB, `exchange-queue/rows.tsv` 151 KB, `stop-limit/counts.tsv` 112 KB.

## 2. Numbers

- **`stop-limit.md`, round 2:** all 48 rows, 144 cells, equal `rows-r2.tsv`. The ratio from `ordinary-larger-r2.tsv` again: 46 of 48 equal. The other two are ties of the ordinary order's fall: at 15, 1, 11 in October - December 1.34 against 1.31, at 7, 2, 11 only the `*`. Mean ratios 1.09 | 0.87 and g 1: 1.00 | 0.85 (`equal-fall-r2.tsv`): equal.
- Its other tables: `both-ahead` 1 048 / 1 335 / 10.7 and `only-crowd` 220 / 477 / 9.3 (`parts-r2.tsv`); orders 94 053 | 39 402 | 31 029, peaks 162 | 758 | 533 (`orders-r2.tsv`); turns within 4 ms 81 | 88 % (`age.tsv`); control q 4 794 $ and own fill 4 962 | 1 732 $ (`rows.tsv`): equal.
- **Headline against the critic's record:** equal in every number; the four changes the critic asked for are made.
- **`exchange-queue.md`:** equal in (11,8) low 7.43 / 1.68 / 2 042, September 518 | 233 | 131 (`rows.tsv`); (4,8) 6 759 | 11 045 (`x8.tsv`); over 213 prints 12.18 / 1.74 / 1 466 (`third8-3.tsv`); F = 4 flying -1 220 (`entries-full.tsv`); rule 8 % 594 | 433 (`rule-read.tsv`); first grid cell 1 334 (`grid-feb-jul.tsv`); quiet alone 172 (`crowd-rows.tsv`); rank 0.86 / 76 % (`crowd-thirds.tsv`).
- **The year of version 4 by delay,** dealt again from the stored lots, 1 February - 29 December: 3 ms 6.06 / 2.05 / 8 344.9; 4 ms 7.17 / 1.99 / 7 150.9; 6 ms 8.34 / 1.89 / 5 227.8; 8 ms 10.88 / 1.77 / 3 628.2. The brief's four numbers hold. **The page has only the 4 and 8 ms ones;** 3 and 6 ms stand in `kb/task/TK-1125/print-by-print.md`.

## 3. Look-ahead and days

- **Days:** g, the rule, the cells of H-649 and the crowd's cuts (83 | 294) come from February - July. The 8 % rule was committed (21:08) before it was read (21:14). August - September and after 18 December are pictures. The cuts 52 | 213 of the older crowd table come from the whole year; they describe, nothing is chosen on them.
- «Read once» is true of each form. The same 79 days have now been read in round 1, in 36 cells of round 2 and for forms A and B, and round 1 had shown g = 1.9 higher there before round 2 chose it on February - July (the page says so). October - December is therefore a weak confirmation.
- **The send-ahead reader (`xrobot.rs`):** the reference is the last print 1 s or older at the send; the block after a bounce starts only after it; falls that never become a blow are in. No look-ahead found.
- **What the crowd count sees at the send:** the coin's prints in (send - 10, send] by the exchange's stamps, so the whole ms of the print that made us send, also prints after that print. The stream's 2 - 3 ms are not taken off (the page says so).
  - Without the send's own ms (12 % of the prints) 328 of 3 323 sends change their third in February - July and 122 of 1 268 in October - December; over 294 prints 1 107 -> 970 and 615 -> 586.
  - Form A then: 10.1 / 1.80 / 4 148 and 9.9 / 1.87 / 1 154; about 0.88 | 1.16 of the larger order. Still a tie.
  - In form A the crowd sets only the modelled wait, the bot decides nothing by it. In form B and in the mixed rows it decides, so there the lag matters. The last 2 - 3 ms: not counted.
  - The critic's join takes the nearest moment within 2 s, also a later one. With earlier moments only, every row is the same (97 % of the lots have their own ms).

## 4. CI

GC 53205758867 and Quality 53205758922: success on `14a208eccd43d56d39a35b9a20b44bb899bece1d`.

## Small text errors (not the reason of the RETURN)

1. `stop-limit.md`, headline: 1.12 is not «of the same fall»: form A's fall is 9.9 %, the ordinary order's at x4 is 7.5 %. The table has the `*`, the headline does not.
2. `stop-limit.md`, «the coin's prints in the 10 ms before the send»: the send's own ms is inside (`xsplit.rs`, `tape.at(send + 1) - tape.at(send - 9)`).
3. `stop-limit.md`, orders, under «alive 11»: 341 orders a day in February at g = 1 is the alive 7 row; alive 11 has 336.
4. `exchange-queue.md`, section 4 cites `queue-exact.md`: on neither this head nor master, only on `t3/tk1129-queue-exact`. `mechanics.md` and `queues.md` are on master, so whole after the merge.

## Not checked

Form B and the form A rows named above; the tape passes themselves (read, not run again); the live waits behind 4 | 11 ms, which are another page's measurement.

# Second reading: `abb9da394` (the delta after the RETURN)

**LAND `t3/tk1129-stop-limit` @ `abb9da394d52cda1f9d07714aa647a79b0958943`.** The join of form A and the ratio of equal fall are Rust now (`xstop join | ratio`, `looks/src/xjoin.rs`) and give my numbers to the decimal.

- **Scope vs owner words:** «брат у нас конвенция скорости. все долэно быть на раст за исключением мелких скриптов который не влияют ни на что»: the delta ports the two readings the headline rests on, adds the year by delay and repairs texts, nothing beyond.
- **Speed first:** the delta and the CI result only; no run on the server.

## 1. The delta

- **`xstop join`, read whole:** the ordinary order at 4 ms up to 294 prints at its send and at 11 ms above, plus the lots that arrived D ms after their send. It is the rule I joined by. It refuses D = 4 and 11, where a level could not be told from a fallback. Two tests cover the forms and the curve.
- **The numbers against my own join of the first reading:** ordinary order 3 168.0 | 652.7, x1.5 4 381.4 | 816.5, x4 4 960.9 | 1 026.5, form A 4 078.2 | 1 146.0 $, falls 9.82 | 9.93: all equal. Form B 3 666 | 1 055, alive 7 4 237 | 1 379, x1.5 plus levels 5 148, every wait 11 ms 2 981 | 1 096: equal to the critic's, which I had not joined.
- **`xstop ratio`:** I computed every row again from the curve file, 38 of `form-a-ratio.tsv` and 255 of `equal-fall-r2.tsv`: no difference. 0.94 | 1.12 hold, and so do the means the form was chosen by (1.09 | 0.87; g 1: 0.99 | 0.85). Against the awk two of the rows moved, both by ties of the ordinary order's fall (655 for 671, 1 689 for 1 706 $); the page has the one it shows.
- «Without any one month 0.89 - 0.99» holds: 0.894, 0.919, 0.929, 0.955, 0.992, 0.911.
- **The year at 3 and 6 ms** is in `exchange-queue.md`, equal to my count (6.06 / 2.05 / 8 345; 8.34 / 1.89 / 5 228).
- `bot/` and `src/`: no change. The merge with master is clean.
- **What still rests on a script:**
  - The awk of the ratio is gone. `stop-limit-md.awk` and the awk in `stop-limit-join.sh` only move columns.
  - `stop-limit-read.sh` still makes shares from Rust counts (the 81 - 88 % that turn within 4 ms). They explain, no row and no choice rests on them, and `age.tsv` gives the same (81.1 | 87.9).
  - The critic's `.py.txt` stays as the critic's own check; the page no longer takes numbers from it.

## 2. CI

GC 53210410731 and Quality 53210410728: success on `abb9da394d52cda1f9d07714aa647a79b0958943`.

## Small errors left (not a RETURN)

1. **`stop-limit.md`, headline, and the fault is mine:** «the most the larger one reaches is a 7.5 % fall» is wrong. 7.5 % is the fall of x4, as my first record said; x2 falls 8.9 % (`form-a-curve.tsv`, 880 $). Right: «the most the larger one falls is 8.9 %, under form A's 9.9; the most it makes is 1 026 $, at 7.5 %». The `*` and 1.12 stand.
2. `form-a-ratio.tsv`, rows `A-no02` … `ord15-no07`: a half-year without a month stands beside the curve of the whole half-year, so those ratios (0.68 - 0.95) mean nothing. The page does not use them.
3. `stop-limit-join.sh` reads `ord-curve.head`, which no glue in the branch writes; `stop-limit-md.awk` still names `cmp.tsv`.

Three of the four text errors of the first reading are repaired; the headline's has become number 1 above.
