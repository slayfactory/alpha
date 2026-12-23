# TK-1125: the hypothesis bank of the wick / impulse strategy with the MACD exit (22.12.2026)

Owner words: «агрегируй банк гипотез. я пошел. не скупись на гипотезы и тесты» · «не то что бы мне это не нравится просто если это прям механика, то давай туда тоже гипотезы ебанём» · «Еще как гипотезу возьми - нахождение в конце проьойного сетапа» · «ты можешь погонять какие то микроструктурные вещи нормально подключив сторедж к серверу» · «Попробуй взять из hft какого то там подрядчика. У нас ключ есть сравни с бинансом».

**State: descriptive; critic 22.12, four rounds, all lists applied here (`docs/research/reviews/tk1125-critic-2026-12-22-hypothesis-bank.md`, `…-hypothesis-bank-3.md`, `…-blow-entry-prereg.md`); § 7.3 and the real-book table of § 8.2 came after them and have no record.** Every number is a model on 1 Oct – 18 Dec 2026 (LYN out), one market regime, the same three months for the search and for the reading. No forward run (В-358). Nothing here is a verdict.

**The bar of the search (В-369, owner 22.12: «искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «либо где огромный винрейт типа 90%+»).** Rows are ranked by it: winners many times a short stop, or 90 % of wins without a wide stop, or another place. New rows: H-486 with the blow instead of against it (`bs=f`), H-487 a 1 % stop with the size from the risk (В-368, `rx=s`).

How to read: «$ a phase» = the sum over the four start phases / 4, one limit 500 $. Three months as Oct / Nov / Dec, L / S = long / short. [a..b] = 95 % band of a bootstrap over 3-day blocks. Book 4034 = the site book (MACD 6/52/21), 4005 = the same with 12/104/42, 4350 = the ladder run's base ladder with 12/104/42 (PS-1463). Fees: maker 1.4, taker 3.5 bps + 2 ticks. Outputs and reading scripts: `bank/`.

**Python (В-339, the owner: «я писал всё в раст»).** The passes behind this page — over the tick store (`react*.py`, `flowall*.py`, `ava3x.py`, `sim2.py` …), over the vendor's order book (`obq.py`, `obq_b.py`, `fullbook*.py`), and the exits replayed on saved price paths (`exit-scan/ex*.py`, `turn-entry/`) — were written in Python by the coordinator against that order. They are a look: no figure of them is a result before the Rust engine repeats it, and no new pass is added in Python. These 64 scripts are out of this branch: git tag `archive/tk1125-python-scans-20261222`, srv `/data/tk1125/top-loss/`. What stays here in Python only tabulates stored results (`*_read.py`, `*_real.py`, `bookpx.py` on stored answers) or fetches files. The Rust path: `t3/tk1125-blow-entry` (§ 2.5), the state exit (landed), the distance key (§ 7.3).

## 1. Best directions first

