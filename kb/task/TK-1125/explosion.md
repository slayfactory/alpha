# TK-1125 / H-533: an explosion on minutes, the entry along by a limit on the pullback (PS-1541) - reading of the look

Owner: «а че мы ниче не придумали на резкий проброс или взрывной рост? на примере power 7 декабря».
Page: `explosion-draft.md` (branch `t3/tk1125-records-5`). Code `src/wickentry/explosion/` (`alpha-wickentry explosion events|blind|tables|dump`), run `tools/p42/tk1125/explosion/run.sh`, tables `explosion/`. Seen days only, 1 Oct - 18 Dec 2026, 592 coins (LYNUSDT out), 5 392 coin-days of tape, 42 859 event rows, 29 234 lots.

## Answer by the page's rule (the main cell: 10 % in 120 s, half given back, take at the old extreme)

- **Rise:** -0.039 R a lot, 1 199 lots; the wider band (coin-days) -0.101 .. +0.023, by 3-day blocks -0.085 .. -0.001. Refuted by the page's rule: nothing above +0.1 R is left, on either half. The 325 rises that never gave the half back are not in it.
- **Fall: not decidable: 140 of its 931 lots are 4 December** (3.1 SE = 0.32 R by 3-day blocks, 0.12 by coin-days). Row: +0.125 R (-0.069 .. +0.309); without 4 December +0.009 R (-0.085 .. +0.111). 114 of the 140 were filled within one hour, 133 coins.
- **Both sides: not «worth an engine cell».** +0.033 R (-0.060 .. +0.129), halves -0.049 / +0.099 (signs differ); without 4 December -0.023 R (-0.071 .. +0.024).

## Blind (before the take was mended; the counts do not depend on it)

| main cell | rise | fall |
|---|---|---|
| events / filled | 1 524 / 78.7 % | 1 376 / 67.7 % |
| leg, median % | 13.6 | 13.3 |
| minutes event -> fill, median | 0.93 | 0.91 |
| fill print beyond the entry, median in stops | 0.005 | 0.006 |
| events with a refused send | 103 | 73 |
| events holding a blow of 5 % in 1 s | 35.0 % | 45.7 % |

