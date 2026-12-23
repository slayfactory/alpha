# TK-1125 critic: protocol «one limit after a blow and a bounce» + the state exit with the stop awake — PART 1 FIX, PART 2 PASS / PASS / FIX

Date 22.12.2026. Object: `t3/tk1125-two-set-run` at e0e09f821, `kb/task/TK-1125/macd-exit/blow-entry-prereg.md` (called `pre` below). Own scripts and prints: srv `/data/tk1125/critic-blow/` (`ext.py` events and windows, `rp.py` replay of every E cell on four grids, `rd*.out`, `q.py`, `lad.py`, `s21*.py`, `rchk.py`, `real1.py`). Seen days 1 Oct – 18 Dec 2026, LYN out, one 500 $ order, model prices unless «real» is said. Bands 95 %, 3-day blocks, 27 blocks. No engine run, no other month opened. Everything here was counted before the run on the days the run will read: the run cannot add evidence, only check the engine.

## PART 1. The protocol before the run — FIX, 12 items

My replay = `react9ra.pkl` on all 364 trades of its cell (largest difference 0.0 $); 4 more trades come from the F ms after the close, as `pre:19` wants.

### What the run will most likely print (model, average of four grids)

| cell | trades | $ a phase | 2.8 SE | L / S |
|---|---|---|---|---|
| **E1** | 366 | **+716 [304..1 192]**, +272 +269 +175 | 647 | +320 [−2..701] / +396 [103..710] |
| **E2 − E1** | same | **+125 [−1..269]** | 192 | |
| E2z − E1 · E2 − E2z | | +87 [−32..211] · +37 [−4..102] | 172 · 78 | |
| E2a − E1 · E2b − E1 | | +76 [−38..203] · +186 [5..390] | 170 · 274 | |
| E3 − E1 | | +363 [57..698] | 462 | |
| E4 bounce 1 % · E5 3 % | 580 · 208 | +946 [272..1 747] · +605 [279..970] | 1 073 · 495 | +868 / +78 · +304 / +301 |
| E6 blow 3 % · E7 5 % | 478 · 264 | +472 [−59..1 031] · +706 [292..1 139] | 781 · 605 | |
| E8 100 ms · E9 200 ms | 362 · 344 | +762 · +650 [202..1 159] | 654 · 692 | |
| E10 − E1, the clock | | −18 [−285..290] | 410 | |
| **S2 − S1**, 4030, stored lots | 1 721 | **+702 [323..1 103]**, three months of three | 556 | +475 / +227 |

