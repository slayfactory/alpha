# TK-1129, verifier: the own stop's money over the year, H-648 (`t3/tk1129-queue-exact` over master `a4f2f6218`)

**LAND `t3/tk1129-queue-exact` @ `e53ed4b5f65ea790205861e1c7c5925d76a90c14`.** The numbers repeat, the lots are the same on both sides, no rule is broken. **In the model the stop on the exchange gives a smaller fall and more $, but the $ are not separable from zero, and all of them come from one kind of lot: a level touched in the first 3 ms after the entry reached the book.** No live stop has met that case yet. So 5 537 $ is what the stop makes if it stands in time, not a figure to expect.

- **Scope vs owner words:** «Больше всего беспокоит очередь на вход и выход конечно» · «меня интересует всегда просадка и риск ревард»: the page prices the exit that does not wait in the queue and gives fall and risk-reward in every cell. Nothing is closed by it.
- **Speed first:** reading, and recounts from the stored lots only (`xdoor`'s tables, dealt by `alpha-rows`), 4 - 10 rows at once, each batch under 35 s. No engine pass, no tape read.

Cells: fall % / risk-reward / $, 1 February - 31 December, one 500 $ deposit, launch brake. «Raw» = the lots as sent, mean of four grids, no deposit and no brake. Every recount is my script's check over stored lots, not a row to quote as a result.

## 1. The claim attacked

**Control:** own sale 8.93 / 1.82 / 5 064.9, limit +1 ms 7.29 / 1.97 / 5 537.3, +9 ms 7.83 / 1.87 / 5 238.0. Equal to the page.

**The same lots: yes.** 9 154 lots a side with the same coin, grid, send, fill, price and size. 2 129 against 2 136 is the deposit's doing.

**What a limit at the level gets: not a touch.** It fills only by prints a whole step past the level, by takers of the other side, up to our coins (`xdoor.rs`, `limit`). Whoever stood before us at that price is then filled too, so our place in the queue does not matter. That part is careful.

**The other part is not careful.** If the first seller's print after the stop's arrival is two steps or more above the level, the lot is sold at that print. How the 4 226 touched lots leave:

| how the limit stop +1 ms leaves | lots | raw $ against our own sale |
|---|---|---|
| at once, better than the level (half of them by 0.9 % or more) | 2 101 (50 %) | +668 |
| whole at the level within 100 ms | 401 (9 %) | -107 |
| part or nothing at the level, the rest at market | 1 724 (41 %) | -392 |

- So the gain needs bids to be back 1 ms after the sweep. Our own sale leans on the same model 4 - 11 ms later.
- Both held to their level at best: 9.99 / 1.84 / 3 294 against 13.05 / 1.75 / 2 864. The sign holds.
- Only the exchange's stop held to its level, ours as stored: 3 294 against 5 065 $. The price got against the level is therefore the first thing to measure live.

**How much is a few lots:**

| without | own sale | limit +1 | difference, $ |
|---|---|---|---|
| nothing taken out | 8.93 / 1.82 / 5 065 | 7.29 / 1.97 / 5 537 | +472 |
| the one best send (IDOLUSDT, 29 October) | 8.77 / 1.85 / 5 184 | 7.29 / 1.97 / 5 538 | +353 |
| the ten best for the stop | 7.76 / 1.89 / 5 392 | 7.25 / 1.97 / 5 546 | +154 |
| the ten best and the ten worst | 7.76 / 1.87 / 5 284 | 7.25 / 1.98 / 5 607 | +324 |
| the five best days | 8.19 / 1.85 / 5 165 | 7.29 / 1.97 / 5 424 | +259 |

- The page's «the ten give +28 $, without them +142» takes the ten largest of both signs. The ten best alone give +180 $ raw, more than the whole +170.
- **Noise, raw, days redrawn:** year +170 [-67; +408]; February - July +91 [-61; +247]; August - September -51 [-187; +72]; 1 October - 18 December +128 [+16; +254]. At +9 ms the year is +84 [-65; +233].
- **The brake makes most of the 472 $.** Raw the stop is +2.8 % (6 318 against 6 148 $), dealt +9.3 %. With the brake off: 15.05 / 1.77 / 5 666 against 9.10 / 1.93 / 5 882, so +216 $ and a far smaller fall. The stop cuts the large losses and the brake then halves fewer orders.
- **The fall is the firmer half.** Sends that lose over 10 $: 34 with our sale, 10 with the stop; over 15 $: 12 and 2. At +9 ms this is gone (29 and 10).
- Nine of eleven months is by the dealt rows; raw it is eight (June -45, August -10, September -41).

**Where the money is.** Raw, code's rules against our own sale:

| lots | raw $ |
|---|---|
| level touched under 3 ms after the entry's arrival (692 lots) | +151 [+12; +293] |
| all the rest | -6 [-199; +182] |

- Of the 692, 524 are sends in a crowd. If there the stop stands 3 ms after the entry, and our sale goes for those lots, the year is 8.44 / 1.91 / 5 217. In calm a stop 3 or 7 ms late costs nothing (5 535, 5 561 $).
- The row «with the code's rules» lets the stop arrive in the entry's own ms. The probe (`mechanics.md`) saw the stop stamped 3 - 9 ms after the send, by another road than the entry, and «no stop that stood before a fill was then touched». In a crowd it may also stand before a held-up entry and be fired away: on 688 of 6 088 lots at 11 ms the level was printed in the 7 ms before the arrival. The page's row does not take those.
- The stop acting +9 ms on crowded sends and +1 ms on calm ones: 7.66 / 1.98 / 5 428.

**The own sale's wait:** at the sale's own ms, yes (`wait(send)` at the touching print, again for the rest). One thing leans against our sale: the word of the fill waits by the same door (4 or 11 ms), though news is not an order and does not stand in that queue. It matters on just the 692 lots. Not counted, it needs the tape.

## 2. The modelled doors (August, September, 19 - 31 December)

The same stand-in on the months with the exact pass, $ exact / modelled:

| month | own sale | limit +1 | limit less own |
|---|---|---|---|
| February | 224 / 238 | 264 / 265 | 40 / 27 |
| March | 276 / 349 | 298 / 330 | 22 / -18 |
| April | 892 / 913 | 946 / 1 005 | 54 / 92 |
| October | 431 / 412 | 510 / 509 | 79 / 98 |
| nine exact months | 4 011 / 3 940 | 4 466 / 4 409 | 455 / 469 |

- A month is off by 2 - 26 %, the sum by 1 - 2 %, the lots by -10 %. The row with the code's rules is off by -6 %.
- The stop's gain in a month is off by 27 $ on average, with the wrong sign in March and June.
- It does not carry the claim: without the three modelled spans the year is 4 011 -> 4 466 $ (+455), 8.93 -> 7.25 %. In August and September the gain is nothing (+2, -9 $).

## 3. Rules

- CI: GC 53216225446 and Quality 53216225478, success on the head. Merge with `a4f2f6218`: clean. `bot/` untouched. `src/wickentry` has one new engine key (`xf=1`, off unless asked) with its test. No new file over 100 KB.
- All computing is Rust (`xdoor.rs`, `xq.rs`, the engine); every script has its `# Glue:` line, no Python.
- Days: no second leg was chosen; the three differ by 5 $ on February - July. 1 October - 18 December is read once for these arms, but October's stop rows had been seen in round 2. August, September and late December stand in the year's sum, nothing is chosen on them.
- Look-ahead: none found. The door counts the prints of (t - 10, t], the whole ms t included; it sets a wait, it decides nothing.
- Cells: all 157 of round 3 equal `r3-rows.tsv`; the counts (144 of 9 154, 2 482 of 6 776, 15 910, 11 115 of 11 119) equal `r3-count.tsv`; rounds 1 and 2 checked on 16 cells of five files, equal.

## 4. What the first 20 touched stops must show

**At least 6 of 20 sold better than the level (the model has 10), the match at most 2 ms after the touching print also with over 294 prints in 10 ms, and no stop missing or rejected where the level is touched within 3 ms of the fill: the model has about 3 such in 20, and they carry the whole gain, so about 60 touches are needed to judge them.**

## Small text errors

1. «The ten lots»: add the ten best alone (+180 $ of +170).
2. «Tonight's live triggers were +1 ms (314 prints) and +9 ms (storm)» has no source in the branch or on master.
3. Rounds 1 and 2 still say what round 3 has done since: the unit that «runs on», «April - September, November … not counted», «Next: the other seven months».
4. `exchange-queue.md` on master says `queue-exact.md` is «not on master»: stale once this lands.

## Not checked

The engine's 11 ms passes themselves; the tape reading of `xdoor` beyond its code and its control; the wait of the fill's news; how often a storm stands in the year.
