# TK-1125: the working line, one rule at a time (PS-1482) — MAIN 2, the timer, the map (22.12.2026)

Every number here is at 50 / 100 ms (the flight of the order / the delay of an exit) and at the rule that takes an order back in flight. В-372 makes 4 ms the headline (PS-1483 – PS-1485), so this note is a map of the old base.

**Correction 23.12.2026: the real prices below are too good, use this table.** The walk sold stops into a book older than the crash (PS-1488); the price is now cut at the tape's last print. Source: verifier, `docs/research/reviews/tk1125-verifier-2026-12-22-stale-book.md` § 5. 15 cells, 50 / 100 ms, one deposit of 500 $:

| cell | told below | **cut** | next book | cut less base | word |
|---|---|---|---|---|---|
| M0 | +337 | **+312** [72..567] | +359 | | |
| L0 | +354 | **+337** [110..586] | +360 | | |
| S1 `ml` 50 | +320 | **+291** | +314 | -21 | same |
| S2 `ml` 250 | +407 | **+376** | +395 | +63 [29..103] | same |
| S3 `ml` 500 | +430 | **+394** | +387 | +82 [9..172] | same |
| Q1 quiet 15 s | +291 | **+250** | +322 | -63 [-192..39] | «не стоит» becomes **«не видно»** |
| Q2 quiet 5 s | +689 | **+635** | +702 | +323 | same |
| Q3 quiet 1 s | +581 | **+508** (drawdown 113) | +611 | +196 [-66..503] | same |
| W1 order's life | +291 | **+261** | +311 | -51 | same |
| R1 stop 0.20 | +321 | **+276** | +334 | -36 | same |
| R2 stop 0.30 | +333 | **+310** | +354 | -2 | same |
| R3 stop 0.35 | +298 | **+281** | +319 | -32 | same |
| B1 bounce 1 % | +292 | **+240** | +271 | -73 | same |
| B2 bounce 3 % | +255 | **+240** | +266 | -73 | same |
| LQ3 (less L0) | +835 | **+773** | +834 | +435 | same |

MAIN 2 stays «не видно»: by the MACD -4 [-13..3]; by the stop, beside, +67 [34..106] (next book +39 [1..81]). The two other deposit rows of the timer's section need the same cut and are not counted. At 4 ms the old real prices were wrong by far more; the repaired ones are in `line-late.md` and `line-border.md`.

Protocol: `macd-exit/line-check-prereg.md` (branch `t3/tk1125-line-check`), critic `docs/research/reviews/tk1125-critic-2026-12-22-line-check-prereg.md`. MAIN 1 (the late order) is another executor's. No verdict here. Owner: «пока продолжай покать перекапывать» · «перепроверь спеку заодно» · «таймер мне совсем не нравится» · «просадки нет. почему метрики не написал основные?» · «проверь еще с ебаным шагом цены монеты».

## What was run

- Engine `/data/tk1125/risk-reward/bin/parts` (md5 ab7af90e…), contexts and blocks of PS-1476, 1 Oct – 18 Dec, 4 grids, 15 cells (13 on M `q-be5-w1000-bb2`, 2 on L `q-be4-w1000`), one key changed a cell (`tools/p42/tk1125/line_cells.py`, `run-line.sh`). Every key was accepted; grid 0 parsed dry first. rc 0; wall 58 / 52 / 54 / 53 s a grid (p0 / p500 / p250 / p750).
- Cell files md5: p0 b28dc793, p250 4e4241eb, p500 ff1de4ba, p750 e78e718e. `fills.tsv` md5: 93c1b24f, d379812d, bfc09fca, d62ca05a.
- LYNUSDT is out of the run (§ 4). Its own row: a second pass with that coin alone (`run-lyn/`, `line-res-lyn.tsv`), model price, no deposit rule.
- Real price: `book walk` over the new fills, `--discard` (the binary of the elsewhere read, md5 ae87364b), walk.tsv md5 8a3172c3; 2 s, the hours were in the store.
- Table: `alpha-wickentry book line` (`src/wickentry/book/line.rs`, this branch, binary md5 7bba2eae), `read-line.sh`, 33 – 36 s. Outputs: `macd-exit/line-res-{gates,table,main2,timer,months,lyn}.tsv`.