**The main number, counted before the run** (215 coin-hours of the vendor's book fetched for this, 372 s; 98.0 % of the exits known):

| real book | $ a phase | Oct / Nov / Dec | L / S |
|---|---|---|---|
| **E1** | **+531 [141..962]**, 2.8 SE 600, widened **[−135..+1 197]** | +168 +240 +124 | +231 [−60..561] / +300 [4..614] |
| E2 · E2 − E1 | +661 [288..1 083], widened [+20..+1 303] · **+130 [2..280]**, 2.8 SE 200 | +238 +246 +177 | +239 / +422 |
| E2z · E2b | +618 [254..1 034] · +729 [349..1 146] | | +245 / +373 · +260 / +469 |
| E3 | +904 [502..1 335] | +414 +218 +272 | +366 / +538 |
| E8 100 ms · E9 200 ms | +585 [198..1 009] · +481 [60..938] | | +245 / +339 · +197 / +284 |
| **stop 2 % · 3 %** | +121 [−352..555] · **+236 [−166..650]** | −73 +120 +74 · −38 +186 +88 | −132 / +253 · **+7** / +229 |
| stop 8 % · none | +603 [146..1 084] · +700 [247..1 174] | | +214 / +389 · +242 / +459 |

So by the letter of the draft E1 will read «repeats on seen days» and E2 − E1 sits on the edge of 0. Both labels are known today; the run tells only whether the engine does the same.

### The attacks

**1. E1 is not the ladder done better: it is other trades.** The site ladder 4034 traded only 74 of E1's 366 blows (20 %; 4030: 60, 16 %; a lot of the same coin and side between 2 s before the blow and 2 s after our fill). On those 74 the ladder loses −2 113 $ on 257 lots and E1 makes −4 $. **All of E1's money, +720 $, is on 292 blows the ladder did not trade.** So the thesis «a ladder is filled within 5–50 ms and cannot be taken away; one limit after the turn» explains why a loss is avoided on 74 blows, not where the money comes from. Why the ladder has no fill on the other 292 (range gate, share gate, rungs too far) is not counted, and it is the first thing the run should print.

**2. The comparison he asked for is missing.** «500 одна лимитка» and «почему депозит 8000 если депозит 500?» ask what one 500 $ order earns, on his ladder and here. From the stored fills, one order at a time, first come first served, no run needed:

| one 500 $ order at a time | trades | model | real book |
|---|---|---|---|
| site ladder 4034, stored exits, any lot | 2 049 | +450 [−79..978] | **+301 [−229..828]**, L +527 S −226 |
| 4030, the same | 1 706 | +408 [−204..979] | +299 [−317..868] |
| 4034, only the first limit of a position, stop 5 % awake | 2 055 | +362 [−48..792] | −88 [−507..341] |
| **E1** | 363 | +741 | **+557 [159..1 000]** |
| E1 minus 4034 | | | +258 [−403..923], 2.8 SE 960: **not told apart** |
| E1 and 4034 on one deposit | 2 338 | | +588 [−109..1 269], of it E1 +424 |

So on 500 $ E1 makes the same or more with a sixth of the trades and three months in plus, but «better than the ladder» is not visible, and putting both on one deposit adds +31 $ [−498..556] to E1 alone. Kind to the ladder: its limits on all coins stand without holding the deposit, and its stop sleeps.

**3. Power.** SE 221 is right for one grid. Four grids: SE 231 – the average is no narrower than one grid (235–257). MAIN 1: 2.8 SE = 647 against +716 in the model, and **600 against +531 through the real book: the effect is smaller than the smallest one these days show reliably.** MAIN 2: the +169 is of the 624 clocked trades; on E1's own trades the point is **+125** (real +130) against 192 – 200. MAIN 3 has no figure in the text: 556 in the model (522 from the stored real-book band of B3 − B1) against +702: the only one of the three the days can see. By side E1 needs 494 (L) and 439 (S) and has 320 and 396: **neither side can be seen alone**, and he wants two strategies.

**4. The four grids are the same blows.** Yes: 349 of 385 blows are filled on all four, fill time and price are equal on every grid in 100 % of them, the dollars correlate 0.96. `pre:41` says it correctly. Four reinvested lines (`pre:53`) are one sample shown four times.

**5. The stop reading cannot catch a result that rests on the stop.** Dollars rise with every step of room: 2 % +298 · 3 % **+419 [7..852]** · 5 % +716 · 8 % +778 · none **+871 [383..1 423]**. A stop of 3 % takes −297 [−526..−114]. `pre:50` asks whether E11 *and* E12 are not above 0; with a wider stop always earning more, E12 is above 0 whenever E1 is, so the alarm never rings. **Through the real book it should have rung already: +236 [−166..650] at 3 %, +531 [141..962] at 5 %, +603 [146..1 084] at 8 %.** By side it matters most: longs **+95 [−150..347]** at 3 % against +320 at 5 % (−52 at 2 %; real: +7 against +231), shorts +324 against +396 (real +229 against +300). The longs of this entry live on the room of 3–5 %. His «попытка хакнуть систему через очко» is about exactly this number, and the row without any stop is not in the table.
What is not so: the room is not paid by holding losers to a return. 63 trades a phase stood 3–5 % against us and were not stopped; together they make −202 $. The 3 % stop is worse because it sells at a lower price than the MACD does a few seconds later (the 102 trades that touch −3 %: −1 458 $ with the stop, −1 161 with 5 %, −1 005 with none).

**6. The thesis' control tests the size, not the blow.** Size passes: trades of E6 below 4 % make −1.35 $ each (156 trades, −210 [−453..−4]), E1 minus them +3.30 $ [1.96..5.25]. Two things it does not show. (a) The money starts at 5 %, not at 4: E1's 120 trades with a move of 4–5 % make +0.32 $ each, the 246 larger ones +2.75. (b) **Speed.** The same order after 4 % within ten seconds that was never 4 % within one: 304 trades, +0.99 $ each, +300 [−142..754]; E1 minus it +0.97 $ [−0.43..2.33]. Shorts need the blow (slow −17 $), longs do not (slow +317). «After a blow» is untested without this cell; the key `bw` exists.

**7. Gate (a) fails by construction.** The scan has no volume cap; `pre:19` puts the ladder's cap on. My cap test of round 3 took 8 % of the dollars (+1 110 → +1 019), the gate allows 2 %.

**8. The deposit reading is not computable.** `blow.rs` returns filled orders only (`blow_fills`: `if let Some(f) = hit`). 1 039 of 1 407 orders sent are never filled and stand 5.1 s (median, at most 19 s). `pre:60-63` asks for no such output. In my replay it costs 11 trades of 365 and −66 … +28 $: small, but it must be counted, not said.

**9. Cost.** «Hours of the already fetched coin-hours are reused» is wrong: `obq.py` deletes every hour file after the queries, only the answers at the old moments are stored. For the E cells with bounce 2 % and blow 4 % alone 4 278 of 5 517 exit moments are new, 215 coin-hours; the last fetch did 1 636 coin-hours in 28 min. S1 … S3 need theirs too. The run is 3.5 min, the main number is not.

**10. The run is not ready.** The gate cells of the new keys are refused by the binary («has no np=1», `/data/tk1125/blow-entry/out-gate/stderr.log`), so no blow cell has come out of the engine yet.

### FIX list with replacement text

1. `pre:8` thesis → «Money sits in the return after a fast move of 5 % and more. One limit goes to the extreme only after the price has turned by 2 %; it is filled by the second prick. This is a book of its own, not the ladder repaired: in the scan the site ladder traded 20 % of these blows (E1 −4 $, the ladder −2 113 $ there); the +720 $ are on blows it did not trade. The run prints, for every E1 trade, whether 4034 and 4030 had a lot within 2 s of it, and if not, which rule kept the ladder out.»
2. `pre:9` → «Against: the real-book band of E1 is below 0; or E1 earns no more a trade than E6 below 4 % (size); or no more than E13, 4 % within 10 s that was never 4 % within 1 s (speed). A band across 0 is «not visible».» And `pre:29-32` + rows: «**E13** | `be=4;bw=10000`, trades never 4 % within 1 s | wave | 6/52/21 | control of the speed» · «**E14** | E1 without a stop | wave | 6/52/21 | the owner's objection to a % stop» · «**E15** | E1 with `bq=15000` | wave | 6/52/21 | the minute».
3. `pre:19` → after «the ladder's cap by traded volume» add «(E1c = E1 without the cap, for gate (a))».
4. `pre:38` gate (a) → «E3 at grid 500 **without the volume cap** against `react9ra.pkl` (12/104/42, life e6, bounce 2 %, one lot): ≥ 97 % of both lists paired, dollars within 2 %. Known in advance: about 4 more trades from the F ms after the close. Then the cap is switched on and its price is printed (scan: −8 %). Before it the 12 gate cells of `blow-entry-keys.md` have passed.»
5. `pre:43` → «2.8 SE = 600 $ through the real book (the four grids are one sample); the critic's replay has +531 [141..962] there, +716 in the model. By side 494 / 439 against +320 / +396: a single side is «not visible» in advance.» Labels: «above 0 → **«the engine repeats the scan»**; the word «earns» is not used, the days are the ones the cell was chosen on. The widened band (sup-t over the 160 scan cells, the 57 cells of the critic's replay and this run) stands in the same line and decides whether the owner hears «above 0» or «above 0 only as a chosen cell»; in the replay it is [−135..+1 197] real, [−4..+1 435] in the model.»
6. `pre:45` → «2.8 SE = 192 $, the scan's point on E1's own trades +125 [−1..269] (real +130 [2..280]; the +169 is of the 624 clocked trades).»
7. `pre:46` → add «2.8 SE = 520–560 $, the stored lots of 4030 with this stop +702 [323..1 103] in the model, L +475 S +227. The level of S1 through the real book is printed first; 4034 with this stop was −190 [−2 484..1 980].»
8. `pre:48` → «Longs and shorts are two strategies: labels are given to each side; the sum is a reference line.»
9. `pre:50` → «**The stop.** E1 at 3 / 5 / 8 % and without one, by side, in one line. If a side is not above 0 at 3 %, the first sentence about this side says «lives on the room of 3–5 %» (replay, real book: longs +7 at 3 %, +231 at 5 %; both sides +236 [−166..650] at 3 %). Beside it: trades that stood 3–5 % against us and were not stopped, count and dollars; the worst trade against the stop's nominal 25 $ (scan: −107).» Before the run the table of the worst and the best move goes in (В-293): no stop, worst move 1 / 5 / 10 / 25 / 50 % of trades = −13.1 / −7.2 / −5.3 / −3.1 / −1.5 %; best move 50 / 75 / 90 / 95 % = 2.1 / 3.4 / 4.9 / 6.1 %; reached −3 %: 102 trades, 26 % end in plus.
10. `pre:53` → «The engine writes every order sent (coin, side, sent, gone, filled or not); without that file the reading is «a fill holds the deposit» and says so.» + in `pre:60-63` item 5: «the list of orders sent.» + «Beside it, on the same rule and through the real book: the site ladder 4034 and 4030 on one 500 $ order (+301 [−229..828] and +299 from the stored fills, E1 minus it +258 [−403..923]). The four reinvested lines are one sample.»
11. `pre:57` → «Whatever the label, the trades are shown to the owner only if he asks for the book on the site. E2 or E1: MAIN 2 is blind here, so the choice is not made by its band; both stay, E2 with the waiting money printed (scan +37 of +125). S2 above 0 → «the gain does not need the sleeping stop», nothing about the MACD as such.»
12. `pre:66` and `pre:68-77` → cost: «run 3.5 min; the vendor's book again for every new moment, 215 coin-hours for blow 4 % and bounce 2 %, about 1 s each at 7 processes, more for the other cells and S1 – S3». The walk is Python (`obq.py`, `bookpx.py`): said as a deviation from В-339 and ported before the number is used beyond a scan. Drop basis, rows missing: **order taken away by the wave** (ours; 1 039 of 1 407 orders) · **volume cap** (ours; shrinks, −8 %) · **netting `np=1`, one price, same-side cap** (ours; 0 in the scan, printed by the run) · **stop 5 %** (ours, he objects; 39 trades, −959 $) · the minute: **795 further bursts after 359 of 1 634 blows, 318 of them after our trade had left** – not «the run prints the count» but E15.

