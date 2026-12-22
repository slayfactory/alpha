# TK-1125 critic: blow entry protocol, amendment 1 (PS-1464) — FIX: fold it, do not run it on its own

Date 22.12.2026. Object: `kb/task/TK-1125/macd-exit/blow-entry-amend-1.md` at 9f809ebc6 (`am` below); gate numbers from `kb/task/TK-1125/blow-entry-keys.md` at 30b433c36. Counts: my stored replay `/data/tk1125/critic-blow/rp-*.pkl` (366 trades a grid, four grids, real book known for 98 % of the exits), scripts `/data/tk1125/critic-dist/e14b.py`, `r2.py`, `r4.py`, `rr2.py`, `eq.py`. Seen days 1 Oct – 18 Dec 2026, LYN out, one 500 $ order.

## Answers

| attack | answer |
|---|---|
| (a) the gate changed after its result | **Honest as a disclosure, no longer a gate.** The new bar was already met on the only data it names (397 of 397). The dollar bar also moved, 2 % → 3 %, just past the measured −2.1 %, and `am:23` does not say so. An independent bar exists in stored tables: item 3 |
| (b) 660 $ and the sides | **The whole is right, the sides are wrong.** Counted: 663; longs **572** (written 545), shorts **394** (written 485). Shorts +459 stand above 394, so «each side alone is not visible» is false for shorts |
| (c) worth running? | **Fold.** No possible outcome changes a decision, and one of its cells is already in the distance run |

## (a) The gate

- The cause is real: the engine waits for a new cross (В-354), the scan armed on any green bar. All 33 extra fills come after the scan's order had gone. The engine is the rule, so the list to trust is the engine's.
- But the replacement repeats the diagnosis on the same cell and the same grid. It would pass by construction, and `why8.py` is a Python pass over the tape, which В-339 no longer allows as evidence.
- Not looked at: grids 0, 250 and 750. My replay holds, for each of them, the filled trades (364 / 366 / 366) and the orders taken away unfilled with the moment they went (1 270 / 1 268 / 1 268). So the claim «every extra fill stands on an order the scan had already taken away» can fail there, and it needs no tape. It is independent in the bars, not in the blows: the same blows, other bar grids.

## (b) Bands of the twins, counted

| no percent stop, real book | $ a phase | 2.8 SE | wins | mean win / loss | long | short |
|---|---|---|---|---|---|---|
| **E14** (6/52/21) | +700 [247..1 174] | 663 | 63 % | **0.86** | +242 [−146..669], 572, 0.81 | **+459 [191..741], 394**, 0.93 |
| E2 twin (plus → three weaker bars) | +837 [395..1 332] | 663 | 59 % | **1.07** | +264 [−116..687], 572, 0.98 | +573 [316..852], 385, 1.18 |
| E3 twin (12/104/42) | +1 181 [729..1 668] | 674 | 63 % | 1.01 | +495 [146..949], 586, 0.97 | +686 [394..1 007], 442, 1.05 |
| MAIN 2, E2 − E1 on the twins | +137 [9..282] | 196 | | | +22, 89 | +114, 205 |
| E14 − E1 (what the stop costs) | +169 [−22..405] | 308 | | | +11 | +158 |

- Scaling by 660 / 600 fails because taking the stop away stretches the longs' tail and leaves the shorts' alone.
- MAIN 2: 196 against a point of 137, a coin's toss to see it. MAIN 3 on twins cannot be counted from stores: my `s21-*.pkl` has the 5 % row only.
- **Way back (В-363), E14:** 39 trades a phase beyond −5 % make −820 $; 4.5 ended in plus, +12 $. Way back +169 $ = 24 % of the result: longs 11 of 242 (5 %), **shorts 158 of 459 (34 %)**. The shorts, the only visible side, owe a third to it.
- Best move reached: +1 % 79 % of the trades, +2 % 51 %, +3 % 30 %, +5 % 9 %, +10 % 0.7 %. Longest hold 21 s.

## (c) Why fold

1. **The answer is known on these days.** Same trades, same real book; the engine finds 364 of 364 of them at −2.1 %. New would be the late fills (33, −47 $), netting and the cap: a check of the entry code, and every blow row of the risk run uses that same entry.
2. **No row reaches В-369.** Best ratio 1.18 at 60 % of wins (shorts of the E2 twin). His bar is several risks with a short stop, or 90 %.
3. **The question it was built on is gone:** «оставить стоп или убрать» he has answered.
4. **The delay is known too:** 50 / 100 / 200 ms: +531 / +585 / +481 $ (5 % row).
5. **S1's twin (cell 119) is D11 (cell 6111) of the distance run**, equal key by key on all four grids. It would be run and read twice.
6. The engine's five minutes are cheap; the reading, the book for new moments, a critic and a verifier are not.

**What the fold must keep:** the risk run (`risk-reward-prereg.md` at b24282a18, my record `tk1125-critic-2026-12-22-risk-reward-prereg.md`) has no row without a stop, and its cell file (319 blow rows) shares none with this protocol. Without a base nobody can say what its stop and target add. That is seven rows, about 5 seconds a grid.

## FIX list (exact text)

