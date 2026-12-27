# TK-1125 critic: H-602, the stick that turns at once

Read: `kb/task/TK-1125/fast-turn.md` @ 12472a36f and its repair @ 5407d3382, its tables, the verifier's record @ 1ccf364cb, the H-601 critic's record @ fd9d6a384. Own count over the stored lots: `kb/task/TK-1125/fast-turn-critic/` (scripts and outputs). Gate: live 2 141 $ / fall 68 / 1 120 trades (new) and 954 / 52 / 406 (seen), as stored; the 1 s life 2 047 / 74 and 891 / 41 (stored 884); the take of half 2 245 and 927 $ (page 2 250 and 954: on the seen days mine is 27 $ low).

**Verdict: FIX (5 texts). The direction is alive; the name of the cause is not proven.** The number that decides: of the slow turn's -0.50 R (new) and -0.33 R (seen), only -0.22 [-0.50 .. +0.04] and -0.08 [-0.47 .. +0.21] are left once lots filled equally long after the blow are compared. More than half of the sign is the late fill.

Scope vs owner words: «надо изучить природы минусов в марте и сделать выводы», «а как это убрать чтобы не заруинить стратежку?», «че реально можно бесплатно эти минусы убрать?)», «не входили с лимитками там, где палка ещё летит» - this record answers what is removed, at what cost, and whether the flying stick is seen; nothing is chosen for live.
Speed first: stored lots only, five passes on one thread each, two at a time, about a minute at most; no engine run, no lock, no tape.
Drop basis: 5 conditions, 2 checked as detectors (the 10 ms turn: what it drops earns -0.01 R new, +0.09 R seen; the fine step: section 3), 0 only label, 5 reject (turn, 10 ms life, fine step, 500 $ deposit - his, the BABYUSDT lot out).
False positive: Z on the new days: last quarter of the days 25 % of the $, best month 31 %, ten best trades 15 %; seen 21 / 56 / 26 % (October carries it). Live is the same: 24 / 30 / 15 and 19 / 60 / 27 %.
False negative: Z drops 305 lots a grid worth -17 $ (new) and 106 worth +50 $ (seen); of the seen ones the 34 filled within 1 s made +74 $ (+0.44 +-0.17 R). Every contract, seen: 366 dropped lots made +320 $. Steadier for less money: only fills within 50 ms of the blow, pluses over minuses 2.58 / 2.69 against Z's 2.26 / 2.31, at -208 / -175 $ to live.

**Neither range is clean for Z.** H-602 was found by my own cut after the look at these same days (`tk1125-critic-2026-12-27-feb-jul.md`), then 40 rules were read on them. Every band below is of a rule already picked here. «New» is not a forward check.

## 1. The strongest and the weakest honest sentence

Fine step, live -> Z, mean of four grids, backtest:

| | $ | less live [2.5 .. 97.5 %] | fall $ | fall, times live's | minuses $ | trades | R | long / short $ |
|---|---|---|---|---|---|---|---|---|
| New | 2 141 -> 2 158 | +17 [-199 .. +237] | 68 -> 49 | [0.55 .. 0.97] | -2 613 -> -1 710 | 1 120 -> 815 | 0.38 -> 0.53 | 945 / 1 196 -> 1 035 / 1 123 |
| Seen | 954 -> 900 | -54 [-156 .. +46] | 52 -> 48 | [0.60 .. 1.15] | -1 002 -> -687 | 406 -> 301 | 0.47 -> 0.60 | 525 / 429 -> 440 / 460 |

| $ by month | Feb | Mar | Apr | May | Jun | Jul | Oct | Nov | Dec |
|---|---|---|---|---|---|---|---|---|---|
| live | 127 | 38 | 653 | 461 | 520 | 343 | 569 | 271 | 114 |
| Z | 128 | 80 | 660 | 464 | 449 | 378 | 501 | 276 | 124 |

- **Strongest:** a quarter of the trades brings nothing (-17 $ of 2 141, +50 of 954) and holds a third of the minuses (903 of 2 613, 315 of 1 002). Without them the money is about the same. Seven months of nine are not worse; June (-71 $) and October (-68 $) are.
- **Weakest:** no more money is shown on either range. The smaller fall is shown on the new days only, and there it is mostly one episode: 22 - 27 March holds live's largest fall in three grids of four. On the seen days neither $ nor fall is told apart from live. On every contract, seen, Z loses 260 $.
- To «бесплатно»: partly. The minuses go together with as many $ of pluses (885 new, 369 seen). Smaller risk for the same money, not extra money.

