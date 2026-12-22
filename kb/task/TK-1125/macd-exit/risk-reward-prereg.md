# TK-1125: exits whose profit matches the risk - pre-registration (22.12.2026)

Written before the run. Keys, forms, tables: `kb/task/TK-1125/risk-reward-keys.md` (`t3/tk1125-risk-reward`). Decisions: В-368 (profit against risk, size from the risk), В-369 (the bar of the search), В-363 (no waiting in a loss), В-364 (500 $).

**Owner words.** «нет выход может быть любой какой придумаешь но соответствующий риску профит должен быть тогжа. если 5 стоп, тогда должна быть минимум 5 прибыль, а желатеьно соотношение 1к1.5 или 1к2 или даже 1к3» · «ну и если у нас 5% стоп у нас должна быть сниженная позиция при этом чтобы например мы тратили при этом стопе 1 или 2% а зарабатывали в два раза больше» · «профессиональные скальперы выдерживают огромный риск ревард при просто убожеском винрейте, торгуя с коротким стопом и ведя позициюю таким образом чтобыы в ЛЮБОМ случае ослабить убыток» · «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «либо где огромный винрейт типа 90%+» · «таймер мне совсем не нравится» · «лонги надо отделить от шортов»

## 1. Thesis
After a blow of 4 % and a bounce of 2 % the second prick either turns within about 1 % or goes on. A stop of about 1 % pays for the ones that go on; the ones that turn are worth 2 – 3 stops if the position is led, not closed at the first touch. So the money is in the ratio, not in the share of wins.
Against it: the led form is not better than the bare stop with the same MACD exit; or the result is ten trades; or the real book gives the stop back (a 1 % stop that costs 1.5 %).

## 2. What was seen (stored trades of the entry, 366 a phase, model price, no leading, 5 $ at the stop, 500 $ at most; a trade that touched the stop loses stop + 0.22 %)
| exit | stop | wins | $ [band of 3-day blocks] | visible from (2.8 SE) | longs | shorts | best 10 trades |
|---|---|---|---|---|---|---|---|
| 12/104/42 | 0.5 % | 20 % | −68 [−400..264] | 484 | −166 | +98 | +290 |
| | 0.7 % | 26 % | +88 [−304..491] | 561 | −96 | +184 | +302 |
| | **1 %** | 35 % | **+450 [22..907]** | **630** | +133 [−132..384] | +317 [80..605] | **+397** |
| | 1.5 % | 44 % | +330 [64..598] | 383 | +98 [−84..283] | +232 [82..399] | +265 |
| | 2 % | 50 % | +273 [67..498] | 313 | +65 [−73..204] | +208 [72..363] | +205 |
| 6/52/21 | 1 % | 38 % | +190 [−150..513] | 481 | −13 | +203 [24..397] | +347 |

Said before the run: (a) **the best row rests on ten trades: 397 of 450 $**; (b) no row is larger than what these days can see, shorts at 1.5 and 2 % just reach it (226 and 206 $); (c) longs are «not visible» at every stop; (d) the bands are not widened for the eight stops and two exits looked at, and the price is the model's. The days are read hundreds of times; no other month is opened (В-358).

## 3. Cells
Entries: **E1** (blow 4 % in 1 s, bounce 2 %, life = the 6/52/21 wave) and the **first rung of the site ladder** (4034, `ln=1`). Forms: `b` stop + MACD break and nothing else (the base) · `t` target · `m` target, and out by the MACD break in minus · `r` breakeven after the touch · `h` half at the target · `s` led by steps, no cap on the profit. Stops 0.3 – 2 % and as a share of the move; targets 1 / 1.5 / 2 / 3 risks; both MACDs. One witness an entry with a 5 % stop and a target of 2 risks (his own example). At most 300 cells, 4 bar grids. Size = 500 $ × 1 % / stop, 500 $ at most; one deposit of 500 $, first come first served (`capped`).

