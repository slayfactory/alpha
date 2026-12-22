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

# Re-check @ d31ca62039c637e9f187453489da20b327c02190 (22.12.2026)

**Verdict: LAND for this head.** But it does not merge as it stands: two files collide with `t3/tk1125-new-list`, so a merge commit comes first and that new head needs its own CI and LAND (§ R5). Diff since 901182a3b: two commits, five files. GC and Quality green; the six committed tables equal `/data/tk1125/line/out/` by md5, the binary is 7bba2eae as the note says.

## R1. The price step
- Cause as found: `day_tick` (common divisor) is replaced by `blowlist::grid_step` over the whole day. The test puts one settlement print off a grid of 0.00001 and shows both: the divisor 0.000001, the step 0.00001; it also holds the 0.05 % edge and the empty day.
- My own step (coarsest of 1 / 2 / 5 × 10^k that 80 % of the prints stand on, from the raw tape) equals the day table on 152 of 152 coin-days with a fill.
- The six coin-days are right as those that cross the 0.05 % bar (AGT 20790; AKE 20781, 20783, 20785; BULLA 20773, 20775). The divisor itself was too fine on 24 coin-days, by 2, 10 or 20 times. The note's «10 times finer on six coin-days» is my own short wording; exact: «2 – 20 times finer on 24 coin-days, six of them cross 0.05 %». Not a reason to return.
- All 45 real rows recounted: M0 33.25 lots, +322.41 $ without them; Q3 43.75, +562.04; L0 29.25, +349.16. Equal to the file within 0.003 $, LQ3 apart (§ R3). No lot stands on the edge itself.
- **Nothing else moved:** of the table's 90 rows, only `coarse_trades`, `no_coarse_usd` and `no_coarse_usd_pct` changed (86 rows). `gates`, `main2`, `timer`, `months` are not in the diff.

## R2. LYN on L
L0 18.25 lots, −56.68 $: equal to mine. LQ3 43.5 lots, −92.07 $: right, and my 42.75 of the first round was three lots short (their price did not join in my script). The M rows are unchanged.

## R3. The key without a price
Named in «Choices of the reader» and left in the code. Of the 21 064 lots of the 15 cells 20 pairs share a key, 16 in LQ3 and 4 in Q3; with the price in the key none does. Q3 has no 5 % filter, and its rows equal mine. In LQ3 4 lots over four grids are dropped wrongly: the sum 835.2 → 832.7 $, trades 419.25 → 420.25, the difference to L0 +481.2 → +478.8 [−67..1303]. **No word moves**, LQ3 stays «не видно». The note's «+481 → +479 $» is that difference, not the sum; one word would say it.

## R4. The owed sentences
All in: who holds the 500 $ with the three rows, the +244 $ on 23 October and three coins, Q1 not firm, exits on the tape for grid 0 only, coarse lots 33 with +14 $, LYN's rows. The numbers equal this record. New on top: every number is at 50 / 100 ms and the order taken back in flight; true.

## R5. The merge with `t3/tk1125-new-list` 6ab2ead04
- `book/mod.rs`: yes, only two added blocks from this side, the variant `Line` (33 lines) and its arm (27 lines), nothing removed. But git weaves them into `Elsewhere` in four hunks: «keep both sides» hunk by hunk gives code that does not parse (tried). Put each block whole after its neighbour: 60 lines added, none removed, it parses.
- **`book/rings.rs` collides too:** `mod line;` beside `mod elsewhere;`, keep both.
- `blow.rs` has the same word in both and merges by itself. No function that `line.rs` calls has another signature there. The merged head's CI is the gate; I did not build it.
- `tools/land.sh` stops on the conflict, and the LAND below does not carry over a merge of master (Rust paths after it).

## R6. `src/wickentry/liquidity.rs:440` on master
- **Yes, the same fault, and only labels.** `day_tick` there feeds `tick_pct` and the jumps in ticks (`jmed_tk_*`, `jp90_tk_*`). They go to `lots-turnover.tsv`, `coins.tsv`, `curve.tsv` and the tables of `kb/task/TK-1125/liquidity/`; no engine code reads them (`fillreal.rs` takes only `quantile` from the module). No fill, stop, exit or $ of a trade depends on it.
- Size: 215 of 1 681 lots on 42 coin-days (BULLA 82, AGT 65, AKE 45, others 23) carry a step 2 – 20 times too fine; 50 lots have no day row and are unknown. Two rows of its README move: `tick_pct` ≥ 0.01 % labels 957 lots, not 790; ≥ 0.02 % 588, not 469. LYNUSDT: 0 lots touched, so what it says about LYN stands.
- **Repair, one line, `liquidity.rs:440`:** `grid_step` of `tape.slice(day * DAY_MS, (day + 1) * DAY_MS, day * DAY_MS)` / 1e8, NaN when the slice is not ok or the step is 0, in place of `tape.day_tick(day)`; then the module's read again.
- The root is `tick_of` (`src/wickwalk/tape.rs:257`), and **the engine itself uses it** when the context has no `ticks.tsv` (`retune/driver.rs:1499`, also `run.rs:1891`, `gridrun.rs:266`): «beyond the price» means more than half a tick. Checked on the working line: 111 different fills on the 24 coin-days with a wrong divisor, 0 of them lack a print half a true step beyond the price. So no fill of these 15 cells moves. Not checked: orders set off the extreme (`bo`, rounded to the tick), and other runs.

Scope vs owner words: «проверь еще с ебаным шагом цены монеты» - the column is right now, coarse lots hold +14 of +337 $; «перепроверь спеку заодно» - all words stand.
Speed first: stored runs and the tick store, scripts of 1 – 47 s, no engine, no build.

LAND t3/tk1125-line-run d31ca62039c637e9f187453489da20b327c02190
