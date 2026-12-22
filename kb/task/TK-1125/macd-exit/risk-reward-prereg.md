# TK-1125: exits whose profit matches the risk - pre-registration after the critic's 8 fixes (22.12.2026)

Written before the run. Critic: FIX, 8 items, all taken with the critic's text: `docs/research/reviews/tk1125-critic-2026-12-22-risk-reward-prereg.md`. PS-1464 is folded in here (`blow-entry-amend-1.md`). Keys, forms, tables: `kb/task/TK-1125/risk-reward-keys.md` (`t3/tk1125-risk-reward`). Decisions: В-368 (profit against risk, size from the risk), В-369 (the bar of the search), В-363 (no waiting in a loss), В-364 (500 $).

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

Said before the run, recounted by the critic: (a) **the best row rests on ten trades: 397 of 450 $; through the real book +392 [−14..830], and +0 $ without them** (longs −254, shorts +4 without the ten best of the side); (b) no row reaches what these days can see, neither side at any stop (shorts at 2 %: +187 against 195); (c) the choice of 1 % with 12/104/42 holds on the month left out for the sum (+180 +119 +92), for longs hardly (+63); (d) the stop is read off the worst move before the MACD exit, so the order is right; the 0.22 % over the stop is a guess: measured at 2, 3, 5 % it is about 0, one in twenty 1.3 – 1.8 %. (e) The three main cells and their site twins ran twice on grid 0 as gate cells before the registration (22.12, `out-gate`); their model dollars are in the gate's tables, and the gate log prints sums of two of them at twice the size. Questions, cells and reading were fixed before. Three things of the engine changed between the two gates, from the verifier's reading of the code and not from a sum: the size with both fees, the volume cap on the target, MFE / MAE from the fill on. Grid 0 is not a fresh look. The days are read hundreds of times; no other month is opened (В-358).

