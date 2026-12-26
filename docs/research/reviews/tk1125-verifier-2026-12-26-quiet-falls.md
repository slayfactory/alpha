# TK-1125, verifier: H-597, falls on quiet coins

Head e4b3fceff35b7374230e4e5afc863abd63a5bb03, branch `t3/tk1125-quiet-falls`, from 82e0725fe. Page `kb/task/TK-1125/quiet-falls.md`, code `looks/src/tipquotes/quiet.rs`. GC and Quality are a success on this SHA. Days read: 1 October - 18 December 2026 (1 - 10 November for the price check only); 24 Dec not opened.

**LAND. Bar 1 holds under every attack, also by the vendor's book: +24.3 bps [+17.0 .. +31.1] on falls, gap +30.4 [+17.9 .. +41.8]. The money does not hold: priced by the book, the 10 s twin of the named order gives -0.135 R [-0.244 .. -0.025] where the tape gives +0.123. The page's «about 0.00 R» is a little too kind. Five ready texts, none turns a reading round.**

- Scope vs owner words: «где купить в конце палки так чтобы ебало себе не сломать если что» - the limit at the extreme is not the order that takes this way (item 3); the median lot loses 0.18 R; «по разному работает в лонг и в шорт» - yes, in the first ten seconds, a gap of 31 bps [16 .. 48] by days; «ложно положительные ложноотрицательные не нужны» - no false positive in bar 1; in the money the tape's price is one, as the page says.
- Speed first: own walk of all 17 545 moments with 48 market coins 48 s on 4 threads, tables a few seconds; the vendor's book 2 899 of 5 114 coin-hours at 4 a time in the background. The page's run was not started again.

## Ready texts (not a condition of the landing)
1. **«Attack», «One coin or evening».** «The largest coin-day is 0.8 of 100 falls, but one evening is 14 of 100: 4 December, 22 - 24 h UTC, 682 falls and 527 rises. By days instead of coin-days the way is +32.7 [+26.2 .. +40.3], the gap +31.4 [+16.3 .. +48.1].»
2. **«It weakens by month», December.** «December's +12 is that evening: on 4 December the falls went +20, the rises +34. December without it: +24 against 0, gap +24 [+7 .. +42]. The gap does get smaller, by 17 bps in 30 days [3 .. 30] without that day; the falls' own way by 7 [-2 .. +16], not told: it is the rises that went from -16 to +10.»
3. **«Bar 2».** «It is carried by few lots: the median lot is -0.18 R, the best 5 of 100 bring 1 560 of the 1 504 $, 7 and 8 October 565 $. By days +0.194 [+0.089 .. +0.307]; without the best five days +0.085 [+0.004 .. +0.153].»
4. **Between the two bars, the main one for what comes next.** «The two bars are about different falls. Where the limit at the extreme fills (1 548), the price went on down: the way of bar 1 is -42 bps [-54 .. -30] there; where it does not fill (3 252) it is +68 [+62 .. +75]. The order takes the falls that did not go back. The way of +33 needs another order.»
5. **«The price's own error».** «On these coins the tape pays more than on live's: 0.26 R a lot [0.21 .. 0.30] against the vendor's book (10 s twin, 875 fills, verifier), so about -0.06 R is left of the +0.194 (model), not 0.00.»

## Item 1. The way: right, and not made by an old print
- **Own walk:** 17 545 of 17 545 ways the same to 0.01 bps; 17 461 moments confirmed by my own rule of the call.
- **How old the last print is at the start:** falls, buying side 1 ms at the half and 8 at 90 of 100, selling side 2 and 58; rises 2 and 138, 2 and 8. After 10 s all about 145 ms and 1.1 - 1.4 s. The older side is under 50 ms in 4 153 of 4 800 falls: +34.3 there, rises +1.1.
- **The side that lags does pull the level, not the gap.** By the selling prints alone a fall reads +52, by the buying prints +14; a rise -16 and +18. Falls less rises on the lagging sides 34, on the other sides 30.

**By the vendor's book**, a random 2 899 of the 5 114 coin-hours of the quiet moments, mid against mid, the same 2 664 falls and 2 325 rises:

| the way to 10 s | falls | rises | gap |
|---|---|---|---|
| tape, the frozen clock | +30.5 [+22.7 .. +38.0] | -4.0 | +34.6 [+21.4 .. +46.3] |
| **book, the first message after ts + 8** | **+24.3 [+17.0 .. +31.1]** | -6.1 | **+30.4 [+17.9 .. +41.8]** |
| book from ts + 58 ms | +21.5 [+14.4 .. +28.0] | -6.3 | +27.9 [+15.9 .. +39.3] |
| book from ts + 1 s | +12.7 [+6.1 .. +18.9] | -6.9 | +19.6 [+7.5 .. +30.2] |
| October / December, book | +35.1 / +14.7 [+2.2 .. +27.3] | -8.7 / -1.4 | +43.8 / +16.1 [-5.8 .. +37.3] |

