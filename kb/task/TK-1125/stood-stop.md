# TK-1125: the price stands beyond the stop at the news of the fill

Owner: «то есть почему вышли где то в очке вообще» · «не забывай проверять себя в спеке на хуйню». Defect found on the
A2ZUSDT stick (`stop-slip.md`). Rule and reading written before the numbers.

## The rule

- A lot is **standing** when the last print at or before fill + 4 ms (the fill's own print included) is at or through its
  stop. The tape's order decides prints of one ms.
- A standing lot whose stored exit is later than fill + 8 ms, by any way, gets a market order sent at fill + 4 ms. It
  arrives at fill + 8 ms and is walked through the stored book like every other stop (`book walk`). Where no book is known:
  the standing price, 2 steps worse.
- A standing lot already gone by fill + 8 ms keeps its stored exit. Every other lot is unchanged.
- The same override under the three rows: live, the risk set, the risk set with the limit at the stop (a standing lot sends
  the market order there too, not the limit). The deposit is dealt again: a slot freed early may take another lot.
- Both ranges (1 February - 31 July, 1 October - 18 December 2026), four grids, fine step and every contract.

## The reading

- Price = dealt $ a grid with the override less the stored $, per row, range and universe; lots by sign; the ten largest.
- «False win» = a standing lot the stored run closed in profit.
- The stored results stand as written if in every row, range and universe $ moves by less than 2 % and the fall by less
  than 2 $ (our thresholds, not the owner's). Otherwise the pages that quote them name the price of the defect.
- Calibration: standing lots gone by fill + 8 ms are walked too; the walk must return their stored net.
- Prediction: the stored run sold these lots later than a robot would; most differences are positive, some negative where
  the price came back. No claim on the size.

## Result (27.12; the rule above unchanged)

**The defect is real and small on the fine step; repairing it costs money on balance.** Selling at once is worse than the
stored wait more often in $ than better: the price came back. One deposit dealt again takes no other lot (0 added, 0 gone).

$ a grid, stored -> with the market order at the news (largest fall beside):

| row | range | fine step | every contract |
|---|---|---|---|
| live | Feb - Jul | 2 141 -> 2 137 (68 -> 67) | 5 026 -> 4 976 (123 -> 121) |
| live | Oct - Dec | 954 -> 955 (52 -> 52) | 1 262 -> 1 217 (143 -> 146) |
| risk set | Feb - Jul | 2 012 -> 2 008 (53 -> 53) | 4 579 -> 4 573 (63 -> 70) |
| risk set | Oct - Dec | 905 -> 906 (25 -> 25) | 1 317 -> 1 314 (74 -> 74) |
| risk set + limit at the stop | Feb - Jul | 2 054 -> 2 026 (50 -> 50) | 4 736 -> 4 706 (53 -> 60) |
| risk set + limit at the stop | Oct - Dec | 959 -> 958 (22 -> 22) | 1 429 -> 1 434 (46 -> 46) |

- **By the reading: the stored results do not stand as written.** Fine step: every row within 1.4 % and 1 $ of fall. Every
  contract: live Oct - Dec -3.5 % and fall +3 $; the fall of both risk rows Feb - Jul +7 $.
- **Lots a grid** (every / fine): standing 101 / 26 of 3 110 / 1 128 Feb - Jul, 70 / 21 of 1 321 / 413 Oct - Dec; sold
  later than fill + 8 ms 32 / 3 and 39 / 3. All of those were stops.
- **By sign, every contract, at the live size:** Feb - Jul 15 better +36 $, 14 worse -86 $; Oct - Dec 12 better +12 $,
  22 worse -107 $. Fine step: Feb - Jul +3 / -7 $, Oct - Dec +1 / -0 $.
- **Two causes in one:** 17 of 32 (Feb - Jul) and 14 of 39 (Oct - Dec) had a print beyond the stop at fill + 4 itself: the
  run fired in time and filled at its next own-side print. The other 15 and 25 are the stop not fired at the arming.
  `sb=1` answers both.
- **False wins** (standing, closed in profit by the run): every 5 and 5.5 a grid, -48 and -63 $; fine 1 (-7 $) and 0.
- **Prediction failed:** most $ of the difference are negative, not positive.
- **The limit row:** for a standing lot this rule sends the market; keeping the limit's 100 ms did better on those lots
  (-28 $ Feb - Jul fine step against -4 $ for live).
- **Calibration:** standing lots already gone by fill + 8 walk back to the stored net: 0 difference, except 3 rows of 69 a
  grid Feb - Jul every contract (+10 $) with no known book, where the stored net is a charged one. A moved lot with no
  known book (11 and 2 a grid) takes the print 2 steps worse, without that charge: kinder than a stored row.

Ten largest, every contract, $ a grid (all four grids unless said), GMT+4, net stored -> at once:

| Feb - Jul | $ | net % | | Oct - Dec | $ | net % |
|---|---|---|---|---|---|---|
| 1000WHYUSDT S 17.03 11:08:56 | -18.3 | -2.8 -> -8.2 | | PUMPBTCUSDT S 05.10 12:32:07 (3 grids) | -23.9 | +6.6 -> -2.9 |
| HOOKUSDT L 24.03 12:32:15 | -17.0 | +3.0 -> -1.9 | | BROCCOLIF3BUSDT L 05.12 02:47:51 | -14.1 | +1.8 -> -2.3 |
| PLAYUSDT L 12.02 17:31:00 | -16.6 | +2.8 -> -4.8 | | HEIUSDT L 05.12 02:47:06 | -11.9 | -1.3 -> -4.4 |
| RVVUSDT S 10.02 12:02:42 | +9.7 | -9.0 -> -4.1 | | HANAUSDT L 05.12 02:47:46 (3 grids) | -10.3 | +0.6 -> -3.2 |
| DENTUSDT L 21.04 12:32:47 | -8.8 | +1.1 -> -2.2 | | MAVIAUSDT S 05.12 02:47:32 | -8.5 | +0.4 -> -3.3 |
| 1000WHYUSDT L 17.03 12:21:12 | -7.0 | -0.1 -> -2.7 | | DRIFTUSDT S 05.12 02:47:28 | -6.9 | +0.6 -> -2.3 |
| RLSUSDT S 08.04 12:34:04 | +6.8 | -3.5 -> -1.4 | | GUAUSDT S 17.12 12:00:13 | -5.7 | -1.9 -> -6.2 |
| DUSDT L 10.04 03:09:37 | -6.8 | +0.4 -> -1.9 | | AVAAIUSDT S 05.12 02:47:20 | -4.5 | -0.5 -> -1.8 |
| 1000WHYUSDT S 17.03 12:00:28 | +6.1 | -2.5 -> -0.1 | | 1000000BOBUSDT S 05.10 12:41:00 | -3.6 | -1.7 -> -3.0 |
| ZKJUSDT S 29.04 12:32:22 | -5.8 | -1.1 -> -2.7 | | CHILLGUYUSDT S 05.12 02:48:46 | -3.5 | -0.7 -> -1.8 |

## The repair

Key `sb=1` (`blow-entry-keys.md`), off by default: `walk::standing_stop`, used by `walk_core` and the MACD walk's stop
race; tests `src/wickentry/standing_tests.rs` (the A2ZUSDT shape). No stored range was rerun with it. The risk exits' own
stop walk (`riskexit.rs`, `rx`) has the same shape and is not repaired; `sb` is refused with `rx`.

## The neighbours

| shape | same defect | where |
|---|---|---|
| exit by the colour whose signal bar closed before the fill | **no**: the rules read bars from the fill's own bar; earlier bars only warm up | `src/wickentry/macd.rs:1714` (`gb = b0`) |
| take already crossed at its arrival | **yes, in price**: the engine sees it at once and fills at the next print; the reader's 2.5 % take waits for a later print beyond (the price is through at fill + 8 on 179 lots a grid Feb - Jul, 67 Oct - Dec). Not priced | `src/wickentry/walk.rs:589`, `looks/src/riskset/walk.rs:49` |
| the order's life ends while the cancel is in flight | **yes**: the reader drops a fill after 1 000 ms as if the cancel were instant; a fill in the next 4 ms is real: 2 and 3 a grid, -13 and -21 $ at the live size (fine 1, -8 $, Feb - Jul) | `looks/src/fastturn/saw/parts.rs:172` |

## How

`fast-turn --stood-fills` -> `book walk --beyond-after` -> `fast-turn --stood` (`looks/src/fastturn/stood.rs`,
`tools/p42/tk1125/stood/run.sh`). Tables: `stood/{new,seen}/`. The live gates came back (2 141.19 and 954.16 $).