## 3. Cells
Entries: **E1** (blow 4 % in 1 s, bounce 2 %, life = the 6/52/21 wave) and the **first rung of the site ladder** (4034, `ln=1`). Forms: `b` stop + MACD break and nothing else (the base; form `rx=b`, so that it stands in the same tables and accounts as the others). · `t` target · `m` target, and out by the MACD break in minus · `r` breakeven after the touch · `h` half at the target · `s` led by steps, no cap on the profit. Stops 0.3 – 2 % and as a share of the move; targets 1 / 1.5 / 2 / 3 risks; both MACDs. One witness an entry with a 5 % stop and a target of 2 risks (his own example). The cell file holds 297 rows and the block «base» (7 rows, ids 297 – 303). Main cells: MAIN 1, 2 `blow-s2-s1-w0-n0-p0` (id 189), its base `blow-b2-s1` (167), MAIN 3 `blow-t-s1-k2-q1` (19; the form has no MACD exit, the periods in its name are idle). Three rows were added after the reading of the distance run (critic, `tk1125-critic-2026-12-22-distance-reading.md`): `site-s2-s1-w0-n0-p0-kd`, `site-b2-s1-kd`, `site-t-s1-k2-q1-kd` (294 – 296), the site entry with the limit that keeps 1 % from the price, beside the same rows without `kd`; they belong to the map, no main question. Binary `/data/tk1125/risk-reward/bin/new` md5 596e1be75693becd06de82b7184f72bb; cell files md5 p0 a9680ea9d1ed93def2a6311193e1eba3, p250 2cecc32e376c24c26d62da0918ffdd6c, p500 973893f7536f5759a46209c4a2234ce6, p750 a65ff7c22de58959eca22cac238b3223, names 65382422d1a4be03318c39c2b9cefb3a. **Block «base», the same blows without a stop, from PS-1464, which is not run on its own:** its rows 17 (6/52/21), 102 (plus is led to three weaker bars), 104 (12/104/42), 111 and 112 (delay 100 and 200 ms), 116 (blow within 10 s), and 0 (5 % stop, control). Known from the replay, real book: 17 +700 [247..1 174], ratio 0.86; 102 +837 [395..1 332], 1.07; 104 +1 181 [729..1 668], 1.01. They are compared at equal size in $ only; a row without a stop has no risk to size from and is never a candidate.
4 bar grids. Size = 500 $ × 1 % / (stop + both fees), 500 $ at most: 477 $ at a 1 % stop (the tape is kept 600 s after a window's end, as in the gate and the stored runs; a position still open there is closed at the last print and counted apart); one deposit of 500 $, first come first served (`capped`).

**Three main questions, all on E1, stop 1 %, MACD 12/104/42, one deposit, real book:**
- **MAIN 1: `s` (default steps, `rn3=0`, `rp=0`) − `b`,** on the `planned` account, where both take the same entries; `capped` beside it. **Printed first, before the sum: the 2.8 SE of the difference and the number of trades that differ.** Expected 350 – 500 $ = 0.2 – 0.27 of the risk a trade, about as much as the base makes (0.21); so «across 0» means «these days cannot tell», never «leading adds nothing». Then the difference in four lines: stops at −1 risk that became smaller; breaks in plus below +1 risk that `s` holds; winners of one risk and more that were shaken out; the rest. Beside it: the share of trades by first touch of −1, −0.5, 0, +0.5, +1, +2, +3 risks.
- **MAIN 2: the level of `s`,** `capped`. Longs and shorts apart. The base for scale, real book: longs +103, visible from 356; shorts +288, visible from 362. Both are «not visible» in advance unless leading adds.
- **MAIN 3: `t`, target 2 risks.** Share of wins against the share it needs: (1 + a) / (3 + a − w), a = loss beyond the stop in risks, w = costs of a win in risks, both measured in the run. At 0.22 and 0.05 it is 38 %, at equal costs of 0.22 41 %. The stores leave it open: 30.5 % sure wins, 28.4 % sure losses, 33.3 % touched both, 7.8 % neither. Visible from about 7 points above the need. The form has no MACD exit: hold and seconds in minus stand in its first line.
The rest is a map: read by neighbours, never by its best cell.

## 4. Gates before any number is read
- (a) Cells without the keys = the stored fills lot for lot (key card). The first start ended with rc 2 (a binary without `retune`); nothing is read before a full gate log.
- (b) `b` with `rq` off = the same cell without `rx`, lot for lot, but for the netting, listed.
- (c) `b` at 1 % on **all four grids** against the critic's replay (`/data/tk1125/critic-blow/rp-*.pkl`; no pass over the tape): (1) ≥ 97 % of its trades by coin, side, fill within 100 ms, same price; (2) every trade of the engine alone stands on a blow whose order the replay had taken away unfilled, and fills after that moment; one that does not is named and stops the reading; (3) such trades are at most 12 % of the list (8.3 % seen on grid 500); (4) the share that ends at the stop within 3 points of 61.7 % on the paired trades. The dollars at the stop are gate (d), not this one.
- (d) Loss at the stop in % of the deposit: mean and worst, in the model and through the real book. **Mean above 1.5 % of the deposit where 1 % was planned → the stop does not hold what the size assumes, and every ratio is read with the measured loss, not the planned one.**
- (e) Exits through the real book: unknown ≤ 5 %, they keep the model price and are counted. `book walk` reads `how` 34 as a resting exit. A lot that left in several pieces has a real price only with the engine's `fills-parts.tsv`; this binary does not write it, so the 54 cells `h` / `rp` have no real-book number from this pass, and the few capped targets that then stopped (3 of 397 on grid 0 of MAIN 3) count as unknown. The 54 cells and MAIN 3 are passed once more with a binary that writes the pieces and changes nothing else (`fills.tsv` of these cells byte-equal to this run's, else that pass is not read): the same trades, one more table, no new trial.
A failed gate = no reading.

