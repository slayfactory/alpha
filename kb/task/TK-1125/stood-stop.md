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

The live rows charge a moved lot without a known book as every stored lot of that kind is charged (the verifier's count; 45 of 129
moved grid lots Feb - Jul, 7 of 156 Oct - Dec); the risk rows do not and are kinder.

| row | range | fine step | every contract |
|---|---|---|---|
| live | Feb - Jul | 2 141 -> 2 133 | 5 026 -> 4 951 (123 -> 125) |
| live | Oct - Dec | 954 -> 955 (52 -> 52) | 1 262 -> 1 211 |
| risk set | Feb - Jul | 2 012 -> 2 008 (53 -> 53) | 4 579 -> 4 573 (63 -> 70) |
| risk set | Oct - Dec | 905 -> 906 (25 -> 25) | 1 317 -> 1 314 (74 -> 74) |
| risk set + limit at the stop | Feb - Jul | 2 054 -> 2 026 (50 -> 50) | 4 736 -> 4 706 (53 -> 60) |
| risk set + limit at the stop | Oct - Dec | 959 -> 958 (22 -> 22) | 1 429 -> 1 434 (46 -> 46) |

- **By the reading: the stored results do not stand as written.** Fine step: every row within 1.4 % and 1 $ of fall. Every
  contract: live Oct - Dec -4 % (-75 $ Feb - Jul, -1.5 %); the fall of both risk rows Feb - Jul +7 $.
- **Lots a grid** (every / fine): standing 101 / 26 of 3 110 / 1 128 Feb - Jul, 70 / 21 of 1 321 / 413 Oct - Dec; sold
  later than fill + 8 ms 32 / 3 and 39 / 3. All of those were stops.
- **By sign, every contract, at the live size:** Feb - Jul 15 better +36 $, 14 worse -86 $; Oct - Dec 12 better +12 $,
  22 worse -107 $. Fine step: Feb - Jul +3 / -7 $, Oct - Dec +1 / -0 $.
- **One cause, the fill, not the order** (verifier, 27.12): every late standing lot, 32 and 39 of 32 and 39 a grid, had its
  order out at fill + 4 ms and was filled at the next print of our side; a stop not fired at the arming: 0. The live rule
  fires at the first print at or through the stop from the fill's own ms on (`riskexit.rs`), sends then or at fill + 4, and
  fills at the first own-side print 4 ms later (`stopnews.rs`, `moved_exit`); that rule alone gives the stored ms and price
  on 5 979 of 5 979 and 2 724 of 2 724 stopped grid lots. On 28 of 129 and 54 of 156 moved grid lots no print from the
  arming to the exit is beyond the stop at all.
- **False wins** (standing, closed in profit by the run): every 5 and 5.5 a grid, -48 and -63 $; fine 1 (-7 $) and 0.
- **Prediction failed:** most $ of the difference are negative, not positive.
- **The limit row:** for a standing lot this rule sends the market; keeping the limit's 100 ms did better on those lots
  (-28 $ Feb - Jul fine step against -8 $ for live).
- **Calibration:** standing lots already gone by fill + 8 walk back to the stored net: 0 difference, except 3 rows of 69 a
  grid Feb - Jul every contract (+10 $) with no known book, where the stored net is a charged one. The counts by sign and
  the ten largest below take a moved lot with no book at the print 2 steps worse, without the charge.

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

**The live row is not repaired in the engine.** Every cell of the stored runs is `rx=b`, on both ranges and all four grids,
and `sb=1` is refused with `rx` («extras sb: the risk exits (rx) walk their own stop»). The prices above are an override on
the stored exits, not a run with the key. A live repair belongs in the FILL of the risk exits (`riskexit.rs`,
`stopnews.rs`): that walk has no arming to wait for, only the wait for the print.

Key `sb=1` (`blow-entry-keys.md`), off by default, is for a cell without `rx` (`walk_core`, the MACD walk's stop race and
its print-by-print copy `macd_ref.rs`): **no stored or planned cell uses it today.** There the exit is stamped when its order
arrives (fill + 8 ms on the 4 ms line) and the freed deposit, the next order and the signal's race read that time; the
price is the last own-side print by then. Tests `src/wickentry/standing_tests.rs`. No stored range was run with it.

## The neighbours

| shape | the run | the exchange | the run errs | price |
|---|---|---|---|---|
| exit by the colour whose signal bar closed before the fill | reads bars from the fill's own bar; earlier bars only warm up (`src/wickentry/macd.rs`, `gb = b0`) | the same | **no defect** | - |
| take already crossed at its arrival | the engine sees it at once and fills at the next print (`walk.rs`, `how` 1); the reader's 2.5 % take waits for a later print beyond and fills at the limit (`looks/src/riskset/walk.rs`) | executes at once as a taker, at the limit or better | engine: the next print's price, either way; reader: **against us** (fills missed, price no better than the limit), less the taker fee. Price through at fill + 8 on 179 lots a grid Feb - Jul, 67 Oct - Dec | not counted |
| the order's life ends while the cancel is in flight | the reader drops a fill after 1 000 ms, as if the cancel were instant (`looks/src/fastturn/saw/parts.rs`) | fills until the cancel arrives, 4 ms later | **for us** in the risk set: the dropped lots lost money | fills 1 001 - 1 004 ms after the order's **arrival**: 2 and 3 lots a grid, -12.6 and -20.9 $ Feb - Jul / Oct - Dec at the live size (fine 1, -8.0 $, Feb - Jul; none Oct - Dec); no deposit dealt again. «For us» holds only if the robot also counts its second from the arrival; counted from its send, the flight is already in the rule and there is no defect |

## How

`fast-turn --stood-fills` -> `book walk --beyond-after` -> `fast-turn --stood` (`looks/src/fastturn/stood.rs`,
`tools/p42/tk1125/stood/run.sh`). Tables: `stood/{new,seen}/`. The live gates came back (2 141.19 and 954.16 $).
