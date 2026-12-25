# TK-1125 / H-581, verifier: a sell limit that already stands when the entry fills

Branch `t3/tk1125-exit-ahead` @ 1af1b46bc750d1209221908678dd725a572739c0, page `kb/task/TK-1125/exit-ahead.md`. 26.12.2026. Seen days 1 Oct - 18 Dec 2026, $ of one 500 $ deposit, a mean of four grids unless said.

**RETURN, texts only. The $ are right and need no rerun; the headline says the opposite of its own per-order file.**
1. **The losing lots ARE cut.** Pre-sent best row at 4 ms: live's 179 losing lots a grid go -1 002 -> **-101 $**, 60 of them turn to plus. The new minuses come from **228 orders a grid that never fill**: -381 $ net, -534 $ of minuses.
2. **8 ms holds in sign, not in size.** On the engine's own 8 ms orders (grid 0) live is 504 $, the same row 445 $ (-59, band -335 .. +213), not 297 against 567.
3. **The take sent 4 ms after the fill has no lead over live** once the ms of its arrival does not pay: 906 $ (+2.5 %) and 926 $ (half move) against 949.

- Scope vs owner words: «где купить в конце палки так чтобы ебало себе не сломать если что» - the look answers exactly this, no extra run or page. The answer he would get («does not cut the losing lots») is wrong as worded: the lots are cut, a second trade eats it.
- Speed first: no engine turn; stored lots and the tick store, own reader, 4 threads: 28 s (four grids, 29 rows, 17 conditions) + 12 s + 13 s; minutes only while another engine run held the 8 cores.

## How
Own Rust `kb/task/TK-1125/exit-ahead-verify/eav.rs` (plain `rustc`, no crate of the project, own `.tk` decoder, orders built from `blow-orders.tsv` + `lots.tsv`, not from the branch's `orders.tsv`). Three inputs, outputs beside it: `a` the stored 4 ms cell on four grids; `b` the engine's own 8 ms cell (1808 of `reject/runs.tgz`, exits of `life-flight-verify/walk-8-grid0`), grid 0; `c` the 4 ms twin read as `b`: live 943 / -1 012 / 52, the stored list has 942, so `b` stands on the same footing.

## 1. CI
GC success, Quality success, both on 1af1b46bc.

## 2. The numbers
| $ / minuses / fall | page | mine |
|---|---|---|
| live | 949 / -1 002 / 52 | 949 / -1 002 / 52 |
| take 2 ms, +2.5 % | 1 224 / -681 / 42 | 1 224 / -681 / 42 |
| take 4 ms, +2.5 % | 1 047 / -743 / 42 | 1 047 / -743 / 42 |
| pre-sent best | 1 254 / -1 198 / 52 | 1 254 / -1 198 / 52 |
| of it with no buy yet | +654 | +654 |
| 8 ms: live, take, pre-sent | 567, 459, 297 | 567, 459, 297 |

Also equal: 1 625 of 1 625 lots matched, 27 refused, 1 866 never filled, all 29 rows I redid at 4 ms, months, long side, the evening of 23.10 (live 997, pre-sent 1 260), stands 368 of 406, 122 / 228 / 77, market close 954, coarse 1 292 / 818 / 1 767, 696 fills under 8 ms, 348 and 528 lots gone, bands within 15 $.

**Where the pre-sent row's $ come from** (mine and `store-per-order.tsv` agree):

| | live $ | row $ | minuses in the row |
|---|---|---|---|
| live's losing lots, 179 a grid | -1 002 | **-101** | -653 |
| live's winning lots | 1 950 | 1 736 | -12 |
| orders never filled, sold: 228 | 0 | **-381** | **-534** |
| sum | 949 | 1 254 | -1 198 |

So the «654 $ of sells with no buy» are +1 035 $ on 122 orders that fill later and -381 $ on 228 that never do. Attack (f) reads «live's losers +520 $»: the code counts every order with `live <= 0`, a never-filled one has 0 (`looks/src/exit_ahead/tables.rs`, `attack`). True: losers +901, never filled -381, winners -461 and +246; the sum is the same +305.

## 3. The 8 ms and 20 ms columns
- The page's sentence is unclear: a lot that never fills has **no** result (0 $). The stored result is kept by the lots that fill **later**: 348 at 8 ms (278 $ of live's 567), 304 at 20 ms.
- **A gift to live.** Grid 0, 92 refilled lots: the engine fills 53 at that price for 153 $ where the page keeps 187; 39 more (130 $) have no engine lot at that price. Live, grid 0: page's way 565, engine 504 (`life-flight.md`: 105 %, 525 $, four grids).
- **A penalty to the pre-sent rows.** The orders the page drops become sells with no cover: 303 $ by the page's way, 445 $ on the engine's orders (grid 0). The engine also sends a new order after a reject; the page calls it dead.