## 5. Reading, written before the run
- Unit: $ on one 500 $ deposit, sum of the four grids / 4; band of 3-day blocks, all grids inside, 4 000 draws; the band widened over all cells of the run and the rows of § 2 stands in the same line. **Longs and shorts are two strategies**: the label goes to a side, the sum is a reference line.
- Label of a main question: band above 0 → «the engine repeats the look» (never «earns»: seen days); across 0 → «not visible», with the 2.8 SE beside; below 0 → «loses».
- **Profit against risk:** mean win / mean loss in risks and share of wins, both. Below 1 → «планку 1 к 1 не проходит», whatever the dollars.
- **His bar (В-369).** A side of a cell is brought to him as a candidate if all hold: the widened band is above 0 (for the 1 % stop about +390 $ on a side = 0.4 of the risk a trade; the look has 0.29 for shorts, 0.12 for longs); the ratio is ≥ 1.5; without its best 3 coins it is above 0; its neighbours in stop (and target, where there is one) have the same sign. **The ten best trades are printed as a share and do not reject:** a short stop with few large wins is what he described («убожеском винрейте»), and such a rule lives on few trades by design. If the rest without them is below 0, the first sentence says «всё заработали 10 сделок из N», and he decides. The leg of 90 % of wins cannot be reached here (no stop of 0.3 – 2 % has more than 50 % in the look): it is not tested by this run, and the sentence «таких сделок здесь нет» is said only of the first leg. Expected: no cell passes.
- **«в ЛЮБОМ случае ослабить убыток»:** mean loss in risks, `s` against `b`; losers at −1 R or worse / between −1 and −0.5 / better than −0.5; and what it cost: trades ≥ 3 R in `b` that `s` cut below 1 R, count and $.
- Waiting in a loss (В-363): seconds in minus, mean, median, 95 %, longest, for wins and losses; a form whose gain over `b` comes from positions held in minus past a MACD break says so in its first sentence. МПП / МПУ in risks for every cell.
- Beside, decide nothing: months GMT+4, without the best 3 coins, drawdown, refused and cut positions, `planned` against `capped`.
No verdict on the strategy follows from this run.

## 6. After it
MAIN 1 above 0 → the led form goes onto the entry with the blow (`bs=f`, `t3/tk1125-blow-follow`) and onto the distance rule. Across 0 → which vessel moved is read from the losers' and winners' tables (small minuses shrank, large wins cut?) and the next form comes from there. All of E1 below his bar → the next search leaves this entry (his advice: «искать взлом рынка в другом месте»), the engine keys stay.

## 7. Trials and speed
At most 300 cells × 4 grids after 48 rows of the look and thousands of cells before on the same days. Three main questions, Holm beside, decides nothing. Engine: 36 s + 0.75 s a cell a grid ≈ 4.5 min a grid, 18 min for four. The book from the store on srv by `book walk` / `book read` (Rust). The seven base rows add 5 seconds a grid; the trials of PS-1464 count here.

## 8. Drop basis
| rule | whose | checked on his cases | removes |
|---|---|---|---|
| stop 1 % in the main cells | ours, from the look (one peak of eight) | no | 65 % of the trades end at it or in minus |
| blow 4 %, bounce 2 % | ours / his idea («когда откат пошел») | no | see `blow-entry-prereg.md` § 8 |
| first rung only on the ladder | ours: a risk per position needs one entry | no | rungs 2 and deeper |
| one deposit, first come first served | 500 $ his, the order ours | — | printed: refused, cut |
| LYN out | his | — | one coin |
| ten best trades | ours | — | rejects nothing (label) |
| widened band | ours | — | cells, not trades; the family = all cells and sides of the run + the 24 side rows of § 2 (sup-t of those alone 3.0) |
| volume cap (`fc=100`), coin list and armed hours, one blow a minute | ours, the engine's | no | see `blow-entry-prereg.md` § 8 |
