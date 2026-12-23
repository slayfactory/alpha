# TK-1125 verifier: an explosion on minutes, the entry along on the pullback (H-533, PS-1541), 24.12.2026

Object: `t3/tk1125-explosion` @ a4f80f4046e0aadd406873eef8a19f55345592a8 (23 files, +2 852).
**Verdict: LAND, with seven texts.** The main cell comes out the same in a pass of my own. The table of our own lots does not follow its own definition; no decision rests on it, the text below puts it right.
Scope vs owner words: «а че мы ниче не придумали на резкий проброс или взрывной рост? на примере power 7 декабря» - the note answers for one way in: along, by a limit after half is given back. It does not answer for a rise that gives no half back (325 of 1 524), nor for a market entry (asked before, PS-1494: -0.55 R).
Speed first: no engine run; own events, orders and exits from raw prints of 1 603 coin-days on srv, 3 threads, 607 s (Slow: a candidate day is read whole, with its neighbours where a leg may cross midnight); the tables from it in 20 s.
CI of the head SHA: GC success, Quality success (read, not rerun). Conflicts: `kb/task/TK-1125.md` with master and with volume-burst, keep all sections; with stick-end also `src/bin/alpha-wickentry.rs` and `newhighs/events.rs` (both open `load`; `pub` holds both).

## 1. The main cell: reproduced
Events / fills: rise 1 524 / 1 199, fall 1 376 / 931, events with a refusal 103 / 73: equal to the note.

| R a lot, net | all | 3-day blocks | coin-days | 1 Oct - 8 Nov | 9 Nov - 18 Dec | without 4 Dec |
|---|---|---|---|---|---|---|
| rise | -0.039 | -0.084 .. +0.001 | **-0.102 .. +0.024** | -0.079 | -0.007 | -0.047 |
| fall | +0.125 | -0.063 .. +0.314 | +0.051 .. +0.202 | -0.011 | +0.239 | +0.009 |
| both | +0.033 | -0.057 .. +0.131 | -0.012 .. +0.076 | -0.049 | +0.099 | -0.023 |

**«Rise refuted»: right by the page's rule.** The rule: the band reaches no higher than +0.1 R, and 3.1 standard errors stay under 0.2 R. The wider band ends at +0.024, 3.1 SE is 0.10. Each half alone also ends under +0.1 (+0.020 and +0.081 by coin-days; 3.1 SE 0.15 and 0.14).
- The page takes the wider of the two bands. For the rise that is the coin-days, not the 3-day blocks the note prints. So the rise is not «below zero», it is zero with nothing above +0.1 R left.
- What the owner may be told: «buying a rise of 10 % in two minutes after half is given back, out at the old top, earns nothing: -0.04 R a lot, 1 199 lots; before costs it is a coin toss». Not: «a sharp rise cannot be traded». One rise in five (21 %) never gave the half back and is not in the count.
- On the fine step the word does not hold: 385 lots, band up to +0.14 in the note's own table. The row also hangs on the price the step is measured by: +0.030 at the day's first price, -0.021 (389 lots) at the entry.

**«Fall not decidable»: right.** 140 of 931 lots and 109 of its 117 R are 4 December, 114 of them filled within one hour (22:00 - 23:00 UTC), 133 coins: one fall of the whole market. No other day moves the mean by more than 0.015 R. Without it +0.009 R [-0.085, +0.110].

## 2. Does any order act sooner than it could
- The entry on its own event print: no. It is sent at the event print, stands 4 ms later, and a print of the very ms of the arrival does not fill it. A new extreme moves it 4 ms late, the old one can still be filled meanwhile.
- The 60-minute close: no, its time is known from the fill.
- **The take and the stop right after the fill: by 4 ms.** The fill is known 4 ms after it, an order sent then stands at 8 ms (PS-1540 says so for its target, and this reader itself takes 4 + 4 ms after a refusal). The take rests at 4 ms, a stop touched by the filling print is paid from 4 ms on. With both at 8 ms: rise -0.035, fall +0.124, both +0.035. 27 takes stand at 5 - 8 ms, +40 R become +34 R; 48 early stops -42 R become -37 R. Nothing moves; AINUSDT, take 5 ms after the fill, is such a lot.
- The event reads the prints up to its own; the step of the price grid is read off the whole day, harmless.

## 3. The money table is no deposit
A lot of 5 $ risk is 120 $ of notional (median; 73 - 148). All lots at once are 6 325 $ on 500 $, 12.7 times the deposit.

