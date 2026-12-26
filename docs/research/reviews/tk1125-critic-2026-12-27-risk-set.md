# TK-1125 critic: three risk levers in one book (H-601)

Read: `kb/task/TK-1125/risk-set.md` @ 314940322 with its tables, `looks/src/riskset/`, `order-life.md`, `life-flight.md`, `behind.md`, `exit-ahead.md`, `new-days-freeze.md`, `new-days-ready.md`. Seen days only, 1 October - 18 December 2026; $ = mean of four grids on a 500 $ deposit; bands 5 / 50 / 95 %, 4 000 draws, set and live drawn together. No day outside was read.

**FIX, 8 texts. The direction of the sentence holds: the smaller fall is not one path. Its size is a seen-days size, «keep the income» is not shown, and the take pays for its part in the reward against risk.**

L = order life 1 s, S = size by the $ behind, T = take of 2.5 % on half. LS = without the take, LST = all three.

Scope vs owner words: «я про новое. что снизит рисковую нагрузку» - the page answers it with three levers in one book and a staged page; nothing more is claimed here. The «new» in it is the joining: each lever had its own page.
Speed first: stored lot tables only, 9 passes on srv under `systemd-run`, seconds to two minutes each, 0.2 MB of scratch; no engine run, no tape.
Drop basis: 3 conditions, 0 checked as detectors, 1 only label (the coarse step, shown apart), 2 reject: LYNUSDT (his word) and the 1 s life (ours, 120 lots a grid, +64 $ in all, shown with and without).
False positive: of the 561 $ of minuses saved 58 % is October, 22 % November, 19 % December; the largest fall of live is one evening (52 $, 41 $ without it); the best tenth of the lots makes 42 % of the set's $ (76 % of live's).
False negative: LS has the same fall (32 $), +10 $, a win / loss of 1.63 against 1.41 and live's best lot (50 $ against 30); ST loses nothing (+12 $) at a fall of 37 $, its $ at an equal fall above live in every draw.

Axes: «less risk on these days» = true plus. «The same income» = not told apart (-171 .. +82 $). «Minuses -56 %» as a fall of risk = part true, part by construction (item 3).

## 1. Is the smaller fall more than one path? Yes

| fall | live | LS | LST | LS / live | LST / live | draws where LST falls less |
|---|---|---|---|---|---|---|
| fine step, 3-day blocks | 40 / 59 / 91 | 23 / 32 / 46 | 20 / 32 / 35 | 0.42 / 0.55 / 0.76 | **0.35 / 0.50 / 0.63** | all 4 000 |
| fine step, 7-day blocks | 34 / 52 / 65 | 26 / 32 / 39 | 18 / 32 / 32 | 0.46 / 0.61 / 0.83 | 0.34 / 0.61 / 0.61 | all |
| every contract, 3-day | 85 / 120 / 180 | 57 / 79 / 117 | 37 / 77 / 99 | 0.45 / 0.64 / 0.84 | 0.35 / 0.59 / 0.79 | all |
| every contract, 7-day | 72 / 104 / 143 | 50 / 68 / 106 | 39 / 80 / 99 | 0.45 / 0.66 / 0.95 | 0.34 / 0.74 / 0.89 | all |

| set against live | $ difference | $ over live made smaller to the same fall | income over fall, times live's |
|---|---|---|---|
| LST fine, 3-day / 7-day | -171 / -41 / +82; -200 / -42 / +111 | **+245 / +426 / +643**; +241 / +358 / +553 | 1.41 / 1.94 / 2.96; 1.38 / 1.63 / 3.20 |
| LS fine, 3-day / 7-day | -147 / -35 / +82; -147 / -37 / +101 | +128 / +383 / +610; +67 / +335 / +528 | 1.20 / 1.73 / 2.47; 1.10 / 1.55 / 2.40 |
| LST every, 3-day / 7-day | -229 / +3 / +230; -220 / +4 / +222 | +184 / +510 / +945; +92 / +369 / +916 | 1.17 / 1.74 / 3.09; 1.07 / 1.46 / 3.05 |

Cuts, fine step, $ / fall (live -> LST), and income over fall times live's:

| cut | live | LST | times | LS times |
|---|---|---|---|---|
| all | 949 / 52 | 905 / 32 | 1.56 | 1.58 |
| each of the four grids | 939 - 965 / 52 | 900 - 912 / 32 | 1.5 - 1.6 | 1.5 - 1.6 |
| 1.10 - 8.11 / 9.11 - 18.12 | 673 / 52; 275 / 35 | 592 / 32; 313 / 18 | 1.44; 2.21 | 1.54; 1.42 |
| without 22 - 24 October | 831 / 41 | 813 / 21 | 1.87 | 1.26 |
| without October / November / December | 385 / 40; 677 / 52; 835 / 52 | 436 / 18; 637 / 32; 738 / 32 | 2.52; 1.54; 1.45 | 1.69; 1.57; 1.51 |
| without live's three best coins | 559 / 59 | 610 / 32 | 2.00 | 1.69 |
| without the set's three best coins | 600 / 59 | 570 / 32 | 1.74 | 1.58 |

No cut turns it. Without 22 - 24 October the band stays: LST / live 0.32 / 0.48 / 0.70. The four grids are one path (52 and 32 $ on each), not four tries. The draws reuse the same 27 blocks: a kind of day that did not come is in none of them.

## 2. How much is choice

- The set itself was named before the joined look: no choice among the eight rows. The levers were chosen: life 1 of 10 (and 10 mixes), size 1 of 5, take 1 of 4 sizes with the half named after the look, behind it 31 rows and about 60 rough ones.
- **L and S, picked on one half of the blocks and read on the other** (10 lives, 6 size rules, 3 000 halves): income over fall 1.76 times live's where it was picked, **1.37 [0.88 .. 2.16]** on the other half. LS held fixed reads 1.57. Every contract 1.81 -> 1.47 [0.85 .. 2.30], fixed 1.69. So about 30 % of the gain (in logs) is choice. The $ kept by a picked pair on the other half: 0.86 of live's [0.60 .. 1.05], not 0.96.
- As many lots taken out at random with the size cuts dealt at random reach LS's ratio in 0 of 1 500 deals (every contract 3 of 1 000), its small fall in 9 of 1 000 (50 of 1 000). L alone is reached in 23 (44) of 1 000, before the ten tries.
- The take's choice cannot be recounted from stored rows (the furthest print holds the first 8 ms; it overstates the take by about 225 $). What can be: 47 of its 179 hits a grid fall in the very ms the sell arrives. With that ms dead LST is **865 $, fall 32, minuses -513**, not 905 / -441.
- **Expected on new days (model, not a forecast): fall about 0.7 of live's [0.5 .. 1.0], $ about 0.9 of live's [0.7 .. 1.1], pluses over minuses about 1.25 times live's (seen 1.56).** In a stretch like the seen one: about 37 $ of fall where live has 52.

## 3. Which lever does what

Mean over the six orders of adding them (fine step; every contract in brackets):

| | $ | largest fall | minuses | mean of the five deepest falls, path |
|---|---|---|---|---|
| L | -62 (-75) | -10 (-30) | -328 (-964) | live 40 (82) -> L 30 (66) |
| S | +24 (+29) | -4 (-30) | -57 (-367) | LS 26 (54) |
| T | -6 (+49) | -7 (-4) | -175 (-350) | LST 21 (47) |

- **«The take does not move the fall» is true of the one largest fall only.** On top of LS it takes 0 $ off it (every contract +12 $), but the five deepest go 26 -> 21 $ (54 -> 47), and without 22 - 24 October the largest goes 30 -> 21. L is the other way round: its largest-fall gain is that evening (without it 42 against 41).
- **Is the smaller sum of minuses less risk?** Partly. Live made smaller to a 32 $ fall has minuses of -611 $: LS (-603) is no better by this measure, LST (-441) is, by 28 %. At equal income live has -956. The size-free measure is pluses over minuses: live 1.95, LS 2.52, LST 3.05 (2.68 with the arrival ms dead); times live's 1.29 [1.15 .. 1.47], 1.56 [1.39 .. 1.82], 1.37 [1.20 .. 1.61] in 3-day blocks; above live in each month. A take lowers the minuses by construction even where it earns nothing.
- **What T is made of, on top of LS:** 22 losers turned (-92 -> +37 $), 91 stay losers (-511 -> -441), 101 winners cut (1 210 -> 957), 46 raised (210 -> 254). Income +/- 0.
- **Yes, it cuts the big winners.** Lots over 10 $: 80 -> 41 a grid, 1 174 -> 512 $ (LS keeps 66, 960 $). Best lot 50 -> 30 $. Lots of 3 planned risks and more: 24 -> 4, their share of all R 51 -> 9 %.
- **His words:** «сообщающиеся сосуды» is what T does: the won share 61 -> 68 of 100 is paid by the mean win, 1.77 -> 1.40 R; the mean R of a lot does not move (0.63 -> 0.62). Win / loss 1.53 (live), 1.63 (LS), 1.41 (LST); in planned risk, without the size cuts, 1.53 / 1.54 / 1.31. LST is over his «минимум 5 прибыль» and under his «1к1.5»; LS is over both. L and S raise the quality of a lot and touch no winner's size.
- No lever sits a loss out: the stop is live's. «что угодно кроме … но не просадку» is kept (item 6).

