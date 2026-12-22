# TK-1125 verifier: `t3/tk1125-line-run` (22.12.2026)

Head `901182a3b55c494545525f7607c3b518d12ba8d6`, base master 7577d09db, 15 files, +2 106 −1. Protocol PS-1482 (`line-check-prereg.md`, equal to the Chronicle's text, registered 15:30 UTC; the cell files are of 15:35). **Verdict: RETURN**, for two wrong numbers beside the answers and one silent choice (§ 1). The answers hold: MAIN 2, the timer, all 13 words and the run itself equal my own count.

No verdict on the money, that is the critic's.

## 1. To repair (a new read, 33 s; no run)
1. **The price step.** `line.rs` (`tape_facts`) takes `day_tick`, the common divisor of the day's first 200 000 prints. A settlement print off the grid makes it 10 times too fine; `blowlist::grid_step` was written for this. On six coin-days (AGT 20790; AKE 20781, 20783, 20785; BULLA 20773, 20775) 99.4 – 100 % of the prints stand on the coarser step and only half on twice that step, so the coarser one is the true one.

| M0, real, a grid | the file | the true step |
|---|---|---|
| lots above 0.05 % | 25.5 | 33.25 |
| their $ | +0.2 | +14.5 |
| $ without them | +336.7 | +322.4 |

   «They sum to about 0» in the note is wrong; `coarse_trades` and `no_coarse_usd` of `line-res-table.tsv` are off in nearly every row (Q3: 34.0 lots → 43.75; +579 $ → +562). Repair: `grid_step` over the day's prices, or the day table's `step_e8`. No other column moves.
2. **LYN on L.** «L0 27, −128 $» counts the blows of 4 – 5 % too, which L does not trade: `lyn_lines` has no 5 % filter. With 5 % and more at the order's mark L0 has 18.25 lots, −57 $; LQ3 42.75 lots, −92 $ instead of 60.25, −160 $. M0 (24.25 lots, −91.4 $) is right.
3. **Who holds the 500 $.** The reader gives the money at the fill, to a lot that fits; an order in the book holds nothing. The protocol says «first come» and leaves it open, the critic's counts used the first order sent, and the note does not say which. It matters for the short quiet:

| who holds the deposit | M0 $ | Q3 $ (drawdown) | Q3 − M0 | Q2 − M0 | Q1 − M0 |
|---|---|---|---|---|---|
| the fill (the reader) | +337 | +581 (95) | +244 [−46..611] | +352 [−90..1015] | −46 [−163..61] |
| every sent order holds its own size | +346 | +477 (89) | +130 [−36..331] | +253 [−79..770] | −62 [−177..46] |
| the first order sent, alone | +314 | +443 (70) | +130 [−85..417] | +209 [−117..733] | −66 [−180..43] |

   About half of the +244 $ needs orders that hold no money. The timer's answer is the same in all three. Q1's «не стоит» is not firm: it turns to «не видно» in both other accounts, and in 3 of 40 seeds of the reader's own. One sentence and these rows into the note.
4. Small: the reader's `Key` has no price, so two lots of one coin and side filled in one millisecond share their marks. Only LQ3 moves: 4 lots dropped wrongly, +481 → +479 $, 419.25 → 420.25 trades. Put the entry price into the key.

## 2. The engine's line and the run
- `blow.rs`: `fn max_1s` became `pub(crate) fn max_1s`, one word of visibility; nothing in the engine's path changes. The run used the stored binary ab7af90e, as registered.
- Base cells against the stored run of PS-1476, as text: `fills`, `blow-orders`, `rr-lots` of cells 61 and 12 on four grids, 24 of 24 equal.
- `t_order_ms` is not used by the new reader; no 50 ms are added anywhere. Order less bounce is 50 ms in all 62 532 orders.

## 3. The cells
Each string against its base, key by key, four grids: M and L equal the stored strings with all their columns. S1 – S3 `ml` 50 / 250 / 500, Q1 – Q3 and LQ3 `bq` 15000 / 5000 / 1000, W1 `wf=12;ws=104;wg=42`, R1 – R3 `rs` 0.2 / 0.3 / 0.35, B1 / B2 `bb` 1 / 3, and nothing else. Between the grids only `mo` changes.

Late exits on the raw tape, grid 0: for all 271 lots one signal time explains the four exits at 50 / 100 / 250 / 500 ms (142 by the MACD, 129 by the stop), each sold at the first print of our side after the delay. In 129 of 129 stops that signal is the first print at the stop.

## 4. The numbers
Own code from `fills`, `blow-orders`, `walk.tsv` and the day volumes; the 5 % mark from my own tape reader.
- 15 cells × long / short / all at the real price: $, trades, win share, profit factor, drawdown (mean and worst grid), Sharpe, worst trade equal; the chain, $ without the ten best, median MFE / MAE equal for both sides together. Off: § 1 and rounding of 0.002 $. Bands within a few $ (other draws); 13 of 13 words equal.
- 5 % at the bounce print: M's blows are 5 % at their own print already; L: 2 066 lots under it by my mark, 2 070 in the file (the 4 of § 1.4).
- **MAIN 2**: 267.25 lots a grid stand in both rows and none changes its way out. By the MACD 137.5 lots: +971.7 → +969.7 $, −2.0 [−11..6]. By the stop 129.75: +71.6 [37..108]. «не видно» is right.
- **The timer**: +244.4 $ [−46..611]; classes 108.75 / 19.25 / 12.25 / 35.25 lots with +156.4 / +87.7 / −19.8 / +12.3 $, lost 4.25 lots with 22.2 $; drawdown 95 against 45. The open −14 $: 7 lots a grid that both rows hold but with another stop or size, nearly all IRYSUSDT (−18 $).

**Is the +244 $ a few trades or one day? Yes.**

| part | $ a grid |
|---|---|
| three coins: IRYS, Q, AIN | +114, +106, +81 = +301, more than the whole |
| the difference without the best two coins | +24 |
| 23 October alone (IRYS only) | +134 |
| the difference without the best two days | +50 |
| five best added trades of 179 | +280 |
| the ten best left out of each row | +120 against +92: +28 |
| added trades by month, October / November / December | +286 / +10 / −59 |

The minute stays by the rule. This belongs beside the row in the note.

## 5. Labels and deviations
- Every word follows § 6 by its text. «не стоит» for `ml` 250 stands on a band wholly above zero [38..106]; the note says so itself. «стоит на ней» only for S1 short, as the note says.
- Gate (d): the first read (binary of 15:54 UTC) stopped on it, repaired 15:58, passed 16:06. The repair is right: 11 of 129 stops have their first print at the stop in the fill's own millisecond. It touches the gate only, no $. The reader's tables did not exist before; the walk's own log held sums by cell from 15:44.
- L read again at the bounce: asked by § 1 row 2 of the protocol, in the first commit (15:43 UTC), before the walk.
- LYN is in no sum: 0 rows in the four runs' fills; named in «What was run» and under the main table as outside, model price, no deposit.
- «Holm beside» (§ 7) needs MAIN 1 too; owed when both notes are in. The note's map, MAIN 2 and timer tables give $ without the % of the deposit; the files have it.

## 6. Code, tests, merge
- GC and Quality green on the head. 12 tests of the parts; none for the 5 % filter with the deposit granted anew, MAIN 2's pairs or LYN's rows (my recount covers them here).
- `line_cells.py` edits strings, it computes nothing. No new `allow`. Merge with master clean, `kb.py check` on it 0 errors. Against the sister branches it collides: `book/mod.rs` with `t3/tk1125-new-list`, `book/rings.rs` with `t3/tk1125-line-late`; whoever lands second merges master first and keeps both sides.

Scope vs owner words: «перепроверь спеку заодно» and «не забывай проверять себя в спеке на хуйню»: each constant has its word, 13 of 13 confirmed; «таймер мне совсем не нравится»: the minute is tested down to 1 s and stays unproven, not proven; the price step he asked for («проверь еще с ебаным шагом цены монеты») is the column that is wrong.
Speed first: 15 cells in 52 – 58 s a grid, the read 33 s; the repair needs only the read.

RETURN t3/tk1125-line-run 901182a3b55c494545525f7607c3b518d12ba8d6
