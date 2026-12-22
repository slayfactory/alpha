# TK-1125 critic, round 3: the no-clock entry, limits after a bounce, the state exit, the flow exit, real-book exits — FIX

Date 22.12.2026. Object: `t3/tk1125-two-set-run` at d7f634ed3, `kb/task/TK-1125/macd-exit/hypothesis-bank.md` § 2.5 (event life), § 7.1, § 8.1, § 8.2 and `state-exit-reading.md` § 6. Own scripts and prints: srv `/data/tk1125/critic-bank3/` (`rc.py` replay, `ra*`, `rb*`, `rb2*`, `t1` … `t4`). Seen days 1 Oct – 18 Dec 2026, LYN out, 500 $ a lot, stop 5 % from the average awake at once, model prices unless said. Bands 95 %, 3-day blocks. All splits were made after the look. No engine run, no other month opened. The real-book count of parts 1, 2 and 4 is «not checked yet».

| part | verdict | the number that decides |
|---|---|---|
| 1. Entry with no clock (§ 2.5) | **PASS**, wording | own replay equal: 579 / 364 trades, +1 355 / +1 110 $; at 200 ms of flight +1 257 / +884 |
| 2. Limits only after a bounce (§ 7.1) | **FIX, a bug** | the first lot was taken out of ladder order; repaired +2 078, not +2 497; +71 [−1 800..2 180] against the static ladder |
| 3. State exit without a ladder (§ 8.1) | **FIX** | «does not carry over» is wrong for three weaker bars: +169 [32..305], three months of three |
| 4. Flow exit for all (§ 8.2) | **FIX the reading** | waiting in minus is +1 049 of +2 012 (a half, not three quarters); 6/52/21 plus a 6 s wait makes the same dollars |
| 5. Real-book exits (state § 6) | **PASS** | own walk equal on all 42 514 exits; B2 − B1 +1 009 [430..1 606] |

## 1. The entry with no clock — PASS

Own replay (other code, same tick store): the same trades and dollars in both cells.

| what was changed | bounce 1 % | bounce 2 % |
|---|---|---|
| as in the bank, 50 ms | +1 355 [510..2 425] | +1 110 [608..1 693] |
| flight 100 / 200 / 300 / 500 ms | +1 319 / +1 257 / +1 122 / +1 229 | +1 101 / +884 / +861 / +703 |
| the order is taken away 100 / 300 ms late | +1 360 / +1 314 | +1 132 / +1 134 |
| bounce seen on own-side prints only | +1 298 | +989 |
| other three grids of the 250-ms bars | +1 358 / +1 337 / +1 256 | +1 093 / +1 050 / +1 047 |
| paid only for the volume beyond our level within 100 ms | +1 231 | +1 019 |
| exit at the last own-side print | +1 151 | +959 |
| one 500 $ order over all coins | 555 trades, +1 238 [505..2 090] | 350 trades, +1 058 [608..1 570] |
| **exit 6/52/21 instead of 12/104/42** | **+1 015 [256..1 957]** | **+742 [340..1 207]** |

- **Does the event do more than a clock?** Against 5.3 s from the blow: +182 [46..348] at 1 %, +32 [−173..239] at 2 %. Against a clock counted from the last extreme (1 – 8 s): +194 … +646 at 1 %, +10 … +608 at 2 %, never worse. The wave's life is mostly 3 – 8 s, so it is a close relative of the 5 s. The other two events (12/104/42, flow) are below the clock, and 6/52/21 is the best of three, found after the look.
- **The slow exit is not needed.** Entry life and exit can both be 6/52/21, with the band above 0. The slow exit adds +340 [30..661] at 1 % (+74 on trades in plus, +266 in minus) and +368 [21..773] at 2 % (+239 [34..464] in plus, +129 in minus).
- **Width.** Widened over the 160 printed cells: 1 % [−175..+2 885], 2 % **[+274..+1 947]**. Cell picked on two months, read on the third: +352 / +254 / +156, together +762 $.
- **Sides.** 1 %: L +974 [296..1 861], S +381 [51..726]. 2 %: L +500 [94..982], S +610 [331..911]. The 2 % form is the even one, by side and by month (+570 / +244 / +296).
- «No clock is left in the entry» is too much. The 1-s ruler of the blow and «one event a minute» stay, both ours. No trade was filled later than 60 s and none overlaps another of its coin and side.
- The size-of-3 row (+2 972) has a widened band of [−458..+6 402]: not a finding.

Owner sentence: «Вход без таймера держится: удар 4 %, отскок 2 %, заявка на экстремум, живёт до слома волны 6/52/21 — +1 110 $ [+608..+1 693] на 364 сделках за три виденных месяца, лонги +500, шорты +610. Не учтено: выход по реальному стакану, очередь, и это пока не движок.»

## 2. Limits only after a bounce — FIX

