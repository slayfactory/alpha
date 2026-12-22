# TK-1125 critic: the reading of the risk run, PS-1470 (22.12.2026)

Object: `kb/task/TK-1125/macd-exit/risk-reward-reading.md` @ 0bbdb426e, protocol beside it, tables `/data/tk1125/rr-read/out2/`, lots of `/data/tk1125/rr-walk/`, `/data/tk1125/rr-read/base/`.

**Verdict: FIX, 8 edits.** The numbers are right, two sentences are not. (1) «The money without a stop is money from sitting through a minus»: false, the trades that sat through more than 1 % lost 702 $ together; the money is made by those that never went that far. (2) «The search leaves this entry»: too early. Two thirds of all −1 % touches come within one second of the fill, and the short pause he asked for was never run here.

Scope vs owner words: the reading answers his risk-and-profit question; it does not say that his own pause («очень короткий, без стопа») is missing from all 297 cells.
Speed first: stored lots only, 17 cells cut into one small file, scripts of seconds, 2 threads, no engine lock.
Drop basis: 14 conditions, 1 checked as detectors, 1 only label (checked: volume cap; label: ten best trades; the other 12 – coins and hours, blow, bounce, minute, order life, one deposit, widened band, ratio, three coins, neighbours, gates, LYN – reject unchecked).
False positive: shorts, bare 1.5 % stop, +191 $: best month 48 % (Nov), December 10 %, ten best trades 98 %, one coin (AGTUSDT) about half; bare 2 %, +207 $: 43 %, 16 %, 70 %, 38 %.
False negative: shorts with the bare 2 % stop win 53 % at ratio 1.27, months +88 +86 +33, and earn more than any row of the reading's table; they are left out because the ratio is below 1.5.

$ = real book, 1 Oct – 18 Dec 2026, four grids / 4, 12/104/42 unless named. My splits by lot are without the one-deposit rule (sums differ by 10 – 40 $).
## 1. Labels
- MAIN 1: right. Shorts lose, longs not visible. It holds for all six led sets with 12/104/42, not only w0: shorts −281, −249, −261 against the 1 % stop, −210, −172, −214 against 1.5 %, every band below 0, every month of the sum minus.
- MAIN 2: **not by the rule.** The label goes to a side; both sides are across 0 → «not visible». The sum below 0 is a reference line.
- MAIN 3: right; the side split is missing: shorts 45.2 % wins against 37.4 % needed, longs 39.8 against 38.2.
- Bare stop: right. Not said: the look had +392 $, the engine gives +255 on the same 366 trades and −41 on its 31 own ones.
## 2. The four lines
- Meaning: nearly right. **Every** winning trade thrown out left by a moved stop: 89.5 trades, −1 010 $. Losers cut smaller: 109.5 trades, +514 $, not 55.5 and +435; the remainder hides in «the rest».
- Not an artefact of real prices: the model says −1 001. Not of the 50 ms either: the delay lets a winning trade live longer, it cannot throw one out.
- Where they left: at −0.5 R 16 trades −249 $, at zero 33 −388, at +1 R 27 −297, higher 11 −116. With the single step `1:0` the loss is the same, −474 [−950..−153]. **So my own advice «keep `1:0`» (row B13) falls too**, and B14 (break held below +1 R) touches 1 trade, not 20.
## 3. The shorts
- **Not one lucky stretch.** Bare 1.5 %: +81 +91 +19; bare 2 %: +88 +86 +33. By 3-day blocks (2 %) 17 up, 6 down, best block 17 % of the sum.
- **Neighbours are smooth in the stop:** rows above 0 without the led form: 0.3 % 0 of 18, 0.5 % 2, 0.7 % 5, 1 % 16, 1.5 % 14 of 14, 2 % 14 of 14, a quarter of the blow 16 of 16. Longs: 7 of 44 at 1.5 %, 2 % and a quarter.
- **The target is not part of it.** The bare stop earns the same or more (+191, +207 against +148, +139, +179). The rows with ratio ≥ 1.5 are the same 209 trades with another exit.
- **The fourth row breaks the registered neighbour rule**: 0.15 of the blow with the same exit is −140 $. All cells are one sample of 209 trades (0.4 – 0.9 correlated by blocks), so «eight of 297 is what a search gives by itself» is not counted either way.
- What is thin is the coins and the tail (axis line), not the time. December is the weakest month in every row looked at.
## 4. The dips
| went against the entry | trades | no stop | 1 % stop | 2 % stop |
|---|---|---|---|---|
| under 1 % (23 of 166 are the zero legs) | 143 live | **+1 815** | +1 618 | +852 |
| 1 – 3 % | 109 | +661, 69 % wins | −485 | +55 |
| 3 – 5 % | 64 | −113 | −495 | −330 |
| over 5 % | 58 | −1 250 | −425 | −323 |
- «Full losses» is counted right. «The whole cost» is not: the 1 – 3 % group costs 1 145 $, the 3 – 5 % group 382, small trades 197, and the stop **saves** 825 on the avalanches; net −899.
- **When the −1 % touch comes** (259 of 397 trades): within 50 ms 73 trades, −409 $ by the stop against −46 without one; within 1 s 175 trades, −1 012 against −566. A quarter of all touches is the same burst that filled us. The stop is triggered from 4 ms on and sells 100 ms after its trigger (corrected, see «Protocol pause»).
- A limit further out does not help (my estimate, stored lots, model price, 1 % stop): 0.5 % beyond the extreme +134 [−150..417], 1 % −263, 1.5 % −127, 2 % −26. That supports the reading.
- § 6 does send the search to the entry with the blow, and his words allow both: «искать взлом рынка в другом месте, либо в этом со стопом». PS-1471 is running this same entry now (X3, X4, X14).
## 5. Edits
1. MAIN 2: the label per side, «not visible»; the sum as reference.
2. Four lines: 109.5 trades +514 $ against 89.5 trades −1 010 $; add that `1:0` loses the same, so the whole led form leaves this entry, not only the table of steps.
3. Shorts: add the bare 1.5 % and 2 % rows, strike the target from the direction, mark row 4 «neighbour of the other sign», strike «what a search gives by itself».
4. Say that `blow-b2-s5` has the widened band above 0 for the sum (+187, from +12) and fails by the ratio 0.82.
5. Dips: 143 live trades, the four costs above, not «the whole cost».
6. Replace the «sitting through a minus» sentence: the trades under 1 % make +1 815 $, all the others −702.
7. Last section: «the search adds the entry with the blow; this entry stays open for the pause, for shorts, and for PS-1471», not «leaves».
8. Under «Not checked» put the pause first.

