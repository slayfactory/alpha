# Leverage 2 and reinvestment, cell 1504 (23.12.2026)

Owner, 23.12: «ок ладно дай второе плечо и выгрузи сделки по актуальному самому топовому что ты придумал», «без компаундинга чтоли?», «мне нужно 2 варианта / компаундинг без плеч и с плечом», «зачемвкладки. просто настройки такие сделай». No verdict words; model and measured values only.

## Algorithm

- Object: cell 1504, context `ctx-db`, 4 ms in and out, every contract but LYNUSDT, four grids, 1 Oct – 18 Dec 2026, only price steps under 0.01 % (day before), exit at our own side's price through the stored books.
- Fixed (f): the engine sizes a lot on a deposit of 500 $: leverage 1 = 5 $ at the stop (fees in), order ≤ 500 $; leverage 2 = `rd=1000`: 10 $ (2 % of the deposit), order ≤ 1 000 $. The order is filled only up to the $ that traded against it (`fc=100`). Open orders together ≤ 500 / 1 000 $.
- Reinvested (r): the order is planned from the deposit at the lot's open (risk 1 % / 2 %, ≤ 1x / 2x of it), capped by `m_in_usd` of `fills-cap.tsv` (shared with the earlier lots of the coin, side and second); closed lots move the deposit; the exit is walked through the book at that size; walk → sizes again until no size moves by more than 1 $ (leverage 1: 4 rounds, leverage 2: 6).
- Code: `src/wickentry/book/flight_reinvest.rs` (`book flight --lots --reinvest-lev`), `--buying-power`; scripts `tools/p42/tk1125/lev2/`; outputs srv `/data/tk1125/lev2/` (`tables.txt`, `loss.txt`, `hand.txt`).

## Gates

- Engine: 1504 at leverage 1 in the pass binary (md5 `1ac79503…`) = stored `run-db` `fills.tsv` byte for byte, 4 grids. Leverage 2 differs from it only in `net_usd` (same lots, same orders).
- Reader, leverage 1: 1 000.70 $, 406.25 trades, drawdown 52.41 $ (the stored reading).
- Sizing code with the deposit held at 500 $: the same lots as the engine, sizes within 0.014 $.
- Page: the four countings of the index equal their reader's grid-0 rows (`line4.sh check step`). Three trades by hand against the tape (`hand.txt`): prints at or beyond the limit at entry, exit at or worse than the prints of its ms, fees 4.9 bps, order ≤ $ traded against it.

## Numbers, mean of the four grids (grid 0 in brackets)

| | 1x fixed | 2x fixed | 1x reinvested | 2x reinvested |
|---|---|---|---|---|
| deposit at the end, $ | 1 501 (1 495) | 2 393 (2 381) | 2 997 (2 958) | 7 080 (6 818) |
| gain, % of 500 $ | 200 (199) | 379 (376) | 499 (492) | 1 316 (1 264) |
| drawdown, % (fixed: of 500; reinvested: of the running top) | 10.5 (10.5) | 20.0 (20.0) | 9.6 (9.4) | 24.8 (27.9) |
| Sharpe | 10.53 | 10.18 | 9.91 | 7.97 |
| trades / won | 406.25 / 231.75 | 406.25 / 231.25 | 407.25 / 232.25 | 409.0 / 229.25 |
| plus over minus | 1.53 | 1.49 | 1.33 | 1.09 |
| worst trade, % of the deposit at its open | -3.50 | -7.01 | -3.51 | -7.01 |
| МПП / МПУ, mean, % of the deposit | 1.99 / -0.84 | 3.91 / -1.67 | 1.95 / -0.83 | 3.65 / -1.62 |
| deepest running loss of a lot, % of the deposit | -3.9 | -7.8 | -3.9 | -7.8 |
| Oct, % (month start deposit when reinvested) | 123 | 234 | 215 | 662 |
| Nov, % | 55 | 107 | 64 | 120 |
| Dec 1–18, % | 22 | 38 | 16 | -15 |
| long / short, $ | 545 / 456 | 1 027 / 866 | 1 264 / 1 233 | 3 120 / 3 460 |
| largest order, $ | 385 | 770 | 2 392 | 13 391 |
| largest open notional, $ (x deposit) | 437 (0.87) | 874 (1.75) | 2 454 (0.92) | 13 391 (1.75) |
| lots filled under their planned $ | 179.75 | 181.75 | 20 | 56 |

