# TK-1125 verifier: calling the scenario off, load and unload (H-517, H-521; PS-1529 with PS-1537), 24.12.2026

Object: `t3/tk1125-call-off` @ f2c10cda644ab205478eab2d47dfbf800ccad461 (28 files, +3 477).
**Verdict: LAND.** Every number I recounted is right; four texts (section 5). Loaded lots +0.40 R against +0.67; no mark is a candidate for calling off.
Scope vs owner words: «если кто то сильно разгружается или сильно загружается, как на power, то лучше не лезть?» - `load`, `unload` and the POWERUSDT rows answer both halves. In scope.
Speed first: stored tables and own small readers, no engine run; 1 441 daily files, 5 218 exits, each part under a minute.
CI of the head SHA: GC success, Quality success (read, not rerun).

## 1. When a row of the open interest was public
- Own reading of the daily files with my own stamp rule (value / open interest against the mark price at the stamp and 5 minutes later): 1 343 files stamped at the snapshot, 69 five minutes early, 29 do not tell, 14 absent. `load` and `unload` of all 1 652 fine rows: **0 apart** from the table.
- The snapshot used is 10.0 - 15.0 minutes old at the send, median 12.2; no stamp is younger than 10.01 minutes.
- Measured on the exchange's public endpoint now: a row shows up 27 - 152 s after its stamp (3 rows, BTCUSDT and POWERUSDT). Ten minutes is on the safe side.
- The daily file is what the exchange serves: 864 of 864 stamps of three coin-days carry the same open interest at the same stamp.
- The answer does not hang on the ten minutes: at 0 / 5 / 10 / 20 minutes the loaded lots give +0.42 / +0.42 / +0.40 / +0.41, the rest +0.64 / +0.65 / +0.67 / +0.67.

## 2. The lots, the joins, R
- The 406.25 fine lots a grid are the site's 1x book key by key and the lots of `t3/tk1125-still-flying`; every one finds its row by coin, side, grid and send. 2 lots a grid of one coin have no `load`.
- R, not a sample but all 5 218 walked exits against the raw prints: the price is the last own-side print walked by the size. It stands better than that print in 9 rows (ERAUSDT and IRYSUSDT on the four grids, EDENUSDT once), 0.42 R at most; one of them is on the fine step, 0.01 R. Every fill has its print in its ms.
- Sums from my side: 201.8 R fine, 272.3 R every, as the gate table (201.8, 272.2). The site's own book has 200.6 R on the same lots (its exit takes the stored book as well).

## 3. The tests
| fine step | note | mine |
|---|---|---|
| `load` short / long / both | -0.60 / +0.08 / -0.34 | -0.60 / +0.08 / -0.34 |
| `load` less placebo | -0.15 [-0.59, +0.20], p 0.40 | -0.15 [-0.58, +0.19], p 0.38 |
| `unload` less placebo | +0.11 [-0.26, +0.49], p 0.60 | +0.11 [-0.30, +0.50], p 0.62 |
| `behind`, depth beside, less placebo | +0.29 [-0.15, +0.72], p 0.20 | +0.25 [-0.17, +0.64], p 0.24 |
| `load` at 1.3: over / under | 273.5 lots +0.40 / 130.75 +0.67 | the same |
| every contract: `behind` | +0.48 [+0.19, +0.83] | +0.43 [+0.12, +0.76] |

- Holm over the three as registered: 0.79 / 0.60 / 0.79, right. The rule «opposite signs, the sum gets no word» is kept.
- **Blind counts = what the critic saw.** From edec8d0a1 to the head only the rows of `memory` move (it is made of R, and the walk is the mended one) and the rows of `unload` are added; load borders, `behind`, POWERUSDT, the halves of the others are byte for byte the same.

## 4. What the bar could see, and the case
- The SE of `load` less placebo is 0.20, so the test sees 0.56 R between the thirds. The point of -0.15 is neither a yes nor a proof that load is harmless.
- **The loaded shorts are where nothing is earned.** At a load of 2 and more: shorts 109 lots +0.03 [-0.29, +0.38] on 19 coins; under a load of 2: 142 lots +0.63 [+0.40, +0.86]; longs at 2 and more +0.82. It is not POWERUSDT alone: without it 66 lots on 18 coins +0.08 [-0.37, +0.62]. After the fact, one cut of many, and the placebo of the shorts takes -0.26 of their -0.60.
- POWERUSDT itself: 43 shorts -0.05 R a lot, 9 longs +0.89.
- Strong unloading does not hurt: open interest at half of its 14-day high or lower, 55 lots on 7 coins, +0.51 [+0.05, +0.90].

## 5. Texts
1. «What the numbers say», after the last sentence: «The test sees 0.56 R between the thirds (2.8 SE); a smaller harm of the load is open, not excluded.»
2. The same section, new: «At a load of 2.0 and more the shorts earn nothing, +0.03 R on 109 lots against +0.63 on 142; it is no loss, so by the rule it is a question of size and not of a refusal, for days not opened. The cut is seen after the fact.»
3. Object, «exit prices of the mended walk» -> «R at the last print of our own side, walked by the size (the mended walk)».
4. A line in `kb/task/TK-1125.md`: the branch does not touch the card. «**24.12.** Load and unload before the send (H-517, PS-1529): loaded lots +0.40 R against +0.67, no candidate for calling off; loaded shorts (2.0 and more) +0.03 on 109 lots, a question of size for new days (`call-off.md`).»

## 6. Development
Not a coin left out, but the shorts of a loaded coin at a smaller size: one question for days not opened, the border of 2.0 fixed now. `behind` on every contract (+0.4 R beside the depth, the same sign on both sides) is the other one; it is outside Holm.

## 7. Merge
No conflict with `t3/tk1125-still-flying`. Since the site landed (78364fbc3) one with master: `src/wickentry/book/tests.rs`, both sides append a test module at the end of the file; keep both. Own files only, English, no page or site file.

Not checked: `behind` was not recomputed from the books, only its slope; the labels only as printed; the publication delay is of today, not of October - December.
Drop basis: LYNUSDT, the owner's word; lots without a mark are counted beside with their R.
False positive: n/a - no yes is claimed. False negative: section 4.
