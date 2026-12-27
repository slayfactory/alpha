# TK-1125 verifier: a second engine from the rules alone (validation A), 27.12.2026

**Equal lots.** With the holes of the text filled the way the stored engine fills them, 99.1 % (February - July) and 99.5 % (October - 18 December) of the filled sticks are the same trade in my engine: price of the order, ms of the fill, stop, ms of the exit, size.
From the text alone, before I opened a stored lot, price and ms of the fill were the same on 78 % and 65 % (version 1, grid 500), and no stop was.

**The disagreement in $.** Version 4 as the site shows it (grid 0, the half taken): 1 400 of 1 404 and 416 of 416 stored lots are in mine. On these, at the stored sizes, the stored side makes **less**: 4 456 against my 4 832 $, and 1 381 against 1 622 $. Nearly all of it is the price of the exits. The trades that differ in anything else are 35 and 9, worth -31 and -7 $ stored.

**Best working thing seen.** Version 4, mode P, my engine, one 500 $ deposit: 5 136 $ with a fall of 43 $, and 1 605 $ with a fall of 17 $. The money is not made by the stored engine's code, by a look ahead, or by kind exit prices.

**What is wrong**, in the order of weight:
1. Half of the lots (738 of 1 398, 223 of 414) fill within 4 ms of the order's arrival and carry 58 and 64 % of my $. Neither engine can prove that a real order is on the book by then: both assume 4 ms.
2. The written rules do not give the trade. Twelve holes are listed below. The stop's quarter alone changes every lot; the fill's taker and the cap (5, 6) some 1.4 and 3 % of them, the life's restart with the last of the cap 0.4 and 1.5 %.
3. The risk / reward shown (1.83 / 1.91) belongs to a **third** taken at 2.5 %. The written rule A3 takes a **half**: 1.65 / 1.62, nearly the same $.

- Scope vs owner words: «делай валидацию всего что есть» - this is one part of it, the engine rebuilt and the look ahead; «а нет тут нигде никакого заглядывания в будущее?» - none found in my engine on 265 064 tapes cut or filled with noise; the stored engine was not run on a cut tape, what stands for it is that it makes the same trades. «максимальная правдоподобность движка» - the 4 ms and the place in the queue stay assumed.
- Speed first: every coin and day instead of a sample. 13.8 billion prints in 678 s (two threads) and 544 s (one), side by side; after that every change was read on cut-out slices in about a minute. No engine turn, no lock.

## 1 - 2. What was built and run

**Removed 27.12 by the owner («другой движок убирай лишнее все тоже»): the code and `/data/tk1125/validate-a`; the code is last in git at 4c517aa86, the lots are gone.**
`kb/task/TK-1125/validate-a/` (Rust, nothing of `src/` in it). Tick store, 592 coins, LYNUSDT out, 1 February - 31 July and 1 October - 18 December. No other day was read. Flight 4 ms.
The blind lots were written and hashed before a stored lot was opened (`/data/tk1125/validate-a/blind/`, md5 of the unpacked lots 1ad88823…, ed868d1e…); how each hole was read then: `validate-a/readings.md`, not touched since. The numbers below are the last full run (`/data/tk1125/validate-a/final/`, md5 7755ad0e…, 408b2257…).
**The 99 % are not blind.** To reach them I compared with the stored lots, and for the order's life I read `src/wickentry/blow.rs`. They show that the two codes do the same thing by the same rules, not that the text alone gives it.

## 3. The lots against the stored cells (grid 0, every contract, no list)

| | Feb - Jul: blows | mine $ | stored $ | Oct - 18 Dec: blows | mine $ | stored $ |
|---|---|---|---|---|---|---|
| **near limit (cell 7101): equal** | **3 339 of 3 369** | 9 378 | 8 790 | **1 388 of 1 395** | 3 282 | 3 044 |
| the blow keyed on another print | 7 stored, 8 mine | 10 | -17 | 1, 1 | 10 | 9 |
| price of the order, stop | 9 | 32 | 29 | 1 | -5 | -5 |
| filled in mine only | 1 | 5 | 0 | 2 | 7 | 0 |
| filled in the stored one only | 1 | 0 | 33 | 0 | 0 | 0 |
| the exit, the size | 4 | 24 | 50 | 2 | -1 | -1 |
| **live's limit (cell 3404): equal** | **3 091 of 3 116** | 7 562 | 6 993 | **1 320 of 1 328** | 2 717 | 2 485 |