- At the start the tape's mid of a fall stands 7.5 bps under the book's, of a rise 2.1 the same way; after 10 s 1.6 and 0. So the old print gives about 6 of the 31 bps, not the 33. On 1 - 10 November, by the quotes, 3.4 and 5.7.
- **A trap for the next reader:** the last book message before ts + 8 is 18 ms old at the half (111 at 90 of 100) and stands 104 bps from the tape: with it the way of a fall reads -73. The book's messages come late inside a stick; the next one comes 15 ms after.

## Item 2. The clock: right, with a quarter of the way in the first 50 ms
| start after the calling print, to the same 10 s | falls | rises | gap |
|---|---|---|---|
| 8 ms (frozen) | +32.7 [+26.8 .. +38.8] | +1.3 | +31.4 [+22.1 .. +41.0] |
| 58 ms | +23.9 [+18.3 .. +29.4] | -0.4 | +24.3 [+14.5 .. +33.7] |
| 508 ms | +18.9 [+13.5 .. +24.2] | -2.3 | +21.2 [+11.8 .. +30.6] |
| 1 s | +15.5 [+10.6 .. +20.4] | -3.9 | +19.4 [+10.6 .. +28.4] |
| 5 s | +7.3 [+3.9 .. +10.6] | -2.8 | +10.1 [+4.6 .. +15.7] |

- Nothing of the moment's own return is inside: the start is behind every print of the calling ms. But half of the way is over in one second. The gap holds from every start.

## Item 3. The money

The named order's twin, out by the market after 10 s, whole lot through the depth, the first book message after the arrival; the same lots:

| R a lot | falls (875) | rises (771) |
|---|---|---|
| tape | +0.123 [+0.022 .. +0.228] | -0.083 [-0.186 .. +0.011] |
| **book** | **-0.135 [-0.244 .. -0.025]** | -0.354 [-0.469 .. -0.252] |
| tape less book | **0.258 [0.212 .. 0.303]** | 0.271 |
| out by the stop: tape / book | -0.70 / **-1.03** (554) | -0.82 / -1.16 |
| October / November / December, book | +0.11 [-0.04 .. +0.27] / -0.19 / -0.37 [-0.57 .. -0.17] | -0.42 / -0.36 / -0.28 |
| out after 60 s: tape / book | +0.158 / -0.097 [-0.243 .. +0.054] | -0.19 / -0.46 |

