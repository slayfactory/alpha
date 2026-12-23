# TK-1125 verifier: the burst of volume (H-531; PS-1539), 24.12.2026

Object: `t3/tk1125-volume-burst` @ cf22ee8703f57d79a379afa6d4d8d407ebbb113e (22 files, +11 474).
**Verdict: LAND.** Every number I recounted is right; three texts and an order of landing (sections 5, 6).
Scope vs owner words: «также мне кажется можно что то поделать со всплеском объёма» - whether the stick is still fed (`alive`) and how large it is for the coin (`burst`): both answered as rows. In scope.
Speed first: stored tables and own small readers, no engine run; the raw prints of 4 601 lots in three parts, the rest under a minute each.
CI of the head SHA: GC success, Quality success (read, not rerun).

## 1. The marks, and what they could know
- Own marks from the raw prints for all 4 601 rows of `burst-lots.tsv`, four grids: stick length, its $, `alive`, the least `alive`, `burst`, `back`, `at once`: **0 apart** (1e-4). My cut stands at T (fill less 4 ms) for `alive` and `back` and at the send for the stick and `burst`: no later print is read.
- The stick is read from the reference print, not from `t_blow`. That is the right start (see the RETURN of H-529); it is said in the note.

## 2. The take-back (own books, one 500 $ deposit a grid)
| rule | fine $ / dd / at live dd | diff to live | beats live at an equal drawdown, share of the draws | every contract $ / dd / at live dd |
|---|---|---|---|---|
| live | 1 009 / 52 / 1 009 | - | - | 1 334 / 151 / 1 334 |
| `alive` < 0.5 | 803 / 56 / 749 | -206 [-416, -6] | 0.37 | 920 / 62 / 2 238 |
| < 0.2 | 805 / 61 / 691 | -204 [-437, +3] | 0.32 | 972 / 83 / 1 776 |
| < 0.1 | 869 / 55 / 833 | -140 [-325, +35] | 0.47 | 1 112 / 93 / 1 799 |
| < 0.05 | 847 / 61 / 722 | -162 [-351, +6] | 0.38 | 1 160 / 94 / 1 871 |
| = 0 | 888 / 63 / 741 | -122 [-292, +44] | 0.36 | 1 173 / 102 / 1 734 |
| clock 20 ms | 829 / 30 / 1 459 | -180 [-390, +16] | 0.89 | 959 / 60 / 2 422 |

All as in the note. The lots a border drops pay +0.18 .. +0.24 R each: less than the others, not a loss.

- **Every contract, where the drawdown falls more than the $: one episode.** Live's 151 $ is 5 - 11 December (110 lots a grid). Without the three blocks that hold it live is 1 284 $ at 73 $, and at live's drawdown the borders stand at x0.81 / 0.85 / 1.03 / 0.95 / 0.82 of live, the clock at x0.87. Nothing is left of the gain.
- **The fine step's «no» at the drawdown is one night as well.** Without 22 - 24 October live is 890 $ at 41 $ and the borders stand at x1.15 .. x1.36, the clock at x1.21. So the comparison at the drawdown says nothing firm either way; what stands on both steps is the $: less in every row.
- Against throwing out as many trades at random (400 draws, fine step): the borders keep more $ (random does as well in 0 - 1.5 %), but their drawdown is no better (random as low in 72 - 81 %). The clock beats random in both ($ 0 %, drawdown 0.5 %).
- **«Do not send» against «take back»** (the note's open point): already under the border at the send 89 of 183 lots at 0.5, 52 of 167 at 0.2, 38 of 154 at 0.1, 34 of 148 at 0.05, 5 of 108 at 0. The lots under 0.1 already at the send that did not fill at once, dropped alone: 37.5 lots at +0.09 R, 991 $ at 46 $, -18 [-68, +33]. One more try, after the fact, no word.

## 3. «At once» (fill up to 4 ms after the arrival)
| | lots | R a lot | share of the lots / of the profit |
|---|---|---|---|
| fine, at once | 183 | +0.82 [+0.59, +1.07] | 45 % / **74 %** (149.7 of 201.8 R) |
| fine, waiting | 223 | +0.23 [+0.04, +0.38] | 55 % / 26 % |
| every, at once | 363.5 | +0.44 [+0.28, +0.62] | 32 % / 60 % |
| every, waiting | 778.5 | +0.14 [+0.03, +0.24] | 68 % / 40 % |

- Longs at once +1.08, waiting +0.48 [+0.09, +0.83]; shorts +0.70, waiting +0.05 [-0.15, +0.23]. By halves of the days: at once +0.96 / +0.61, waiting +0.27 / +0.17.
- The time to the fill is known only after it. It is no filter at the send; used, it is the clock.

## 4. Is «`alive` adds nothing beside the clock» what the page's test says
- Mine: `alive` with the clock held -0.11 R [-0.78, +0.59], halves -0.08 [-0.90, +0.85] and -0.43 [-2.12, +0.73]; the clock with `alive` held -0.53 [-0.98, +0.13]. As the note.
- The page asks for a band off zero on both halves before an engine run. **Not met: no engine run**, and that is what the note writes.
- More than that the test does not say. The error of the slope is 0.35 R, so it sees about 1.0 R between the lowest and the highest `alive`; the waiting lots pay 0.23 R on average. A line of half an R would have passed unseen.
- `burst`: thirds 0.23 / 0.75 / 0.51, slope with the clock held +0.22 [-0.26, +0.76]. Not one direction, no word, right.

## 5. Texts (none moves a number)
1. `volume-burst.md`, every contract, last sentence. Replace «Here the drawdown falls more than the $, unlike the fine step.» by: «Here the drawdown falls more than the $, unlike the fine step; both come from one episode each. Without live's fall of 5 - 11 December the borders stand at 0.81 - 1.03 of live's $ at an equal drawdown (every contract); without the night of 23 October at 1.15 - 1.36 (fine step). The $ alone is less in every row.»
2. Result, item 2, add: «The slope's error is 0.35 R: the test sees about 1.0 R between the lowest and the highest `alive`, not less.»
3. «What was not checked», the line on the lots already under a border at the send. Replace by: «Already under the border at the send: 89 of 183, 52 of 167, 38 of 154, 34 of 148, 5 of 108 dropped lots (0.5 .. 0).»

## 6. Landing
- **After the mended still-flying, not before.** The branch carries e4ce0c1e3, so its `stillflying.rs` is the reader I returned at c8645e460. No number of H-531 comes from it (my marks do not use it), but the trunk would hold the faulty form.
- Conflict with master, and with the mended still-flying: `src/wickentry/book/tests.rs` only, both sides append a test module; keep both. The merged head needs its own green CI.
- No line in `kb/task/TK-1125.md` comes with the branch: the coordinator adds it. The page's path in the note exists once `t3/tk1125-records-5` is landed.