The $ differ on equal lots because the stored cells charge a market exit two price steps and I take the next print of our own side.

**Version 4 on the site** (`runs/wk-v4`, set `0-f10h`), $ of the stored lots:

| | Feb - Jul: lots | stored $ | mine at that size | Oct - 18 Dec: lots | stored $ | mine at that size |
|---|---|---|---|---|---|---|
| equal, price of the exit within 0.05 % | 400 | 1 056 | 1 077 | 93 | 84 | 87 |
| same trade, colour exit priced apart | 587 | 4 280 | 4 420 | 191 | 1 598 | 1 641 |
| same trade, stop exit priced apart | 382 | -827 | -584 | 123 | -294 | -97 |
| stop exit at another ms | 29 | -69 | -89 | 7 | -27 | -27 |
| a take in one only, stop, order | 2 | 15 | 9 | 2 | 20 | 18 |
| stored only | 4 | 23 | - | 0 | 0 | - |
| mine only | 2 | - | (14) | 1 | - | (2) |

My 500 $ have no room for 25 and 27 lots; 21 and 24 of them are missing in the stored list too, 4 and 3 stand in it.

**Whose fault, one trade each**

| class | the trade, print by print | who |
|---|---|---|
| exit price at the stop | BIRBUSDT short, 3 February. Buyers sweep .28485 -> .31088 in one ms (…810, 52 326 $): our .30182 is filled and the stop .31064 is passed in the same sweep. Our order is on the book at …818; the next buy prints at .29584 (mine, +3.25 $). Stored: .30210 by the book (-0.24 $) | neither is proven; stored is harsher |
| limit at the stop | PLAYUSDT long at .065, fill …060633. Next print after the stop .06706 at …655: mine is filled at the stop, .06355 (-4.95 $); stored sells into the book at .0668 (+5.97 $) | mine too harsh, the bid stood above the limit |
| equality of 2 % and 5 % | LABUSDT 1784592121083: .135 x 1.02 = .1377 exactly, traded at …102. Mine sends there, stored waits for …104. BULLAUSDT 1793082305494 the same at .102: stored sends 1.7 s later and is not filled. PORTALUSDT 1796420805723: .0098 -> .00931 is 5 % exactly | stored: rounding of floats; no $ to speak of |
| prints off the price grid | ARIAUSDT 1776191220632: extreme .15462 on a .0001 grid. Mine drops such prints, stored keeps them. KGENUSDT 1791795306859: live's order stands at .15887 on a .0001 grid | stored: an order no exchange takes; 10 lots, 3 $ together |
| still line | CHIPUSDT 1776323900288, ARXUSDT 1782191629228, AZTECUSDT, GENIUSUSDT: over 10 % in mine, within it in the stored one | the text («within 10 %» of what); 4 lots, 23 $ |
| the exit's ms | DUSDT 1775358779956: the price goes between .0188 and .0234 inside 25 ms; stored out 7 ms after mine at .0227 instead of .0205 | neither; one lot, 26 $ |

## 4. My $ beside the stored ones (one 500 $ deposit, grid 0)

| $ / fall / lots / won / mean plus over mean minus | February - July | October - 18 December |
|---|---|---|
| version 4 stored, half taken | 4 479 / 46 / 1 404 / .663 / 1.65 | 1 381 / 25 / 416 / .663 / 1.62 |
| **mine, P** | **5 136 / 43 / 1 398 / .678 / 1.74** | **1 605 / 17 / 414 / .676 / 1.95** |
| mine, Q (rests though the price was beyond) | 5 209 / 46 / 1 486 / .669 / 1.71 | 1 634 / 31 / 474 / .639 / 1.94 * |
| mine, blind (from the text) | 5 631 / 52 / 1 368 / .706 / 1.76 | 1 365 / 59 / 400 / .650 / 1.87 * |
| version 1 stored (`assembly.md`, row 0, mean of 4 grids) | 2 102 / 68 / 1 102 | 954 / 52 / 406 |
| mine, version 1, P | 3 018 / 53 / 1 102 / .567 / 1.88 | 1 263 / 32 / 402 / .597 / 1.78 * |

\* without 1 October. P on the same days: 1 556 / 17 / 407.
Q against P: +73 and +78 $. The refusals do not make the result.
Version 1 is 30 and 24 % lower in the store than in mine on as many lots: its market exits walk the book. **Mine is the kind one there: take the stored number, not mine.**
The size by the book was not in the blind run. Mine uses 500 $ of notional and the cap by the second after the fill; the stored sizes in version 4 were taken as given in section 3.