Useful as they are: E3, E8, E9, E11, E12, E2z, S2z, gates (b) and (c). Decide nothing and may stay only as a plateau, never as a choice: E2a, E2b, S2a, S2b (steps of 50–60 $ against 170–270 visible), E10 (−18 against 410).

### Framing: whose word

| word of the protocol | whose |
|---|---|
| entry on the way back, no ladder («когда откат пошел», «наивной сетке») | his idea, our form |
| 500 $ an order, 500 $ deposit, reinvested; longs and shorts apart; no waiting in minus; МПП / МПУ | his |
| blow 4 % in 1 s, bounce 2 %, the minute, armed list and rank | ours; 1 s and the minute are two clocks left after «таймер мне совсем не нравится» |
| **stop 5 % from the entry** | ours, against his words → E14 beside it; question to him: «Стоп 5 % — наш. Без стопа вход даёт +700 вместо +531 по реальному стакану, но 1 % сделок уходит дальше −13 %. Оставить стоп как страховку или убрать?» |

### Record lines, part 1

- Scope vs owner words: «короче покрути по всякому … можно на этой заходить когда откат пошел» is met by E1 – E10; «почему депозит 8000 если депозит 500?» is missing from the quotes and its comparison with his ladder is missing; his objection to % stops is not quoted and has no cell.
- Speed first: events and windows once (3 shards, 172 s), then the replay of all cells on four grids 28 s; the book fetch 372 s in the background; ladder tables from stored fills, seconds.
- Drop basis: 11 conditions, 0 checked as detectors, 0 only label; 11 reject or shrink (LYNUSDT his; ten ours): 6 rows in the protocol, 5 missing (item 12).
- False positive: E1: December 24 %, best month 38 %, top 10 trades 49 %, best 3 coins 52 % of the grid-0 sum; widened band across 0 already, in the model and through the real book.
- False negative: E2b, four weaker bars, +186 [5..390], three months of three, is higher than the chosen E2 and stands as a mere neighbour; E7, blow 5 %, makes the same dollars (+706) on 264 trades instead of 366, 2.68 $ each against 1.96; E5, bounce 3 %, is the evenest by side (+304 / +301) and loses 111 $ to E1.
- Cell: lead, not distinguishable from a chosen cell.