2 130 lots on 1 028 coin-days (2.07 a coin-day, max 20), 304 coins; largest EVAAUSDT 118, AGTUSDT 111, AKEUSDT 95. 3.1 SE of the mean R, 3-day blocks / coin-days: both 0.156 / 0.071, rise 0.066 / 0.100, fall 0.317 / 0.121. So 0.15 R is within reach for the rise and (just) both sides, not for the fall. Own lots of cell 1504 (a grid): 228 outside an event, 49 inside on its side, 129 inside against it (`explosion/blind.tsv`; the count of `read::inside`; the verifier's is in «Our own lots» below).

## The main cell beside its zero (R a lot, costs in unless said)

| set, side | lots | net R (3-day band) | gross | zero's gross | take % | zero's take % |
|---|---|---|---|---|---|---|
| all, rise | 1 199 | -0.039 (-0.085 .. -0.001) | -0.029 | -0.047 | 34.1 | 38.3 |
| all, fall | 931 | +0.125 (-0.069 .. +0.309) | +0.135 | -0.036 | 39.0 | 38.7 |
| all, both | 2 130 | +0.033 (-0.060 .. +0.129) | +0.042 | -0.042 | 36.2 | 38.5 |
| no blow of 5 % inside, rise | 773 | -0.077 (-0.158 .. +0.007) | -0.067 | -0.039 | 33.6 | 38.7 |
| no blow, both | 1 267 | -0.041 (-0.127 .. +0.037) | -0.031 | -0.034 | 34.4 | 38.8 |
| without 4 Dec, both | 1 877 | -0.023 (-0.071 .. +0.024) | -0.014 | -0.035 | 33.9 | 38.7 |
| price step < 0.01 %, both | 623 | +0.048 (-0.037 .. +0.139) | +0.057 | -0.018 | 38.5 | 39.3 |
| without the 3 largest coins, both | | +0.034 | | | | |
| slow legs (10 % in 10 - 60 min), rise | 2 371 | -0.048 (-0.104 .. +0.006) | -0.038 | -0.010 | 28.0 | 39.6 |
| slow legs, fall | 1 336 | +0.021 (-0.092 .. +0.132) | +0.030 | -0.010 | 28.6 | 39.6 |

The share of takes is under the zero's on rises: the gross mean stands above the zero's only through lots closed at 60 min (11 % of rises, +0.05 R each).

Fine step: rise +0.030 (-0.078 .. +0.141), 385 lots: not refuted there.

## Rows beside (both sides, all events; no word)

| row | net R | rise | fall |
|---|---|---|---|
| third given back, 1 to 1 (2 634 lots) | -0.014 | -0.063 | +0.042 |
| take at 2 stops | -0.004 | -0.089 | +0.107 |
| take at 3 stops | -0.019 | -0.085 | +0.066 |
| MACD 12/104/42 on 5-s bars | -0.042 | -0.067 | -0.009 |
| half the stop | +0.002 | -0.106 | +0.140 |
| 5 % in 60 s, half / third | -0.038 / -0.049 | -0.074 / -0.078 | -0.003 / -0.023 |
| 20 % in 300 s, half / third | +0.021 / +0.011 | -0.037 / -0.076 | +0.150 / +0.168 |

**The fade in time** (at the along fill a limit at the running extreme, stop a third of the leg beyond, take at half given back; 585 lots): +0.111 R (-0.047 .. +0.239), rise +0.118, fall +0.102, zero's gross -0.020. **Without 4 December +0.011 R** (-0.095 .. +0.124): the row is that one day.

## Our own lots of cell 1504 (mended exits, a grid)

| by the note's words, own count | lots a grid | R a lot (3-day band) | stopped within 1 s | the note |
|---|---|---|---|---|
| outside | 159 | +0.72 [+0.45, +1.02] | 27 % | 228, +0.66 |
| inside one, its side | 34.5 | +0.12 [-0.31, +0.57] | 26 % | 49, +0.31 |
| inside one, against it | 139.25 | +0.52 [+0.27, +0.79] | 25 % | 129, +0.38 |
| inside a rise and a fall | 73.5 | +0.34 [-0.16, +1.02] | 32 % | - |

The verifier's count; `read::inside` books a lot inside two events by the rise and ends an event at the fill of its order. By halves outside less inside turns its sign (+0.57 / -0.21): no filter.

## One 500 $ deposit, 5 $ of risk a lot (main cell)

No deposit: 6 325 $ of open lots on 500 $. Held to 2 times the deposit: 1 940 lots, +28 $, drawdown 231 $; to 5 times: +95 $, 267 $.

| | both | rise | fall | both without 4 Dec |
|---|---|---|---|---|
| profit $ | +351 | -233 | +584 | -218 |
| drawdown $ (% of 500) | 281 (56) | 311 (62) | 182 (37) | 324 (65) |
| Sharpe | 1.20 | -2.70 | 2.13 | -1.83 |
| trades / won % | 2 130 / 43.7 | 1 199 / 40.9 | 931 / 47.3 | 1 877 / 41.4 |
| plus / minus $ | 6 126 / -5 775 | 3 243 / -3 476 | 2 884 / -2 300 | 5 072 / -5 290 |
| worst lot $ (R) | -15.9 (-3.17) | -15.9 | -15.8 | -15.9 |
| МПП / МПУ, mean, stops | 0.94 / -0.79 | 0.91 / -0.83 | 0.99 / -0.75 | 0.92 / -0.80 |
| Oct / Nov / Dec $ | -180 / -61 / +592 | -169 / -87 / +23 | -10 / +26 / +568 | -180 / -61 / +22 |
| mean win / mean loss, % of price | 6.28 / -4.45 | 6.10 / -4.46 | 6.48 / -4.43 | 6.15 / -4.44 |
| МПУ of the winners, stops (mean / median) | -0.41 / -0.36 | -0.44 / -0.38 | -0.39 / -0.34 | -0.42 / -0.36 |
| winners that were over half a stop down | 34.7 % | 37.6 % | 31.6 % | 35.6 % |
| minutes in minus, median / mean | 1.1 / 7.3 | 0.9 / 6.3 | 1.3 / 8.6 | 1.2 / 7.6 |
| lots open at once, max / mean | 74 / 1.45 | 16 / 1.14 | 71 / 1.46 | 23 / 1.33 |

Long = the rise column, short = the fall column. The median stop is about 4 % of the price. 74 lots at once = 370 $ of risk on the 500 $ deposit.

## His case

![POWERUSDT, 7 December](explosion/power-7dec.png)

POWERUSDT, 7 Dec, GMT+4: the leg starts 05:22:51 at 0.16719; event 05:23:03 (+10 % in 12 s); the top of the leg 0.21367 at 05:24:11; the buy limit at 0.19043 filled 05:27:13; the low after it 0.1762 at 05:28:53, 0.92 of the stop (0.17493); take at 0.21367 at 05:43:53, +1.50 R. The page read the same case off minute bars as stopped out by 0.2 %: on prints the leg starts lower (0.1672 against 0.1691), so the stop stands lower.

Ten lots on this coin that day, +4.2 R together; the example is a good day of a rule that earns nothing.

## Five events beside the tape (reader = my count off the prints)

| coin, side | entry / stop / take | what followed | R |
|---|---|---|---|
| POWERUSDT, rise, 7 Dec | 0.19043 / 0.17493 / 0.21367 | take, 17 min | +1.50 |
| ZESTUSDT, rise | 0.21427 / 0.20135 / 0.23365 | stop, 15 min | -1.04 |
| AINUSDT, fall | 0.07599 / 0.07887 / 0.07168 | take, 5 ms after the fill | +1.49 |
| IDOLUSDT, rise | 0.019694 / 0.019013 / 0.020715 | stop, 2 min | -1.03 |
| PORTALUSDT, fall | 0.01173 / 0.01218 / 0.01106 | stop, 3 min | -1.06 |

The four beside POWERUSDT are every 426th lot of the main book by time. Event print, fill print, stop touch and take print agree; the origin differs by prints of one ms (the reader takes the furthest of them).

**Error found by this check and mended** (commit `b199629da`): the take rested from the fill's own ms. 48 such lots of the main cell carried +72 R of its +89 R; with the take resting 4 ms after the fill the both-sides mean went from +0.042 to +0.033 R and the rise from -0.034 to -0.039 R (most of those takes are still reached after 4 ms).

## Choices where the page is silent

1. A send or an amend that would cross at its arrival is refused and sent again at the first print after the robot learns of it (4 ms); the live rule waits for a bounce, this order has none. Sends refused run into the hundred thousands; events with any refusal are what is counted.
2. The stop is checked from the filling print on; the take rests 4 ms after the fill; a market already past it then pays as a taker (14 lots of the main cell). An order sent when the fill is known stands 8 ms after it; with the take and the stop at 8 ms the main cell reads -0.035 / +0.124 / +0.035 R.
3. Slow legs: 10 % from the low of the last hour, not made within the last 10 min.
4. Fade: take at half given back, stop a third of the leg beyond the extreme, 60 min, not sent again.
5. «Holds a blow»: a blow of 5 % of the new-highs run, in the leg's direction, from the leg's start to the fill (or the order's end).
6. «Inside an event»: from the event to 10 min after its last extreme. The three largest coins are by lot count. Fine step: under 0.01 % of the price.
7. MACD: exit on the first weaker bar after the histogram crosses into the lot's favour, 5-s closes warmed over 2 h; the stop and 60 min stay.

## Not checked

The queue and the size at our price (a passing print fills the whole lot); the book under the market exits (the stop pays the worst print of its ms); a 5 $-risk lot against the depth; funding; new days; the events that the minute bars did not name (a range of the leg over its bars is a necessary condition, not tested against a full pass); the multiplicity of the rows; why the share of takes on rises is under the zero's.

## Wall

Wall: `explosion events` 338 s on 8 threads (429 s the first run); base 18 s (the awk pass over nine days of minute bars, 2 threads). Slow: the base is bars alone; this pass reads 5 392 coin-days of tape with the day before and after (the event pass of `new-highs` took 268 s). The minute-bar lever holds: 5 392 coin-days opened of about 46 000.