## 6. Not checked, and could change the decision
**The pause** (above) · which of the 1 – 3 % dips turn back, readable at the touch or not · shorts without AGTUSDT on another month (closed by his word) · seconds in minus.

## Development
1. **The pause of the stop on this entry**, his idea, a key that exists: cell 167 without `rx=b;rq=1`, `ihs=1;sr=a;sg=0.05 / 0.25 / 1 / 3`, size 500 $ and scaled in the table. If none of these lots were stopped later: +363 $ for 50 ms, +446 for 1 s.
2. **Shorts as their own strategy**: bare stop 1.5 – 2 % or a quarter of the blow with 12/104/42 (the last is X3), read by coin.
3. **What tells a 2 % dip from an avalanche** at the moment of the touch: 109 trades that mostly come back against 122 that mostly do not. That is where the money is, more than in any target.
4. The entry with the blow goes on beside it: 175 of 397 fills run 1 % further within a second.

## Protocol pause
Object: `pause-prereg.md` @ 18d42cee5, `/data/tk1125/pause/cells-p*.tsv`. **PASS with edits 1 – 6 before registration; the 32 strings may stay.**
- **Strings do what § 2 says.** `sr=a;sg=T`: S % from the entry, no trigger before T, later the first print beyond (`macd.rs:1399`). `sr=w`: S % beyond the lowest (highest) of the order's extreme and every print up to T, known when the stop wakes (`engine.rs:241-261`). Not always one lot: 4 of 393 positions a grid hold two, and the second fill puts the stop of both to sleep again (`sp=1`); count them.
- **Edit 1, the base is T = 0, not 0.05.** My own remark misled you. A stop here is triggered from 4 ms on and **sells 100 ms after the trigger** (`ml=100`): of 257 stopped lots none left earlier than 100 ms after its fill. T = 0 already pays the travel; T = 0.05 sells at 150 ms or later, a real pause. So MAIN 1 = `a1-p1` − `a1-p0`, MAIN 2 against `a1-p0`, and the bases in `cells-read.tsv` with them. Against 0.05 the run would hide the 73 touches it is about.
- **Edit 2, say what can be seen.** If the lots touched within a second were never stopped again, 1 s against 0 is worth L +374 $ (2.8 SE 473), S +122 (599). So «не видно» is the likely answer on both sides, known now. Strike «half of 5 $ × trades × 0.4», a synthetic of yours; print this limit beside the result.
- **Edit 3, whose level.** His words («за импульсный хай от которого лимитки») are the extreme the order stands at, that is `aS`; `wS`, beyond the extreme reached during the pause, is our reading. MAIN 2 changes level, anchor and pause at once: print `w0.5-p1` − `w0.5-p0.05` beside it. His 0.5 % with his own anchor is missing: add `a0.5-p0` and `a0.5-p1`, or say so.
- **Edit 4, equal risk decides.** At 500 $ a cell with larger losses can win by risk alone. Read each MAIN twice, at 500 $ and at 5 $ in the mean stop (one factor a cell, both sides, known only afterwards); different signs → «не видно». Print the mean of **all** losing trades too: a sleeping stop moves losses to the MACD exit. The candidate's band is the widened one, as in PS-1470.
- **Edit 5, gates.** (e) A lot that never touches S % leaves in every `aS` cell exactly as in `none`. (f) Without `rx` the engine writes no first touches: take them from cell 167 by coin, side and fill time, and name the lots that do not join.
- **Edit 6, T = 3 is a control, not a neighbour**: 222 of 259 touches fall inside it, it is almost no stop. The neighbours of 1 s are 0.25 s and nothing above; one more row at 2 s would give the other side.

Scripts: srv `/data/tk1125/critic-spec6/` (`w2.py w3.py mk.py v2.py v3.py v4.py v5.py v6.py v7.py v8.py v9.py`).