1. `am:1` title → «amendment 1 - folded into the risk-reward run, not run on its own». `am:7-11` →
> ## 1. PS-1464 is not run on its own
> Its answer on these days is known from the stored replay (§ 2), the engine finds 364 of 364 of its trades, and no row can reach the owner's bar (В-369). Nothing is read under PS-1464. Its rows go where they serve:
> - **Risk-reward run (`t3/tk1125-risk-reward`), block «base», seven rows, the same blows:** 117 (E14: no stop, 6/52/21 alone), 102 (E2 without a stop), 104 (12/104/42 without a stop), 111 and 112 (delay 100 and 200 ms without a stop), 116 (blow within 10 s, without a stop: the control of the speed), 0 (E1 with the 5 % stop, control: ties to the replay). They are the base every stop and target is compared with, not candidates.
> - **Distance run:** 119 (S1 without a stop) is its D11, the same settings. 120 (S2 without a stop) goes there as D14 and is read only as D14 − D11, with its own 2.8 SE; positions of 6 and more lots first.
> - **Not run:** the other 37 rows. For E4 – E7, E10, E15 the replay's numbers stand as a look; neighbours and S3 cannot be told apart on these days (`blow-entry-prereg.md` § 3).
> The Chronicle gets a line under PS-1464: «not run, folded into the risk-reward protocol; no result».

2. `am:14`, from «2.8 SE from that band's width» to the end →
> 2.8 SE = 663 $, counted on the replay; longs 572 against +242 [−146..669], shorts 394 against +459 [191..741]. So the whole and the shorts are just above what these days can see, the longs are «not visible» in advance. Way back of the shorts 158 of 459 $ (34 %), of the longs 11 of 242 $. E2 − E1 on the twins: +137 [9..282], 2.8 SE 196 (longs +22, shorts +114): it can be missed. S2 − S1 without a stop is not counted anywhere: the run prints its own 2.8 SE beside the label.

3. `am:23`, from «and the gate is replaced» to the end of the paragraph →
> The literal gate is **not passed**; the dollar bar of 2 % is missed too (−2.1 %) and is not moved. A replay of the diagnosis on the same cell and grid proves nothing new and is not a gate. In its place, fixed before anyone has looked, on grids **0, 250 and 750**, row 117 against the critic's stored replay (`/data/tk1125/critic-blow/rp-*.pkl`: `b4`, bounce 2 %, 50 ms, no stop; no pass over the tape):
> - (a1) ≥ 97 % of the replay's trades (364 / 366 / 366) are in the engine by coin, side, fill within 100 ms and the same price;
> - (a2) every trade of the engine alone stands on a blow whose order the replay had taken away unfilled, and fills after that moment (`tg`); a single one that does not is named and stops the reading;
> - (a3) the engine's extra trades are at most 12 % of its list (8.3 % on grid 500; the 12 is ours);
> - (a4) dollars of the pairs that leave by the signal within 2 %, model price, no volume cap (one extra gate row, 117 without `fc`); netted pairs are a line of their own.
> The extra trades and their $ are printed as a line of their own on every grid. The bars are independent of the diagnosis, the blows are not.

4. `am:17`, last sentence →
> Known in advance, real book, no stop: E14 0.86 at 63 % of wins (longs 0.81, shorts 0.93), 12/104/42 1.01 at 63 %, E2 1.07 at 59 % (longs 0.98, shorts 1.18). So E14 is expected to fail 1 to 1 and E2 to pass it barely.

5. `am:30`, `am:37` →
> Seven rows and one gate row in the risk-reward run: about 6 s a grid. Trials: these rows count there; PS-1464 adds none.

`am:18-20`, `am:27`, `am:35` stand. The mutants of `lad_*`, `b2` and `gone` stay open; none of the seven rows uses them, (a2) reads `tg` of the replay, not `gone`.

**If the coordinator runs it alone all the same:** items 2, 3 and 4 are still required, 119 is dropped, and the first line says that no row can reach В-369.

## Record lines

- Scope vs owner words: «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «либо где огромный винрейт типа 90%+»: no row of this protocol is either, so a run of its own is not what he asked for; the risk run is. «запрещено пользоваться пересидкой как взломом системы»: the shorts' 34 % must be said with their number. «500 одна лимитка» is met.
- Speed first: folding saves one registered run, one reading and two reviews for about 6 s a grid in the other run; my counts took 5 seconds of stored tables.
- Drop basis: 11 conditions, 0 checked as detectors, 1 only label (the 5 % stop, control). The fold drops no trade; the 33 late fills are kept and shown.
- False positive: E14 +700: months +325 +236 +139, best month 46 % (October), way back 24 %, shorts 34 %; a gate that passes by construction would have been read as proof of the engine.
- False negative: MAIN 2 has about an even chance to be missed; «each side is not visible» would have thrown away the shorts (+459 above 394). Of the 37 rows not run only the blow-size controls carry money: E6 and E7 can come back as an axis of the risk run.
- Stability (VESSELS § 7): E14 three months of three, falling; E2 twin +388 +251 +198.

## Development

**What works and why.** The stroke back after a blow is there in both sides and all three months; the led exit without a stop is the first row of this entry with a ratio above 1, because it lets the pluses run, not because it sits out the minuses (way back +175 of +837).
1. **Risk run, one MAIN row named before the start,** read in risks a trade, longs and shorts apart; the other rows with the widened band. The stored look for a 1 % stop with 12/104/42 is 35 % of wins and +0.25 of the risk a trade (В-369): the natural candidate.
2. **Led exit plus a short stop.** The E2 twin's shorts have 1.18 with no stop at all; the 2 % stop with the same exit has 1.36 at 51 % (+335 [115..568]). With a 1 % stop it is ahead of 6/52/21 (+141 [37..259]) and not of 12/104/42 (−119 [−253..+3]).
3. **Shorts first:** the narrowest band of the two sides, in all three exits.
4. **Blows of 4 – 6 %** as a printed axis, not a filter: В-369 has +0.47 of the risk there, found after the look.
5. **With the blow instead of against it** (`t3/tk1125-blow-follow`): the other place in the same events; the same base rows and the same gate (a1 – a4) serve it.

Not checked: the ladder twins without a stop (119, 120), the queue in front of the order, months outside October – December.