| # | hypothesis | what the tape says | what decides it |
|---|---|---|---|
| A1 | **No ladder, no race: after a blow of 4 % within 1 s, one order at the blow's own extreme, sent 0.15–1 s later, stands 5 s, left by 12/104/42** | §2.3, the engine's coin list and armed hours: **needs a stop that sleeps for 10 s (ours): awake at once −404 $ [−747..−91], a 3 % stop awake at once +948 [281..1 774]; with exit 6/52/21 +636 [−185..1 487]; the slow exit adds +806 $ on trades in minus and −70 $ on trades in plus.** With the sleeping stop 624 trades +2.20 $ each, **+1 372 [711..2 146], +728 / +402 / +242, L +864 S +509** at 300 ms; the same at 150 ms (+1 405), 500 ms (+1 336), 1 s (+1 059) | widened band [113..2 631] over 292 cells, +998 $ when the cell is picked on two months and read on the third. **Honest form: stop 5 % awake at once +1 012 [319..1 866], through the real book +827 [188..1 547]; the 300 ms can be replaced by a bounce of 1–3 % (+925 … +1 173, §2.5), the 5 s not yet.** Then Rust |
| **A1b** | **The same entry with no clock (protocol `blow-entry-prereg.md`): blow 4 % → bounce 2 % → one order at the extreme → taken away when the 6/52/21 wave breaks; exit 6/52/21** | §2.5, critic's replay on four grids: 366 trades, **real book +531 [141..962]** (+168 +240 +124; L +231 S +300), plus → three weaker bars +661, 12/104/42 +904; 292 of the 366 blows are not traded by the ladder; on one 500 $ order +557 against the site ladder's +301 | widened band [−135..+1 197]; the stop: 3 % +236, 5 % +531, none +700; the engine run, the real delay, the queue |
| **A1c** | **The limit keeps its distance: it stands only while the price of 200 ms ago was 1 % or more away** | §7.3, a look, critic's count: no percent stop, one 500 $ order at a time, real book, exit 6/52/21: +313 → +1 088 $ [534..1 635], difference +775 [530..1 016], three months of three; longs +762, shorts +325 (its band crosses 0); not E1's trades; the avalanches stay | the Rust key and the registered run `distance-prereg.md` |
| A2 | The fast version: one order 0.5 % below the bid 50–250 ms after the blow | §2.1–2.2, inside the gate: +1 519 [933..2 217] at 50 ms, +1 173 at 100 ms, +1 293 at 250 ms; the fast fills are the bad ones | real delay; A1 looks sturdier for the same money |
| B | **Slower exit 12/104/42 instead of 6/52/21** | 4034 +2 278 → 4005 +4 088; ladder run 4301 +2 245 → 4350 +5 110 (+2 260 / +1 225 / +1 625; L +2 727 S +2 382), difference +2 865 [1 507..4 314] | already registered (PS-1463), the critic's reading |
| C | **An exit order triggered by the fill itself, resting half way back** | 4034: +10 252 / +7 062 / +5 383 / +4 362 / +3 735 $ at a delay of 1 / 3 / 5 / 8 / 12 ms, +2 478 at 100 ms (book +2 278); 4005: +4 230 / +3 902 at 8 / 12 ms (book +4 088), so with the slow exit the gain ends at about 10 ms | the real delay of a triggered order on Binance; the hole closes in 2–5 ms (§4) |
| D | **The end of a breakout** (the owner's idea) | §3: an old daily breakout the blow's way 5.1 $ a position against 1.9 $ without one | sizing test, the critic |
| E | Leaving by a resting order at the exit signal (0.05 % better than the ask, then market) | 4034 +611 [39..1 139], 4005 +638 [288..957] at 3 s | real queue; the book replay |
| F | Coins without a Binance spot market | 4350: 1 378 positions +4 657 $ (3.38 $ each) against 302 positions +453 $ (1.50 $ each) on coins with spot | known beforehand, confounded with the coin's kind |

## 2. Entry without a ladder (A1, A2)

A blow = the price stands X below the price one second earlier (above, for shorts). `delay` ms later ONE post-only 500 $ order goes `deeper` below the last sell print and stands 1 s; it fills only on a print beyond it. Stop 0.1 % beyond the extreme, live 10 s after the fill. One event per coin and side a minute.

### 2.1 All coins and days of the tick store (41 233 coin-days, 429 coins; the first scan saw only the coin-days where a ladder had filled and is not quoted)

| X, delay, deeper | trades | $ each | $ a phase | months | 
|---|---|---|---|---|
| 4 %, 50 ms, 0.5 % | 3 022 | 1.10 | +3 318 [1 415..5 171] | +2 594 +1 115 **−391** |
| 4 %, 100 ms, 0.5 % | | | +2 836 [1 146..4 576] | +2 322 +815 −301 |
| 4 %, 250 ms, 0.5 % | | | +2 372 | +2 330 +1 118 −1 076 |
| 5 %, 50 ms, 0.5 % | 1 875 | 1.46 | +2 734 [1 434..4 149] | +1 600 +625 +509 |

### 2.2 The coin choice decides: the engine's coin list and armed hours (rank 1–25 of the hour AND the coin armed for 24 h, the top 20 for 72 h, after a known wick; two of the engine's conditions, not all of them)

| 4 %, 50 ms, 0.5 % | trades | $ each | $ | months |
|---|---|---|---|---|
| **armed, rank 1–25** | 785 | 1.93 | **+1 519 [933..2 217]** | +767 +604 +148, L +930 S +589 |
| armed, rank worse | 86 | | −14 | |
| not armed, rank 1–25 | 852 | −0.05 | −39 | Dec −317 |
| not armed, rank worse or unknown | 1 299 | 1.43 | +1 853 [21..3 735] | +1 654 +318 −120: October |

Inside that coin choice (`react4.out`, `combo.out`, `rob.out`, `dep.out`):
- Blow 3 % (50 ms): +1 646 on 1 333 trades, thinner a trade (1.23 $); without the best 5 % of the trades it is −229.
- An order when the fall STALLS (no new low for 20–500 ms) is worse at the bid (+640 … +884) and at the market (−213 … +424); at the extreme +738 … +1 074.
- Deeper orders: 1 % +1 120 on 443 trades (2.53 $), 2 % +411, 3 % about zero.
- A resting target on the whole way back adds a little (+1 826 against +1 708 on the same sample), half way back takes from it (+1 450).
- Exits: 12/104/42 +1 519, 8/70/28 +1 329, 20/170/70 +1 225; the controls: hold 5 s +242, 10 s +1 072, 20 s +1 029, 60 s +669. On A1 a hold of 20 s gives +1 334 against +1 372: the MACD is NOT shown to be better than a clock here.
- Coins above 300 M$ a day: 131 trades, 5.31 $ each, all months positive; below 70 M$: 0.76 $ each.
- **Fills later than 300 ms after the order: 260 trades, 3.60 $ each, wr 68 %, +936 [384..1 573]; within 20 ms at a 100-ms delay: −2.31 $.** The same at both delays. A quick fill = the fall is still running. That gave A1.

### 2.3 A1: wait, then rest at the extreme already seen (called «the second prick» in the scripts)

W ms after the blow ONE order goes to the extreme known 50 ms earlier; a print beyond it fills it; it stands 5 s. `react5.out`, `dep5.out`, all inside that coin choice.

| X | sent after | trades | $ each | $ a phase | months | L / S |
|---|---|---|---|---|---|---|
| 4 % | 150 ms | 629 | 2.23 | +1 405 [779..2 178] | +785 +343 +277 | +885 +520 |
| 4 % | 300 ms | 624 | 2.20 | +1 372 [711..2 146] | +728 +402 +242 | +864 +509 |
| 4 % | 500 ms | 593 | 2.25 | +1 336 [594..2 282] | +909 +251 +175 | +821 +515 |
| 4 % | 1 s | 527 | 2.01 | +1 059 [373..1 797] | +653 +215 +191 | +578 +481 |
| 4 % | 2 s | 472 | 1.84 | +868 [393..1 386] | +529 +190 +150 | +486 +381 |
| 5 % | 300 ms | 372 | 2.76 | +1 025 [445..1 599] | +568 +214 +243 | +711 +314 |
| 5 % | 1 s | 314 | 3.48 | +1 093 [439..1 932] | +675 +144 +273 | +615 +477 |

- 4 %, 300 ms: wr 59 %, mean win 10.9 $, mean loss −10.4 $; adverse excursion (МПУ) mean −2.3 %, worst 1 % −15 %, worst −21 %; the worst trade −79 $; days: drawdown 75 $, worst −73 $, sharpe of days 6.7.
- One 500 $ order at a time over all coins: 587 trades, +1 280 $ (+632 +391 +257), drawdown 173 $; with reinvesting 500 → 4 868 $, drawdown 32 %. At 1 s: +1 008 $, 500 → 2 941 $.
- Concentration: without the best 5 coins +283, without the best 5 days +578, without the best 5 % of the trades +290; 71 % of 56 coins positive. Extra cost of 0.1 / 0.2 % a trade: +1 060 / +748.
- Speed of the robot matters little: 150 ms to 1 s cost a quarter of the money. Deeper than the extreme (0.25–1 %) is not better a trade; standing 20 s instead of 5 s takes Dec to about zero; at X 3 % the band includes 0.

The critic's stop table for A1 (4 %, 300 ms, the same 624 trades, exit 12/104/42):

| stop | $ | months |
|---|---|---|
| 0.1 % beyond the extreme, awake at once | −404 [−747..−91] | −216 −96 −92 |
| … awake after 3 s / 5 s / 7 s | +278 / +769 / +1 127 | |
| … awake after 10 s (all tables above) | +1 372 | +728 +402 +242 |
| none | +1 368 | +706 +375 +287 |
| 1 % / 2 % from our price, awake at once | +383 / +626 | |
| **3 % from our price, awake at once** | **+948 [281..1 774]** | +528 +323 +97 |
| 5 % from our price, awake at once | +1 012 [300..1 805] | +628 +304 +80 |

Controls of the critic (same order, exit and stop): a quiet moment −0.67 $ a trade (16 321), a blow of 1–2 % −0.6, 2–3 % −0.32, 3–4 % +0.05, 4 % and more +2.20: the size of the blow is the edge. 430 of the 624 trades have no 4350 fill within 60 s (+1 288 $): additional money. One 500 $ order for both: 4350 +1 193 → +2 102 $.

### 2.4 A ladder that reacts: a second order only after the first is filled

The second prick (300 ms) as the first order; when it fills, one more order D lower, in the book 0 or 100 ms later; both leave by the same turn of 12/104/42. `ladder1.out`, 24 cells, one-lot base +1 375 (4 %) and +1 026 (5 %).

| X, D, delay | second fills | both orders | months | second lot, $ each | worst position |
|---|---|---|---|---|---|
| 4 %, 0.5 %, 100 ms | 337 | +2 193 [946..3 738] | +1 316 +581 +296 | 2.65 | −132 $ |
| 4 %, 1 %, 100 ms | 292 | +1 670 [768..2 713] | +961 +555 +153 | 1.34 | −144 $ |
| 4 %, 2 %, 100 ms | 221 | +1 940 [1 078..2 973] | +1 040 +489 +411 | 2.95 | −156 $ |
| 4 %, 4 %, 100 ms | 102 | +1 698 [1 071..2 353] | +682 +499 +518 | 3.28 | −191 $ |
| 5 %, 0.5 %, 100 ms | 215 | +1 644 [722..2 638] | +1 037 +262 +345 | 3.04 | −154 $ |

The second lot is positive in all 24 cells and on both sides **with the sleeping stop**, and 100 ms cost little. The first lot of these positions loses (−1 073 … −1 830 at 1–3 %) by construction: a second fill means the price went on falling; it is not a finding. Capital 1 000 $ a position.

With a stop from the average price, awake at once (`react7b.out`, the first order lives 5 s, 12/104/42):

| X 4 % | one order | second 0.5 % lower | second 2 % lower |
|---|---|---|---|
| stop 3 % | +948 [268..1 805], +528 +323 +97 | +1 480 [291..3 177], +961 +455 +64 | +1 015 [149..2 023], +641 +367 +7 |
| stop 5 % | +1 012 [319..1 866], +628 +304 +80 | +1 679 [390..3 190], +1 209 +458 +13 | +1 442 [539..2 449], +815 +489 +138 |
| stop 5 %, flow MACD 16/64/21 | +1 038 [198..2 019], +566 +230 +242 | +1 718 [148..3 801], +1 113 +262 +342 | +1 355 [283..2 652], +769 +260 +326 |

The second order adds +7 … +66 % for twice the capital; one of four bands of the addition is above 0 (0.5 % lower, 5 % stop: +668 [45..1 491]). A lot earns the same (1.54–1.74 $ against 1.52–1.62): more money put in, not a better trade; the same 500 $ cut into two halves make 172–441 $ less than one order. December of 12/104/42 is about zero, the flow MACD spreads the money more evenly.

### 2.5 Without clocks: the 300 ms can go (the critic's count, `/data/tk1125/critic-bank/q6`), the 5 s too on seen days (critic round 3: PASS)

**The order sent on a bounce instead of 300 ms after the blow**, following each new extreme (a deeper print needs a new bounce; 50 ms of flight; 12/104/42, 5 % stop awake at once; fills up to 5.3 s after the blow). My first count (`react6`) made one attempt a blow, lost 557 of 938 fills and wrongly closed the form.

| bounce before the order | fills | $ | $ each | Oct / Nov / Dec | minus the clock | fills later than 5.3 s |
|---|---|---|---|---|---|---|
| the clock: 300 ms, life 5 s | 624 | +1 012 [327..1 850] | 1.62 | +628 +304 +80 | | |
| 0.5 % | 682 | +1 039 [363..1 837] | 1.52 | +734 +233 +72 | +27 [−222..301] | −370 [−755..−21] |
| 1 % | 597 | **+1 173 [378..2 173]** | 1.96 | +829 +219 +125 | +161 [−128..448] | −447 [−879..−53] |
| 2 % | 373 | +1 064 [477..1 755] | 2.85 | +595 +238 +230 | +52 [−326..434] | −565 [−1 082..−96] |
| 3 % | 214 | +925 [451..1 498] | **4.32** | +538 +78 +309 | −86 [−629..428] | −496 [−925..−106] |

- The larger the bounce, the more a trade earns. In the clock's own trades 382 fills after a bounce of more than 1 % hold +847 of the +1 012 $, 124 fills after less than 0.5 % −3 $. The name «second prick» fits. Counted after the look on the same three months: a candidate. The 1 % form has 31 % of its money in one 3-day block, 71 % in October.
- **The order of 300 ms, taken away by a bounce** instead of after 5 s (`react7.out`): worse than the clock by −857 / −660 / −515 / −420 $ at 1 / 2 / 3 / 4 %, bands below 0: it removes the order just before the good fills.
- **The 5 s:** nothing more is earned later than about 5 s after the blow; by the life of the order the money is flat from 3 to 20 s (+923 … +940), 3 s against 5 s is not resolved.

**An event in place of the 5 s (`react9`; critic round 3: PASS, own replay equal): the order lives until the MACD wave that followed the last extreme has broken**, that is until the moment a position opened at the last extreme would have left. Two of our clocks stay: the 1-s ruler of the blow and «one event a minute». The rest is events: blow 4 % → bounce → the order at the extreme → the wave breaks, the order is taken away. 5 % stop awake at once, exit 12/104/42, one lot:

| life of the order | bounce 1 % | bounce 2 % |
|---|---|---|
| 5.3 s (clock) | 597 trades, +1 173 [371..2 201] (+829 +219 +125) | 372, +1 078 [503..1 784] (+594 +238 +245) |
| 20 s (clock) | 796, +1 128 (+874 +234 +20) | 594, +994 (+588 +256 +149) |
| **6/52/21 breaks** | **579, +1 355 [508..2 461] (+944 +254 +156), L +974 S +381** | **364, +1 110 [612..1 678] (+570 +244 +296), L +500 S +610** |
| 12/104/42 breaks | 619, +1 016 [391..1 807] (+697 +242 +77) | 419, +876 [460..1 339] (+398 +260 +219) |
| flow MACD breaks | 595, +1 022 [318..1 949] (+768 +192 +62) | 394, +996 [498..1 637] (+570 +234 +193) |

Critic round 3 on these rows:

| what was changed | bounce 1 % | bounce 2 % |
|---|---|---|
| widened over the 160 cells | [−175..+2 885] | **[+274..+1 947]** |
| flight 100 / 200 / 300 / 500 ms | +1 319 / +1 257 / +1 122 / +1 229 | +1 101 / +884 / +861 / +703 |
| **exit 6/52/21 instead of 12/104/42** | **+1 015 [256..1 957]** | **+742 [340..1 207]** |
| against the 5.3-s clock | +182 [46..348] | +32 [−173..239] |

The 2 % form is the even one by side and by month, and the only one whose widened band stays above 0. The slow exit is not needed: life and exit can both be 6/52/21. The slow exit's extra (+340 / +368 $) comes from trades in minus with 1 % (+266) and from trades in plus with 2 % (+239 [34..464]).

With a further lot after a further bounce, up to 3 (1 500 $ a position): 6/52/21 life, 1 % +2 972 [1 108..5 390] (+2 207 +545 +221), 2 % +1 816 [888..2 901] (+1 172 +141 +503); 2.8–3.4 $ a lot against 2.3–3.1 for one lot, so here the added lots are not worse than the first; the widened band of the 1 % row is [−458..+6 402]: not a finding. 160 cells printed (2 exits × 5 lives × 4 bounces × 4 sizes), all of the 1–3 % ones above 0; seen days.

**Exits through the vendor's real book** (`react9_real.out`, 97.7–98.9 % of the moments known, the walk the critic passed in round 3; critic: PASS, own walk equal in all rows). Exit 12/104/42, stop 5 %, one lot and up to 3 lots:

| life, bounce | trades | model | real book | Oct / Nov / Dec | L / S |
|---|---|---|---|---|---|
| 5.3 s, 1 % | 597 | +1 173 | +902 [170..1 785] | +682 +172 +48 | +776 / +126 |
| 5.3 s, 2 % | 372 | +1 078 | +866 [343..1 476] | +477 +203 +186 | +314 / +552 |
| wave, 1 % | 579 | +1 355 | +1 101 [325..2 059] | +798 +211 +93 | +845 / +256 |
| **wave, 2 %** | **364** | +1 110 | **+918 [479..1 420]** | **+457 +213 +248** | **+401 / +517** |
| wave, 3 % | 208 | +935 | +819 [419..1 278] | +449 +89 +282 | +543 / +276 |
| wave, 2 %, up to 3 lots | 364 (528 lots) | +1 816 | +1 537 [694..2 499] | +1 018 +102 +417 | +715 / +822 |

**With the exit 6/52/21** (the critic's replay on four grids, 366 trades): model +716 [304..1 192], **real +531 [141..962]**, widened [−135..+1 197], months +168 +240 +124, L +231 [−60..561] S +300 [4..614]; plus → three weaker bars +661 [288..1 083] real.

**The stop decides a part of it** (real book, exit 6/52/21): 2 % +121 · 3 % +236 [−166..650] (longs +7) · 5 % +531 · 8 % +603 · **none +700 [247..1 174]**. Not by holding losers to a return: 63 trades that stood 3–5 % against us and were not stopped make −202 $ together; a tight stop sells lower than the MACD does a few seconds later.

**These are not the ladder's trades:** 4034 traded 74 of the 366 blows (E1 −4 $, the ladder −2 113 $ there), all of E1's money is on the other 292. One 500 $ order at a time, real book: E1 +557 [159..1 000] on 363 trades, the site ladder +301 [−229..828] on 2 049; the difference +258 [−403..923] is not told apart. The money starts at a move of 5 %: 4–5 % 0.32 $ a trade, above 2.75.

**How far the order stands from the 4-minute average price** (`skip2.py`, `dist.py`; the average with a decay of 229 s read one second before the blow; 364 trades, exit 12/104/42, model; found after the look, not reviewed):

| order beyond the average by | trades | $ | $ each | Oct / Nov / Dec | L / S | the rest |
|---|---|---|---|---|---|---|
| 0 % | 304 | +1 094 [555..1 701] | 3.60 | +622 +232 +239 | +497 / +596 | 60: +17 |
| **5 %** | 248 | **+1 037 [462..1 671]** | 4.18 | +638 +224 +175 | +538 / +499 | 116: +73 [−169..340] |
| 7.5 % | 184 | +903 [419..1 477] | 4.91 | +568 +139 +195 | +473 / +429 | 180: +207 |
| 10 % | 125 | +744 [302..1 295] | 5.96 | +515 +100 +129 | +386 / +358 | 239: +366 [50..689] |

The earnings of a trade rise with the distance in every step; with a move of 5 % and a distance of 10 % together 96 trades make 6.99 $ each. A blow back towards the average (the end of an opposite spike) gives nothing: 60 trades, 0.28 $ each. An axis for the reading of the run, not a filter. Which rule keeps the ladder out of the 292 blows is not known from this: my average is not the engine's centre (they differ by −7 … +5 %), the run prints the engine's own answer.

Seven of the 364 exits (−45 $) have no fresh book and keep the model's price; the stopped exits cost 18 bps against 9 for the others. One small order loses 12–23 % of its money in the real book. The site ladder loses all of it (§7.1): +2 023 → −190 $ on 4 881 lots. The entry's queue and the delay of the order are still outside.

### 2.6 The sleeping stop in the ladder books

The stored positions with their own exit, plus a stop awake from the first fill (`lstop.out`; lots after the stop are not taken; the stop leaves at the last print − 2 ticks 100 ms later). The rows «awake 1 / 3 / 5 s» of `lstop.out` are not the engine's rule (its extreme includes the sleep) and are not quoted. «The same stop awake at once» switches the ladder off rather than makes the stop honest: it stands above the next rung, 1 070 of 4 911 lots (4034) and 905 of 3 953 (4350) are never bought:

| book | stored (0.1 % beyond the extreme, sleeps 10 s) | the same stop awake at once | 3 % from the average, at once | 5 % at once | 8 % at once |
|---|---|---|---|---|---|
| 4034 | +2 278 | −870 | +1 622 | +1 827 | +1 807 |
| 4005 | +4 088 | −471 | +2 464 | +3 218 | +3 829 |
| 4350 | +5 110 | −379 | +3 118 | +3 999 [2 172..5 883], +1 656 +1 061 +1 283 | +4 609 |
| 4351 | +4 682 | +281 | +3 001 | +3 819 | +4 054 |

With the vendor's real book on top (the critic's walk by the engine's rule; where a stop acts, the last own-side print minus the mean walk of that many lots, still kind to the stop):

| stop | 4034 | 4350 |
|---|---|---|
| stored rule (sleeps 10 s) | +718 | +3 940 [1 571..6 144] |
| 0.1 % beyond, awake at once | −2 782 | −1 883 [−2 751..−1 133] |
| 3 % from the average, at once | −51 | +1 886 [116..3 667] |
| **5 % from the average, at once** | **+259 [−2 003..2 406]** | **+2 898 [1 124..4 676]** |
| 8 % from the average, at once | +281 | +3 572 [1 289..5 645] |

The stored stop hardly exists: it acts on 2 of 2 076 positions a phase in 4034 and on 64 of 1 681 in 4350. About 1 100 $ a phase of 4350 come from positions that stood more than 5 % against us (В-363). The whole strategy, not only A1, needs room of 3–5 % against it: a stop at the edge of the wick is inside its noise. None of these stops removes avalanches (6+ lots in 4350: −1 648 stored, −1 972 with 5 %).

## 3. Where the blow stands inside a breakout (D, the owner's idea)

Breakout of N hours = the first minute close beyond the extreme of the N hours before it. `with` = the blow goes the breakout's way (its last leg), `against` = the blow shakes the breakout out. `brk.out`.

| 4350, positions | n | $ each | $ | months |
|---|---|---|---|---|
| no daily breakout the blow's way in 8 h | 1 099 | 1.92 | +2 113 | +918 +136 +1 058 |
| daily breakout the blow's way, 1–60 min old | 153 | 5.8 | +892 | +367 +267 +259 |
| … 61–240 min old | 251 | 3.60 | +902 | +355 +417 +130 |
| … 241–480 min old | 178 | 6.76 | +1 202 | +619 +405 +178 |
| hourly breakout the blow's way, 1–15 min old (a FRESH one) | 290 | 0.28 | +82 | −126 −104 +312 |
| hourly breakout, 16 min and older | 1 323 | 3.62 | +4 788 | +2 270 +1 308 +1 211 |
| daily breakout AGAINST the blow, 1–15 min old | 75 | −0.40 | −30 | −213 +232 −49 |

- Safe after the critic: only a daily breakout 4–8 h old, in the ladder books (4034 +3.51, 4350 +4.16 $ a position more, widened bands above 0, all months of one sign). «Any daily breakout against none» is +3.23 [−0.26..+6.73] widened on 4350 and +0.29 on 4034; «a fresh hourly breakout pays nothing» is not distinguishable. «First close beyond the extreme of N hours» is our definition: ask the owner what he calls the end.
- It does NOT separate in the ladder-free entry (0.91 against 0.98 $ a trade): there the 4 % blow is the selection itself. A fresh breakout against the blow is bad in both (−0.6 … −1.4 $ a trade).
- As a filter it adds nothing in dollars (the cut group is about zero); it is a size or capital rule.

## 4. The hole: what the real book does (68 of our events, Tardis free full days, quotes in microseconds)

- The spread of our coins is 0.05 % (median) before the blow; at the fill 0.17 %, in one event of ten 0.6–0.8 %, and it is closed again after 3–5 ms. This is a market mechanic, not a fault of our data and not wash trading.
- No warning: the $ standing near the price do not thin out before the blow (4 561 $ at −1 s, 4 443 $ at −20 ms, within 25 levels).
- After an avalanche fill only 3 separate blows on 2 coins are in these days (30 lots): too few for a number (critic). For 1–2 limits the bid stays above our price for good.
- Public reports of the order round trip from Tokyo are 4–6 ms (a forum post, not measured by us), so a robot that first hears of its fill is too late; only an order that already waits at the exchange can do it.

## 5. Cost of size: the model's exit is too cheap for several lots

The model leaves at the last print − 2 ticks whatever the size. Walked through the depth really standing there:

Every stored exit walked through the vendor's full book at its own millisecond (`realexit.out`; it REPLACES the model's price, so the 2 ticks are not counted twice). Moments where the vendor's stream stood still for more than 2 s (0.1 % of the ladder's, 1–2 % of A1's: 1000000BOB froze for 18 min inside a blow) keep the model price; without this filter A1 showed a false +2 001 $.

| book | model $ a phase | through the real book | months | L / S | by lots at the exit |
|---|---|---|---|---|---|
| 4034 (site, 6/52/21; not distinguishable from 0) | +2 278 | **+732 [−1 651..2 986]** | −384 +147 +969 | +1 253 −521 | one −0.02 %, two −0.04 %, 3–5 −0.08 %, 6–10 −0.14 % |
| 4005 (12/104/42) | +4 088 | +3 171 [1 045..5 275] | +1 239 +700 +1 233 | +1 730 +1 441 | −0.01 / −0.03 / −0.06 / −0.15 % |
| 4350 (ladder run, 12/104/42) | +5 110 | +4 034 [1 654..6 320] | +1 707 +899 +1 427 | +2 163 +1 870 | −0.01 / −0.03 / −0.06 / −0.15 % |
| 4351 (first rung 3.5 %) | +4 682 | +3 970 [1 701..6 303] | +1 823 +984 +1 163 | +1 951 +2 019 | −0.01 / −0.04 / −0.07 / −0.16 % |
| 4352 (dense and deep) | +9 496 | +6 432 [1 805..10 626] | +3 149 +1 585 +1 698 | +2 972 +3 459 | 6–10 −0.12 %, 11 and more −0.21 % |
| A1, 4 %, 300 ms | +1 372 | +1 134 [567..1 811] | +581 +355 +198 | +737 +398 | one lot |
| A1, 5 %, 300 ms | +1 025 | +855 [335..1 394] | +470 +182 +203 | +618 +237 | one lot |
| A2, 4 %, 50 ms (first scan's sample) | +2 119 | +1 651 | +885 +656 +110 | +962 +688 | one lot |

All rows carry the sleeping stop; with a stop 5 % from the average awake at once: 4034 +259, 4350 +2 898 (§ 2.6), A1 4 % +827 [188..1 547] (its 123 stopped exits still at the model's price). The change is even by side; the best quote is better than the model's price (+443 / +482 $), walking the size costs −1 989 / −1 558 $. As a point the site book keeps a third of its model money, the slow exit 78 %; the dense ladder loses 3 thousand to its own size; 4350 and 4351 become equal. The cruder count from Binance's 30-s bookDepth gave the same order (−1 241 / −880 / −1 008 / −665 / −2 477). 98–100 % of A1's orders would have rested by the real quotes (post-only legal).

## 6. The vendor's book against the others

CryptoHFTData, Binance futures `orderbook`, AKE 1 Nov, 657 moments: the $ within 0.1 % of the bid equal Tardis exactly (ratio 1.00 at the 10th, 50th and 90th percentile), the best bid equal in 56 % of the moments and within 0.05 % in 87 % (the vendor writes a message every 25 ms, Tardis every quote); no crossed book, no broken chain. Binance's own public bookDepth (30 s) agrees in the median (0.97–1.04) and is too coarse for a blow. So: the vendor is good for depth and shape at 25 ms, Tardis or our own recording is needed for the first milliseconds.

Marks of the full book around all blows (365 948 moments, 2 347 coin-hours, no broken chain, no crossed book; `ob_read.out`), thresholds from the other two months:
- **Before the blow no gain of about 1 000 $ or more is visible in single marks** (the error is about 400 $; the marks together were not tried). Depth within 0.2–10 %, the balance of the sides, the pull of orders in the last 50 ms – 60 s, the spread, the steepness: gains between −950 and +458 $ on 4034, none with a band above 0; cutting by the pull of orders costs money (−384 … −950).
- **After the fill one mark separates: where the middle of the book stands 1 s later** (fifths −2 818 … +2 467 on 4034; its lowest fifth holds −2 583 of the −2 737 $ of avalanches). But it is the loss itself: made into a real exit (`early.out`: look at 50 ms – 2 s, leave 50–1 000 ms later through the real depth, 1–10 % beyond) it costs money at nearly every threshold (4034 at 2 %: −1 806 [−3 029..−460]; 4350: −2 853). Only 6–8 % beyond gives +309 … +518 on 4034 and +54 … +233 on 4350, 15–29 positions a phase, bands include 0. A stop on the way down does not remove avalanches: at 1–6 % beyond staying is better in 59–80 % of the positions; at 8 % and more, and for 6+ lots of 4034, it is a coin toss.

## 7. Avalanches (6+ limits within 1 s: 60 a phase, −2 737 $ in 4034; 41, −980 $ in 4005)

| idea | result | status |
|---|---|---|
| the middle of the real book Y beyond the fill → leave (48 cells a book) | §6: a loss at 1–5 %, +300 … +500 at 6–8 % on 15–29 positions | does not work as a stop |
| leave right after it is seen (100 ms, 0.5 s, 1 s) | 4034 −2 737 → −2 205 / −1 711 / −1 670, bands include 0; under 12/104/42 worse than waiting | not better than the slow exit |
| leave at 35–50 % of the way back | −1 872 / −1 978 | same |
| ban the coin 1–99 days after one | no gain over a random cut (best +339 [−404..1 218]) | does not work |
| single marks, a logistic of all marks (AUC 0.51–0.65) | no gain with thresholds from the other months | does not work |
| leave when the other side's quotes went too | +261 [−339..1 132], October only | unclear |
| a one-sided blow (≥ 90 % of the $ on its side) left at +350 ms | 4034 −658 → −185, 4005 −546 → −87 | one bin of eight (80–85 % and 85–90 % give −77 and +168): not a rule yet |
| ladders of the registered run (24 cells) | none removes the blow deeper than 12 %; it loses in every cell | the first rung at 3.5 % trims it |

### 7.1 A limit only after a bounce (`react9r`, critic round 3: FIX, applied): cuts the loss of avalanches to a third, the ordinary ladder of 3–5 lots pays the same amount

The naive ladder fills six limits within one second because all of them stand there beforehand. Here the first limit is the stored one; a further lot is placed at the running extreme only after the price came back Z % from it (50 ms of flight), a deeper print needs a new bounce. Same exit (from the last fill), same stop, 5 % from the average awake at once; a later stored position that would overlap is dropped. **My first table was wrong**: fills of one millisecond lost the order of the ladder (`react9.py:87`, `:105`), so the «first lot» was a deeper and better one in 1 252 of 8 308 positions; the whole lead of +474 $ was that. Repaired:

| book, exit | rungs | $ a phase | Oct / Nov / Dec | lots | −50 $ and worse | worst | against the static ladder |
|---|---|---|---|---|---|---|---|
| 4034, 6/52/21 | static, all | +2 023 [−193..4 139] | +410 +303 +1 311 | 4 881 | 57 | −370 | |
| | static, at most 5 | +2 158 [303..4 035] | +643 +224 +1 291 | 4 781 | 58 | −279 | +134 [−326..813] |
| | static, at most 3 | +1 341 [25..2 754] | +244 +41 +1 057 | 4 230 | 48 | −219 | −682 [−1 636..464] |
| | **bounce 0.5 %, up to 5** | **+2 065 [1 020..3 252]** | +785 +176 +1 104 | 3 574 | 35 | −188 | +41 [−1 826..2 207] |
| | bounce 1 %, up to 5 | +1 604 [792..2 493] | +649 +182 +773 | 2 726 | 22 | −188 | −419 [−2 328..1 767] |
| 4350, 12/104/42 | static, all | +4 158 [2 302..6 127] | +1 741 +1 013 +1 404 | 3 927 | 50 | −370 | |
| | bounce 0.5 %, up to 5 | +2 406 [645..4 146] | +950 +603 +853 | 3 176 | 40 | −213 | −1 751 [−3 204..−264] |
| | bounce 1 %, up to 5 | +1 847 [648..2 972] | +675 +490 +683 | 2 369 | 25 | −213 | −2 310 [−3 745..−932] |

By the number of stored lots (4034, the critic's count, no overlap filter):

| stored lots | static | bounce 0.5 % |
|---|---|---|
| 1 (670 positions) | +1 958 | +2 653 |
| 2 (649) | +2 885 | +2 329 |
| 3–5 (688) | +513 | **−1 844** |
| **6 and more (70)** | **−3 348** | **−1 060**, bad positions 25 → 6 |

- On avalanches the rule does more than fewer lots (+1 104 [503..1 839] against rungs removed at random to the same total). Over the whole book it is only fewer lots (+857 [−399..2 173]). The class «6 and more» is known only afterwards: §7.2 looks for a sign at the moment.
- About 880 of the 1 060 $ left are the first lot itself.
- **The order at a running extreme is a race:** +1 725 / +1 406 $ at 100 / 200 ms of flight.
- Sides at 0.5 %: L +1 376, −444 against static; S +702, +515 against static; neither difference is clear of 0.
- **The owner's own bad trades** (`react9r_case.out`): AKE long 28.11 09:45:59, 10 lots, −427 $ → static with the stop −348, bounce lots −47 (the first lot alone), first lot by a bounce too −0 … +11. POWER short 12.12 13:55:14, 10 lots, −349 $ → −202, −27, +5. The 80 worst stored positions of 4034: −3 675 $ a phase → −2 909 / −919 (1 %, up to 3) / −240 (first lot by a bounce too); the 80 best: +1 378 → +1 265 / +621 / +207.
- **Exits through the vendor's real book** (`react9_real.out`, 99.7 % known; critic: PASS, own walk equal): the site ladder with the 5 % stop has nothing left. **The first limit alone, «500 одна лимитка», is −195 [−620..241] too (+258 in the model)**: the ladder loses its money on every exit, not only on avalanches. Of the bounce rows only «the first lot by a bounce too» is clear of 0, and it is one of 36.

| book, exit | rungs | model | real book | Oct / Nov / Dec | L / S |
|---|---|---|---|---|---|
| 4034, 6/52/21 | static, all | +2 023 | **−190 [−2 484..1 980]** | −567 −416 +793 | +706 / −896 |
| | bounce 0.5 %, up to 5 | +2 065 | +504 [−414..1 581] | +60 −254 +698 | +551 / −48 |
| | bounce 1 %, up to 5 | +1 604 | +633 [−116..1 417] | +182 −66 +516 | +517 / +116 |
| | the first lot by a bounce too, 1 %, up to 3 | +1 233 | **+896 [303..1 529]** on 439 trades | +460 +169 +267 | +368 / +528 |
| 4350, 12/104/42 | static, all | +4 158 | +2 461 [612..4 312] | +972 +480 +1 010 | +1 496 / +965 |
| | bounce 0.5 %, up to 5 | +2 406 | +1 081 [−750..2 742] | +308 +220 +553 | +936 / +145 |

### 7.2 Can the avalanche be recognised when it starts? No: the same sign marks the good ladder too, and the rungs fill within milliseconds (`ava3x`, `avspeed`; critic: FIX, applied)

The stored ladder stands; when k rungs fill within W ms the rest is cancelled (F ms of flight), and further lots come only after a bounce. 4034, 6/52/21, stop 5 %, model:

| rule | $ a phase | against the ladder | on 6+ lots | on 3–5 lots | lots |
|---|---|---|---|---|---|
| 2 rungs in 300 ms → only cancel, 50 ms | +1 646 | −361 [−629..−96] | +113 | −475 | 4 580 |
| 3 rungs in 300 ms → only cancel | +1 892 | −116 [−329..85] | +107 | −222 | 4 794 |
| 2 rungs in 300 ms → cancel + bounce lots 1 % | +2 616 | +608 [−165..1 552] | −38 | −207 | 5 016 |
| 2 rungs in 1 s → cancel + bounce lots 0.5 %, 50 / 200 ms | +3 016 / +2 944 | +1 008 [−115..2 120] / +937 [23..1 892] | −249 / −156 | −300 / −6 | 5 606 |

How fast an avalanche fills (4034, 70 positions a phase with 6 and more lots, the lots after the second fill: 318 lots, −1 648 $):

| after the second fill | 0 ms | 5 ms | 10 ms | 50 ms | 200 ms | 1 s |
|---|---|---|---|---|---|---|
| of the later lots already filled | 11 % | 53 % | 66 % | 78 % | 85 % | 92 % |
| a cancel arriving then still avoids, 6+ lots | +1 269 | +494 | +327 | +80 | +119 | +46 |
| the same cancel on positions of 3–5 lots | −2 834 | −1 123 | −775 | −525 | −374 | −189 |

- **A sign made of our own fills does not pay, at any speed.** A cancel at the second fill with no delay saves 1 269 $ on avalanches and costs 2 834 on ladders of 3–5 lots, −1 565 [−2 712..−238] together; at 5 ms 30 % of the avalanche money is still there, the balance is −629 [−1 272..141]. A faster server would not help.
- **Nor does the tape before the first fill.** Over the last second, read 10 ms before it, avalanches moved 0.39 % toward us, ordinary fills 0.57 %: they come out of a quieter second, not a louder one; a cancel at 1 / 2 / 4 % gives −985 / −577 / +260 $, no band clear of 0.
- **Nor does the book of that last second** (`lastbook`, the vendor's book 50 and 200 ms before the first fill against 1 and 5 s before; 99.8 % of the positions known; 15 marks × 2 moments × 2 books; not reviewed). The chance that a mark ranks an avalanche above an ordinary position is 0.43–0.57 for every one of them (0.50 = no sign). The limits in front of ours are not pulled away: our side within 1 % is 0.99 of what it was a second earlier before an avalanche, 1.01–1.02 before the others. Leaving out a fifth of the positions by any mark avoids at most 21 of the 70 avalanches.
- What the same table shows on the side: **a limit the price creeps up to loses.** The fifth with the least money left in front of the limit 50 ms before the fill: 404 positions, −836 $ [−1 733..−130] in 4034, −469 [−1 407..236] in 4350; the fifth where the price still has the longest way to go earns +1 429 / +2 183 $. One of 60 rows in 4034, a lead: it says the same as § 2.5, the fast stroke pays and the slow touch does not.
- So, as far as price, trades and our own fills show, the choice is made before the blow: how many limits stand at all. One limit and then only after a bounce (§7.1), or none before the bounce (§2.5): the second has no avalanche by construction.
- The rows with bounce lots are an added entry: of +937 / +1 008 $ about +661 / +884 are on positions with a blow of 4 % within 5 s, the § 2.5 entry beside a ladder; widened bands across 0; not through the real book. By side the first row is L +328, S +609 [33..1 237].
- 54 cells for each of two ladders, seen days, a scan after the critic's round 3 («worth a cheap count first»).

### 7.3 A limit that keeps its distance: far limits pay, near ones lose (`react10`, `creep2`; critic: FIX, applied, `docs/research/reviews/tk1125-critic-2026-12-22-distance-ladder.md`; **a Python look, no figure here is a result before the engine repeats it**)

**Without a percent stop (the reading; the 5 % stop below is the coordinator's, refused by the owner: В-171, В-173, В-300).** From the engine's stored fills, one 500 $ order at a time, real book, exit 6/52/21: 4034 **+313 → +1 088 $ [534..1 635]** (+345 +280 +463), difference **+775 [530..1 016]**, widened level [+258..+1 917]; longs +538 → +762 [379..1 137], shorts −225 → +325 [−207..837]; 4220 +302 → +892 [332..1 404]. 62 of 1 226 trades went beyond −5 %, 4.8 of them ended in plus (+38 $); at most 16 % of the level comes from the way back (В-363). The worst 1 % of the moves is −10.5 % against −8.6 %. Every table below is the control with the 5 % stop.

**The mark.** Where the price stood 200 ms before the first fill, in % from the first limit. In the stored site ladder 4034 (stop 5 % awake, exits through the vendor's real book): nearer than 0.75 % 942 positions a phase, **−2 024 $ [−3 434..−779]**; 0.75 % and further 1 130 positions, **+1 837 $ [360..3 211]**. The dollars a position rise with the 200-ms distance, with two steps down (`creep.out`, model: −0.85 → −0.99 $ and 5.52 → 2.54 $). Months in this section go by the date of the first fill (GMT+4), in § 7.1 and § 8.2 by the block of the run, so the same row can read differently there.

**The rule made of it.** A limit stands in the book only while the price of W ms ago was at least X % away from it: the price creeps nearer → the limit is pulled, the price goes away → it is put back, both arriving W ms late. The level itself is new every second and is taken to stand 4 ms after the edge: 23 % of the kept lots fill within 200 ms of it. Late in everything is not counted. Each rung is judged by itself. Replay from the stored lots that pass, own MACD from the last fill, stop 5 % from the average awake at once, W = 200 ms, $ a phase, real book:

| book, exit | X | positions / lots | real book | $ a lot | Oct / Nov / Dec | L / S | against the standing ladder |
|---|---|---|---|---|---|---|---|
| 4034, 6/52/21 (the site) | 0 | 2 076 / 4 881 | −190 [−2 484..1 980] | −0.04 | −567 −224 +600 | +706 / −896 | |
| | 0.75 % | 1 513 / 3 300 | +1 440 [−677..3 366] | 0.44 | +418 +391 +631 | +1 198 / +242 | **+1 630 [932..2 277]** |
| | 1 % | 1 242 / 2 582 | +1 638 [−269..3 403] | 0.63 | +576 +530 +532 | +1 102 / +536 | **+1 828 [946..2 676]** |
| | 1.5 % | 772 / 1 525 | +1 685 [233..3 051] | 1.11 | +681 +572 +432 | +988 / +696 | +1 875 [675..3 120] |
| 4220, 6/52/21 (new impulse) | 0 | 1 720 / 3 956 | +421 [−1 279..2 129] | 0.11 | −260 −120 +800 | +657 / −236 | |
| | 1 % | 1 034 / 2 128 | +1 657 [351..2 986] | 0.78 | +573 +465 +619 | +909 / +747 | +1 235 [466..1 992] |
| 4220, 12/104/42 | 0 | 1 682 / 3 888 | +2 410 [518..4 314] | 0.62 | +929 +468 +1 013 | +1 497 / +913 | |
| | 1 % | 1 024 / 2 112 | +3 045 [1 624..4 520] | 1.44 | +1 447 +914 +684 | +1 353 / +1 692 | +635 [−221..1 438] |

MPP / MPU and stops a phase in 4034 by X: 0 → 1.33 / −0.95 %, 45; 0.75 → 1.59 / −1.06, 41; 1 → 1.75 / −1.11, 40; 1.5 → 2.14 / −1.26, 34. Same exit, hold 4.9 → 5.0 s: nothing is waited out (В-363). Widened over the 456 cells: difference [+362..+3 294], level [−1 136..+4 412]. X picked on two months and read on the third: +830 $ (one limit), +1 771 $ (ladder) against the standing one.

**One 500 $ order at a time** (only the first limit of a position, first come first served, all coins on one deposit, real book):

| book, exit | standing limit | distance 1 % | Oct / Nov / Dec | trades |
|---|---|---|---|---|
| 4034, 6/52/21 | −111 [−522..345] | **+798 [334..1 305]** | +237 +246 +315 | 1 230 |
| 4220, 6/52/21 | −29 [−546..497] | **+656 [197..1 143]** | +148 +166 +342 | 1 025 |
| 4034, 12/104/42 | +548 [95..1 068] | +1 225 [790..1 677] | +460 +375 +390 | 1 194 |
| 4220, 12/104/42 | +589 [72..1 116] | +1 118 [620..1 607] | +371 +335 +412 | 1 012 |

By side at 1 %: 4034 L +510 [158..852], S +287 [−177..726]; 4220 L +440 [113..749], S +216 [−164..573]. Difference +908 [623..1 197], widened level [+84..+1 511]. Only a fill holds the deposit here; resting limits are free.

- Every X from 0.5 to 1.5 % is better than the standing ladder in all five books, with one limit, three and all; the model price gives the same order. W of 50 / 200 / 500 ms at 0.75 %: +2 604 / +3 018 / +2 921 $ in the model (4034), so the delay does not decide.
- **By month the gain is October and November.** Against the standing ladder with all rungs the 1 % rule gives +1 143 +754 −68 $ in the site's book, and December is below it in all five books (−68, −211, −181, −329, −292): the standing ladder had a good December.
- It does **not** remove avalanches: positions that had 6 and more lots keep −2 230 of −3 348 $ (4034, model). It removes the slow, small losers; beyond 3 % the ladder loses again (−380 $). His AKE of 28.11: −379 → −327 $, POWER of 12.12: −228 → −198 $.
- **Not § 2.5 again:** 103 of the 1 230 one-order trades stand beside an E1 fill and lose −590 $; the money is on the others. Same number of limits: distance +575, depth from the centre +78, random −69 $. The rule and E1 on one 500 $ deposit: +1 144 $ [479..1 780].
- **The cheapest form:** the distance read once, at the second's edge, when the rung is priced anyway: +486 against +575 $, no pull and no message inside the second.
- Not in it: about 2 300 refused lots a phase can be priced again and filled, direction not known; the order messages (a peak of 10 s over all coins; 300 allowed); the margin of resting limits of other coins. 12/104/42 still waits in minus (В-363), so the honest rows are 6/52/21. Seen days, 456 cells of this scan alone, the split was found after the look.

## 8. Exit by the MACD

| idea | result | status |
|---|---|---|
| feed it a cleaner price (median of 3 bars, middle of the bar, size-weighted mean) | 6/52/21: +1 167 [433..2 009] / +855 / +743; 12/104/42: none | **only a longer hold**: the book's own exit 0.5–0.75 s later gives the same (+3 780 against +3 884), 6–10 s later +6 232 / +6 337 |
| resting target / resting exit at the signal | see E | candidate |
| the MACD on own-side prints or the middle of the two sides | +389 / +395 | small |

### 8.1 The exit by state (6/52/21 breaks: minus leaves, plus is led on) on the entry without a ladder (`react8`, 624 trades of A1, model exits; critic round 3: FIX, applied)

| exit | one order, stop 5 % at once | МПП / МПУ | second order 0.5 % lower, stop 5 % |
|---|---|---|---|
| 6/52/21 for all | +578 [−147..1 445] (+283 +269 +26) | 2.05 / −1.75 % | +1 011 [−111..2 391] |
| flow MACD 16/64/21 for all | **+1 038** [173..2 108] (+566 +230 +242) | 2.30 / −1.75 % | **+1 718** [155..3 823] |
| 12/104/42 for all | +1 012 [319..1 865] (+628 +304 +80) | 2.41 / −1.87 % | +1 679 [414..3 343] |
| three weaker bars for all | +981 [168..1 935] (+485 +323 +173) | | +1 536 [284..3 060] |
| state: plus → flow | +650 [−145..1 580] (+247 +255 +149) | 2.41 / −1.85 % | +1 263 [−30..2 925] |
| state: plus → three weaker bars | +747 [31..1 552] (+348 +333 +66) | | +1 366 [227..2 718] |
| state: plus → 12/104/42 | +586 [−89..1 322] (+251 +305 +30) | | +1 178 [41..2 510] |
| hold 10 s / 20 s (control) | +817 / +797 | | +1 330 / +1 284 |

Change to 6/52/21, one order, stop 5 % (the critic's split):

| exit | all | trades in plus at the 6/52/21 break | in minus |
|---|---|---|---|
| state: plus → flow | +73 [−206..349] | +33 | +39 |
| **state: plus → three weaker bars** | **+169 [32..305]** (+65 +64 +40), L +59 S +110 | +243 [118..368] | −74 (8 trades) |
| state: plus → 12/104/42 | +8 [−280..259] | +57 | −48 |
| flow for all | +461 [−5..968] | −206 [−607..125] | +667 [194..1 308]: +250 waits longer, +417 leaves earlier |
| three weaker bars for all | +403 [194..631] | +308 [145..492] | +95 |

**The state exit carries over with «three weaker bars»**, not with the flow: above 0 in all 8 cells of blow 4 / 5 %, stop 3 / 5 %, one or two orders, clear of 0 in 6. With the flow it is above 0 in all 8 too, clear in 3, not visible in the main cell; with 12/104/42 it does not carry over. My line «not bought by sitting through a loss» did not follow from equal means: the flow leaves some losers earlier and holds 160 others longer (worst move −2.38 → −2.69 %), and on trades in plus, the only side В-363 leaves, it loses. 60 cells were printed (10 exits × 2 sizes × 3 stops), all on seen days.

### 8.2 The flow MACD as the exit of every ladder position (`flowall`, `flowall2`; critic round 3: FIX of the reading, applied)

The site books' own entries, one exit for all positions, stop 5 % from the average awake at once, overlapping later positions dropped, model prices.

| exit | 4030 (live book), $ a phase | Oct / Nov / Dec | МПП / МПУ | 4034 (site book) |
|---|---|---|---|---|
| 6/52/21 on price | +2 168 [558..3 827] | +511 +374 +1 282 | 1.28 / −0.92 % | +2 023 [−193..4 139] |
| 9/78/32 on price | +3 739 [1 823..5 745] | +1 527 +753 +1 458 | 1.41 / −1.02 % | +3 996 |
| 12/104/42 on price | +4 082 [2 179..6 092] | +1 688 +944 +1 451 | 1.49 / −1.11 % | +3 957 |
| 16/64/14 on the flow | +4 060 [2 234..5 859] | +1 406 +1 057 +1 597 | 1.40 / −0.96 % | +4 326 |
| **16/64/21 on the flow** (the registered set) | **+4 153** [2 325..6 065] | +1 598 +1 197 +1 358 | 1.44 / −0.99 % | **+4 346** [2 231..6 661] |
| 12/104/42 on the flow | +4 579 [2 512..6 707] | +2 096 +1 180 +1 303 | 1.52 / −1.08 % | |
| control: hold 6 / 8 / 10 / 15 s | +2 682 / +3 370 / +3 810 / +4 413 | | −0.97 / −1.06 / −1.13 / −1.26 % | +2 345 / +3 309 / +3 889 / +4 454 |

All eight flow sets give +3 284 … +4 907 on 4030. Where the difference to 6/52/21 comes from (4030, no overlap filter, `flowall2.out`):

| exit | difference | positions in plus when 6/52/21 leaves | positions in minus then | against holds of the same lengths | without the best 3 coins |
|---|---|---|---|---|---|
| 12/104/42 on price | +2 036 [953..3 242] | +797 [289..1 324] | +1 239 [298..2 323] | +624 [178..1 112] (+386 +3 +236) | +1 160 |
| 16/64/14 on the flow | +1 962 [1 056..2 903] | +433 [−194..1 048] | +1 529 [873..2 260] | +1 048 [613..1 497] (+375 +281 +392) | +1 051 |
| 16/64/21 on the flow | +2 012 [1 027..3 071] | +569 [−59..1 212] | +1 443 [705..2 290] | +852 [424..1 282] (+332 +345 +175) | +1 050 |

Flow 16/64/21 against 6/52/21 on 4030, by what the flow does to the position (the critic's split):

| | positions | $ |
|---|---|---|
| in plus, led on longer | 1 016 | **+988 [418..1 609]** |
| **in minus, waits longer** | 448 | **+1 049 [335..1 859]**; 28 % turn to plus, worst move −1.37 → −1.64 % |
| in minus, leaves earlier | 67 | +395 [238..573] |
| in plus, leaves earlier | 101 | −419 [−550..−301] |

- **Half of the gain (+1 049 of +2 012) is waiting in a losing position**, forbidden by В-363. What is left is +988 $, the plus side led on: that is the state exit already run in the engine (+980, `state-exit-reading.md`).
- The mix of holds was a soft control: with the lengths matched inside plus / minus and the lots class the +852 becomes +448 [55..860], with the own hold of 6/52/21 matched too +180 [−329..661].
- **In dollars the flow is not told apart from «6/52/21, six seconds later»:** +16 [−690..729]; against four seconds later +408 [−154..1 062]. Its gain is a smaller worst move, −0.99 against −1.15 %.
- Plus side alone, against four seconds later: L −25 [−293..261], S +372 [129..652]: the flow says something on shorts, on longs it is a wait.
- Eight flow sets, three price sets and seven holds on four books and two stops: 144 cells, seen days.

**Through the vendor's real book** (`flowall_real.out`, 99.7–99.8 % of the exits known; not reviewed), stop 5 % awake:

| exit | 4030 model → real | Oct / Nov / Dec | L / S | 4034 model → real | L / S |
|---|---|---|---|---|---|
| 6/52/21 | +2 168 → **+421 [−1 279..2 129]** | −260 −194 +874 | +657 / −236 | +2 023 → **−190 [−2 484..1 980]** | +706 / −896 |
| 12/104/42 | +4 082 → +2 410 [518..4 314] | +929 +421 +1 060 | +1 497 / +913 | +3 957 → +1 882 [−568..4 308] | +1 595 / +287 |
| flow 16/64/21 | +4 153 → +2 383 [554..4 240] | +802 +661 +920 | +1 288 / +1 095 | +4 346 → +2 178 [28..4 451] | +1 737 / +441 |
| flow 16/64/14 | +4 060 → +2 309 [455..4 087] | +613 +538 +1 158 | +1 475 / +834 | +4 326 → +2 179 [18..4 286] | +1 915 / +264 |
| hold 10 s (control) | +3 810 → +2 215 [512..3 888] | +765 +617 +833 | +1 415 / +800 | +3 889 → +1 969 [−463..4 252] | +1 840 / +130 |

- The ladder pays 1 600–2 200 $ a phase to the book whatever the exit: the size is bought deep and sold thin. With 6/52/21 nothing is left.
- **The flow MACD does not beat a hold of 10 s through the real book** (+2 383 against +2 215 on 4030): what pays is staying about 10 s, not the signal.
- **Most of that gain is waiting in minus:** of the flow's +1 962 $ on 4030 +1 381 are on positions in minus when 6/52/21 leaves, +581 on positions in plus; on 4034 +2 049 of +2 369. By В-363 the exit for all positions is not a proposal; the plus side alone is the state exit (§ 8.1, `state-exit-reading.md`).

## 9. Marks known one second before (thresholds from the other two months)

About 40 marks of price, flow, liquidations, time and 30 of depth, open interest and premium, each on two books. Beyond noise: the coin's price (cheap coins lose; +732 [−16..1 768], but it is a mark of the coin, so its noise level is understated), liquidations on the blow's side in the last minute (+611 [−1..1 322] in 4034, +62 in 4005), few trades in 5 minutes (+351 / +432), the first three minutes of a quarter hour (−1 435 of the −2 737 $ of avalanches; the cut gives +306, December −262), little depth within 1 % (+424 [−96..1 193] / +202), small open interest (+307 / +378). None has a band clear of 0; most of the depth marks are the same thing, a small coin.

Spot (17 % of the blows are on coins with a Binance spot pair): the split by spot's own move over the same second does not separate; the coins without spot carry the result (row F).



## 10. Trials

avexit 108, bans and marks ≈ 165, hole ≈ 80, triggered exits 192, one side 21, resting exits 30, entries around the hole 46, marks ≈ 80, depth marks ≈ 60, ladder-free entry 288 + 480 (first scans) + 27 × 9 (all coins) + 16 gate splits + 144 (stalls, depths, targets) + 60 splits + 315 (second prick) cells, breakout splits ≈ 40 × 5 books, spot 21 × 4. Together about 2 600 cells before §2.4, about 900 after it (`react6` 660, `react7` ≈ 180, stops 36, second order 24). The three months were read hundreds of times: a band from this page is not a test. The ladder run (24 cells) is the only registered part; 84 ladders had been run earlier under MACD exits (M-MACD).

## 11. Drop basis (В-350): what removes a trade in A1

| condition | whose | with / without |
|---|---|---|
| LYNUSDT out | his («неторгуемо») | – |
| rank 1–25 and armed | ours | the other coins and hours: 1 719 trades, +898 $, Dec −256 |
| blow of 4 % | ours | 3–4 %: 774 trades, +36 $ |
| one event a minute; 6 earlier bursts | ours | not counted |
| the order lives 5 s | ours, a clock | 1 s +769, 20 s +1 217 $; the event form in §2.5 |
| the price already beyond the level | ours | 62 orders |

## 12. Not checked

The queue in front of a resting order (a fill needs a print beyond the price); the delay of a triggered order; the effect of our own order on the thin book; the coin choice of the job lists; other months.