The set shown, by the same count on the stored lots: a third taken 4 494 and 1 390 $, plus over minus 1.87 and 1.92; a half 4 479 and 1 381 $, 1.65 and 1.62; none 4 522 and 1 399 $, 1.83 and 1.86 with a fall of 55 and 31 $.

## 5. Look ahead

My engine, version 1 and 4, P and Q. Every send, refusal, fill, stop, take and exit is asked again on a tape that **ends at that ms**, and on a tape whose later prints are replaced by noise.

| | blows | decisions | tapes cut + tapes of noise | differ |
|---|---|---|---|---|
| February - July | 7 971 | 134 023 | 91 077 + 91 077 | **0** |
| October - 18 December | 3 642 | 62 876 | 41 455 + 41 455 | **0** |
| planted: the extreme of the 5 ms after the send is known | 1 214 | 21 110 | 13 649 + 13 649 | 1 565 + 1 565 |

Seven blows of October - December were taken as given (the coin was silent for 5 minutes, its price of 1 s ago is not in the slice).
Known only afterwards, by design, in both engines: the cap of the size (what trades at our price or beyond in the second from the fill). It only cuts a lot down, the way a part fill would.
**The stored engine itself was not run on a cut tape**: it reads a context store built beforehand, no cheap way was found. What stands for it: the same trades as an engine that does not look ahead, on 99 % of the sticks.

## 6. Placebos (version 4, list and still line, $)

| | February - July | October - 18 December |
|---|---|---|
| version 4, P | 5 136 | 1 556 |
| the side turned over at the same fill and price | -5 274 | -1 436 |
| a robot that joins the break one flight after the fill, taker | -2 323 | -566 |
| the same limit, stop and exits at a random moment of the same coin and day, 20 seeds | all minus: -166 … -394 | all minus: -35 … -159 |

The exits and the fees make nothing by themselves; the moment does.

## 7. The holes of the rules (what the stored engine does)

1. The stop is a quarter of the blow's **per cent** (from the price 1 s before to the extreme), put on our own price. The text allows a quarter of the way in price.
2. The order's life (MACD 6/52/21) **starts again at each new extreme until the order is sent**, not at the blow; an extreme during the flight does not restart it.
3. The four grids are four starts of the 0.25-s bar: 125, 187, 0 and 62 ms for 0, 250, 500 and 750. «250 ms» of a 250-ms bar says nothing.
4. The running extreme starts with the second **before** the blow's print, so it can be older than the blow (AGTUSDT 1794398547324).
5. The order's own arrival ms refuses, it does not fill. The fill comes strictly after it, a whole price step beyond, by the taker that would meet us: BANKUSDT 1797301403065, a **sell** print at .01121 does not fill our .0112, the buy 36 ms later does.
6. The size cap counts from the fill's ms, one second, our price or beyond, only the takers that would meet us: ZEREBROUSDT 1796424523504, 26.6 $ and not 300 $.
7. Size = 5 $ / (stop + 0.049 % of fees); without the fees a lot with a stop of 1.25 % is 4 % larger.
8. The 1 s of version 4 counts from the order's **arrival** and holds for the list only; `risk-set.md` says from the blow's print. The still line keeps the MACD life.
9. After a refusal: again at the news if the bounce still stands, else at the next bounce.
10. The quiet minute is strictly more than 60 s from the blow that opened it.
11. The price step is the coarsest 1-2-5 grid of the day before's prints, single prints off it allowed (border between 12.6 and 21 %; mine 15 %). «Under 0.01 %» is of the **order's** price, not of the day before's (325 of 325 listed, 81 of 81 not).
12. The stop is awake from the fill's ms, nothing leaves before fill + 4 ms.

Also unsaid in the text: 1 February is left out; «within 10 %» of the still line has no base named.

## Not checked

- The exits by the book and the size by the book: not rebuilt from raw books. On stop exits they are worth 243 and 197 $ against my prints, on the harsh side.
- The place in the queue and whether an order really stands after 4 ms. My fill needs a whole step beyond the price, so the queue at our price is passed; a sweep that stops inside our own size is not seen.
- Grids 250 and 750 were not run; 500 only on the slices, before the last full run (99.1 % both ranges).
- Other days: closed for me.
