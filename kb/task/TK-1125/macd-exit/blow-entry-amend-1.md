# TK-1125: blow entry protocol (PS-1464), amendment 1 - folded into the risk-reward run, not run on its own (22.12.2026)

Written before the run. Critic: FIX = fold, all texts taken (`docs/research/reviews/tk1125-critic-2026-12-22-blow-amend-1.md`). Row 117 of the registered text (PS-1466) is row 17, corrected here and by one more line in the Chronicle. Amends `blow-entry-prereg.md`; what is not named here stands. Keys and gates: `kb/task/TK-1125/blow-entry-keys.md`.

**Owner words, all said after PS-1464 was written.** «телега про длинный стоп откуда?» · «нет выход может быть любой какой придумаешь но соответствующий риску профит должен быть тогжа. если 5 стоп, тогда должна быть минимум 5 прибыль, а желатеьно соотношение 1к1.5 или 1к2 или даже 1к3» · «высокий стоп это попытка взлома системы…» · «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «либо где огромный винрейт типа 90%+» · «брат у нас конвенция скорости. все долэно быть на раст за исключением мелких скриптов который не влияют ни на что». Earlier: «стоп 5% нигде не может быть».

## 1. PS-1464 is not run on its own
Its answer on these days is known from the stored replay (§ 2), the engine finds 364 of 364 of its trades, and no row can reach the owner's bar (В-369). Nothing is read under PS-1464. Its rows go where they serve:
- **Risk-reward run (`t3/tk1125-risk-reward`), block «base», seven rows, the same blows:** 17 (E14: no stop, 6/52/21 alone), 102 (E2 without a stop), 104 (12/104/42 without a stop), 111 and 112 (delay 100 and 200 ms without a stop), 116 (blow within 10 s, without a stop: the control of the speed), 0 (E1 with the 5 % stop, control: ties to the replay). They are the base every stop and target is compared with, not candidates.
- **Distance run:** 119 (S1 without a stop) is its D11, the same settings. 120 (S2 without a stop) goes there as D14 and is read only as D14 − D11, with its own 2.8 SE; positions of 6 and more lots first.
- **Not run:** the other 37 rows. For E4 – E7, E10, E15 the replay's numbers stand as a look; neighbours and S3 cannot be told apart on these days (`blow-entry-prereg.md` § 3).
The Chronicle gets a line under PS-1464: «not run, folded into the risk-reward protocol; no result».

## 2. What was seen for the new main rows
Critic's replay, real book, no stop, exit 6/52/21, 366 trades: **+700 $ [247..1 174]**, L +242, S +459; worst move of 1 / 5 / 10 % of the trades −13.1 / −7.2 / −5.3 %. 2.8 SE = 663 $, counted on the replay; longs 572 against +242 [−146..669], shorts 394 against +459 [191..741]. So the whole and the shorts are just above what these days can see, the longs are «not visible» in advance. Way back of the shorts 158 of 459 $ (34 %), of the longs 11 of 242 $. E2 − E1 on the twins: +137 [9..282], 2.8 SE 196 (longs +22, shorts +114): it can be missed. S2 − S1 without a stop is not counted anywhere: the run prints its own 2.8 SE beside the label.

## 3. Reading added
- **Profit against risk (В-368).** Mean win / mean loss of every cell by side, beside the share of wins and the best move reached (+1, 2, 3, 5, 10 %: share of trades). Below 1 → the first sentence about the cell says «планку 1 к 1 не проходит», whatever the dollars. Known in advance, real book, no stop: E14 0.86 at 63 % of wins (longs 0.81, shorts 0.93), 12/104/42 1.01 at 63 %, E2 1.07 at 59 % (longs 0.98, shorts 1.18). So E14 is expected to fail 1 to 1 and E2 to pass it barely.
- **His bar for the search (В-369):** trades that pay several times the risk with a short stop, or 90 % of wins. No cell here is expected to reach either. The run is the engine's check and the base of the next one; it is not offered to him as a strategy.
- **No stop must not become waiting in a loss (В-363).** For E14, E2-ns, S1-ns, S2-ns, longs and shorts apart, before any dollar is quoted: the ten worst trades by name (coin, time, worst move, hold, $) and the $ of the worst 1 %; trades beyond −3, −5, −8 %: count, $, ended in plus and with how much, came back above the line but stayed in minus; the way back = $ of the trades beyond −5 % minus what they make when each leaves at its first print beyond −5 % (the same trades in the 5 % row), as a share of the result; hold and seconds in minus, mean, median, 95 %, longest. No label on the share: 25 % and 50 % are our numbers and he has not answered.
- The question of § 5 («Оставить стоп как страховку или убрать?») is withdrawn: he answered it.

## 4. Gate (a) as it came out, before any registered number
The literal bar was ≥ 97 % of both lists. Scan side 364 of 364, engine side 364 of 397 = 91.7 %, dollars of the pairs −2.1 %: **not met on the engine's side**. Cause: the scan's wave takes any green bar, the engine's rule P waits for a new cross (В-354). The scan's own replay with the engine's arming gives 397 of 397 engine fills at the same print. So the engine's 397 trades are the rule, the scan's 364 the approximation. The literal gate is **not passed**; the dollar bar of 2 % is missed too (−2.1 %) and is not moved. A replay of the diagnosis on the same cell and grid proves nothing new and is not a gate. In its place, fixed before anyone has looked, on grids **0, 250 and 750**, row 17 against the critic's stored replay (`/data/tk1125/critic-blow/rp-*.pkl`: `b4`, bounce 2 %, 50 ms, no stop; no pass over the tape):
- (a1) ≥ 97 % of the replay's trades (364 / 366 / 366) are in the engine by coin, side, fill within 100 ms and the same price;
- (a2) every trade of the engine alone stands on a blow whose order the replay had taken away unfilled, and fills after that moment (`tg`); a single one that does not is named and stops the reading;
- (a3) the engine's extra trades are at most 12 % of its list (8.3 % on grid 500; the 12 is ours);
- (a4) dollars of the pairs that leave by the signal within 2 %, model price, no volume cap (one extra gate row, 17 without `fc`); netted pairs are a line of their own.
The extra trades and their $ are printed as a line of their own on every grid. The bars are independent of the diagnosis, the blows are not.

## 5. Mutation checks
18 of 20 are not run on the keys' code (`blow-entry-keys.md`). What stands in their place: every fill of the gate cell paired print for print with an independent replay, and `keys off` byte-equal in 48 files. Not covered by that: the second order (`b2`, in no cell here), the state of the ladder (`lad_*`) and the reason `gone`. Nothing is read from these three until their mutants are run.

## 6. Speed and code
Seven rows and one gate row in the risk-reward run: about 6 s a grid. Trials: these rows count there; PS-1464 adds none.

## 7. Drop basis, changed row
| condition | whose | checked | removes |
|---|---|---|---|
| stop 5 % | ours, **he refused it** | — | control only; the reading has no percent stop |