## PART 2. Three tables written after round 3

| table | verdict | the number that decides |
|---|---|---|
| § 2.5 «Exits through the vendor's real book» | **PASS**, two lines to add | own walk equal in every row: wave 2 % +918 [488..1 394], 98.1 % of the exits known |
| § 7.1 «Exits through the vendor's real book» | **PASS**, one line to add | own walk equal: 4034 static −190 [−2 525..1 902], «first by a bounce too» +896 [295..1 533] |
| § 7.2 the avalanche recognised in flight | **FIX, the reason and one cause** | a cancel with **no delay at all** at the second fill already loses −1 565 $ [−2 712..−238] over all positions |

### § 2.5 and § 7.1

- Own walk through the stored depth, written apart (`bk.py`, `rchk.py`): the same dollars, months and sides in all 13 rows I recounted. The book is not older than 43 ms in 99 % of the ladder's exits.
- Missing in § 2.5: seven of the 364 exits (−45 $ in the model) have no fresh book and keep the model's price; the stopped exits cost 18 bps against 9 for the others (54 trades, −1 267 → −1 316 $).
- Missing in § 7.1: **the first limit alone, «500 одна лимитка»: +258 in the model, −195 [−620..241] real.** The owner's own form of the ladder loses its money on exits too, not only the avalanches. And «static, at most 5» is +99 real: the whole ladder is not kept alive by its deep lots.
- «The bounce lots keep a little» is a point, not a finding: +504 [−410..1 608] and +633 [−137..1 410] cross 0. Only «the first lot by a bounce too» is clear (+896 on 439 trades), and it is one of 36 rows.

