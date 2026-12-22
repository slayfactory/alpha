# TK-1125 critic: the live spec, synthetics for their own sake (22.12.2026)

Object: what is live today. **A** = the site ladder with the MACD exit (cells 4030 / 4034). **B** = the entry after a blow with a short stop (cells 167, 189, 19 of the risk run). **C** = the entry with the blow (not started). Engine `src/wickentry/` @ f66fc156b.

Owner words: «сделай перепроверку спеки нет ли дебильных синтетик ради синтетик» · «таймер мне совсем не нравится. лучше макди покрути или еще какие такие идеи индикаторные, или какую нибудь синтетику сам умную придумай» · «высокий стоп это попытка взлома системы».

**Verdict: FIX.** **64 rules: 12 his, 9 his notion with our number or form, 41 ours, 2 facts; 86 free numbers of ours; 13 rows are synthetic for their own sake.** The three worst: (1) the sleeping stop of A; (2) the range gate 1.75 σ of A; (3) the step table of the led stop of B. The largest money left aside is not a filter: A still leaves by our 6/52/21, picked for an exit rule he rejected; 12/104/42 on the same ladder is +2 865 $ [1 517..4 337] better.

Scope vs owner words: he asked for a re-check of the spec; this is a read, counts on stored tables and one page (`kb/task/TK-1125/spec-v6-draft.md`); no run, no registered protocol touched, no $ of the running risk pass read.
Speed first: stored fills and the stored replay only, seconds per script, at most 2 threads; no engine lock.
Drop basis: 32 conditions, 1 checked as detectors, 0 only label (the other 31 remove trades, coins or cells unchecked; the checked one is the volume cap, against the tape).
False positive: B (1 %, 12/104/42) has 47 % of its $ in October, 24 % in December, 94 % in its ten best trades (grid 125: 381 of 405 $); A with 12/104/42 (cell 4350) has 44 % in October, 35 % in the last quarter of lots, 9 % in the ten best, 55 % in the five best coins.
False negative: B with a 1.5 % stop gives up 110 $ (+319 against +429) for 44 % wins instead of 35 %; B with the stop at a quarter of the blow is +480 with 48 % wins, ratio 1.63; A from 3.5 % off the centre (4351) gives up 427 $ [−1 153..311] and trades 37 % fewer lots.

**How to read the $.** 1 Oct – 18 Dec 2026, days seen hundreds of times, in-sample; model price (prints, +100 ms, 2 ticks, fees) unless «real book» stands beside; $ = sum of the four bar grids / 4 (one sample, not four); […] = band of 3-day blocks; L / S = longs / shorts; months = Oct, Nov, Dec. A is 500 $ a limit with its own sleeping stop; B is 1 % of 500 $ at the stop named in the row. LYN out everywhere.

## 1. Every rule and number

Whose: **his** = his words · **his, our number** = his notion, our value or form · **ours** · **fact** = venue or tape. «№» = free numbers. **S** = synthetic for its own sake (§ 2).