## Gates (§ 5), all passed

- (a) M0 = stored cell 61: 1085 / 1085 lots; L0 = stored cell 12: 1588 / 1588 (coin, side, times, prices, net $, four grids).
- (b) rc 0, 15 cells a grid.
- (c) unknown books 1.3 – 1.8 % of exits a cell; an unknown one = model less the mean of the worst quarter of the gaps of its volume band.
- (d) S1 – S3: 0 of 1085 entries differ; 0 exits moved against `ml`; 0 of 523 stops sold before the print at the stop + `ml`. The MACD's trigger time is not in the run's output, so for MACD exits the reader checks the direction only. Exits that did not move: 16 % / 6 % / 1 %.
- Exits on the raw tape were checked by the verifier for grid 0 only: all 271 lots sold at the first print of our side after the delay, at 50 / 100 / 250 / 500 ms.
- The first read stopped on (d): the reader skipped prints in the fill's own millisecond. Fixed in the reader, re-run.

## Choices of the reader (not in § 4 – § 6)

- The 500 $ deposit is given at the fill, to a lot that fits; an order standing in the book holds nothing. The protocol says «first come» and leaves this open (see the timer).
- A lot is told apart by grid, coin, side and fill millisecond, not price: two lots of one coin filled in one millisecond share their tape marks. The verifier counts 4 LQ3 lots dropped wrongly by it (+481 → +479 $). Not changed here.
- L cells: 5 % is read at the bounce print from the tick store (2070 lots dropped over L0 and LQ3, none without the mark); the deposit is granted anew after the filter.
- Drawdown = mean of the four grids' falls (worst grid beside). Sharpe = daily, GMT+4 days 1 Oct – 18 Dec, empty days 0, × √365, mean of grids. Worst chain = lots of one coin and side entered within 10 minutes of the first of them.
- «Coarse» = day's price step over the entry price > 0.05 %; the step is `blowlist::grid_step` of the day's prints. The first read took the common divisor of the day's first prints, which a settlement print made 10 times finer on six coin-days (verifier).
- «Added» fill = in the cell and not in the base (same grid, coin, side, entry time); its class = the last fill of that coin and side within 60 s before it.

## Main table, real price, both sides ($ on the 500 $ deposit; deposit % = $ / 5)

| cell | $ (%) [3-day band] | trades | win % | win / loss | PF | drawdown $ (worst grid) | Sharpe | worst $ | worst chain $ (lots) | $ without ten best | МПП / МПУ median % |
|---|---|---|---|---|---|---|---|---|---|---|---|
| M0 base | +337 (67) [98..613] | 267 | 48.5 | 1.61 | 1.51 | 45 (57) | 5.1 | −18 | −32 (3) | 92 | 2.33 / −1.70 |
| L0 base (5 %+) | +354 (71) [126..621] | 226 | 52.3 | 1.54 | 1.68 | 40 (45) | 5.7 | −15 | −13 (2) | 134 | 2.45 / −1.65 |

M0 model: +377 (75 %) [123..674]. Long +244 [46..520] (132 trades), short +93 [−89..287] (136). Months (M0, real): October +222, November +51, December +63. The lots with a coarse step are 33 a grid and hold +14 $: without them M0 is +322 (Q3: 44 lots, +562 without them). LYNUSDT alone, model, no deposit: M0 24 trades a grid, −91 $ (−18 %); L0 at 5 %+ at the bounce print 18, −57 $; LQ3 44, −92 $.

## The map: cell − base, real price, both sides