## 2. Is it more than «trade less»

| against | New | Seen |
|---|---|---|
| live made smaller to the same fall | +621 $ [+6 .. +1 100] | +35 [-206 .. +401] |
| live made smaller to the same minuses | +757 $ | +246 $ |
| as many sticks dropped at random, from all lots: Z better in $ / fall / minuses | 100 / 99 / 100 of 100 | 100 / 56 / 98 |
| the same, only from lots filled later than 10 ms | 98 / 98 / 88 | **68 / 52 / 52** |
| a clock from the blow's first print that drops as many (953 ms, 1 269 ms) | 2 014 $ / 74 / -1 802 | 878 / 49 / -707 |
| the 1 s life in the engine (H-601) | 2 047 / 74 / -1 808 | 891 / 41 / -648 |
| Z less the 1 s life, $ (middle of the draws) | +108 [-101 .. +342] | +11 [-138 .. +145] |
| Z's fall, times the 1 s life's | 0.85 [0.55 .. 1.17] | 1.21 [0.86 .. 1.73] |

More than trading less: yes on both ranges by $ and minuses. More than «drop late fills»: on the new days yes, on the seen days not shown.

**Neither carries the other; they share one core.** R a lot, lots a grid, $:

| | both keep | only the life keeps | only Z keeps | both drop |
|---|---|---|---|---|
| New | +0.56, 720, +2 031 | +0.03 +-0.17, 100, +14 | +0.27 +-0.16, 94, +127 | -0.03, 205, -31 |
| Seen | +0.65, 252, +817 | +0.44 +-0.17, 34, +74 | +0.36 +-0.26, 48, +87 | -0.07, 72, -24 |

About two thirds of what Z drops the life drops too (205 of 305, 72 of 106). Where they differ, Z is right on the new days; on the seen days both throw away earning lots. Z on top of the life costs money: seen -71 $ [-164 .. -6], new -15 [-208 .. +160].

**What stands behind both is the time from the blow's first print to the fill.** Live's lots filled after 50 ms are 44 % of the trades, 9 % of the $ and 53 % of the minuses (new: 494 lots, +202 $, -1 393 $); seen 48 / 20 / 54 %. Z = these 50 ms plus the late fills of quickly turned sticks: 192 lots, +224 $, minuses -496 (new), 88, +145, -221 (seen).

**Z and the take on half: a sum in the minuses, not in the $ nor in the fall.**

| | New $ / fall / minuses | Seen |
|---|---|---|
| take | 2 245 / 58 / -2 130 | 927 / 41 / -814 |
| Z + take | 2 178 / 51 / -1 346 | 887 / 39 / -526 |
| Z + take less take, $ | -68 [-260 .. +116] | -41 [-133 .. +52] |
| fall, times the take's | 0.68 [0.47 .. 0.96] | 0.93 [0.62 .. 1.15] |
| 1 s life + take | 2 108 / 56 / -1 406 | 877 / 34 / -487 |

The two cuts of the minuses add up to 91 and 95 % of their sum: they are different lots (Z removes the lot, the take mends lots that first went our way). Z + take against the 1 s life + take: +68 $ [-102 .. +235], +12 [-108 .. +122]: not told apart. So Z can stand in for the life, which is a clock («таймер мне совсем не нравится»). But Z itself is two clocks of 10 ms; it does not free the rule from a timer.

## 3. The mechanism

- **It is not a property of the fine step.** New days, slow less fast: fine -0.49 [-0.66 .. -0.33], coarse -0.53 [-0.69 .. -0.37]; difference +0.04 [-0.21 .. +0.28]. All four bands of the step and all four of the day's volume show the sign.
- **What breaks on the seen days is the fast lot of the coarse contracts, not the slow one alone.** Fast coarse lots: +0.48 R on the new days, +0.02 on the seen; slow ones: -0.05 and +0.16. By step, fast: 0.23 / 0.01 / -0.22 from finer to coarser. It is all three months (October -0.09, November +0.07, December +0.08), and not one day: without 4 December fast -0.03, slow +0.15.
- So the fine step holds on both ranges for a reason not found. Fine less coarse on the seen days is -0.44 [-0.86 .. -0.11], on the new days nothing. A trait that works in one regime only is a trait of the days (the question of H-604) until a reason is shown.
- **The turn beyond the fill's time:** same time bin, slow less fast, fine -0.22 [-0.50 .. +0.04] / -0.08 [-0.47 .. +0.21]; every contract -0.21 [-0.37 .. -0.05] / **+0.21 [+0.02 .. +0.40]**. The reverse holds too: among fast turns, fills after 1 s earn less by -0.31 [-0.67 .. +0.08] / -0.29 [-0.84 .. +0.36]. The two traits overlap too much to be split on these days.
- **Where the stick ends:** a turn does not mark it. After a fast turn the price is still past our stop within 10 s in 43 of 100 (slow 52); on the seen days 44 and 45 (page). What earns is the fill by the push that made the stick; what comes back to our limit later is another push. That answers «там, где палка ещё летит» only in part: Z removes a third of such minuses, it does not see the end of the flight.