| # | rule and value | where | whose | № | what it removes or changes: trades, $ | without it | do | |
|---|---|---|---|---|---|---|---|---|
| K1 | LYN out | A B C | his: «лин не может быть в выборке. это неторгуемо» | 0 | one coin; already out of the stored fills | not counted | keep |  |
| K2 | hour rank ≤ 25 by volatility (`topn`) | A B C | his, our number: «топ 20 монет по волатильности за которыми следим, и выбирать из них которые торгуются» | 1 | ranks 21 – 25: A 92 lots, +159 [25..318], L +136 S +23; B 1 trade, +11 | 20 instead of 25: A −159, B −11 | make it his (20) |  |
| K3 | rank measure: NATR 3 h, re-ranked hourly | A B C | ours | 2 | not counted | not counted | keep, show him |  |
| K4 | volume ≥ 1 M$ a day | A B C | his: «объём вообще любой мне кажется от ляма» | 0 | not counted | not counted | keep |  |
| K5 | armed only 24 h after a known wick (72 h for the top 20) | A B C | ours | 3 | 687 blows of rank 1 – 25: −207 [−533..145] at a 1 % stop | B without it: +222 → about +15 | keep (measured) |  |
| K6 | what a wick is; known after 20 min | A B C | ours | 6 | not counted | not counted | keep, show him |  |
| K7 | ≥ 5 earlier bursts of the coin | A B C | ours | 1 | not counted | not counted | label |  |
| K8 | volume cap: a fill ≤ the traded $ (`fc=100`) | A B C | fact | 0 | A 85 of 3 976 lots shrunk, mean size 0.988; B 7 of 397 | B +1 040 against +985 (5 % stop) | keep |  |
| K9 | 500 $ is one limit, and the deposit | A B C | his: «500 одна лимитка» · «почему депозит 8000 если депозит 500?» | 0 | – | – | keep |  |
| K10 | one order a price | A B C | his: «одна заявка на цену» | 0 | B: never binds | not counted for A | keep |  |
| K11 | same-side cap 10 | A (B C: never binds) | ours | 1 | 0 lots | 4301 − 4300 = 0 | **drop** | **S** |
| K12 | netting against an opposite fill (`np`) | A C | ours | 0 | 3 lots, +65 | −65 at most | **drop** as a rule | **S** |
| K13 | MACD bar 0.25 s (`mw`) | A B C | his: «давай внедрять выход по макди с периодом макди 0.25» | 0 | – | – | keep |  |
| K14 | four bar offsets (`mo`) | A B C | ours, a measurement | 0 | B 469 / 385 / 405 / 455 | – | keep, never pick one |  |
| K15 | exit rule P: leave when the colour breaks | A B C | his: «выход должжен был быть как только тренд зеленых прервется» | 0 | – | – | keep |  |
| K16 | exit periods 6/52/21 | A; B map | ours | 3 | A 4301: +2 245 [76..4 213], L +1 711 S +534 | 12/104/42: +2 865 [1 517..4 337] | replace by 12/104/42 |  |
| K17 | exit periods 12/104/42 | B C main; A 4350 | ours; he allowed the search: «с перебором понятное дело этой настройки» | 3 | A +5 110 (+2 260 +1 193 +1 657; L +2 727 S +2 382); B +429 [28..873], L +126 S +302 | against 14-s hold −483 [−1 340..362] | keep, ask him |  |
| K18 | order +100 ms, 2 ticks worse (`ml`, `mt`) | A B C | ours | 2 | a cost, removes nothing | not counted | keep, replaced by the real book |  |
| K19 | fees; latency 4 ms | A B C | fact; his | 0 | a cost | – | keep |  |
| K20 | warm-up 2 h; tape end 600 s | A B C | ours, technical | 2 | 0 lots end by the tape | 0 | keep, not a rule |  |
| A1 | limits at a distance from a live centre | A | his idea; filter `kg cl nw sf` ours | 4 | clip 2 → 2.5: +991 (15 of 16 pairs); 1 800 → 3 600 s: +2 655 (1 pair); gain flat (old books) | not counted | keep the centre, freeze the numbers |  |
| A2 | burst window 120 s | A | ours | 1 | 90 s: −201 / +81 (old books) | not counted | keep |  |
| A3 | floor 2.5 % from the centre | A | ours | 1 | 2.5 – 3.5 %: 1 721 lots, −204 | 3.5 %: −16 [−651..628] on 1 469 lots fewer, L −145 S +129 | keep or 3.5: same $ |  |
| A4 | ladder × 0.25, 10 rungs, 2 inner dropped | A | his, our number (any number of limits) | 3 | rungs 1 – 10: +152 +319 +523 +560 +269 +79 +125 +56 +101 +62 | × 0.6: +1 587 instead of +2 217, but 2.50 against 1.13 per 1 000 $ | keep |  |
| A5 | share gate: 20 s / 120 s ≥ 0.275 | A | his, our number: «резкого долёта» | 3 | masks 28 of 1 637 blows, 8 trades, +26 | 0.25 … 0.33: 4 458 … 4 325, no order | round to 0.3; check on his episodes | **S** |
| A6 | range gate 1.75 σ of the last second (`rg`) | A | ours | 1 | ladder out at 1 187 of 1 637 blows; 258 blow trades, +614 (L +241 S +373), 5 % stop | never run; 1.5 → 2.5: 4 935 → 3 917 | **test without** | **S** |
| A7 | re-entry only on a new impulse (`rn=1`) | A 4030 | his: «да если был новый импульс мы пока такое рассматриваем» | 0 | 937 lots, +29 [−958..827], L +263 S −234 | 4034: +2 278 | keep |  |
| A8 | «new» = the price came back to the 229-s centre (`taux`) | A 4030 | ours | 1 | in the row above | not counted | keep, show him |  |
| A9 | stop 0.1 % (`ihs`) | A | his, our anchor: «за импульсный хай от которого лимитки»; ours is the worst price while it slept | 1 | closes 7 of 3 976 lots, −166 | −23 [−85..14], L −30 S +7 | **test awake, 1 %** | **S** |
| A10 | the stop sleeps 10 s, again at each fill (`sg`, `sp`) | A | his, our number: «очень короткий, без стопа, чтобы дышал импульс» | 1 | hides 145.5 lots of −3 % and worse, −4 013 | 5 % awake: −287 [−1 054..519], L −470 S +183 | **make it his**: question 1 | **S** |
| B1 | blow ≥ 4 % | B C | ours | 1 | 366 trades a grid | 3 %: −186; 5 %: +130; 4 %: +181 (6/52/21) | keep (measured) |  |
| B2 | in 1 s | B C | ours | 1 | – | 4 % in 10 s: 422 trades, −140 | keep (measured) |  |
| B3 | one blow a minute (`bq`) | B C | ours | 1 | 795 bursts (529 / 110 / 156) | $ not counted | **test 15 s** | **S** |
| B4 | a bounce first | B | his: «можно на этой заходить когда откат пошел» | 0 | 231 of 1 634 blows never bounced | not counted | keep |  |
| B5 | the bounce is 2 % (`bb`) | B | ours | 1 | half of the bounces come within 15 ms | 1 %: 580 trades +136; 3 %: 208 trades +229; not told apart | keep, test 1 |  |
| B6 | limit exactly at the extreme (`bo` 0) | B | ours | 0 | 1 268 of 1 634 orders unfilled | not counted | keep |  |
| B7 | order in the book 50 ms after the decision | B | ours | 1 | – | 100 ms +168, 200 ms +94, 50 ms +181 | keep |  |
| B8 | the order lives while a second MACD 6/52/21 holds (`bl=w`) | B C | ours | 3 | takes away 1 044 of 1 637 | clock 5.3 s: +201 against +181 | **use the exit's MACD** | **S** |
| B9 | stop 1 % (`ihs=1`) | B C | his list: «0.1 - 0.3 - 0.5 - 0.7 - 1%» | 0 | 62 % of trades touch it | 0.7 %: +88; 0.5: −68; 0.3: −116; 0.1: −344; none, 500 $: +1 339 | keep |  |
| B10 | stops 1.5 and 2 % | B map | ours, above his list | 2 | +319 [63..598], ratio 1.67; +267 [61..496], ratio 1.31 | – | map only, say «not his list» |  |
| B11 | stop awake at once, from the average (`sg=0;sr=a`) | B C | ours; he asked for a pause | 0 | one fill a position: average = entry = extreme, 397 of 397 | with a pause: not counted | question 1 |  |
| B12 | led stop, 4 steps (`rw` w0, w2) | B main, map | his, our number: «ведя позициюю таким образом чтобыы в ЛЮБОМ случае ослабить убыток» | 16 | can act on 338 of 366 trades | visible only from 366 – 504 | **drop**, keep `1:0` | **S** |
| B13 | led stop, one step `1:0` | B map | his notion, our number | 2 | can act on 301 trades, 169 of them full stops | not counted | keep |  |
| B14 | a break in plus below +1 R is held (inside `rx=s`) | B main | ours, against his rule P | 1 | 20 trades, +53 | −53 | **drop** | **S** |
| B15 | leave after 3 weaker bars in minus (`rn3`) | B map | ours | 1 | +138 [40..251] on 6/52/21 | 12/104/42 alone: +110 [−5..238] more | keep in the map, not in the spec |  |
| B16 | half out at +1 R (`rp`) | B map | ours | 1 | not counted | not counted | **drop** | **S** |
| B17 | target 1 / 1.5 / 2 / 3 risks (`rt`) | B map, main 3 | his: «желатеьно соотношение 1к1.5 или 1к2 или даже 1к3» | 0 | best move ≥ 2 R: 234 trades, 122 of them full stops | the run counts it | keep |  |
| B18 | targets ≤ 4 % (blow), ≤ 2 % (site) | B map | ours, from «но таких сделок не бывает» | 2 | cells, no trades | – | label |  |
| B19 | stop as a share of the blow 0.15 / 0.25, within 0.3 – 5 % | B map | ours | 3 | 0.25: +480 [163..845], ratio 1.63 | against 1 %: +51, not told apart | **test** with 12/104/42 |  |
| B20 | size: 1 % of 500 $ at the stop | B C | his: «чтобы например мы тратили при этом стопе 1 или 2% а зарабатывали в два раза больше» | 0 | – | – | keep |  |
| B21 | one deposit, first come first served | B C | his 500 $; the order ours | 0 | the run counts it | not counted | keep |  |
| B22 | a moved stop or target is live after 50 ms | B | ours, a cost | 1 | not counted | not counted | keep |  |
| C1 | market order with the blow, against a 1 % stop (`bs=f`) | C | ours, after his «искать взлом рынка в другом месте» | 0 | no $ exist | – | as registered |  |
| C2 | no trade if the wave died before the break | C | ours | 0 | 438 of 1 819 | not counted | label |  |
| C3 | the break ≤ 250 ms after the extreme (`bk`) | C | ours | 1 | 1 058 of 1 265; 84 % of `x1` breaks pass it | cells `x` run without it | as registered, unproven |  |
| C4 | the break is 1 % beyond the extreme (`bo=1`) | C map | ours | 1 | no $ exist | – | as registered |  |
| C5 | the order dies after 1 s (`bt`) | C | ours | 1 | 28 of 1 635 | not counted | **drop** | **S** |
| C6 | exit parts and size after the run (`pa=1`) | C | ours, bookkeeping | 0 | 0 | 0 | keep, not a rule |  |
| R1 | band widened over all cells and both sides | B C | ours | 0 | asks ≈ +390 $ of one side | plain band: B shorts [72..575] stand above 0 | keep; fewer cells |  |
| R2 | above 0 without its best 3 coins | B | ours | 1 | cells | not counted | **drop** in the next protocol | **S** |
| R3 | mean win / mean loss ≥ 1.5 for a candidate; < 1 not offered | B C | his: «тогда должна быть минимум 5 прибыль, а желатеьно соотношение 1к1.5» | 0 | A 0.81; B 2.40 | – | keep |  |
| R4 | neighbours in stop have the same sign | B | ours | 0 | 1 %: 0.7 and 1.5 % both plus | – | keep |  |
| R5 | upper end below +0.2 R refutes a cell | C | ours | 1 | cells | – | keep as registered; it is a cost line, not a law |  |
| R6 | run gates 97 % / 12 % / 3 points / 5 % | B C | ours | 4 | the run, not trades | – | keep |  |