**Three main questions, all on E1, stop 1 %, MACD 12/104/42, one deposit, real book:**
- **MAIN 1: `s` (default steps, `rn3=0`, `rp=0`) − `b`.** Does leading add money on the same trades.
- **MAIN 2: the level of `s`.** Longs and shorts apart.
- **MAIN 3: `t`, target 2 risks.** Share of wins against the share it needs: (1 + c) / 3, c = costs and slip in risks, measured from the run's own stops.
The rest is a map: read by neighbours, never by its best cell.

## 4. Gates before any number is read
- (a) Cells without the keys = the stored fills lot for lot (key card).
- (b) `b` with `rq` off = the same cell without `rx`, lot for lot, but for the netting, listed.
- (c) `b` at 1 % against § 2: pairs by coin, side and fill within 100 ms ≥ 97 % of the scan's list; the engine's extra trades (its wave waits for a new cross, 33 in the blow gate) a line of their own.
- (d) Loss at the stop in % of the deposit: mean and worst, in the model and through the real book. **Mean above 1.5 % of the deposit where 1 % was planned → the stop does not hold what the size assumes, and every ratio is read with the measured loss, not the planned one.**
- (e) Exits through the real book: unknown ≤ 5 %, they keep the model price and are counted.
A failed gate = no reading.

## 5. Reading, written before the run
- Unit: $ on one 500 $ deposit, sum of the four grids / 4; band of 3-day blocks, all grids inside, 4 000 draws; the band widened over all cells of the run and the rows of § 2 stands in the same line. **Longs and shorts are two strategies**: the label goes to a side, the sum is a reference line.
- Label of a main question: band above 0 → «the engine repeats the look» (never «earns»: seen days); across 0 → «not visible», with the 2.8 SE beside; below 0 → «loses».
- **Profit against risk:** mean win / mean loss in risks and share of wins, both. Below 1 → «планку 1 к 1 не проходит», whatever the dollars.
- **His bar (В-369).** A side of a cell is brought to him as a candidate only if all hold: the widened band is above 0; the ratio is ≥ 1.5, or the share of wins ≥ 90 % with a loss no larger than 3 mean wins (the 3 is ours); **without its ten best trades it is not below 0**; its neighbours in stop and target have the same sign. Otherwise the sentence is «таких сделок здесь нет», with what came nearest. Expected: no cell passes the first condition.
- **«в ЛЮБОМ случае ослабить убыток»:** mean loss in risks, `s` against `b`; losers at −1 R or worse / between −1 and −0.5 / better than −0.5; and what it cost: trades ≥ 3 R in `b` that `s` cut below 1 R, count and $.
- Waiting in a loss (В-363): seconds in minus, mean, median, 95 %, longest, for wins and losses; a form whose gain over `b` comes from positions held in minus past a MACD break says so in its first sentence. МПП / МПУ in risks for every cell.
- Beside, decide nothing: months GMT+4, without the best 3 coins, drawdown, refused and cut positions, `planned` against `capped`.
No verdict on the strategy follows from this run.

## 6. After it
MAIN 1 above 0 → the led form goes onto the entry with the blow (`bs=f`, `t3/tk1125-blow-follow`) and onto the distance rule. Across 0 → which vessel moved is read from the losers' and winners' tables (small minuses shrank, large wins cut?) and the next form comes from there. All of E1 below his bar → the next search leaves this entry (his advice: «искать взлом рынка в другом месте»), the engine keys stay.

## 7. Trials and speed
At most 300 cells × 4 grids after 48 rows of the look and thousands of cells before on the same days. Three main questions, Holm beside, decides nothing. Engine: 36 s + 0.75 s a cell a grid ≈ 4.5 min a grid, 18 min for four. The book from the store on srv by `book walk` / `book read` (Rust).

## 8. Drop basis
| rule | whose | checked on his cases | removes |
|---|---|---|---|
| stop 1 % in the main cells | ours, from the look (one peak of eight) | no | 65 % of the trades end at it or in minus |
| blow 4 %, bounce 2 % | ours / his idea («когда откат пошел») | no | see `blow-entry-prereg.md` § 8 |
| first rung only on the ladder | ours: a risk per position needs one entry | no | rungs 2 and deeper |
| one deposit, first come first served | 500 $ his, the order ours | — | printed: refused, cut |
| LYN out | his | — | one coin |