| lots taken while the open notional fits | lots | profit $ | drawdown $ | open at most |
|---|---|---|---|---|
| all (the note) | 2 130 | +351 | 281 | 74 |
| 5 times 500 $ | 2 054 | +95 | 267 | 31 |
| 2 times (the site's leverage) | 1 940 | +28 | 231 | 16 |
| 1 time | 1 863 | -78 | 258 | 7 |

The +351 $ needs the 74 lots of one hour of 4 December. The margin of the resting orders is not counted, so the real one holds fewer still.

## 4. POWERUSDT, 7 December (GMT+4, own read)
Leg from 0.16719 at 05:22:51.065; event 05:23:03.131 at 0.18391; top 0.21367 at 05:24:11.283; the limit 0.19043 filled at 05:27:13.221 (print 0.19042); low 0.17619 at 05:28:53.625, 0.92 of the stop (0.17493); over the top at 05:43:53.765: +1.50 R. Equal to the note but the low, which it gives as «about 0.1766».
**The day had ten lots on this coin, the note shows one:** seven rises +2.9 R (four takes, three stops), three falls +1.2 R, together +4.2 R = 21 $. His example is a good day of a rule that earns nothing over 79 days.

## 5. Our own lots inside an event: the table does not do what it says
Two faults in `read::inside`:
1. It gives the first event of the file that holds the time. Rises stand before falls, so a lot inside a rise **and** a fall is booked by the rise: 48.75 lots a grid of 178.
2. «10 min after its last extreme» is counted from the extreme known when the along order ended (its fill), not from the event's last one. 69 lots a grid called «outside» are inside.

| by the note's words, own count | lots a grid | R a lot (3-day band) | stopped within 1 s | the note |
|---|---|---|---|---|
| outside | 159 | +0.72 [+0.45, +1.02] | 27 % | 228, +0.66 |
| inside one, its side | 34.5 | +0.12 [-0.31, +0.57] | 26 % | 49, +0.31 |
| inside one, against it | 139.25 | +0.52 [+0.27, +0.79] | 25 % | 129, +0.38 |
| inside a rise and a fall | 73.5 | +0.34 [-0.16, +1.02] | 32 % | - |

- Only prints before our send? The label is taken at the fill. Taken at the send it changes for 3 lots a grid (161 / 35.5 / 137.25 / 72.5 lots; +0.70 / +0.12 / +0.54 / +0.34 R): it could be known in time.
- **Worth a page of its own? No.** Outside less inside, at the send: +0.28 R [-0.11, +0.67]; by halves **+0.57 and -0.21**. The sample sees 0.56 R at 80 %. The lots inside earn 103 of the 215 R a grid, so leaving them out costs money. At most a row on new days.

## Texts
1. Answer, rise: «-0.039 R a lot, 1 199 lots; the wider band (coin-days) -0.101 .. +0.023, by 3-day blocks -0.085 .. -0.001. Refuted by the page's rule: nothing above +0.1 R is left, on either half. The 325 rises that never gave the half back are not in it.» The same wider band in the table for «no blow, rise»: -0.158 .. +0.007.
2. Answer, fall, add: «114 of the 140 were filled within one hour, 133 coins.»
3. Rows, the fine step, add: «rise +0.030 (-0.078 .. +0.141), 385 lots: not refuted there.»
4. Our own lots: the table of section 5 in place of the note's, under it: «The verifier's count; `read::inside` books a lot inside two events by the rise and ends an event at the fill of its order. By halves outside less inside turns its sign (+0.57 / -0.21): no filter.» In «Blind» the counts 228 / 49 / 129 carry the same remark.
5. Deposit: «No deposit: 6 325 $ of open lots on 500 $. Held to 2 times the deposit: 1 940 lots, +28 $, drawdown 231 $; to 5 times: +95 $, 267 $.»
6. His case: «the low after it 0.1762 at 05:28:53, 0.92 of the stop»; add: «Ten lots on this coin that day, +4.2 R together; the example is a good day of a rule that earns nothing.»
7. Choices, 2: «An order sent when the fill is known stands 8 ms after it; with the take and the stop at 8 ms the main cell reads -0.035 / +0.124 / +0.035 R.»

## Not checked
The third, 5 %, 20 % and slow books, the fade in time, the MACD and the 2 / 3 stop exits; the chart was looked at by its numbers only; days whose minute bars do not hold the leg.