## 4. The cancel in the rush

Slow turns filled 1 - 10 ms after the arrival (+4 .. +14 ms after the send): 63 lots a grid, +106 $ (new), 37 lots, about +100 $ net (seen).

- They hold **none** of the gain in minuses (without them the minuses are smaller by 114 and 68 $). They hold the evenness of the $: without them Z is -89 / -155 $ to live, not +17 / -54.
- Of the excess over live at the same fall they are a third (621 -> 422, new) and about half (35 -> 15, seen, both inside noise).

| cancel later than written by | New $ / fall / minuses | Seen |
|---|---|---|
| 0 | 2 158 / 49 / -1 710 | 900 / 48 / -687 |
| 5 ms | 2 151 / 49 / -1 723 | 906 / 48 / -687 |
| 10 ms | 2 174 / 49 / -1 727 | 917 / 47 / -683 |
| 20 ms | 2 157 / 52 / -1 763 | 910 / 47 / -690 |
| 50 ms | 2 131 / 56 / -1 835 | 896 / 47 / -704 |
| 290 ms | 2 147 / 71 / -1 995 | 949 / 47 / -731 |

**A late cancel does not break the rule: up to 20 ms late all of it remains.** The harm is on the other side: a cancel that acts 9 ms early costs 81 $ (new) and 44 $ (seen). A cancel late at random (0 - 30 ms, the shares invented) gives the same middle. Not covered: an order late in the rush, and what the engine does after the cancel.

## 5. FIX

Page lines @ 5407d3382; the verifier's list is not repeated.

1. `fast-turn.md:34` -> add: «inside the same time from the blow to the fill the difference is -0.22 [-0.50 .. +0.04] new, -0.08 [-0.47 .. +0.21] seen: more than half of the sign is the late fill»; the same as a row in the table of lines 38 - 47.
2. `fast-turn.md:20` -> add: «the idea itself came from a cut of these same days; neither range is a forward check».
3. `fast-turn.md:22` -> add after «smaller minuses»: «on the new days the smaller fall is mostly one episode, 22 - 27 March (three grids of four)».
4. `fast-turn.md:95` -> «the creeping turn is a stick that is not over» is a reading, not a count: write «is past our stop more often»; add that on the seen days it is the fast lots of coarse contracts that stop earning (+0.48 -> 0.02 R).
5. `fast-turn.md:111` -> put the 1 s life beside Z (2 047 / 74 / -1 808; 891 / 41 / -648; Z less it +108 [-101 .. +342], +11 [-138 .. +145]) and say that Z + take is a sum in the minuses only.

## Development

Ranked by what it can change against its cost.

1. **The push instead of the clock.** At the fill of every lot filled later than 50 ms after the blow (494 and 193 a grid: 53 - 54 % of the minuses): is the tape in the last 100 ms still running against us - trades and $ against / with us, the time since the last new extreme. If it splits these lots on both ranges, it is a state of the stick and no timer. Cost: one pass of the stored tape reader over short windows, no engine run.
2. **Freeze Z + take now and read it on days nobody has seen.** From 26 December, with live's lots kept and only marked. For the turn's sign (0.5 R) about 40 - 50 days are enough at four chances of five; for 0.3 R, 110 - 145 (model, from the bands above). Cost: a mark in the log.
3. **The cancel inside the engine,** fine step, one cell of the usual size: what the engine does after taking the order back (arms again, takes the next blow) is the one part no stored lot can show. Before it, no word on live.
4. **Why the fast lots of coarse contracts stopped earning in October - December.** To H-604: the same split by day from `d.pkl`, against H-604's columns. Minutes; it decides whether Z may ever leave the fine step.
5. **The take on half first, Z second.** The take alone gives +104 $ [-71 .. +279] and a fall x0.77 [0.58 .. 0.94] on the new days, -27 and x0.82 [0.59 .. 1.04] on the seen, and drops no trade. If one lever goes further, this one costs the least.
6. The real delay of a cancel in the rush: last, section 4 shows the rule does not hang on it.
