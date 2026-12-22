# TK-1125 critic: the reading of the bare spec, PS-1471 (22.12.2026)

Object: `kb/task/TK-1125/macd-exit/spec-v6-reading.md` @ 4d48212c3, protocol `spec-v6-prereg.md`, tables `/data/tk1125/spec6/read/`, lots `walk.tsv`.

**Verdict: FIX, 10 edits.** X3 is real in the tables and rests on trades, not on size or on instant fills. Three sentences go too far: «a removed rule was worth its place» (the registered rule says these days cannot answer), «the base of B is a quarter» (two lines after «not replaced yet»), and «what remains open for the ladder is a stop that scales» (the stored fills already say no).

The eight edits to the risk reading: right, but for one leftover: strike «a stop we could not have placed yet» under «Not checked»; a stop here sells 100 ms after its trigger.

Scope vs owner words: the reading answers his check for synthetics rule by rule; it does not tell him that a quarter of the blow is a stop of 1 – 2.8 %, above his own list.
Speed first: stored lots only, scripts of seconds, 2 threads, no engine lock.
Drop basis: 18 conditions, 1 checked as detectors, 1 only label (checked: volume cap; label: ten best trades; 16 reject unchecked, the range gate, the minute and the 17-cell band among them).
False positive: X3 has 42 % of its $ in October and 27 % in December, 71 % in the ten best trades, 59 % in the three best coins; shorts 46 %, 15 %, 72 %, 61 %.
False negative: X4 (0.35 of the blow) wins 52 % with ratio 1.24 and gives up 141 $; the first ladder limit without a stop makes 2.8 times X3 with ratio 0.85 and drawdown 221 against 83.

$ = real book, 1 Oct – 18 Dec 2026, four grids / 4, seen days. My splits by lot are without the one-deposit rule (10 – 20 $ apart).
## 1. Labels
- **The wrong account in the B rows.** X13 and X14 are taken from the `ladder` set (every lot), the protocol says one deposit. Right numbers: X13 − B long +256 [−219..1 071], 2.8 SE 1 019; short −235 [−534..−18], 371. X14 +541 [−10..1 407], L +363 S +178; X14 − X13 +305 [48..580], long +109 [−59..281], **short +196 [23..390], above 0**.
- **MAIN 1 shorts:** 2.8 SE 371 is above half of the base (109 $), so the registered answer comes first: «эти дни не могут ответить». The band below 0 is a hint beside it. The minute (X5 −146 [−399..20]) is across 0 by itself.
- **«The second blow within a minute is a worse short» is not what happened.** The 79 added shorts lost 27 $ (+36 −73 +10); the other 116 $ are 8.5 old trades a grid that vanish, because an earlier blow now takes their place in the count; two trades of one coin (IRYSUSDT) are 65 of it. Keep the minute as it is, do not call it proven.
- MAIN 1 longs, MAIN 2: right.

## 2. X3
- **Size is not the reason.** The stop is never tighter than 1 % (a quarter of 4 %): quartiles 1.15 / 1.38 / 1.86 %, one in ten above 2.8 %. So X3 trades **smaller** than B: 324 $ against 471. At 500 $ an order the shorts make +513 against +276.
- **Fills are not the reason.** A limit is filled only by a print through its price, so the level was eaten. Fills within 50 ms of the order: 17 of 397, −47 $; later than 250 ms: 327, +351 $.
- **Days:** shorts 17 blocks up, 6 down, the three best 47 % of the sum. Longs 12 up, 13 down: the longs carry nothing (+4 $ in November).
- **Coins:** 20 of 31 up for shorts, AGTUSDT 35 %.
- **What it is:** 140 trades that never went 1 % against us make +1 218 $, all the others lose 813.
- **«Widened band above 0» is a matter of counting.** It is widened over 17 cells. The same B shorts have a half-width of 382 $ in PS-1470 (297 cells) and 322 here; with that factor X3 shorts are 313 − 332, across 0. And 0.25 came from my own scan of five fractions on these days: the run repeats the find, it does not confirm it.
- **Ratio:** 1.53 for shorts in % of the position, 1.48 in $: on his line, not above it.
- **Does the scaling do anything?** Lot by lot against a fixed 1.5 %: L +124 [−9..289], S +71 [−17..170]; against 2 %: +81, +69. Same direction four times, not visible once.
- **He may hear:** «Стоп в четверть удара: 386 сделок за 79 дней, +401 $ на депозите 500 $, выигрывает 48 %, средний плюс в полтора раза больше минуса. Почти всё дают шорты (+313). Стоп при этом от 1 до 3 %, шире твоего списка, средняя потеря 5 $, худшая 23 $. Дни те же, на которых искали; лучше ли это стопа 1 %, по ним не видно.»

