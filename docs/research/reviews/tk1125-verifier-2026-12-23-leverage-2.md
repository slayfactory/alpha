# TK-1125 verifier: leverage 2 and reinvestment on cell 1504, 23.12.2026

Object: `t3/tk1125-leverage-2` @ 49e8968e03b7564e4fd38fe9fba23cbc43d78401 (19 files). Note: `kb/task/TK-1125/leverage-2.md`; files on srv `/data/tk1125/lev2/`.
**Verdict: LAND.** Every table of the note comes back from my own walk to the cent. Before the owner sees the numbers again the page should move to the mended tables (section 6); the 2x reinvested column needs two sentences beside it (section 7).
Scope vs owner words: «мне нужно 2 варианта / компаундинг без плеч и с плечом» and «зачемвкладки. просто настройки такие сделай» - four countings, two switches on one book, as asked. «вот эта сделка просто кажется странной … почему выход над графиком вообще? не на уровне стопа?» - answered in section 4; the page still shows the old price.
Speed first: no engine, no build, read-only on srv, 2 threads; my sizing walk over the stored lots takes seconds, the tape pass over 1 001 moments was cut in parts of 38 - 89 s.
CI of the head SHA: GC success, Quality success.

## 1. The four columns and look-ahead
Own sizing walk from `walk.tsv`, `fills-cap.tsv`, `rr-lots.tsv` and the day steps (413 lots a grid under 0.01 %):

| mean of four grids | 1x fixed | 2x fixed | 1x reinvested | 2x reinvested |
|---|---|---|---|---|
| end, $ | 1 500.70 | 2 392.68 | 2 996.50 | 7 080.44 |
| drawdown, % | 10.48 | 20.05 | 9.60 | 24.78 |
| Oct / Nov / Dec, % | 123 / 55 / 22 | 234 / 107 / 38 | 215 / 64 / 16 | 662 / 120 / -15 |
| long / short, $ | 545 / 456 | 1 027 / 866 | 1 264 / 1 233 | 3 120 / 3 460 |
| Sharpe | 10.53 | 10.18 | 9.91 | 7.97 |

Same set of kept lots, sizes equal to 0.0001 $, all equal to the note. The walk without the prints' cap gives 3 700 and 22 233 $, equal.
- **A lot is sized only from lots closed at or before its fill.** The order is sent earlier than the fill; no lot of the book closes between a kept lot's order and its fill (0 cases), so sizing at the order gives the same end to the cent.
- **One more look ahead, not in the note:** the seven lots a grid of 1 October take the price step of their own whole day (there is no day before). They are the first of the compounding: without that day 1x reinvested ends at 2 708 instead of 2 997 $, 2x at 6 184 instead of 7 080 $. No sign changes.

