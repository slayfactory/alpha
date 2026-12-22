# TK-1125 critic: the reading of the blow entry outside the list, PS-1477 / PS-1478 (22.12.2026)

Object: `kb/task/TK-1125/blow-elsewhere-tables.md` @ 3b1aaed90, protocol `macd-exit/blow-elsewhere-prereg.md` with amendment 1. Recount from `/data/tk1125/blow-elsewhere/{run,read}/` with my own scripts (`/data/tk1125/critic-elread/`): my arming gives 1 588 of 1 588 old fills, step 0 +40 $ on 478 trades (page +45 on 477.5), MAIN 2 −36 [−280..174] (page −36.3).

**Verdict: FIX, 6 edits (§ 5).** The numbers are right. MAIN 1 is (iii) «не перенеслось» and MAIN 2 is «не видно», by the protocol's words. But «outside» is two different things that cancel out: list coins in other hours lose, coins never on the list pay like the inside. So the edge is not «the list» as it stands.

Scope vs owner words: «искать взлом рынка в другом месте» - found as a lead on coins without a known wick, not as a result; «проверь еще с ебаным шагом цены монеты» - the step does not explain the zero (§ 1).
Speed first: stored tables, eight scripts of up to two minutes, no book fetched, no engine run, the lock not touched.
Drop basis: 3 conditions, 2 checked as detectors, 1 only label (checked: wick in 24 h, rank; label: N, known only after 18 December).
False positive: N +256 $ is one of about 60 cuts I looked at, in the model; known at the moment it is +176 [−64..422].
False negative: (iii) throws the 5 % line back as a whole, while 164 of its 478 trades carry +1.56 $ each [0.25..2.94].

$ a grid = four grids / 4, one deposit, blows of 5 % and more, model price unless said; bands from 3-day blocks; 1 Oct – 18 Dec.

## 1. Step 0: is «не перенеслось» right?
**Yes by the letter, and nothing single makes it.** Outside +0.08 $ a trade [−0.57..0.83], inside +1.51 [0.64..2.18].
- **Inside minus outside +1.43 [0.29..2.29]**, twin +1.25 [0.21..2.07]. So «слабее, чем на списке» is shown as well. Caution: the cell and the 5 % line were picked on the inside, which flatters it.
- **The line is thin.** By the first fill instead of the first order the sum is +145 on 510 trades, +58 after 0.17 $: above 0. The registered count is the first order, so (iii) stands. A check in its favour: stops at the real book alone bring the +40 to −29 [−385..321].

| cut of the outside | $ | trades |
|---|---|---|
| long / short | +57 / −17 | |
| October / November / December | −21 / +50 / +10 | |
| without 4 December | +20 [−318..350] | 446.5 |
| without the last 72 h of a contract | +1 | 463.5 |
| step under 0.03 % / 0.03 % and more | +55 [−149..260] / −16 | 294 / 184 |
| 70 M$ a day and more | −38 [−223..126] | 160 |
| **N, coins of no old window** | **+256 [39..473]**, +1.56 a trade | 164 |
| **H, list coins in other hours** | **−103 [−368..161]**, −0.31 a trade | 331 |

- N minus H +1.92 a trade [0.23..3.45]. `a-be4-w1000`: N +377 [48..726], H −149 [−640..322]. Twin: +224 and −103.
- The coarse step is not the cause: steps of 0.03 % and more hold 39 % of the trades and are near zero, not deep below.

## 2. Is the list the edge?
**On its own coins yes; against the rest of the market no.**
- Same coins, inside against other hours: **+1.82 $ a trade [0.62..2.81]**, twin +1.62 [0.48..2.62]. H had not been looked at; K5 of my first record (−207 [−533..145] outside the arming) has the same sign.
- **What marks a coin whose blows come back: a known wick in the last 24 h. A step, not a gradient.** List coins, every fill, without 4 December:

| wicks in 24 h | $ a trade | fills | | hours since the last | $ a trade | fills |
|---|---|---|---|---|---|---|
| 0 | −0.43 [−1.19..0.45] | 275.5 | | 0 – 2 | +1.88 [0.27..3.59] | 75 |
| 1 | +2.43 [1.12..3.38] | 154 | | 2 – 8 | +0.57 | 62.5 |
| 2 – 3 | +1.15 | 83.5 | | 8 – 24 | +2.46 [0.58..3.75] | 120 |
| 4 + | +0.08 | 20 | | 24 – 72 | −0.90 [−2.47..0.76] | 100 |
| | | | | 72 and more | about −0.2 | 175 |