**Dead in B and C, though written in every key string** (`ba=1` skips the ladder: `retune/driver.rs:740-742, 776, 894`): burst window 120, floor 2.5, share gate 0.275 @ 20/120, range gate `rg`, `dmax`, `kg cl nw sf taux`, `ls lk ln`, `rn`, arm `2880:0`. `np` is ignored wherever `rx` stands (B), live in C. The cap 10 and one-price rules look at the blow's own orders and never bind. Dead in A too: `dmax=0`, the `k = 0` of the arm. `taux` in A is alive only through `rn=1` (`engine.rs:702-713`); in 4034 it does nothing, the MACD replaces the take.

**Direct answers.**
- **Is the 1 % stop of B the one he named?** The anchor yes: the order stands at the extreme and filled there on 397 of 397, so 1 % from the entry = 1 % beyond the impulse extreme. The timing no: B's stop is awake at once, he asked for «очень короткий, без стопа, чтобы дышал импульс». 1 % is the last level of his list; 1.5 and 2 % are ours, above it. 0.1 % was left out: it is touched by 96 % of trades, −344 $ [−534..−156], L −131 S −213.
- **6/52/21** is a corner of our 324-cell lattice, chosen under rule T, which he rejected. **12/104/42** is that corner doubled. His **2/39/15** on a 0.1-s bar makes +462 [−983..1 813] on the same first lots of A.
- **The 0.25-s bar is his**: «давай внедрять выход по макди с периодом макди 0.25».
- **«250 ms from the extreme»** (C) has a reason in words (a fresh break is fed by forced orders), but the number is ours and it removes 1 058 of 1 265 breaks before any $ is known.