## 3. The ladder
- «No variant passes 1 to 1» holds **in $**: 0.70, 0.62, 0.69, 0.53. In % of the position A has 1.02 and the 1 % stop 1.18: it adds to the losing positions. Name the measure; the row on the range gate mixes ladder $ with the ratio of `1×500`.
- «The 3 % stop closes more than would have fallen» is right, also by position: 46.5 positions at −3 % and worse (−4 235 $) become 74 (−4 731).
- **Not offered: right. Not told: wrong.** `В-368` says a rule without a stop shows its worst trades and its ratio. So: +1 109 $ [536..1 655], 60 % wins, ratio 0.85; 65 trades lost 3 % and more (−1 644), 24 lost 5 % and more, the worst 77 $ of 500. «What he calls a hack» he said about a high stop, not about this table: strike.
- **A stop that scales with its impulse does not save it.** Stored first lots, stop as a share of the distance to the centre, 500 $: 0.15 −747, 0.25 −838, 0.35 −628, 0.5 −388, 0.75 −131, 1.0 +194 [−307..673]; without one +850 on the same lots. Shorts below 0 at every share. No run needed.

## 4. The range gate
Neither rule decides. The difference is +2 030 $ with 2.8 SE 6 384: not visible, so nothing is «out» by it. And the risk of one position is the same: 2.72 % of positions end at −3 % and worse without the gate, 2.77 % with it. It is 3.4 times the trades at half the money each (0.47 $ a lot against 1.03). On one deposit +1 883 against +1 109 with drawdown 553 against 221. Leave it as a setting of the reference ladder and spend no more runs on it while A has no stop.

## 5. Edits
1. X13 / X14 on one deposit (§ 1). 2. MAIN 1 shorts: «эти дни не могут ответить», the band as a hint. 3. «What follows» 1: the base stays the 1 % stop, X3 stands beside it until PS-1472. 4. X3: print the stop's width and the smaller size. 5. Band: both widths, 17 cells and 297. 6. Ladder: name the measure of the ratio. 7. Show the worst trades of `1×500`, strike the «hack». 8. Strike path 3, put the numbers of § 3 there. 9. «426 of its 361 $» → one coin (IRYSUSDT) gives 328 of the 361 $ the added longs make. 10. Strike «the second blow within a minute is a worse short» (§ 1).

## Development
1. **PS-1472 first** (pause, neighbours of X3); no new cells of B before it.
2. **What tells a dip from an avalanche at the −1 % touch.** The same split carries both entries: under 1 % against, B makes +1 218 (X3), the ladder's first limit +3 661; the rest lose 813 and 2 811. The ladder gives 731 such touches a grid, three times B: count it there first, in Rust, before any engine cell.
3. **Shorts of X3 frozen as they are**, counted on days after 18 December. These days cannot decide it any more. Needs his word (`В-358`).
4. The entry with the blow with a stop scaled the same way: `rs` is refused there today (`bs=f` with `rx`), a small change of code.

Scripts: srv `/data/tk1125/critic-spec6/` (`z1.py z2.py z3.py z4.py`).