- One against none +2.27 [0.81..3.43]. More wicks are not better. **Rank adds nothing:** rank 1 – 25 without a wick −0.65 [−1.47..0.24] on 206 fills. The 72 h arm for the top 20 therefore brings nothing here.
- Limits: the 24 h line was set on the inside trades. The unseen part with a wick in 24 h is 39 fills, +0.92 [−1.20..3.35]: right sign, no proof.
- **N does not fit «the list is the edge».** No known wick, yet +1.56 a trade, 71 coins, all three months above 0, both sides above 0, without 4 December +188 [−8..375]. N looks ahead: a coin that got a window later is moved to H. Known at the moment («no window since 1 October so far»): +176 [−64..422] on 214 trades, +0.82 a trade; from 1 November +157 [−11..350] on 120.
- Not explained: why a list coin gone quiet is worse than a coin never listed. Contracts under 90 days old are 14 fills of N and lose (−33).

## 3. «0.15 s later»: −36 or +133?
**A bot gets neither. The honest answer: not seen outside; inside both say the same (+82 and +87).**
- **It is not the deposit.** On the same 584 lots the measure of § 4b gives +209 [−70..608], MAIN 2 −36. Gap 246 [63..509].
- **Half of the gap (121 $) is 65 lots, 11 %, where the engine's own sale came late:** no print of our side until more than 250 ms after the trigger. There § 4b puts zero by construction, and MAIN 2 waits another 150 ms after a print the bot would not have waited for (−1.87 $ a lot). On one deposit inside this is 1 lot in 100, outside 7: thin coins.
- **The other half (125 [26..286])** is waiting for a print against taking the book by the clock. A timed market order does not wait, so § 4b is the kinder one.
- **Nearest to a bot:** MAIN 2 on the 519 lots sold in time, **+85 [−128..334]**, +0.16 $ a lot. For the late 65 lots the book at trigger + 100 ms was never read.
- One day decides the sign of MAIN 2: 7 October −84 $ (DYMUSDT, METISUSDT). Without it +47 [−96..201]; without 4 December as well −8 [−114..94], § 4b there +106 [−6..208].
- The mean loss at the stop goes 5.29 → 5.35 $, the worst twentieth gets worse: no key for the engine, by the protocol's own condition. `a` +262 [103..440] is § 4b's kinder measure; MAIN 2's measure on `a` gives +94 [−189..399].

## 4. Verdict on both questions, and what works
- **MAIN 1: (iii) «не перенеслось»; the 5 % line goes back to a direction.** MAIN 2: **«не видно»**; the delay stays a finding of the inside.
- **What works:** a fresh wick on a list coin, and coins without a known wick. What loses: list coins that went quiet.
- **Best ceiling (a look, seen days, not registered): change the list, not the entry.** New list = a known wick in the last 24 h, or no window of the coin so far. One deposit:

| | trades | model $ | a trade | stops at the real book | win / loss there |
|---|---|---|---|---|---|
| X3, old list | 223 | +337 [111..590] | +1.51 | +309 [99..540] | 1.50 |
| **X3, new list** | **466** | **+591 [275..924]** | +1.27 | +526 [220..841] | 1.40 |
| X3, what the new list leaves out | 245 | −138 [−343..69] | −0.56 | | |
| `a`, old list | 224 | +373 [−38..806] | +1.66 | +339 [−66..766] | 1.61 |
| **`a`, new list** | **472** | **+776 [213..1 373]** | +1.65 | +668 [137..1 229] | **1.52** |

- New minus old: X3 +251 [34..477], twin +220 [40..401], `a` +398 [15..783]. X3: October +251, November +126, December +215; without 4 December +505 [202..818].
- **Against the bar of `В-369`:** only `a` stands at 1.5, by a hair, and only the stops are real there. The exits by signal (about 250 a grid) and the queue at the entry on thin coins are not priced; they only take away.

## 5. Edits before the owner hears it
1. Say N and H apart, next to the sum: +256 on 164 and −103 on 331.
2. Add inside minus outside +1.43 [0.29..2.29].
3. Say that (iii) rests on the first-order count; by the first fill the line is passed (+58).
4. Do not write «the list is the edge». Write: on list coins a wick in the last 24 h is; N is open.
5. MAIN 2: «не видно» with the reason for the two numbers (§ 3); do not quote +133 or +262 as what a bot gets.
6. Name 7 October beside 4 December in the stop table.

## Development
1. **Register the new list as its own row** (X3 and `a`, one deposit, first order), then the real book for its exits by signal and time, and the queue at the entry. Kill line before the run: real win / loss under 1.5 on both cells, or the added trades alone not above 0 after the book. The added trades in the model now: X3 +237 [24..454] on 252, `a` +395 [24..770] on 254.
2. **«No window so far» must be made causal:** it starts empty on 1 October. Take the last 30 days of windows from the blow list before the blow; the first 30 days then count apart.
3. **Proof only forward:** these days are seen and other months are closed (`В-358`). The added trades come at about 3 a day; +0.94 $ at the noise measured here needs about 425 of them for 2.8 SE, four to five months; the whole new list at +1.27 about 220 trades, five to six weeks. So the site should show the new list's trades now.
4. **One missing row for the stop:** the book at trigger + 100 ms against trigger + 250 ms, both by the clock, every stop, no waiting for a print. It settles § 3 without a run of the engine.