## 2. Synthetic for its own sake, worst first

1. **The sleeping stop of A (`ihs=0.1;sg=10`).** The level is his, the 10 s and the anchor «worst price reached while it slept» are ours. Against no stop: −23 $ [−85..14] (4030), +0 [−83..80] (4034), L −30 S +7. It closes 7 of 3 976 lots, because a lot lives 5.3 s (median) and 95 % are gone by 8.6 s. **What it hides:** 145.5 lots lost 3 % or more, −4 013 $; the stop closed 4.5 of them. 12.2 lots lost 10 % or more, −758 $; the stop closed none. The table says «stop 0.1 %», the book has no stop.
2. **The range gate 1.75 σ of A (`rg`).** «The ladder stands only after a second whose range was 1.75 of the filter's σ»: no reason in his words or ours. It keeps the ladder out at 1 187 of 1 637 blows. The blow entry took 258 trades there, +614 of its +985 $ (5 % stop, 500 $, grid 500; L +241, S +373). In every old one-key grid the loosest value was best: 1.5 → 2.5 gives 4 935 → 3 917 $; 1.0 → 1.5 gives 2 856 → 1 830. The teardown (R8) called it interior: it is not. Off (`rg=0`) was never run.
3. **The step table of the led stop (`rw`, sets w0 and w2; B).** The idea is his («ведя позициюю таким образом чтобыы в ЛЮБОМ случае ослабить убыток»), the 16 numbers are ours. The difference to the bare stop is visible only from 366 – 504 $, and the whole base makes +429. A hidden rule sits inside: a MACD break in plus below +1 R is **not** obeyed (20 trades, +53 $), against his «выход должжен был быть как только тренд зеленых прервется». `1:0` (stop to zero after +1 R) says the same in 2 numbers.
4. **`rp`** (half out at +1 R): one more number on the same 366 trades, cuts the large wins the short stop lives on. $ not counted.
5. **A second MACD for the life of the order (6/52/21 beside the exit's set, B and C).** Three numbers; +181 $ against +201 for a plain 5.3-s clock (1 % stop, exit 6/52/21): not told apart. It takes away 1 044 of 1 637 orders. One MACD should do both.
6. **One blow a minute (`bq`, B and C).** A clock, no reason written. 795 further bursts (529 / 110 / 156) after 359 blows, 318 of them after our trade had left. $ not counted: the stored replay does not hold them.
7. **The third digit of the share gate (0.275, A).** 0.25 / 0.275 / 0.3 / 0.315 / 0.33 → 4 458 / 4 351 / 4 426 / 4 418 / 4 325 $ in the old books. The notion is his («резкого долёта»), the digit is noise.
8. **The order of C dies after 1 s (`bt`).** A clock that removes 28 of 1 635 orders.
9. **Same-side cap 10 (`cap`).** 0 lots differ with it and without it (4300 = 4301).
10. **Netting (`np`) as a rule of the strategy.** 3 lots, +65 $; ignored in B.
11. **«Without its best 3 coins above 0» as a bar for a candidate.** Ours, no reason for 3; a strategy that picks coins is refused for having picked them. It rejects cells, so it can bend a decision. The protocol is running: not changed, only named here.

Reading rules that bend without being synthetic: the band widened over all ~300 cells asks about +390 $ of **one side**, the look has +302 (S) and +126 (L). So the main cells are likely refused by the size of the map around them. Fewer cells, not a softer band.

## 3. Self-sabotage the other way

| what | trades | $ | read |
|---|---|---|---|
| A leaves by 6/52/21, not 12/104/42 (4350 − 4301) | same ladder, 3 953 against 3 976 lots | **+2 865 [1 517..4 337]**, visible from 2 004; +1 828 +887 +149; L +1 016 S +1 849 | the largest sum left aside; known, not yet in 4030 / 4034 |
| range gate keeps the ladder off the blows | 258 | up to +614 (5 % stop) | upper bound: it is the blow entry's money, not the ladder's |
| one blow a minute | 795 bursts | not counted | needs a run (cell 5) |
| blows outside the armed list, no stop, 500 $ | 1 719 | +823 [−982..2 646], +1 062 +173 −412, L +1 189 S −366 | the scan's «+898» |
| the same with the 1 % stop | 1 719 | **+24 [−732..890]** | nothing thrown away under his short stop |
| – of them rank 1 – 25, not armed | 687 | −207 [−533..145] | arming by a known wick does real work |
| – of them coins never armed | 609 | +224 [−202..699], L +228 | the only part worth a look |
| orders the wave took away or never sent | 1 268 of 1 634 | clock instead of wave: +20 | nothing visible |

So **money thrown away without his word: +2 865 $ (measured, model price) by the periods of A, up to +614 $ by the range gate; the armed list throws away nothing with a 1 % stop.** The two sums do not add: other stops, other entries.

## 4. Attack on this list

- **12/104/42 may be only «hold longer».** On the same 3 493 first lots of A a plain 14-s hold makes +4 571, the MACD +4 088: −483 [−1 340..362]. Its lead over 6/52/21 is +149 $ in December against +1 828 in October. What holds: the sign, in all months and both sides, on A and on B (+248 [89..425]; +138 +32 +77; L +139 S +109).
- **The range gate may protect the ladder**: per fill the looser gate earns a little less (4 935 $ on 1 137 fills against 4 310 on 818), and all those grids were counted with the centre exit, no stop and no slip. So «test off», not «drop».
- **Hold when read by month and side, though ours:** the armed list (2.19 $ a trade inside, 0.48 outside), blow 4 % (3 % gives −186 at the same stop), the new-impulse definition (937 lots removed, +29 [−958..827]: harmless, not proven).
- **The steps may still pay in a way the sum cannot show**: 200 of 338 trades that saw +0.5 R ended as full stops. That is an argument for `1:0`-type protection, not for 8 numbers.
- **His words against the measurement:** 2/39/15 (above) · stops 0.1 – 0.5 % beyond the extreme lose in B (−344 / −116 / −68 $) · top 20 instead of 25 costs A 159 $ [25..318] on 92 lots, B 1 trade.
- **An earlier reading of ours falls too** («B earns on blows of 5 % and more»): that came from the 5 % stop. With 1 % the money is in blows of 4 – 6 % (+447 of +429), above 6 % it is −18. A fixed short stop suits small blows; that is the reason to try a stop scaled to the blow.
- **A does not meet his own bar 1 to 1** (`В-368`): mean win / mean loss 0.81 (4030), 0.88 with 12/104/42; it lives on 60 – 63 % wins. No filter of § 1 changes that; a real stop might. An awake 5 % stop from the average cost −287 [−1 054..519] on 6/52/21; 1 % was never run on the full ladder.
- **Not checked:** his episodes of «резкого долёта» and of a new impulse; the rank measure; the wick definition; anything outside these three months; real book for § 3.

## Development

1. **One MACD everywhere** (exit and order life), one stop awake from the first moment, no `rg`: ten rules, `spec-v6-draft.md`. Twelve one-change cells there show what each removed rule was worth.
2. **The stop as a share of the blow** (0.25 – 0.35 of the move): +480 $ [163..845], +260 +120 +99, L +195 S +285, 48 % wins, ratio 1.63. One number instead of a level, and the losses scale with the impulse, as his «сообщающиеся сосуды» ask.
3. **A real risk for the ladder**: the 145 lots that lose 3 % and more are −4 013 $, more than the whole +2 245 of the book. The next question of A is what those lots look like before they lose, not another gate.
4. **Coins that never had a wick** (609 blows, longs +228 at 1 %): a separate small look, since the armed list rests on past wicks.
5. **Fewer cells in the next map**: each cell of ours widens the band his two main sides must clear.

## Protocol spec-v6

Object: `spec-v6-prereg.md` @ e3e6d4bdd, cells `/data/tk1125/spec6/cells-p*.tsv`. **PASS with edits 1 – 5, to be put in before registration.** Without edit 1 MAIN 2 answers nothing.

- **Strings: all 16 do what § 2 says** (parser and engine read; the grids differ in `mo` only). X9: `rg=0` is off, a second without prints has range 0 and passes (`grid.rs:187, 338`). X10: awake from the first fill, 1 % from the size-weighted average of the open lots, moved for all of them at each new fill (`engine.rs:215, 2094`). X7 / X13: the wave takes its own periods on the exit's bars (`engine.rs:456`). X5: 15 s counted from the last **counted** blow, not from the last burst (`blow.rs:231`).
- **Edit 1, MAIN 2 is decided by the stop before it runs.** My X12 was a mistake: it mixes two removed rules with a new stop. On the stored fills of 4350 a 1 % stop from each lot's own fill turns +5 110 into −703 $ [−1 553..112] (L +338 S −1 042), difference −5 813 [−7 880..−3 834]: 46 % of the lots touch −1 %. 2 % gives +772, 3 % +2 338 [836..3 905], 5 % +3 534 (rough: own fill, not the average; model price). So: X12 = `4350` with `topn=20` and `rg=0` and **its own stop kept**; X10 stays alone against A; add one row X15 = X10 with `ihs=3`.
- **Edit 2, the sentence «лестница живёт только без стопа» goes.** One level cannot say it. Write «со стопом 1 % (3 %) от средней лестница даёт N $», with the ratio. And a rung whose lot was stopped stays out to the end of its window piece, up to 2 h (`engine.rs:2346`), though he allows a new impulse; no key changes that. In A 244 such later fills made +708 $ (L +380 S +327): X10 is a lower bound, print the lost fills beside it.
- **Edit 3, «across 0 leaves it out» is fair for our filters only** (X5, X7, X9). It is not for his own number: ranks 21 – 25 already show +159 $ [25..318] in A, so § 4 could bring 25 back over his «топ 20»; X1 / X11 report a price, his 20 stands. It is not for a new stop either (X10, X15): their line is $ against the lots of −3 % and worse. And 2.8 SE of each MAIN is printed first; above half of the base's $, say «эти дни не могут ответить».
- **Edit 4, § 5:** «X3 / X4 / X14 above B» needs a band above 0 on both sides, and X14 is read against X13, not B (stored: +51 $, not told apart).
- **Edit 5, gates.** X10 / X12 / X15: `one500` is not read where the stop is awake, the first lot's stop moves with rungs that account does not hold. X5 / X13 / X14: count positions with two lots (each is sized at 1 %, together 2 %). X9 / X12: message peaks and margin beside the $, the one job the range gate may really do. The «only ranks 21 – 25 differ» check is counted, not a stop: a dropped lot also moves later fills of its rung.
- **Synthetic inside the protocol:** 15 s is still a clock with our number, so say «a shorter clock», not «no clock»; «two of three months» and «−3 %» are ours, labels only.

Scripts and outputs: srv `/data/tk1125/critic-spec6/`.