## 2. The $ filled
- The $ of the second, counted by me from the tick store (price and quantity) for all 1 001 moments: equal to `m_in_usd` on every one.
- **Sharing:** no two kept lots of a grid have the same coin, side and second (0 pairs), so the rule is right and takes nothing here.
- **Fill against the exit:** 110 lots a grid close within a second of the fill, so prints after the exit could have been counted. They matter for 2 lots a grid at 2x reinvested: with the prints before the exit only, 7 069 instead of 7 080 $. At fixed sizes no lot.
- **What the cap does not say:** it gives us 100 % of the $ that traded at our price or beyond, as if nobody stood before us. Fixed 1x takes 93 % of its $ in the fill's own millisecond, 2x reinvested 62 %. With a quarter of the second's $ (the lots' stored exit prices kept, not walked again): 1x reinvested about 2 560 $, 2x reinvested about **3 670 $, drawdown 38 %**.

Three of the largest orders (grid 750), my own level-by-level replay of the stored book:

| order | traded against it: fill ms / before the exit / second | exit used | my price: book before / after |
|---|---|---|---|
| EVAAUSDT long, 1796438708243, 13 931 $ | 21 831 / 21 840 / 49 925 $ | 1.17863 | 1.19310 (-15 ms) / 1.17647 (+11 ms) |
| POWERUSDT short, 1796606583130, 13 930 $ | 8 642 / 123 621 / 410 803 $ | 0.187158 | 0.186753 (-1 ms) / 0.187621 (+26 ms) |
| FIGHTUSDT short, 1796044050241, 13 882 $ | 22 998 / 205 025 / 205 025 $ | 0.020760 | 0.020696 (-15 ms) / 0.020754 (+11 ms) |

All three are filled whole within 1 ms. The exits used are worse than the book before and within 0.25 % of the book after. The orders stand.

## 3. The ceiling
All nine rows equal (2x, 5 000 $: 7 792 $, 16.76 %; none: 7 080 $, 24.78 %).
- The difference of 712 $ is the sum of large pluses and minuses. The ceiling gains most on POWERUSDT 1796984724778 (+331 $), 1797486409043 (+246 $), 1797002587710 (+235 $) and FIGHTUSDT 1796971009696 (+231 $); it gives up most on FIGHTUSDT 1795997064137 (-418 $).
- Without the first of them 8 059 against 7 553 $; without the first two 8 210 against 7 950 $; without three 8 376 against 8 324 $; without five 8 856 against 9 311 $. **So the gain in $ hangs on three losing lots.** Two of the four largest are the two mended exits.
- The drawdown does not hang on them: 16.8 against 22.7 - 22.9 % in each of these cuts, and on each grid lower with the ceiling (16.4 - 17.3 against 22.7 - 27.9 %).

## 4. The mended exits
Both are **stops** (`how` 4): the tape went through the stop before the exit reached the book.

| | POWERUSDT 1796984724778 | FIGHTUSDT 1796971009696 |
|---|---|---|
| order / stop | 0.175 / 0.17758 | 0.036613 / 0.037241 |
| exit after the fill | 4 ms | 5 ms |
| book before | 14 ms old, ask 0.16452 | 13 ms old, ask 0.03460 |
| **first book after** | **16 ms late**, ask 0.17935 | **13 ms late**, ask 0.03800 |
| buys of the exit's ms: mean, highest | 0.17793, 0.18186 | 0.03796, 0.03810 |
| buys of the 17 ms from the exit: mean | 0.18219 | 0.03824 |
| old price (all books) | 0.18426 | 0.03875 |
| mended, 1x fixed / 2x reinvested | 0.18235 / 0.18444 | 0.03810 / 0.03817 |
| my replay of that book, the same sizes | 0.18283 / 0.18493 | 0.03801 (the print's 0.0381 holds) / 0.03817 |

- **Is it honest: yes, and it leans against us.** It is a real book, inside the prints of those milliseconds; both coins were still running our wrong way, so 13 - 16 ms later is dearer than the moment itself. It is not the price at the exit: small orders of that ms paid 0.1779 and 0.0380 on the mean.
- The walk spreads a band's $ evenly; on POWERUSDT the real asks stood further away, and my price is 0.26 % worse (0.9 $ at 328 $, about 31 $ at 11 557 $).
- To the owner's question: the stop was at 0.17758. The price jumped from 0.1645 to 0.1799 in 18 ms and passed it. The old 0.18426 was no price, a constant 12 % over a stale book.
- **Flags off:** `walk.tsv` of both fixed books and the lots, grid and grids tables of 1x fixed are byte-equal; `money.tsv` has three new columns, the common ones equal. The reinvested books and the 2x reader were not run again with the flag off; the code path is the same.

## 5. The empty volume band
- The band is not empty: it holds **one** walked lot. Its gap is 0.00 bps at leverage 1 and 0.47 - 0.51 at leverage 2. The charge of CTUSDT is one lot's rounding, so a limit of 0.05 bps decides by chance. **The rule is right at leverage 1 and wrong at leverage 2.**
- **Honest there: the charge of all lots, as at leverage 1.** At 2x that is 123 bps (fixed) and 129 bps (reinvested) by my count over all 5 230 walked lots; the code's own set gave 107 - 109 bps at 1x where mine gives 115 - 117.
- What it takes: 2x fixed 2 408.80 -> about 2 394 $; 2x reinvested 7 174.92 -> about 7 050 $ (-1.7 %, the day is the first of the compounding).
- From the tape alone CTUSDT is cheaper: the long 42 bps under the model's price over the prints that would fill it, the short 1 bp the other way. So the charge of all lots leans against us.
- The rule to write: a band with fewer walked lots than a fixed number (say 30) takes the charge of all lots, in place of the 0.05 bps.

## 6. Which tables the site should carry
**The mended ones: `/data/tk1125/lev2/out-both/` = `--beyond-after` on both `book walk` and `book flight`**, the rest as now (`--lots-own --lots-step-under 0.0001`, no `--order-ceil`). One set for all four countings.
- The live page still holds `out/` (grid 0: 1 494.87 / 2 380.59 / 2 957.58 / 6 818.07 $) with the POWERUSDT exit at 0.18426. With the mended set: 1 496.33 / 2 396.63 / 2 963.86 / 6 907.80 $.
- The default view (reinvested, 1x) moves by +0.2 %; 2x moves by +1.3 % and is still about 1.7 % too high by CTUSDT until the rule of section 5 is in.

## 7. Texts for the note
1. Weak points, add: «The fill takes 100 % of the $ that traded at our price or beyond in the second, as if we stood first. With a quarter of it (exit prices kept) 2x reinvested ends at about 3 700 $ with a drawdown of 38 %, 1x reinvested at about 2 600 $.»
2. Weak points, add: «1 October (7 lots a grid) takes the price step of its own whole day. Without that day the reinvested books end at 2 708 and 6 184 $.»
3. Ceiling, add: «The 712 $ between 5 000 $ and no ceiling hang on three losing lots (without them 8 376 against 8 324 $); the lower drawdown does not.»
4. The empty band: replace «Leverage 2: that band's charge is 0.47 - 0.51 bps, not 0, so the rule does not reach it and CTUSDT keeps almost the model's price; what 114 bps would take there is not counted.» by «The band holds one walked lot. At leverage 2 its gap is 0.47 - 0.51 bps, so the rule does not reach it; the charge of all lots (123 - 129 bps) would take about 14 $ (fixed) and 125 $ (reinvested).»

## Not checked
The engine pass at leverage 2; the exits of the other lots against raw books; МПП / МПУ; the open lots marked together; the page's drawing.
