# TK-1125: blow entry protocol (PS-1464), amendment 1 - no percent stop in the reading, profit against risk (22.12.2026)

Written before the run. Amends `blow-entry-prereg.md`; what is not named here stands. Keys and gates: `kb/task/TK-1125/blow-entry-keys.md`.

**Owner words, all said after PS-1464 was written.** «телега про длинный стоп откуда?» · «нет выход может быть любой какой придумаешь но соответствующий риску профит должен быть тогжа. если 5 стоп, тогда должна быть минимум 5 прибыль, а желатеьно соотношение 1к1.5 или 1к2 или даже 1к3» · «высокий стоп это попытка взлома системы…» · «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «либо где огромный винрейт типа 90%+» · «брат у нас конвенция скорости. все долэно быть на раст за исключением мелких скриптов который не влияют ни на что». Earlier: «стоп 5% нигде не может быть».

## 1. Rows
46 cells x 4 grids in place of 25. Every cell of § 3 that carries the 5 % stop has a twin without any percent stop (number + 100; the twin of E1 is E14).
- **The twins are the reading. The 5 % rows are the control** and tie the run to the scan; no sentence to the owner starts from them. E11, E12 (3 and 8 %) stay, control.
- MAIN 1 = E14. MAIN 2 = E2 − E1 on the twins. MAIN 3 = S2 − S1 on the twins; the ladder there has neither a percent stop nor the sleeping one, so its positions of 6 and more lots are printed first, count and $.
- No short stop is added here. Stops of 0.3 – 2 %, targets of 1 – 3 risks and the size from the risk are the next run (`t3/tk1125-risk-reward`), on the same blows. This run gives it the base: the same entry with the MACD exit alone.

## 2. What was seen for the new main rows
Critic's replay, real book, no stop, exit 6/52/21, 366 trades: **+700 $ [247..1 174]**, L +242, S +459; worst move of 1 / 5 / 10 % of the trades −13.1 / −7.2 / −5.3 %. 2.8 SE from that band's width ≈ 660 $ (ours, a normal reading of a block band); a side, scaled by 660/600 from § 4: ≈ 545 longs, ≈ 485 shorts. So the whole is just above what these days can see and **each side alone is «not visible» in advance**. For MAIN 2 and 3 the twins' bands were not counted; the 192 and 520 – 560 $ of the stopped rows are a floor, not an estimate: the run prints the twins' own 2.8 SE beside the label.

## 3. Reading added
- **Profit against risk (В-368).** Mean win / mean loss of every cell by side, beside the share of wins and the best move reached (+1, 2, 3, 5, 10 %: share of trades). Below 1 → the first sentence about the cell says «планку 1 к 1 не проходит», whatever the dollars. Known in advance: with the 8 % stop, the nearest row counted, the ratio is 0.86 at 64 % of wins, so E14 is expected to fail it.
- **His bar for the search (В-369):** trades that pay several times the risk with a short stop, or 90 % of wins. No cell here is expected to reach either. The run is the engine's check and the base of the next one; it is not offered to him as a strategy.
- **No stop must not become waiting in a loss (В-363).** For E14, E2-ns, S1-ns, S2-ns, longs and shorts apart, before any dollar is quoted: the ten worst trades by name (coin, time, worst move, hold, $) and the $ of the worst 1 %; trades beyond −3, −5, −8 %: count, $, ended in plus and with how much, came back above the line but stayed in minus; the way back = $ of the trades beyond −5 % minus what they make when each leaves at its first print beyond −5 % (the same trades in the 5 % row), as a share of the result; hold and seconds in minus, mean, median, 95 %, longest. No label on the share: 25 % and 50 % are our numbers and he has not answered.
- The question of § 5 («Оставить стоп как страховку или убрать?») is withdrawn: he answered it.

## 4. Gate (a) as it came out, before any registered number
The literal bar was ≥ 97 % of both lists. Scan side 364 of 364, engine side 364 of 397 = 91.7 %, dollars of the pairs −2.1 %: **not met on the engine's side**. Cause: the scan's wave takes any green bar, the engine's rule P waits for a new cross (В-354). The scan's own replay with the engine's arming gives 397 of 397 engine fills at the same print. So the engine's 397 trades are the rule, the scan's 364 are the approximation, and the gate is replaced: **the replay with the engine's arming pairs ≥ 97 % of both lists, dollars within 3 %; the 33 extra trades (−47 $) are printed as a line of their own.** The level is compared with +700 $ on the 364 common trades, and the 33 stand beside. The bar was changed after its result was known: said here so that nobody takes it for a gate passed as written.
The gate ran on E3 with the 5 % stop. The run repeats it on grid 500 with the final binary.

## 5. Mutation checks
18 of 20 are not run on the keys' code (`blow-entry-keys.md`). What stands in their place: every fill of the gate cell paired print for print with an independent replay, and `keys off` byte-equal in 48 files. Not covered by that: the second order (`b2`, in no cell here), the state of the ladder (`lad_*`) and the reason `gone`. Nothing is read from these three until their mutants are run.

## 6. Speed and code
46 cells x 4 grids: measured 36 s + 0.75 s a cell a grid → about 70 s a grid, 5 min. The real book is walked by `book walk` and read by `book read` (`t3/tk1125-book-rust`, Rust, В-339, В-367) from the store on srv; § 7's Python walk is withdrawn. No reading before that branch has landed.

## 7. Drop basis, changed row
| condition | whose | checked | removes |
|---|---|---|---|
| stop 5 % | ours, **he refused it** | — | control only; the reading has no percent stop |

Trials: 46 cells in place of 25 on days already read hundreds of times; three main questions, Holm printed beside, decides nothing.