- Where the doubled $ of fixed 1x go at 2x: 2 × 1x = 2 001.41 $, 2x = 1 892.68 $, lost 108.73 $: order not filled whole 67.35 $, deeper exit 41.37 $, no lot is taken at only one of the two.
- Reinvestment without the market's cap and without a deeper book (the same sizing on the fixed lots' prices, no `m_in` cap): leverage 1 ends at 3 700 $ (+640 %) against 2 997 $; leverage 2 at 22 233 $ (+4 347 %) against 7 080 $.
- Liquidation: at most 1.75 x the deposit is open and the deepest running loss of one lot is 7.8 % of it (the books are per lot; open lots together are not marked at once: not counted).

## Ceiling of one order, $ (reinvested; mean of the four grids, grid 0 in brackets)

`book flight --order-ceil`, `ceil.sh`, no engine pass, outputs srv `/data/tk1125/lev2/ceil/`. No value is picked; the page is unchanged.

| leverage, ceiling $ | end, $ | gain, % | drawdown, % | Sharpe | Oct / Nov / Dec, % | planned $ not filled, % | lost in the exit's book, $ |
|---|---|---|---|---|---|---|---|
| 1x, 1 000 | 2 775 (2 749) | 455 | 9.4 (9.4) | 10.03 | 214 / 51 / 17 | 2.8 | 779 |
| 1x, 2 000 | 3 010 (2 966) | 502 | 9.6 (9.4) | 9.95 | 215 / 64 / 16 | 3.1 | 1 188 |
| 1x, none (3 000 up is the same) | 2 997 (2 958) | 499 | 9.6 (9.4) | 9.91 | 215 / 64 / 16 | 3.1 | 1 216 |
| 2x, 1 000 | 3 567 (3 529) | 613 | 10.8 (11.5) | 8.84 | 369 / 35 / 13 | 3.3 | 1 060 |
| 2x, 2 000 | 5 459 (5 378) | 992 | 15.9 (16.8) | 8.36 | 562 / 46 / 13 | 4.6 | 1 904 |
| 2x, 3 000 | 6 454 (6 343) | 1 191 | 16.5 (16.8) | 8.72 | 606 / 62 / 13 | 5.5 | 2 692 |
| 2x, 5 000 | 7 792 (7 620) | 1 458 | 16.8 (16.8) | 8.84 | 662 / 89 / 9 | 7.6 | 4 175 |
| 2x, 8 000 | 8 074 (7 826) | 1 515 | 22.6 (22.2) | 8.52 | 662 / 113 / 0 | 9.1 | 6 421 |
| 2x, none | 7 080 (6 818) | 1 316 | 24.8 (27.9) | 7.97 | 662 / 120 / -15 | 10.7 | 7 683 |

The 712 $ between 5 000 $ and no ceiling hang on three losing lots (without them 8 376 against 8 324 $); the lower drawdown does not.

## The set on the site: `--beyond-after` with the 30-lot band rule (`out-site`)

Run: `site.sh`, srv `/data/tk1125/lev2/out-site/`, `--beyond-after` on walk and reader, no ceiling. Flag off: f1 / f2 `lots.tsv`, `grid0.tsv`, `grids.tsv` byte for byte the stored ones; `money.tsv` differs only by three columns added for the ceiling (`planned_usd`, `unfilled_usd`, `book_usd`), and `flight/` follows the book store, which has grown since (the 14:59 binary gives the same files as the new one on it).

| mean of the four grids (grid 0 in brackets) | 1x fixed | 2x fixed | 1x reinvested | 2x reinvested |
|---|---|---|---|---|
| deposit at the end, $, page before | 1 500.71 | 2 392.68 | 2 996.50 | 7 080.44 |
| exits past the band + charge under 0.05 bps (`out-both`) | 1 503.06 | 2 408.80 | 3 007.44 | 7 174.92 |
| **now: exits past the band + 30-lot bands** | **1 503.06 (1 496.33)** | **2 395.49 (2 381.52)** | **3 007.44 (2 963.86)** | **7 094.95 (6 819.18)** |
| gain, % of 500 $ | 200.6 (199.3) | 379.1 (376.3) | 501.5 (492.8) | 1 319.0 (1 263.8) |
| drawdown, % | 10.48 (10.48) | 20.05 (20.05) | 9.60 (9.43) | 24.07 (26.52) |
| Sharpe | 10.59 | 10.24 | 9.98 | 8.05 |
| trades / won | 406.25 / 231.5 | 406.25 / 231 | 407.25 / 232 | 409 / 229 |
| Oct / Nov / Dec 1-18, % | 122 / 56 / 23 | 231 / 107 / 41 | 212 / 65 / 17 | 645 / 121 / -14 |