- **0.193 is too kind for quiet coins:** here the tape pays 0.26 R too much, 0.33 on a stop. Taken off the named +0.194 it leaves about -0.06 R (model: the difference is of the 10 s twin, the named way out is live's).

- **The fill rule is fair:** a print strictly beyond our price clears the level, the queue does not matter; 6 379 of 6 379 of my 10 s and 60 s lots equal the page's to 0.001 $.
- **The stop** is sent at the trigger print's own ms, without the 4 ms of news the entry pays. By the tape that is worth 0.003 R [-0.012 .. +0.017]: nothing.

### Which price to believe: 1 - 10 November, where the best quotes carry their own ms
Limit at the extreme on quiet coins, 132 falls and 81 rises, out after 10 s, R a lot. «Quote» = the best at the arrival for its size, the rest at the next message's depth.

| price of the way out | falls | less the quote | falls out by the stop (70) | rises |
|---|---|---|---|---|
| **quote** | **+0.245 [+0.009 .. +0.458]** | | **-0.766** | -0.307 |
| tape, first print of our side | +0.409 | +0.16 | -0.549 | -0.169 |
| book, the last message before the arrival | +0.738 | **+0.49** | **+0.162** | +0.176 |
| book, the next message after it | +0.234 | -0.01 | -0.784 | -0.311 |

### What H-598 must not miss
1. **The message of the book.** The last one before the arrival is about 20 ms old inside a stick and pays half an R too much, all of it on the stops: a lot stopped a quarter beyond reads as a gain. Take the next message (0.01 R from the quote).
2. **The whole size.** The best level holds the lot in 70 of 425 ways out; price it through the depth.
3. **Bands by days**, 4 December and the best five days apart, the median lot beside the mean, rises beside falls.
4. **Live at the same price** in the deposit, one price model on both sides.
5. **Another order than the extreme** (text 4): the falls it fills are those that go on.

## Item 4. December: one evening, not the end of it; the gap does shrink
| week from | falls | gap | | week from | falls | gap |
|---|---|---|---|---|---|---|
| 1 October | +36 | +57 [+27 .. +93] | | 12 November | +48 | +52 [+22 .. +81] |
| 8 October | +32 | +70 [+43 .. +99] | | 19 November | +31 | +8 [-38 .. +50] |
| 15 October | +32 | +50 [+17 .. +83] | | 26 November | +24 | +14 [-13 .. +39] |
| 22 October | +40 | +27 [+3 .. +50] | | 3 December | +25 | +6 [-14 .. +29] |
| 29 October | +78 | +72 [+35 .. +105] | | 10 December | +19 | +14 [-13 .. +41] |
| 5 November (1 day) | +19 | +30 | | 17 December (2 days) | +19 | +57 [-10 .. +122] |

- **Falls are above zero in every week** and on 60 of 69 days; over the rises on 50 of 69. Each day one voice: +31.7 against -0.1.
- **The gap from 19 November is about a fifth of October's**, except the last two days: the rises stopped going on. Falls' change in 30 days -8 [-17 .. 0], rises' +14 [0 .. +27], gap -22 [-37 .. -5]; without 4 December -7, +10, -17 [-30 .. -3].
- So neither noise nor an end: the way of the falls stands, the difference of the sides is smaller than on the days it was found.

## Item 5. The border, coins against days, the order of things
- **A slope.** Falls by tenths of the 24 h $: +35, +37, +29, +29, +32 (up to 51 M), +21, +18, +8, +11, +3. Any border from 20 to 200 M gives a gap of 26 - 31, each band by days above zero.
- **The day's $, not the coin's name:** 48 coins have 10 falls and more on both sides of the border: +28.5 [+16.2 .. +39.7] on their quiet days, +11.7 [+5.7 .. +17.7] on the loud ones. A large coin under its own usual $ reads +28, over it +8.
- **The band by any cluster:** the gap +31.4: coin-days [22 .. 41], days [16 .. 48], coins [22 .. 40], 10 minutes [18 .. 46].
- **Order (UTC, 26.12):** page, bars and blind counts pushed 07:15:58; reading started 07:16:04, killed for memory 07:18:45, nothing written; the mend pushed 07:56:46; second start 07:59:32; the two deposit rows pushed 08:01:48, third pass 08:04:29. The two tables differ by those two rows alone.

## Item 6. Its own thing in ten seconds, the market's after that
| the same 10 s, up is + for falls | falls | rises |
|---|---|---|
| BTC, our side | +1.4 [+0.4 .. +2.4] | -1.6 [-3.2 .. -0.2] |
| 45 other coins, our side | -3.7 [-9.8 .. +1.7] | -1.4 |
| the way less those 45 | +36.5 [+28.8 .. +41.9] | +2.8 |
| no other coin with the same moment inside 30 s (3 088 / 2 961) | +29.0 [+22.6 .. +35.6] | +2.7 |
| 20 other coins and more (908 / 602), less the 45 | +50.2 [+34.7 .. +65.8] | -4.3 |

- **Not a bounce of the market.** Alone in its half minute a fall goes back as well.
- **Do not hold it longer for this reason.** From 1 s to 3 min the price goes up after falls (+40 [+9 .. +64]) and after rises alike (+43 [+5 .. +79]): no gap (-4 [-21 .. +16]), and BTC (+18) and the 45 coins (+12) rise with it. The way back itself is the first seconds: 11 bps at 1 s, 15 at 5 s, 17 at 10 s, 14 at 60 s, 10 at 3 min (half the sum of the two sides).

## Where the way could be taken (looks on seen days, no bar)
- **The way lies inside the spread.** In and out by market at the book's best, less 7 bps of fees: falls -13 [-21 .. -6] after 10 s, -3 [-15 .. +9] after 60 s; rises -42 and -49. The spread is 41 bps on average at the start (12 at the half), 24 after 1 s, 16 after 60 s. October alone +34 [+20 .. +48] after 60 s, November and December -29 [-47 .. -13].
- **A fall together with others.** Four other coins and more fell in the 30 s before: +38 bps after costs in 60 s, but by 10 minutes [-57 .. +180]: 538 falls are only 23 windows. Without 4 December +149 [+93 .. +185] on 223 falls of 19 windows; rises of that kind lose 196. The evening of 4 December went the other way. Worth a thesis of its own, counted by windows, not by lots.
- **An order between the extreme and the touch**, which rests while the spread is wide: neither bar has read it.

## Merge and what was not checked
- Conflict with master only in `kb/task/TK-1125.md` (card lines).
- Not checked: live's way out (MACD) by my own code: its lots are taken from the page's rows, my money is the 10 s and 60 s twins; the deposit rows; no day after 18 December.
- My cuts were made after the reading: they describe, they are not a bar.

Readers and outputs: `kb/task/TK-1125/quiet-falls-verify/` (`qf.rs` the walk, `bk.rs` the vendor's book, `cal.rs` the price check on 1 - 10 November, `st.rs` the tables, `out-*.txt`). All figures are measured.
