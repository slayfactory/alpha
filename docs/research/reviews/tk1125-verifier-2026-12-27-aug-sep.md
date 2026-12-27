# TK-1125 verifier: the one reading of August - September 2026 and «true to life» (H-616 / H-621, В-389)

`t3/tk1125-validate-b` @ 096ed8f2d0bd376b361a4620444724e3b71d6ce8: `tk1125-critic-2026-12-27-aug-sep-reading.md` + `.tsv`, `tk1125-critic-2026-12-27-true-to-life.md`.

**Verdict: LAND. My own count from the sealed lots gives every version's row to the cent, the marks stood before any lot existed, and «confirmed» is right by the frozen words. Three texts to repair; none moves a mark or a row.**

Scope vs owner words: «нужна максимальная правдоподобность движка» -> every lot walked again from the tape, section 3; «делай валидацию всего что есть» -> sections 1 - 4; «меня интересует всегда просадка и риск ревард» -> in every row. Nothing beside these.
Speed first: one standalone Rust program (`/data/tk1125/ver-augsep/main.rs`, output `out3.txt`), 10 s a build after the first, one to two minutes a pass on 4 threads; no engine run, no lock.

## 1. What stood before what (UTC, 27.12)

| moment | what | source |
|---|---|---|
| 16:05:44 | the marks, 923820c4f, on GitHub | CI start of that push |
| 16:16:23 | the first lots of the pass on disk | file times under `sealed-final/run` |
| 16:57:04, 18:36:51 | the two seals | `sealed.sha256`, `sealed-final.sha256` |
| 18:44:28 | the table of the stand-in for slow orders | `stand.json`, not written since |
| 18:47:23 - 18:50:30 | the stored reader writes the first file that holds $ | systemd journal |
| 18:57:46 | the method and the health counts, 472018b15, on GitHub | CI start |
| 18:57:53 | the first command that prints a $ of these days | the critic's session log |

- The marks' section and the method's section are byte for byte the same in the head as in their commits. The factors 0.9948 and 0.9900 follow from `v-both/versions.tsv`.
- 88 of 88 hashes hold on srv and equal the list on `t3/tk1125-site-sets`.
- The $ file lay on disk for seven minutes before the method was pushed. The log shows it was only listed by name in that time, so «before any $ was opened» is true.

## 2. The rows, from the sealed lots

| | $ / largest fall / risk-reward | August | September | long | short |
|---|---|---|---|---|---|
| version 4, a third taken | **1 339.64 / 35.24 / 1.72** | 730.32 / 35.24 / 1.76 | 609.33 / 28.52 / 1.72 | 943.67 / 26.26 / 1.70 | 395.98 / 22.76 / 1.76 |
| version 1 | **603.03 / 106.05 / 1.47** | 349.52 / 57.55 / 1.51 | 253.50 / 106.05 / 1.46 | 309.49 / 122.55 / 1.56 | 293.54 / 83.77 / 1.37 |

Versions 2, 3, 4 with nothing and with half taken also equal the page. Version 4 less version 1: 736.62 $, 3-day blocks 375 .. 1 125.

The marks word by word: 737 >= 249; 1 340 >= 643; 35 < 106 and <= 50; 1.72 >= 1.6. With ROBOUSDT in, mark 3 reads «refuted» and the whole «left open», as the record says.

## 3. Every lot once more from the tape

For each lot of version 4 (2 358 on four grids) and version 1 (2 057) I rebuilt, from prints up to each moment only: the reference, the 5 % print, the extreme known at the send, the 2 % bounce, the price, the order's life, the fill, the stop, the size, and the exit (stop or colour).

- **2 353 and 2 053 lots have no difference.** Of version 4's other five, four are one BTWUSDT stick whose extreme moved by less than half a price step (the engine's own rule), one is a stop and a colour exit in the same ms. Version 1's four are the same BTWUSDT stick.
- Five lots by a fixed draw, read from the signal to the exit: 龙虾USDT short 19.08, KOMAUSDT long 5.08 and 2.08, MARSCOINUSDT long 7.09 (a stop, -4.95 $), BULLAUSDT short 3.09. All five agree in every item above.
- Still coins: 240 of 240 minute closes in every window, all before the stick's minute.
- Step: 31 978 coin-days equal the day before, 0 differ, 5 are a coin's first day.
- The refused list looks at the book and the prints up to the arrival only (`looks/src/bgrid/quote.rs:judge`).
- Exits without a usable book: two VANRYUSDT sticks of 7 August, 12 $ a grid of version 4's 1 340.
- Exit by the book against the last print: 0.33 % worse on average, at most 0.21 % better.

## 4. ROBOUSDT, 4 September 12:30:11.178

Turned away by the 500 $ alone, on all four grids: CFGUSDT holds 366.36 $, the lot asks 380.44. No other rule touches it. With CFGUSDT missed: **1 241.62 / 100.07 / 1.62**; with both in: 1 282 / 80 / 1.63.

| ms from the fill | tape and book |
|---|---|
| 0 | filled at 0.01088 by a seller's print at 0.01087 |
| +14 | the stop, 0.010742, is crossed; 0.0105 at +16, 0.01007 at +18 |
| +18 | sold at market: -28.7 $ |
| +18 .. +118 | the limit at the stop waits; lowest print 0.00977 at +30, no buyer above 0.01019 |
| +118 | bids: 5 $ at 0.00935, then 8 422 $ at 0.009 |
| +210 .. +261 | buyers are back at 0.0105 - 0.0109, above the stop |
| +253 | the model's sale; bids: 10 $ near 0.0105, 23 $ near 0.0092, then 0.009 |

- **The loss is real, and a little larger than written.** The walk prices what lies more than 10 % below the best bid at a flat 12 % (`src/wickentry/book/walk.rs:34`, `BEYOND`), hence 0.00924 and -57.5 $. By the levels themselves the sale is at 0.00905: -64 $, or -66 $ at +122 when the order would arrive. The fall to plan with is then about 107 $, 21 %.

## To repair (texts)

1. **Section 4.1, the reason.** «the price falls on, and the loss is 57.5 $»: at the sale the price had come back (last prints 0.0105 - 0.0109); the bids were gone. The same lot at that ms's print loses 14 $. So idea 1 of section 6 has a twin with equal standing: leave the limit standing until the bids return (buyers traded past the stop from +210 ms). For other days only.
2. **Section 1, the forecast.** «Both came in near the middle» is true of the $. The lots did not: 590 against 260 .. 565 for version 4, 514 against 235 .. 460 for version 1, and 148 on still coins against 65 - 130. The $ are in the middle because more lots earned a fifth less each; section 4.5 has the half of it.
3. **Section 0 against 4.4.** «depend less on the speed of the order» comes from the fills of every contract (30 %). Version 4's own lots are at 53 % and 62 % of its $, as on the seen days. One clause in 4.4 closes it; the frozen section stays.

## Not checked

The 24 draws «as in life» and «the worst sensible», and the money plan of section 5 (only text against the table file); the seen months' columns; the first seal, left unread; two sends the third pass's own list names and no pass judged.

False positive: one sample, four grids of nearly the same trades. A look ahead in the entry, stop, colour or size would show as a difference in section 3; one in the vendor's book times would not.
False negative: the deposit turned away 104 lots a grid worth +116 $.