The verifier's expectation (about 1 503 / 2 394 / 3 007 / 7 050 $): 2x reinvested comes 0.6 % higher, the rest within 0.1 %. The page's replaced files: `/data/pages/ml/data/runs/wk-step.bak-20261223`.

## Speed of the reinvested walk

A later round walks only the lots whose size is more than 1 $ away from the size they were walked at; the two leverages run side by side. Wall of both: before 431 + 665 = 1 096 s (one after the other, every round in full), after 818 s, and 667 and 626 s in two later runs of the same day (at 818 s the srv load average was about 19: a build and two other jobs). `money.tsv` differs by at most 0.17 $ (deposit at the end 0.10 $), not byte for byte; the rounds are the same (4 and 6). The nine books of the table above: 1 298 s.

## Invented prices: exits past the 10 % band, and the band without a charge (`--beyond-after`)

Owner on the POWERUSDT short (fill 1796984724778, -105.55 $ reinvested): «она мне кажется странной. почему выход над графиком вообще? не на уровне стопа?» The exit 0.1842624 is no print and no level: the walk's book was 14 ms old, the tape was past its 10 % band, and `walk.rs` priced the order past the band at a constant 12 % from the stale best.

- `book walk --beyond-after`: an exit with any of its $ priced by the constant takes the first stored book after the exit moment for its own order, never better than the own-side print; without such a book the old price; column `beyond_after`. A price the tape's print already replaced is not marked (KOMAUSDT 1791904817271 stays at 0.022597).
- `book flight --beyond-after`: a volume band with fewer than 30 walked lots takes the charge of all lots, as a band without a walked lot does. (The runs `out-both` of the table below had the first form of the rule: a charge under 0.05 bps.)
- Flag off: the f1 and f2 `walk.tsv` and the f1 `lots.tsv` are byte-equal to the stored ones. Run: `beyond.sh`, srv `/data/tk1125/lev2/{out-beyond,out-both}/`, reinvested books settled again.

| mean of the four grids | 1x fixed | 2x fixed | 1x reinvested | 2x reinvested |
|---|---|---|---|---|
| deposit at the end, stored rule, $ | 1 500.71 | 2 392.68 | 2 996.50 | 7 080.44 |
| with the exits past the band, $ | 1 509.34 | 2 408.81 | 3 039.23 | 7 174.92 |
| with both, $ | 1 503.06 | 2 408.80 | 3 007.44 | 7 174.92 |
| with both: drawdown, % (grid 0) | 10.48 (10.48) | 20.05 (20.05) | 9.60 (9.43) | 24.28 (26.89) |
| with both: Dec 1–18, % | 23 | 41 | 17 | -14 |
| deposit lots priced past the band, a grid (FIGHTUSDT, POWERUSDT) | 2 | 2 | 2 | 2 |
| their $, grid 0, before -> after | -34.19 -> -25.59 | -68.37 -> -52.32 | -198.31 -> -156.29 | -1 142.48 -> -1 021.35 |

- All lots of the walk file, before the step filter and the deposit: 7 a grid (1x), 8 a grid (2x) take the book after.
- The empty band is the coins without a day-volume file (1 October). Leverage 1: 1.75 lots a grid, 13.74 $ -> 7.46 $ (fixed, mean of grids; the two CTUSDT lots of grid 0: 15.82 -> 8.69 $). The band holds one walked lot. At leverage 2 its gap is 0.47 - 0.51 bps, so the rule does not reach it; the charge of all lots (123 - 129 bps) would take about 14 $ (fixed) and 125 $ (reinvested).
- POWERUSDT at 11 557 $ (2x reinvested) gets worse with the book after: 0.1842624 -> 0.1844449.

## Weak points

- Orders up to 13 400 $ (2x reinvested) are read against a stored book and the prints of one second; our own market impact on later prints is not modelled. December is negative there.
- The prints cap reads ahead one second (model, as before), the arrival of 4 ms in a rush is not a measured fact (spec v8, weak place 1).
- One seen window (1 Oct – 18 Dec), rule, step and leverage chosen on it; reinvestment compounds that fit.
- 14 exits of about 1 320 a grid have no book (charged as before).
- The fill takes 100 % of the $ that traded at our price or beyond in the second, as if we stood first. With a quarter of it (exit prices kept) 2x reinvested ends at about 3 700 $ with a drawdown of 38 %, 1x reinvested at about 2 600 $.
- 1 October (7 lots a grid) takes the price step of its own whole day. Without that day the reinvested books end at 2 708 and 6 184 $.

## Where to look next

Count the running loss of all open lots together for a real liquidation line.