| constant (base → cell) | $ of the cell | 2.8 SE | difference [band] | trades | drawdown | worst chain | word (§ 6) |
|---|---|---|---|---|---|---|---|
| `ml` 100 → 50 | +320 | 35 | −17 [−44..4] | 267 | 45 | −29 | не стоит |
| `ml` 100 → 250 | +407 | 49 | +70 [38..106] | 267 | 39 | −34 | не стоит |
| `ml` 100 → 500 | +430 | 114 | +93 [20..177] | 267 | 39 | −37 | не видно |
| quiet 60 s → 15 s | +291 | 160 | −46 [−164..62] | 337 | 78 | −65 (11) | не стоит |
| quiet 60 s → 5 s | +689 | 805 | +352 [−80..1039] | 381 | 82 | −46 (6) | не видно |
| quiet 60 s → 1 s | +581 | 475 | +244 [−39..620] | 438 | 95 | −79 (17) | не видно |
| order's life 6/52/21 → 12/104/42 | +291 | 113 | −45 [−124..33] | 312 | 56 | −46 | не стоит |
| stop 0.25 → 0.20 of the blow | +321 | 105 | −16 [−92..55] | 267 | 60 | −38 | не стоит |
| stop 0.25 → 0.30 | +333 | 154 | −4 [−99..115] | 268 | 40 | −28 | не стоит |
| stop 0.25 → 0.35 | +298 | 120 | −38 [−128..41] | 269 | 37 | −25 | не стоит |
| bounce 2 → 1 % | +292 | 352 | −45 [−307..187] | 381 | 61 | −39 | не видно |
| bounce 2 → 3 % | +255 | 193 | −82 [−220..47] | 176 | 77 | −14 | не видно |
| L: quiet 60 s → 1 s | +835 | 1064 | +481 [−60..1395] | 419 | 92 | −40 (11) | не видно |

- Band above zero: `ml` 250 and 500 (a later sale is better on these days; § 6 has no word for that, the rule gives «не стоит» / «не видно»).
- Long and short apart: `line-res-table.tsv`. The one «стоит на ней» in any row is S1 (`ml` 50) short: −18 [−32..−6].

## MAIN 2: S2 (250 ms) − base on M, the two ways of leaving apart

| lots that leave this way in both rows (trades a grid) | base $ | S2 $ | 2.8 SE | difference [band], real | model |
|---|---|---|---|---|---|
| by the MACD (137.5) | +972 | +970 | 12 | −2 [−11..6] | −3 [−9..3] |
| by the stop (129.75), beside | −635 | −563 | 51 | +72 [39..109] | +55 [25..88] |

By the registered rule: **«не видно»** (the MACD band is across zero). Long −3 [−9..3], short +1 [−4..5]. S1 short on the MACD lots reads −2 [−4..−0.2].

## The timer: Q3 (quiet 1 s) − base on M

Difference +244 $ [−39..620], 2.8 SE 475 (model +305 [−31..784]). The band is across zero, so by the registered rule **the minute stays, «ours, not proven»**. Beside: drawdown 95 $ against 45; worst trade −30 $ against −18; worst chain −79 $ (17 lots) against −32 (3).

| fills, real, both sides | trades a grid | $ |
|---|---|---|
| added: after our own stop | 108.75 | +156 |
| added: after another exit | 19.25 | +88 |
| added: the earlier lot still open | 12.25 | −20 |
| added: no fill before | 35.25 | +12 |
| lost (in the base, not in Q3) | 4.25 | −22 |

The classes give +258 against the difference of +244: the other −14 $ were not split. Months of Q3: October +516, November +61, December +4 (base +222 / +51 / +63).

The +244 $ rests on few trades, one day and on who holds the deposit (the verifier's count, `docs/research/reviews/tk1125-verifier-2026-12-22-line-run.md`; real price, $ a grid): 23 October alone is +134, without the two best coins (of IRYS +114, Q +106, AIN +81) the difference is +24, and when a sent order holds the deposit it is +130.

| who holds the 500 $ | M0 $ | Q3 $ (drawdown) | Q3 − M0 | Q2 − M0 | Q1 − M0 |
|---|---|---|---|---|---|
| the fill (this note) | +337 | +581 (95) | +244 [−46..611] | +352 [−90..1015] | −46 [−163..61] |
| every sent order, its own size | +346 | +477 (89) | +130 [−36..331] | +253 [−79..770] | −62 [−177..46] |
| the first order sent, alone | +314 | +443 (70) | +130 [−85..417] | +209 [−117..733] | −66 [−180..43] |

The timer's answer is the same in all three. Q1's «не стоит» is not firm: it reads «не видно» in the other two accounts and in 3 of 40 seeds of the reader's band.

## Speed

15 cells: 52 – 58 s a grid (measured) against 252 – 353 s for 64 cells in PS-1476.

## Next

The verifier; the page of § 1 takes the words above; MAIN 1 from the other executor.