## 4. Lateness

Stored lots of `life-flight` (grid 0, one clock d / d, exits by the walk) with S added from the 4 ms books (the send is the same moment; 10 of 100 fine-step lots have no match and keep their size):

| flight | live $ / fall / minuses | LS | LS: income over fall, times live's | LST ceiling (any later print pays the take) |
|---|---|---|---|---|
| 4 ms | 959 / 52 / -1 005 | 936 / 32 / -598 | 1.24 / 1.75 / 2.46 | 1 137 / 32 / -282 (true: 912 / 32) |
| 5 ms | 810 / 49 / -988 | 759 / 33 / -570 | 0.93 / 1.43 / 2.02 | 944 / 33 / -320 |
| 6 ms | 661 / 53 / -1 029 | 669 / 36 / -588 | 1.01 / 1.68 / 2.69 | 851 / 26 / -320 |
| 8 ms | 525 / 47 / -1 013 | 539 / 35 / -539 | 1.03 / 1.87 / 3.58 | 609 / 29 / -364 |

- **LS keeps its share of the fall at every flight;** the income halves for live and set alike. Every contract at 8 ms: 786 $ / 88 against 788 / 161, ratio 0.72 / 1.41 / 2.88.
- **The take is not known past 4 ms.** The ceiling overstates it by 225 $ at 4 ms and stands only 70 $ over LS at 8: I expect no $ of it to be left there (model). On 4 ms fills, a take that stands 2 / 4 / 8 ms later and loses every earlier hit gives 847 / 856 / 860 $, minuses -527: about half of its cut of the minuses survives.
- Owed: the take standing 2 d after the fill on the lots of d = 5, 6, 8 ms, four grids. The engine lots of those flights are gone from `/dev/shm` (grid 0's walk is kept, its orders are not): one engine turn of `life-flight/run.sh` and `STANDS_MS` as an argument.

## 5. Long and short

- Longs, LST less live, fine: -130 $; 3-day [-235 .. -35], 7-day [-233 .. -29], coin-days [-254 .. -17]. **By month -129 / -1 / 0**, by half -122 / -8, five coin-days -114. Every contract -202, coin-days [-416 .. +2], months -158 / -29 / -15.
- Shorts +87: 3-day [-12 .. +187], months +36 / -2 / +53. Every contract +204, coin-days [-11 .. +421], months +75 / +50 / +79.
- The gap between the sides is wide of zero (-217 [-367 .. -72]; every -406 [-638 .. -179]), but the long loss is October alone and about 28 side rows were looked at. Real on these days, not shown as a trait of longs.
- «Longs lose» is about $, not about risk: the long fall goes 32 -> 18 $; live longs made that small earn 288 $, the set 392.
- **The set on shorts alone is a choice after the look:** live longs + LST shorts 1 036 $, fall 43, 1.54 times live's income over fall in the draws against 1.94 for both sides. More $, a larger fall: the other question. A label with its own number, never in place of the set.

## 6. Risk the closed trades hide

- **Open mark:** at 2x the deepest is 14.0 % of the deposit against 12.8 closed (live 21.1 / 21.0): nothing hidden on the fine step. Every contract 33.1 against 31.8.
- **Slip past the stop is untouched.** 103 of live's 179 losers lose more than planned, 239 $ of 1 002; the set 41 of 91, 116 of 441: 24 and 26 %. Over two planned risks: 18.5 -> 11 lots a grid. The worst lot (IRYS short, 23 October, -17.4 $ = 3.5 risks) stands in a book 1.3 times the border: the size rule does not see it. It cuts 21 % of the lots lost over two risks and 11 % of the rest.
- At 2x that lot is -35 $, 7 % of the deposit, in one trade. Table (d) doubles a stored result; the exit is not walked again for twice the size, so 2x reads too well.
- **Several lots at once:** fine step two at most, 1 % of the fills. Every contract: live 6 at most, the set 13 (the size cut frees deposit); fills beside another open lot 5 -> 15 %; planned risk open at once 30 -> 19 $; the worst run of overlapping lots -26 -> -28 $. The set on every contract is more lots of one storm, each smaller.
- At 6 and 8 ms every contract holds one lot of -61 $ in live and in LS (12 % of the deposit).

## 7. What may be said

**To the owner, one sentence:** «Да: на виденных днях просадка с 52 до 32 $ при почти том же доходе (905 против 949 $, разница в шуме); на новых днях жду просадку меньше примерно на треть и доход ниже на десятую (модель).»

One caveat that changes the choice: «Тейк на половину режет крупные плюсы: лучший 50 → 30 $, плюс к минусу 1,41; без тейка та же просадка и 1,63.»

Not to be said: «риск вдвое меньше» as a forecast · «минусы -56 %» as the fall of risk · that income is kept (the band holds -171 $) · that the worst trade is smaller · that the set holds at 8 ms (LS does by stored lots, the take is not counted) · «лонги портятся».

**The row for the closed months: yes, before they are opened.** The page's own words allow it: rows were «added on 24.12.2026, before any new day is opened; none is a word, none moves § 2 or § 3», each «chosen after its numbers on the seen days were read; how many were tried stands in the row», and the same was done on 25 and 26 December (H-571, H-581, H-598). Two of its conditions bind: «the row must first give its seen number» and new days are read by the warm books alone, so S needs its seen number on warm books and a reader with dates (today none, `new-days-ready.md`).

**Which reading.** The largest fall cannot refuse anything unless the effect is whole (300 worlds of 181 days from these blocks): at half of the seen effect the band of the fall clears live's in 7 of 100, the $ at an equal fall in 14 of 100. Pluses over minuses sees half the effect in 100 of 100, a quarter in 94 (101 days: 98 and 70), and trading smaller does not move it. A take moves it by construction, so LS is read first and $ stands beside.

Exact text, to go under § 4 after «Quiet falls»:

> - **Three risk levers in one book** (H-601, `risk-set.md`, the critic of 27.12; added 27.12.2026 before any new day is opened, no say in the money; the set was named before its joined numbers were read, its parts were picked on the seen days: the life one of ten, the size rule one of five, the take one of four sizes with the half chosen after the look). Two sets on one clock (4 ms news, 4 ms flight), one 500 $ deposit a grid. **LS**: cell 1504 with `bl=1000`, size x min(1, $ behind / border), border 50 067 $ for a short, 35 425 $ for a long, as in the row «Size by the money behind the extreme»; a lot with no book or a stop past 10 % keeps its size. **LST**: the same, and at the news of the fill a reduce-only limit for half of the lot at 2.5 % our way, standing 8 ms after the fill, filled by a print one full step beyond it and never by more than the printed $; a taken half frees its $ at the take; the rest leaves by the stop or the colour. Live = cell 3404. Books: the warm ones; the seen numbers are given by them first. Read, LS before LST: (1) the sum of the pluses over the sum of the minuses, times live's, 3-day blocks and coin-days, the wider. Yes = the 5 % end above 1 and the $ not more than 20 % under live's. (2) Beside, no yes or no: the largest fall and the mean of the five deepest, $ less those of live made smaller to the set's fall, win over loss, lots of 3 risks and more, the worst lot, long and short, months; LST also with the ms in which the sell arrives dead. Seen, fine step, 5 - 95 %: live 949 $, fall 52, 1.95; LS 915 $, 32, 2.52, x 1.29 [1.15; 1.47]; LST 905 $, 32, 3.05, x 1.56 [1.35; 1.86]; with the arrival ms dead 865 $, 32, 2.68, x 1.37 [1.20; 1.61]. Expected x 1.2 for LS, x 1.25 for LST, the fall about 0.7 of live's, the $ about 0.9. A miss on the fall says nothing: half of the seen effect clears its band in 7 of 100. Every contract is a row beside.

## FIX, texts

1. `risk-set.md:56-59` -> after «579 $» add «[+245 .. +643] over it in 3-day blocks; the fall is 0.50 of live's [0.35 .. 0.63], smaller in every draw; every contract 0.59 [0.35 .. 0.79]». Replace «The paired difference to the base spans zero in both» by «The income is not told apart from live's (-169 .. +85, -218 .. +221): that it is kept is not shown».
2. `risk-set.md:63` «T on top of LS lowers the minuses … and raises the share of won lots» -> add «at the cost of the mean win: 1.77 -> 1.40 R, win over loss 1.63 -> 1.41, lots over 10 $ 66 -> 41, the best lot 50 -> 30 $; the mean R of a lot stays. It takes nothing off the largest fall, but the five deepest go 26 -> 21 $».
3. `risk-set.md:58` beside «minuses» -> «live made smaller to the same fall has -611 $: LS (-603) is level with it, LST (-441) is 28 % under. Pluses over minuses 1.95 / 2.52 / 3.05».
4. `risk-set.md:65` -> add «The long loss is October alone (-129 / -1 / 0); at an equal fall the longs earn more than live's (392 against 288 $). A set on shorts alone would be a choice after the look».
5. `risk-set.md:176` (d) -> add «The stored result is doubled, the exit is not walked again for twice the size; the worst lot is then -35 $, 7 % of the deposit».
6. `risk-set.md:244` -> add «47 of the 179 takes a grid fill in the ms the sell arrives; with that ms dead LST is 865 $, minuses -513. Past 4 ms of flight the take is not counted; LS from stored lots (grid 0) keeps its smaller fall at 5, 6 and 8 ms: 33 / 36 / 35 $ against 49 / 53 / 47».
7. `risk-set.md:247` -> add «Picked on one half of the blocks and read on the other, L + S gives 1.37 [0.88 .. 2.16] times live's income over fall, not 1.57. Expected on new days (model): fall about 0.7 of live's, $ about 0.9».
8. `kb/task/TK-1125.md:18` -> replace «Long loses $ and short gains.» by «Income not told apart from live's; fall 0.50 of live's [0.35 .. 0.63]. Without the take the same fall, 915 $, win over loss 1.63 against 1.41.» The same caveat belongs in the staged book's line («половина по +2,5 %»).

## Development

- **What works, and why:** each lever covers another hole. L drops the poor late fills (+0.13 R against +0.64), S shrinks the lots in thin books (over half of the gain on every contract), T softens the middle falls. That is why the set stands without the evening, where L alone does not.
- **Next, one thing: the take on a late clock beside LS.** One engine turn at 5, 6, 8 ms and the take standing 2 d after the fill. If LST's minuses at 8 ms stay under LS's -539 $ with no fewer $, the take belongs to the set; if not, the set for a real network is LS, with live's big winners whole. The row above is written first: it costs no run and is lost once the months are open.
- **Alive beside it:** the take on shorts alone over LS (972 $, fall 32, minuses -482, win over loss 1.51: seen after the look, its own number); the size border twice as high (1.86 times live's with L on the fine step, the best of 60); refusing thin books; T with S and no L (960 $, fall 37), for the days when the late fills are good.
- **The untouched quarter of the minuses is the slip past the stop.** None of the three sees it. A mark for it: the $ standing beyond the stop, not before it, in the last book before the send, read against the slip in planned risks, before any $.
- An outsider kept: on every contract LS falls less than LST (68 against 80 $). The take there keeps weak lots of one storm open together.

## Reproduce

srv `/data/tk1125/risk-set-critic/`: `a.py` (bands, cuts), `b.py` (levers, lots, sides), `c.py` (slip, lots at once, mixes), `f.py` (5, 6, 8 ms), `g.py` (choice, chance, the arrival ms), `h.py` (what new days can see), `k.py` (the worst lots), `m.py` (pluses over minuses); outputs `*.txt` beside. The eight rows come out equal to `rows.tsv` in $ and fall. `d.txt` is not used: its rebuilt take fails its own gate (1 078 against 905 $).