| 8 ms, grid 0, engine's orders | $ | minuses | fall | to live, 95 % |
|---|---|---|---|---|
| live | 504 | -1 025 | 47 | |
| pre-sent back 1 %, half move | 445 | -1 407 | 81 | -59 [-335 .. +213] |
| pre-sent back 0.3 %, half move | 503 | -1 289 | 70 | -1 [-275 .. +266] |
| take +3 % | 409 | -948 | 53 | -95 [-293 .. +69] |
| take +2.5 % | 386 | -908 | 48 | -118 [-315 .. +54] |

- «Every row is below live at 8 ms» stands: 0 rows above in six ways to move the fill (page's; arrival ms dead; no reject; reject by the last buy print; late lots gone; unfilled die at once) and 0 on the engine's orders. The size does not: the best pre-sent rows equal live there. 20 ms: 0 above in the same six ways.
- At 8 ms the losing lots are still cut (-1 025 -> -440 $); 241 never-filled orders cost -467 $.

## 4. Order inside one ms
- Right: our fill's print and all before it never pay the take; the taker's side; one full step beyond.
- **Not against us: the ms of arrival.** `Sell::filled_by` pays from `p.t >= stand`. The engine's own orders never fill in their arrival ms (0 of 1 325 on grid 0, 363 in the next 1 - 3 ms).
- **Not against us: the stop's ms.** `until = t_out - f` is the ms in which the stop's price prints, and it still pays the take.

| $ at 4 ms of flight | page | arrival ms dead | stop's ms dead | both |
|---|---|---|---|---|
| take 2 ms, +2.5 % | 1 224 | 1 145 | 1 207 | 1 111 |
| take 4 ms, +2.5 % | 1 047 | 906 | 952 | 897 |
| take 4 ms, half move | 1 027 | 926 | 966 | 926 |
| pre-sent best | 1 254 | 1 175 | 1 254 | 1 175 |

The minuses of the 4 ms take stay cut (-803 against -1 002). The truth lies between the columns: the tape has whole ms.

## 5. Texts to fix, one pass
1. Headline -> «**Partly: it cuts the losing lots (-1 002 -> -101 $ a grid, 60 of 179 turn to plus), but the same sell is hit on 228 orders a grid that never fill and loses 381 $ there. The account's minuses grow to -1 198 $, and at 8 ms of flight no row beats live.**»
2. «654 $ is sells with no buy» -> add «: +1 035 $ on 122 orders filled later, -381 $ on 228 never filled».
3. «The minuses grow ... the thing asked for does not happen» -> «The lots' own minuses fall (-1 002 -> -653 $); sells with no lot add -534 $, cut winners -12 $: -1 198 $ in all, the fall stays 52 $.»
4. «A take sent after the fill does cut minuses (-681 $ at 2 ms, -743 $ at 4 ms)» -> add «both at +2.5 %; at 4 ms its $ are not above live if the arrival ms does not pay (906 against 949)». The Answer table shows the other 4 ms row (-851).
5. (a): state the two rules of § 4 and their table.
6. (a): «stands 91 % (`raw-rows.md`, `raw-modes.md`)» -> the 91 % is in `raw-stands.md`, which is not in the branch: add the file.
7. (d): «(348 lots never fill at 8 ms, 528 at 20 ms; the lot keeps its stored result, an approximation)» -> «(348 lots never fill at 8 ms, 528 at 20 ms, and have no result; the 348 and 304 that fill later keep their stored one)».
8. (d): «every one of the 30 rows is below live» -> add «22 different rows there: the 2, 4 and 8 ms takes are one row at 8 ms. On the engine's own 8 ms orders (grid 0) live 504, this row 445, back 0.3 % 503: not worse beyond noise». Its 297 in the Answer table needs the same note.
9. (f): «live's losers +520 $» -> «live's losers +901 $, orders never filled -381 $»; the same column in `store-attack.md` and `raw-attack.md` holds both for the pre-sent rows: rename it or split it.
10. «Rows looked at: mine 31 named» -> «30 and live»; the coordinator's 60 and «7 of them the same» have no source in the branch: name it.
11. Development paths, «Why it does not cut losers» -> «Why the account's minuses do not fall though the losers' do»; add the path: what tells, when the sell goes out, that the order will not fill (228 orders, -381 $).
12. Card TK-1125, H-581 line: the headline of item 1. «Not checked»: drop «no verifier reading yet».

## Not checked
- The raw-trade tables: the cut files are gone from srv, not fetched again. The row «stop to entry», the parts of the print's size (b), concentration (e).
- The engine's 8 ms on the other three grids (their walked lots are not kept). 15 of its lots have no book: charged 90 bps past the tape.
