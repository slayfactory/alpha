# TK-1125 verifier: `t3/tk1125-meta` @ a542a6ddc (H-492; PS-1498 as amended by PS-1499, PS-1501, PS-1502)

RETURN for one counting error in the code (the overshoot row of rises, 291 of 1 144 events set to 0) and three clauses of the note. The model, its $ and the word on the price step stand: every main number recounted equal.

Scope vs owner words: «а че ты концепции лопеса де прадо и прочих ивент дривенов не разбираешь?» - the second model over the blows is built, read by the rule written before the money, and stays out of the engine. «проверь еще с ебаным шагом цены монеты» - done: the shuffle inside the step, the plain rule beside the model; its last month is not told (point 2).
Speed first: my refit in seconds from the stored features and walk; 80 000 shuffles with a refit each on 2 cores in under two minutes; 2 447 events read again from raw prints in 30 s on 3 cores. No engine run, no lock, no build.

## 1. To repair
1. **The overshoot of our own events on rises is counted from the wrong print.** `ahead.rs`, `run`: `from = partition_point(x < t_send)` is the first print of the millisecond of the send, not the bounce print. On rises the prints of that millisecond before the bounce still stand at the top, which is 2 % above the line, so the count ends at once with 0: 291 of 1 144 rises, all exactly 0 in the branch, 0.63 on average from the bounce print. On falls it cannot happen (2 % back from the line lies beyond the extreme): 0 of 1 303 differ. The two bars start at their turn and are right. My count from raw prints gives the branch's eight event rows to the third digit when I start where it starts, and this from the bounce print:

   | rises, our events | n | mean | median | above 1 | above 2 | the note |
   |---|---|---|---|---|---|---|
   | all | 1 144 | **0.71** | 0.44 | 25 % | 6 % | 0.55 / 0.24 / 19 % / 5 % |
   | 4-5 % | 638 | 0.51 | 0.38 | 15 % | 1 % | 0.37 |
   | 5-7 % | 322 | 0.73 | 0.52 | 33 % | 6 % | 0.60 |
   | 7 % and more | 184 | 1.38 | 0.82 | 46 % | 27 % | 1.10 |

   So rises stand at their bar (0.71 against 0.75) as falls do (0.80 against 0.82). Repair: start at the bounce print (`marks`, `ks`; for the 48 orders without one as now), a test with a print at the extreme in the same millisecond, the table again, the row, «ours are 0.55 and 0.80», «4-5 % rises 0.37 …». The sentence «No word on the market from this row» stays true. The critic's § 5 quotes the same 0.55.