**The bug.** `react9.py:105` sorts the fills by day with an unstable sort, `:87` then sorts by time only. Fills of one millisecond lose the order of the ladder. In 1 252 of 8 308 positions of 4034 (915 of 6 726 in 4350) the «first stored lot» is a deeper rung with a better price. The static ladder with all rungs is not touched; every bounce row and every «at most N» row is. `react9r.py` carries the same lines, so **the real-book count now being fetched has the same error**.

| 4034, 6/52/21 | bank | repaired | lots | −50 $ and worse |
|---|---|---|---|---|
| static, all | +2 007 | +2 007 [−225..4 039] | 4 883 | 57 |
| static, at most 5 (not in the bank's table) | +2 175 | +2 142 [223..3 981] | 4 783 | 58 |
| static, at most 3 / 2 / 1 | +1 496 / +1 106 / +684 | +1 325 / +775 / +252 | | 48 / 27 / 1 |
| **bounce 0.5 %, up to 5** | +2 514 | **+2 078 [1 030..3 229]** | 3 589 | 36 |
| the same, flight 100 / 200 ms | | **+1 725 / +1 406** | | 32 / 26 |
| bounce 0.5 %, up to 10 | +2 699 | +2 264, worst −283 | 3 730 | 31 |
| bounce 1 %, up to 5 | +2 043 | +1 609 [782..2 483] | 2 734 | 22 |
| bounce 2 %, up to 5 | +1 379 | +948 [248..1 668] | 2 248 | 12 |

4350 with 12/104/42: bounce 0.5 % +2 433, 1 % +1 864 against +4 169 static; −1 736 [−3 198..−261] and −2 304 [−3 743..−871]. (No overlap filter here; it moves the rows of 4034 by 45 $ at most.)

**A rule against avalanches, or fewer lots?** Both, in different places.

| 4034, $ a phase by stored lots | static | bounce 0.5 % | |
|---|---|---|---|
| 1 lot (670 positions) | +1 958 | +2 653 | adds 341 lots |
| 2 lots (649) | +2 885 | +2 329 | |
| 3–5 lots (688) | +513 | **−1 844** | the ordinary ladder pays for the rule |
| **6 and more (70)** | **−3 348** | **−1 060** | 25 bad positions → 6 |

- **On avalanches it is more than fewer lots.** With the same number of lots there (129 against 139) «at most 2» makes −1 682 with 10 bad positions, the bounce −1 060 with 6. Against rungs removed at random down to the same total of lots it saves +1 104 [503..1 839] there.
- **Over the whole book it is just fewer lots.** 57 → 36 bad positions; the static book cut to the same lots has 38. Against the random rungs +857 [−399..2 173].
- About 880 $ of the 1 060 $ left is the first lot itself; no rule on further lots can touch it.
- The class «6 and more» is known only afterwards, so the +2 288 there cannot be had without the cost on 3–5 lots.
- **50 ms is not honest enough.** The order at a running extreme is a race: at 100 ms a sixth of the money goes, at 200 ms a third. 154 of 1 512 added lots saw less than 500 $ beyond the level in 100 ms.
- Sides at 0.5 %: L +1 376 [672..2 051], −444 against static; S +702 [−59..1 564], +515 against static. The rule helps the shorts of this book, not the longs; neither difference is clear of 0.
- His own trades stay as told: AKE −348 → −47, POWER −202 → −27 (the first lot alone).

Owner sentence: «Лимитка только после отскока режет лавины: −3 348 → −1 060 $ за фазу, сделка AKE −348 → −47, POWER −202 → −27. Но всего денег она не добавляет: +71 $ [−1 800..+2 180] к обычной лестнице, обычные лестницы на 3–5 лимиток теряют столько же. Не учтено: реальный стакан, а при задержке 200 мс остаётся две трети.»

## 3. The state exit without a ladder — FIX

One order, 624 trades, change to 6/52/21, stop 5 %:

| exit | all | trades in plus at the 6/52/21 break | in minus |
|---|---|---|---|
| state: plus → flow | +73 [−206..349] | +33 | +39 |
| **state: plus → three weaker bars** | **+169 [32..305]**, +65 / +64 / +40 | +243 [118..368] | −74 (8 trades) |
| state: plus → 12/104/42 | +8 [−280..259] | +57 | −48 |
| flow for all | +461 [−5..968] | **−206 [−607..125]** | +667 [194..1 308]: +250 waits longer, +417 leaves earlier |
| **three weaker bars for all** | +403 [194..631] | **+308 [145..492]** | +95 |

- Three weaker bars in the state form are above 0 in all 8 cells of blow 4 / 5 %, stop 3 / 5 %, one or two orders, and the band is clear of 0 in 6. At stop 3 %: +299 [147..463]; with a second order +356 [145..599]. Sides of the main cell: L +59, S +110. The flow in the state form is also above 0 in all 8, clear in 3 (best at blow 5 %, two orders, stop 3 %: +445 [116..777]). The bank printed this row and read over it.
- «Not bought by sitting through a loss, the worst move is the same» does not follow from equal means. The flow leaves some losers earlier and holds others longer (160 trades, −2.38 → −2.69 %, deeper in 31 %). On trades in plus, the only side that counts by В-363 item 2, it loses.
- So the bold row should be three weaker bars, not the flow.

Owner sentence: «На входе без лестницы выход по состоянию работает с «тремя слабеющими барами»: +169 $ [+32..+305] к 6/52/21, все три месяца в плюс, без ожидания в минусе. С потоком там прибавки не видно: +73 [−206..+349]. Не учтено: реальный стакан; это лучший из трёх вариантов на виденных днях.»

## 4. The flow MACD for every position — FIX the reading

4030, 1 721 positions a phase, flow 16/64/21 against 6/52/21, +2 012 [992..3 101]:

| | positions | $ |
|---|---|---|
| in plus, led on longer | 1 016 | +988 [418..1 609] |
| **in minus, waits longer** | 448 | **+1 049 [335..1 859]**; 28 % turn to plus, worst move −1.37 → −1.64 %, deeper in 37 % |
| in minus, leaves earlier | 67 | +395 [238..573] |
| in plus, leaves earlier | 101 | −419 [−550..−301] |
| both kinds of earlier exits | 168 | −25 [−221..172] |

- **«Three quarters is waiting in a losing position» is wrong: it is a half (52 %).** The same signal does shorten other losers (+395), but it cuts winners by as much. The causal rule «a loser leaves at whichever signal breaks first» adds −34 [−156..92] over the state exit: nothing to harvest there.
- **What survives his ban is +988 [418..1 609]**, the plus side led on. That is the state exit already run in the engine (+980).
- **The mix of holds is a soft control.** It gives every position the same length. With the lengths matched inside the sign at the break and the lots class the +852 becomes +448 [55..860]; with the own hold of 6/52/21 matched as well +180 [−329..661]. On 4034: +1 286 → +673 → +129.
- **A plainer control settles it:** 6/52/21 and then a fixed wait. +4 s: the flow is better by +408 [−154..1 062]; +6 s: by +16 [−690..729]. In dollars the flow is not told apart from «6/52/21, six seconds later». Its gain is a smaller worst move, −0.99 against −1.15 %.
- **Sides differ.** On the plus side alone, against +4 s: L −25 [−293..261], S +372 [129..652]. The flow says something on shorts, on longs it is a wait.

Owner sentence: «Поток вместо 6/52/21 для всех позиций даёт +2 012 $ за фазу, но половина (+1 049) — ожидание в минусе, это запрещено. Законная часть — вести дальше только плюсовые: +988 [+418..+1 609]. Не учтено: реальный стакан; по деньгам поток не отличим от «подождать ещё 6 секунд», лучше только просадка: −0,99 против −1,15 %.»

## 5. Exits through the vendor's book — PASS

- Own walk through the stored depth, written apart: no difference on any of 42 514 exits; 99.8 % have a fresh book, 99.6 % one not older than 100 ms.
- B2 − B1 +1 009 [430..1 606], B2z +794 [239..1 381], B3 +717 [346..1 090], B2L +1 239 [653..1 854]. The cost by size is the same in every cell (−1.4 / −3.5 / −7 bps for one, two, 3–5 lots), except 6+ lots in B2L: −16.4 against −13.6 bps.
- Add: without its best 3 coins B2 − B1 is +432 [−55..889], B3 **+406 [83..745]**, B2L +625 [175..1 050]. B3 is the sturdier one: three months positive, band clear without the best coins.
- The level is not shown: B1 +1 051 [−1 247..3 067], B2 +2 060 [−191..4 082].
- Not counted: exits by a stop use the book at the very millisecond of the stop, when it lags the tape most (round 2: 55.6 bps at a fill).

Owner sentence: «Прибавка выхода по состоянию выдержала реальный стакан: +1 009 $ [+430..+1 606] за фазу (в модели +980). Сам уровень книги не доказан: +2 060 [−191..+4 082]. Не учтено: задержка заявки и очередь на входе.»

## FIX list

1. `bank/scripts/react9.py:87`, `:105` and the same lines of `react9r.py` → sort by time and then by rung, the shallowest first; rerun `react9b`, `react9_ov`, `react9_case` **and the running real-book count of part 2**.
2. `hypothesis-bank.md:225-242` → the repaired table, a row «static, at most 5», the split by stored lots, the flight row.
3. `:225` «takes the avalanche out of the entry» → «cuts the loss of avalanches to a third; the ordinary ladder of 3–5 lots pays the same amount».
4. `:241` «the money is the same or a little more» → «+71 [−1 800..2 180] at 50 ms, −601 at 200 ms».
5. `:265` → three weaker bars carry over (+169 [32..305]); the flow is not visible in the main cell (+73) and above 0 in all 8 cells, clear in 3; 12/104/42 does not.
6. `:265` «not bought by sitting through a loss» → the split +250 waits, +417 leaves earlier, −206 on trades in plus.
7. `:289` «three quarters» → «a half, +1 049 of +2 012»; add the four-way split.
8. `:290` → the matched controls and «6/52/21 + 6 s: +16 [−690..729]».
9. `:125` «No clock is left in the entry» → name the 1-s ruler and one event a minute; add the widened bands and the row with exit 6/52/21.
10. `react9.py`, `flowall.py` are Python passes over the tick store (В-339): port to `src/` before either is more than a scan.

## Record lines

- Scope vs owner words: «как убрать лавины» and «сделки типа этой ake 28 числа и power» are answered by § 7.1 for those trades, with a price the bank did not show; «таймер мне совсем не нравится» is met except for the 1-s ruler and the minute; «запрещено пользоваться пересидкой» is respected in the conclusion of § 8.2, though its share was overstated; «лонги отделить от шортов» is missing in § 7.1, § 8.1 and § 8.2 and is given here.
- Speed first: tables first; the tick windows of 447 coin-days were cut once (28–49 s, 3 processes), after that each replay took about a minute. One first draft over whole days was stopped and rewritten.
- Drop basis: 8 conditions, 0 checked as detectors, 1 only label; 7 reject: LYNUSDT out (his) · rank 1–25 and armed (ours) · blow of 4 % (ours) · one event a minute (ours, not counted) · life of the order until 6/52/21 breaks (ours; the 20 s clock has 217 more fills, −227 $ in all) · at most 5 lots (ours; up to 10 gives +186 $) · overlapping later positions (ours; 34 of 8 308 with 6/52/21, 260 with the flow). Label only: a book frozen for more than 2 s keeps the model price.
- False positive: entry 1 %: October 70 %, December 12 %, top 10 trades 35 %; entry 2 %: 51 %, 27 %, 37 %. Bounce limits 0.5 %: December 52 %, and the whole lead over the static ladder (+474 in the bank) was the rung order. Flow for all: December 3 % of the gain, October 52 %.
- False negative: three weaker bars on the entry without a ladder (+169, three months of three) were written off with the flow; bounce 2 % gives 245 $ less than 1 % and is the only one whose widened band stays above 0, with even sides; exit 6/52/21 on the same entry costs 340–368 $ and has the smaller worst move (−1.83 against −1.99 %, −1.96 against −2.13 %).
- Cells: part 1 lead, leaning true plus · part 2 the money framed (a bug), the avalanche part a lead · part 3 false minus for three weaker bars · part 4 framed, its plus side a lead · part 5 true plus for the difference, the level unclear.

## Development

**What works and why.** The size of the blow and the distance to its extreme pay without a ladder, and one and the same indicator, 6/52/21, can say when the order is stale and when the trade is over. The plus side can be led on; nothing found so far makes a loser pay except waiting.

**Two forms deserve a registered engine run.**

1. **The entry with no clock.** Blow 4 % → bounce 2 % → one order at the extreme → taken away when 6/52/21 breaks; stop 5 % awake at once; exits 6/52/21, and «plus → three weaker bars». Neighbours: bounce 1 / 2 / 3 %, blow 4 / 5 %, flight 50 / 100 / 200 ms, all four bar grids. Longs and shorts as two ledgers. Control: the clock of 5.3 s. 12/104/42 only as a reference row, with its split into plus and minus.
2. **«Plus → three weaker bars» on the ladder (B3) with the stop of 5 % awake at once** in place of the sleeping one, neighbours two and four weaker bars, beside B2z. It already holds through the real book (+717 [346..1 090]).

**Not yet for the engine, worth a cheap count first:**

- **A limit after a bounce only once the fall is fast.** The rule pays on 6+ lots and costs on 3–5. Let the ladder stand, and switch to bounce limits when two or three rungs fill within N ms: that is known at the moment, the class «6+» is not. «Не посчитано».
- Bounce limits for the shorts of the site book only (+515 [−879..2 394] against static, longs −444).
- The first lot of an avalanche: about 880 $ of the 1 060 left. «The first lot by a bounce too» is a different book with 40 % of the positions; compare it on one 500 $ order beside the entry of form 1, they may be the same trades.
- The flow on shorts only, plus side only (+372 [129..652] over a 4-s wait).
- Flight: measure the real delay of an order at a running extreme before any bounce rule is quoted in dollars.

Not checked: the real book for parts 1, 2 and 4, the queue, our own effect on the price, the minute between events, other months, stops through a lagging book.