### § 7.2, the sentence «A sign made of our own fills cannot stop an avalanche»

Recounted, equal: 53 % of the later lots within 5 ms, 1 648 $ of loss after the second fill. The conclusion holds, **the reason given is the weaker one**.

| 4034, everything after the second fill is cancelled, the cancel arrives after | 0 ms | 5 ms | 50 ms |
|---|---|---|---|
| saved on 6+ lots | +1 269 | +494 | +80 |
| all positions together | **−1 565 [−2 712..−238]** | −629 [−1 272..141] | −445 [−817..−61] |

- **Speed is not what kills it.** At 5 ms a third of the money is still there to save (494 of 1 648; after the first fill 865 of 2 532). What kills it: two quick fills are also the mark of the good ladder. Even an instant cancel costs more than twice what it saves. A faster server would not help, and the owner should hear it so. On 4350 the same: −2 824 [−4 040..−1 601] at 0 ms.
- «Costs more at every delay than it saves» is right as points; in dollars over all positions the band is clear of 0 at 0 and 50 ms, not at 5.

**The other way round: a sign on the tape before the first fill.** All marks of § 9 stop one second before the first fill, the ones of § 6 – § 7 start after it. The last second was never read. One count, from the stored windows: the move toward our limit over the last second, read 10 ms before the first fill (a cancel still arrives).

| 4034 | 1–2 lots | 3–5 lots | 6+ lots |
|---|---|---|---|
| move in that second, median | 0.57 % | 0.51 % | **0.39 %** |
| way left to the limit then, median | 0.58 % | 0.62 % | 0.62 % |

| cancel all when it moved at least | positions | $ avoided, all | on 6+ | on 1–5 |
|---|---|---|---|---|
| 1 % | 552 | −985 [−2 285..484] | +997 on 13 of 70 | −1 981 |
| 2 % | 185 | −577 [−1 503..452] | +394 on 3 | −972 |
| 4 % | 26 | +260 [−271..1 167], October only | +270 on 1 | −9 |

**Avalanches come out of a quieter second than ordinary fills, not a louder one:** 21 of the 70 are in the quietest fifth, 8 in the loudest. At 50 ms and on 4350 the same picture; the $ traded on the blow's side in that second and the move of the last 100 ms do not separate either. The last 0.6 % to the limit and the rungs behind it go in one stroke. So on price and trades there is no sign before the first fill at our delay. **Not looked at: the book in that last second** (the limits in front of ours pulled away); the vendor has it, it is a new fetch and a new question.

### § 7.2, the rows with bounce lots

«It is the § 2.5 trade once more» was said without a count. Counted: right. Of +937 $ (2 rungs in 1 s, bounce 0.5 %, 200 ms) +661 sit on 214 positions with a blow of 4 % within 5 s; the other 1 169 switched positions give +276 [−368..978]. For the 50-ms row +884 of +1 008. The widened band over the 54 cells is [−461..2 335], and in 4350 the same row is +457 [−396..1 282]. Yet it is not nothing: the sides are +328 / **+609 [33..1 237]**, and it is the only rule of § 7.2 that keeps the ladder and adds.

### FIX list, part 2