2. **The plain rule has no months, and its last month is below 0.** The word goes to this rule, so the reader needs them (they stand in the critic's table, not in the note; the same numbers):

   | step under 0.01 % | Oct | Nov | Dec (to the 18th) |
   |---|---|---|---|
   | rises | 236, +294 $ | 176, +290 $ | 128, -75 $ |
   | falls | 255, +312 $ | 145, +177 $ | 97, -12 $ |
   | both | 491, +606 $ | 321, +467 $ | **225, -87 $** |
   | both, the other steps | 462, -15 $ | 309, -89 $ | 639, -372 $ |

   Fine less the other steps, $ a trade: +1.27 ± 1.74, +1.74 ± 1.68, +0.19 ± 1.80 (2.8 SE). December does not refute the step, it does not carry it either.
3. **«with the step held still it does no better than chance (p 0.14)»** in the first lines says more than the count. It made +496 $ against +358 $ by chance; taken less not taken under 0.01 % is +0.80 $ a trade [-0.42..+2.07]; the planted check sees only 0.75 R (3.75 $) on rises. Write: «with the step held still an edge of its own is not shown (+496 $ against +358 $ by chance, p 0.14)».
4. «What ran» names `features | ahead | model`; add `step`.

## 2. What is clear
- **Refit, own code, from `features.tsv` and the walk of cell 421:** $ of all 2 447 events equal (largest gap 0.00005), mean cost 1.2604 / 0.8551 / 0.6066, 87 unknown exits; the taken set equal on 2 447 of 2 447.

  | row | the note | mine |
  |---|---|---|
  | rises taken | 388, +496 $ | 388, +496.06 $ |
  | p, shuffle inside month x size | 0.018 (0.009 the registered seed) | 0.021 ± 0.0005 (80 000 shuffles) |
  | p, also inside the step | 0.139 (0.135) | 0.139 (20 000), mean of the shuffles 358 |
  | honest order | 138, +106 $, p 0.53 | 138, +106.04 $, p 0.53 |
  | falls taken | 548, +46 $, p 0.54 | 548, +46.48 $, p 0.53 |
  | rises / falls, fine step | 540 +510 $ / 497 +476 $ | +509.57 / +476.33 $, drawdown 130 / 113 |
  | both, fine step / the model | +986 $, 139 / +543 $, 299 | +985.90, 139.2 / +542.54, 299.3 |
  | taken x step, rises | 320 +407, 220 +103, 68 +89 | equal; the other 536 make -330 $ |

  The bands by 3-day blocks are equal within the draws. 0.021 is still under Holm's 0.025 and near it: the word «by the letter» fits.
- **All rows of the reading table, spike, larger-blow label, site rule** recounted: equal (wins, average win and loss, worst, drawdown, Sharpe, months, without the best coin and ten).
- **The step by the exchange** (stored daily list): 765 events, +806.8 $; finer in the prints on 443 events, about ten times on 407, 15 coins by my ratio over 1.5 (the critic 17). 42.5 % of the orders sent are filled.
- **Features from raw prints, own code, 90 events drawn at random:** f1, f3, f4, f6, f7 equal on 90 of 90; the label of the larger blow on 89 (the one apart: I counted 60 s from the send, the branch from the blow).
- **Code.** Features end at the bounce print of the send, or before the millisecond for the 48 orders sent at no bounce print; BTC and the company strictly before the send. Folds by month, ranks and medians from the training months only, the cut from the training predictions. Shuffles inside month x size, and inside the step in `step.rs`. What looks past the send lives in `ahead.rs` and enters no feature. 13 tests; none covers point 1. Only `alpha-wickentry book meta …`, nothing in a live path, no Python.
- **The critic's eight edits:** all in; their numbers are true, except that edits 7 and 8 rest on the row of point 1.
- **CI:** GC and Quality are a success on the full SHA (read by me).

## 3. Merge
- No file conflicts with master 1cf78b57c, with `t3/tk1125-next-extreme` @ 0a14e7bbe and its later head 816133d43, or with `t3/tk1125-new-highs` @ 5a58564a6 (`git merge-tree`, not built together). `t3/tk1125-who-blow` @ f6403c379 conflicts in `kb/task/TK-1125.md` only.
- **Added after the report:** «no file conflicts» is not «builds». new-highs has landed since (master ae73fe299), and its `newhighs/entries.rs:249, 269` calls `flight_fill` and builds `BlowOrder` in the form before `wx`: master merged into this branch does not compile. The repair belongs to next-extreme (`tk1125-verifier-2026-12-23-next-extreme-recheck.md`).
- **Order: next-extreme first.** This branch carries its key `wx` in five files (`blow.rs`, `blow_tests.rs`, `engine.rs`, `retune/driver.rs`, `run.rs`) as of bce8f472b: the second order still keeps `drops`, `t_bounce` and `t_order` of the let-go one, repaired in 816133d43. Landed alone, the unrepaired half reaches master before its own verdict. Taking 816133d43 into this branch solves it too.

Not checked: the planted check, the random turns and the smaller-blow bar of the overshoot table, f2, f5, f8 - f11 from raw prints (the critic's reader compared them on all events), the critic's 94 / 81 / 78 %.

RETURN t3/tk1125-meta a542a6ddc1b818e9821a432456e3b6e2cabff4c4
