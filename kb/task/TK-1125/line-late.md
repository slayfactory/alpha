# TK-1125: the late entry order at the real book (PS-1482 MAIN 1), no engine run

Owner: «пока продолжай покать перекапывать» · «перепроверь спеку заодно» · «все долэно быть на раст за исключением мелких скриптов который не влияют ни на что» · «сразу для стаканов супер турбо ускорение иначе нет смысла никакого».

Tables only, no verdict; not read by the critic or the verifier. Code `src/wickentry/book/late.rs` (`alpha-wickentry book late`), table `macd-exit/line-late-res.tsv`, srv `/data/tk1125/line-late/` (`run.sh`, `out/`).

## Rules
- M = `q-be5-w1000-bb2` (cell 61), L5 = `q-be4-w1000` (cell 12) with a blow of 5 % and more at the bounce print. Four grids of `blow-map`, days to 18 Dec 2026, LYNUSDT out; $ = sum of the grids / 4, one deposit of 500 $ a grid.
- N = 50 / 100 / 250 / 500 / 1 000 ms after the bounce print. Not touched before N: unchanged. Touched: the book at bounce + N; the other side at our price or better = filled through the book, taker fee, never worse than the limit; else it rests and is given twice (`as_base`, `as_0`). Closed by the base before N: 0 in both.
- `touch`: `at` = a print at or beyond our price (the task's words); `beyond` = strictly beyond (the engine's own fill rule).
- Exit time and price are the base's. An exit without a book: model less the mean of the worst quarter of the gaps of its volume band (band of the coin's $ of the day before).
- Bands: 3-day blocks, common draw; 2.8 SE of the difference printed before it.

## Gates
- The base as `book rings` reads it (its fixed gap): M +338.3843 $ on 267.25 trades, L5 +363.0337 $ on 226 trades: equal to the stored rows of PS-1476 (`map.tsv`, `five.tsv`) to 4 decimals. With the worst-quarter charge and the deposit over the set's own lots: M 337.46 $ (267.25), L5 351.16 $ (227).
- N = 50, `beyond`: every row equals the base. N = 50, `at`: `as_base` equals the base; `as_0` does not (41.5 trades a grid rest, +41.2 $ [-26.5..110.5]): a print exactly at our price before arrival does not fill the base either, so zeroing these trades is not a bound of anything. The gate passes under `beyond` only.
- Lots whose exit, put back at our own price, does not give the stored result: 0. Book moments 436, without an answer 0, nothing fetched. Replay of the bounce: 0 filled orders with another bounce than the log's.

## Result at 250 ms, longs and shorts together ($; difference to the base of the same set)
| set | touch | bound | 2.8 SE | diff [band] | $ | trades | changed: crossed / resting / closed before |
|---|---|---|---|---|---|---|---|
| M | beyond | as_base | 27.6 | +15.8 [-1.0 .. 37.5] | 353.2 | 266.25 | 40: 10 / 29 / 1 |
| M | beyond | as_0 | 97.1 | -19.5 [-87.9 .. 48.0] | 317.9 | 237.25 | 40: 10 / 29 / 1 |
| M | at | as_base | 27.6 | +15.8 [-1.0 .. 37.5] | 353.2 | 266.25 | 77.5: 10 / 66.5 / 1 |
| M | at | as_0 | 159.5 | +12.0 [-84.0 .. 137.7] | 349.5 | 201.75 | 77.5: 10 / 66.5 / 1 |
| L5 | beyond | as_base | 24.5 | +15.0 [2.3 .. 34.2] | 366.2 | 227 | 37: 9 / 28 / 0 |
| L5 | beyond | as_0 | 118.3 | -59.0 [-148.9 .. 14.7] | 292.1 | 199 | 37: 9 / 28 / 0 |
| L5 | at | as_base | 24.5 | +15.0 [2.3 .. 34.2] | 366.2 | 227 | 71.5: 9 / 62.5 / 0 |
| L5 | at | as_0 | 71.4 | -27.6 [-80.1 .. 19.2] | 323.5 | 166.5 | 71.5: 9 / 62.5 / 0 |

Registered sentence (both bounds below zero with their bands, else «не видно»), M and L5, both touch rules: **«не видно»**.
Crossing at 250 ms: median price better by 0.44 % (M), taker fee added 0.59 $ a grid. Longs, shorts, wins, worst trade, drawdown and months: the table.

## Other delays (`beyond`, M, difference $)
| N | as_base | as_0 |
|---|---|---|
| 100 | +0.3 [0.0 .. 0.8] | +13.2 [-25.5 .. 76.1] |
| 250 | +15.8 [-1.0 .. 37.5] | -19.5 [-87.9 .. 48.0] |
| 500 | +63.7 [19.0 .. 125.3] | -63.9 [-192.6 .. 25.6] |
| 1 000 | +165.6 [89.4 .. 266.3] | -155.6 [-358.3 .. 4.1] |

## What these rows do not hold: the orders the engine took back
Counts a grid from the tape (replay of the bounce on every order of the set, `out/taken-back.tsv`; a print beyond the extreme inside the engine's 50 ms after a bounce). An order = one blow of `blow-orders.tsv`.

| set | orders | taken back at least once | never filled in the engine | print ≥ 1 ms after the bounce (never filled) | ≥ 10 ms (never filled) |
|---|---|---|---|---|---|
| M | 903 | 556 | 372.5 | 409.25 (278.5) | 31.25 (22) |
| L5 | 812 | 546.25 | 372.25 | 454.25 (314) | 35.25 (24) |

The median first take-back is in the same millisecond as the bounce print (0 ms), where a robot may see the new extreme before it sends. So the orders a robot would really have out and the base never had are between about 22 and 279 a grid on M (by how fast it sends), beside 267 stored trades; the tape does not say which. The counts are the same at every N: beyond 50 ms the engine does not take an order back, it fills it, and that fill is a stored trade.

A robot cannot take back what it has sent. These orders have no stored trade, so no $ is invented and neither bound holds them: the two bounds are over the stored trades only. The base row itself (50 ms) rests on the same take-back.

## State / next

MAIN 1 is computed; not reviewed. Next: verifier on branch `t3/tk1125-line-late`; the extra orders of the section above need an engine row without the take-back (`blow.rs` `bounce_fill`) to have a price.