13. `hypothesis-bank.md:289` title «No: the rungs are filled before a cancel arrives» → «No: the same sign marks the good ladder too, and the rungs fill within milliseconds».
14. `:308` → «**A sign made of our own fills does not pay, at any speed.** A cancel at the second fill with no delay saves 1 269 $ on avalanches and costs 2 834 on ladders of 3–5 lots, −1 565 [−2 712..−238] together; at 5 ms 30 % of the avalanche money is still there, the balance is −629 [−1 272..141].»
15. after `:308` → «**Nor does the tape before the first fill.** Over the last second, read 10 ms before it, avalanches moved 0.39 % toward us, ordinary fills 0.57 %; a cancel at 1 / 2 / 4 % gives −985 / −577 / +260 $, no band clear of 0. The book in that second was not read.»
16. `:309` «So the choice is made before the blow» → keep, «as far as price, trades and our own fills show».
17. `:310` → «of +937 / +1 008 $ about +661 / +884 are on positions with a blow of 4 % within 5 s: the § 2.5 entry beside a ladder; widened bands across 0; not through the real book.»
18. § 2.5 and § 7.1 → «not reviewed» off; add the seven exits without a book, the stop's 18 bps, and the row «first limit alone: +258 model, −195 [−620..241] real».
19. `ava3x.py`, `avspeed.py`, `obq.py` are Python passes (В-339): scan only, as in round 3.

### Record lines, part 2

- Scope vs owner words: «нет тут надо конкретно разобраться как убрать лавины» is answered: neither our fills nor the tape of the last second tell an avalanche in time; what removes it is not having the limits there. «лонги надо отделить от шортов» is missing in § 7.2 and given here for the best row.
- Speed first: stored fills and the windows of round 3 reused; each count under a minute; one new pass, no new search.
- Drop basis: 3 conditions, 0 checked as detectors, 0 only label; 3 reject: «k rungs in W ms» (ours; cancels 326 of 4 883 lots in its plain form), a book older than 2 s keeps the model's price (ours; 6 of 2 076 positions), overlapping later positions (ours; round 3).
- False positive: § 7.2, best row: October 63 %, November −10 %, December 47 % of the gain; 71 % of it on the 4 % blows. § 7.1 «first by a bounce too»: October 51 %, December 30 %.
- False negative: the switch rule on shorts (+609 [33..1 237]) is written off with the avalanche; bounce 3 % in § 2.5 (+819 [427..1 287] real on 208 trades) loses 99 $ to 2 % and earns 3.94 $ a trade against 2.52.
- Cells: § 2.5 true plus for the price of the exit, the entry a lead · § 7.1 true minus for the static ladder's level (not above 0), leads for the rest · § 7.2 true minus for the sign, with a wrong reason.

## Development

**What works and why.** One order after a fast move of 5 % and more and a turn of 2 %: it is in plus in all three months, keeps +481 [60..938] at 200 ms and +531 [141..962] at 50 ms through the real book, and stands on blows the ladder never touches. The return after the stroke is real on these days; what loses on the ladder is the size bought on the way down and the price of leaving with it.

1. **E1 beside the ladder, not in its place** (`ba=0`): 292 of its 366 trades do not meet the ladder. On one 500 $ order E1 makes +557 real, the site ladder +301, both on one deposit +588: with 500 $ E1 alone is enough, the ladder needs its own money to add anything.
2. **Where the ladder is absent:** which rule keeps it out of those 292 blows. If it is one of our gates, the same gate may be keeping good ladder lots out.
3. **The move from the reference print to the extreme as the entry's axis**, 5 % and more, known when the order is sent: 4–5 % makes 0.32 $ a trade, the rest 2.75. Found after the look: a neighbour in this run (E7 is close to it), not a filter.
4. **Four weaker bars** beside three: +186 [5..390] against +125 [−1..269]; two / three / four rise in a line, so the next step is five and «the wave crosses its zero».
5. **Longs without the % stop, shorts with a tight one:** shorts keep +324 at 3 %, longs lose two thirds. Two strategies may need two answers; ask him first (item 9 and the question above).
6. **The slow fall on longs** (4 % in 10 s, never in 1 s): +317 $; shorts −17. A second entry for the long side only.
7. The switch rule on shorts; the book of the last second before the first fill (limits pulled away) as the one unread place for an avalanche sign.
8. Outsiders that stay: bounce 3 % (best a trade, even sides), 12/104/42 on trades in plus only, «first lot by a bounce too» (+896 real).

Not checked: the queue in front of the order, our own print on a thin book, why the ladder has no fill on the 292 blows, E4 – E7, E13 and S1 – S3 through the real book, the engine's own arming, other months.
