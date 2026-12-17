# TK-1125 — turbo-critic: the N1 nonsense guards attacked, coin by coin (18.12.2026)

**Verdict: FIX.** The executor's numbers reproduce from the stored fills (697 → 432 fills, 114 → 43 class episodes, UAI 08.11 −1 569 → −108 $, AIN +980 → +381, BULLA +201 → +75, AGT +119 → −28, IRYS +45 → −372, class b 0 → 10). The reading over them does not hold in four places: (1) 30 of the 43 remaining episodes are made or altered by the stop itself, 7 deep losers and all 10 churn fills did not exist before; (2) the owner's own IRYS 23.10 23:10 trade goes −41 → −155 $ on the published layer; (3) the cost on the good coins is attributed to the stack stop, per coin it is the cap on BULLA (72 %) and AGT (54 %); (4) the same-price fills («задвоены») are the turn entry, profitable on 7 of 8 coins, and the README never answers his «почему». No stop in any price unit separates UAI from AIN; an entry gate in the coin's own unit does (model, stored fills, one event).

Owner words: «а нужно чтобы он не денег добавил а идиотизма сократил» · «это тоже какая то невменозная хуйня IRYSUSDT · 23.10 23:10» · «по факту ликвидация. че в сделке делаем? UAIUSDT · 08.11 05:20» · «почему некоторые сделки задвоены некоторые затроены?» · «причем тут 9 месяцев если я говорил вообще про один?» · «…лимитки следуют за ценой… можно приделать какую нибудь реакцию на возврат чтобы было за что зацепиться… это должно быть именно подгонкой… важно адаптироваться к ним в моменте на монете свои рисунки»

Scope vs owner words: inside. The four questions of the brief only, the month 14.10–13.11.2026 by UTC entry date, every $ figure is one coin; counts of episodes are counts, never $. No page, no layer, no run.
Speed first: n/a — nothing was run on the engine; the review reads the stored `fills.csv.gz` of the branch (59 567 rows, 10 934 in the month) with a local script, seconds.
False positive: the «best» variant h6c + all four guards improves 5 coins (UAI +1 357 $, PTB +79, ICNT +46, LIGHT +46, BLESS +5); the single episode UAI 08.11 is +1 461 $, 95 % of that gain; one month, so last quarter and best month are n/a; the episode count 114 → 43 is 38 % fewer fills first (697 → 432) 89 episodes are removed and 18 added by the stop; 35 of the 89 are class d, which is profitable on 7 of 8 coins.
False negative: the cap alone (`h6c+Ga`) is steadier on the good coins and loses 225 $ to all four on UAI (−337 against −112): IRYS +32 against −372, AIN +643 against +381, BULLA +113 against +75, AGT +17 against −28, TRUTH +16 against −57, ARIA +49 against −47, no stop-made deep loser, class b 0 against 10. Cap 1 has the fewest episodes of the whole table (17 against 43) and was not named.

Times are GMT+4 (the owner's page). «Measured» = read from the stored fills of the run at `0b3c7e48c`. «Model» = a counterfactual computed from the stored fills (their MAE and entry fields), no re-run: a refused or stopped rung is not re-armed in it.

## 0. What was read

`kb/task/TK-1125/data/wick-only/n1-nonsense/` at `t3/wick-nonsense-guards` @ `0b3c7e48c`: `README.md`, `counts-month.md`, `risk-month.csv`, `fills.csv.gz`; code `tools/p42/tk1125/wick_n1_kernel.py`, `wick_h9_kernel.py` (`next_entry_b`). Every fill was paired with its h6c twin (coin, side, rung, entry ms). Under all four guards, under the cap alone and under the stack stop alone the pairing is complete: no guarded fill without a twin, no unexplained missing fill.

Measurement checks (rigid part): the stack stop is causal in the kernel (the side goes off from the stop's exit print, positions are flushed at that print, entries are processed in time order); the cap counts positions open at the fill instant. No look-ahead found. Not checked: the fill of two 500 $ positions at one stop print against the printed size.

## 1. Question 1 — the remaining class e and class b episodes: real or made by the guards

**Class e, 29 fills (measured).** 9 are untouched h6c fills, 13 were deep losers in h6c and the stop changed them, 7 did not exist as deep losers before the stop.

| group | fills | which (coin, entry, $ under the guards; h6c $ of the same fill) |
|---|---|---|
| real, untouched (exit at the centre, held 178–532 s) | 9 | AGT 21.10 10:29 −34, −31 · AIN 26.10 20:34 −37 · AIN 06.11 08:52 −34, −30 · IRYS 23.10 19:18 −27 · IRYS 24.10 05:25 −39 · UAI 09.11 06:15 −32, −29 |
| real in h6c, the stop made it smaller | 8 | UAI 08.11 05:20 −54, −53 (h6c −168, −167) · Q 18.10 14:37 −41, −35 (−95, −90) · PTB 22.10 12:29 −38, −37 (−43, −41) · PTB 22.10 12:35 −60, −56 (−67, −62) |
| real in h6c, the stop made it deeper | 5 | IRYS 23.10 23:10 **−155 (−41)** · IRYS 23.10 19:29 −82, −76 (−31, −26) · Q 18.10 13:10 −33, −31 (−28, −26) |
| made by the stop (not a deep loser in h6c) | 7 | AIN 03.11 11:56 −49, −43 (h6c −13, −7) · Q 18.10 02:37 −43, −36 (−6, +1) · TRUTH 14.10 10:57 −31, −30 (−4, −4) · BULLA 31.10 13:46 −30 (−18) |

So 12 of the 29 are an artefact of the stop (worse than the hold), 8 are a real improvement, 9 are the strategy's own untouched loss. IRYS's new class c episode (0 → 1) is the stop on the 19:29 pair at −16 % and −15 %.

**Why the stop makes deep losers.** The stop is 2 × the entry-to-centre distance of the position (`rstop * dist`, `wick_n1_kernel.py:151`). That distance is the size of the move the rung was filled in: 34 bps on a calm BULLA rung, 1 547 bps on IRYS 23:10. The 38 stops of the guarded month lose from −77 bps to −3 100 bps. The stop is tightest in the calm and widest in the fall: any rung filled 250 bps or more from the centre has a stop that is a class e loss by construction.

**Class b, 10 fills (measured): all 10 are stop exits, none exists in h6c.** 5 are worse than the hold, 5 better.

| coin, entry | held | $ guarded | $ h6c twin | reading |
|---|---|---|---|---|
| Q 17.10 22:59:55 r0, r1 | 151 ms, 9 ms | −14.7, −12.9 | +4.2, +5.9 | stop inside the wick, the wick returned in 29 s |
| ARIA 03.11 02:39:16 r3, r4 | 886 ms | −4.6, −3.7 | +3.0, +4.0 | rung 64 bps from the centre, stop 128 bps, returned in 1 s |
| AIN 02.11 20:08:05 r1 | 12 ms | −0.8 | +1.2 | order filled while the stack's stop was already triggered |
| AIN 01.11 21:36:44 r1 | 15 ms | −0.6 | −2.1 | same race, by luck cheaper |
| Q 18.10 00:01:09 r1 | 6 ms | −0.5 | −5.3 | same race |
| BULLA 31.10 00:23:50 r5 | 84 ms | −3.8 | −7.3 | rung 34 bps from the centre, stop 68 bps |
| Q 18.10 04:27:21 r5, r6 | 557 ms | −5.9, −4.4 | −18.2, −16.7 | real saving |

4 of the 10 are positions 6–15 ms old: a resting rung order filled inside the stop's own latency and flushed at once. That is a race of the guard, not a decision of the strategy.

**The count 114 → 43, opened.** Fills fall 697 → 432 (−38 %). Removed: d 35 (see §2, profitable), a 33, e 20, c 1 (Q) = 89; the classes overlap (UAI 08.11 is a, c, e and f at once). Added by the stop: b 10, e 7, c 1 (IRYS) = 18. Stops under all four guards: 38; 24 are worse than the same fill's h6c exit; of the 29 positions flushed with a stop, 21 are worse. Per coin, stopped + flushed fills / worse than the hold: AIN 14 / 12, ARIA 18 / 15, TRUTH 4 / 4, IRYS 3 / 3, AGT 2 / 2, BULLA 2 / 1, Q 14 / 6, PTB 6 / 2, ICNT 2 / 0, UAI 2 / 0.

## 2. Question 2 — which guard hits AIN, BULLA, AGT (measured, per coin)

Each h6c fill missing under all four guards is attributed by the state at its entry: side off after a stop in the window → block; two same-side positions open → cap; an open position at the same price → one-price. A fill kept with another exit → stop (how 8) or flush (how 9).

| coin | h6c → all four, $ | cap: fills refused / their h6c $ | one price | side-off block | stop + flush: fills, guarded $ against h6c $ |
|---|---|---|---|---|---|
| AIN | +980 → +381 | 34 / +114 | 12 / +126 | 25 / +222 | 14: −158 against −23 |
| BULLA | +201 → +75 | 8 / +90 | 7 / +27 | 0 | 2: −34 against −26 |
| AGT | +119 → −28 | 17 / +80 | 0 | 5 / +17 | 2: −46 against +4 |
| ARIA | +141 → −47 | 27 / +67 | 0 | 25 / +60 | 18: −192 against −131 |
| Q | +110 → −36 | 25 / +164 | 0 | 17 / +39 | 14: −288 against −345 |
| TRUTH | +59 → −57 | 6 / +43 | 0 | 0 | 4: −88 against −14 |
| IRYS | +45 → −372 | 5 / +13 | 0 | 4 / +190 | 3: −312 against −98 |
| EPIC | +68 → +47 | 0 | 12 / +21 | 0 | 0 |
| PTB | −265 → −186 | 2 / −85 | 3 / +11 | 1 / +11 | 6: −215 against −231 |
| ICNT | −35 → +11 | 2 / −39 | 1 / +8 | 0 | 2: −38 against −54 |
| LIGHT | −61 → −15 | 0 | 3 / −46 | 0 | 0 |
| UAI | −1 469 → −112 | 15 / −1 027 | 3 / +6 | 1 / −110 | 2: −108 against −335 |

- **AIN, −599 $:** the stop family is 60 % (block 222 + stop and flush 135), one-price 21 % (126), cap 19 % (114). Half of it is one day, 31.10: one-price 6 fills −113, block 10 fills −109, cap 2 fills −38, stop + flush −40. The refused fills are AIN's profitable fills: the 12 same-price fills earn +10.5 $ each.
- **BULLA, −126 $:** the cap is 72 % (8 fills, +90; 6 of them on 22.10, +84), one-price 22 % (7 fills, +27), the stop 6 % (8 $). The stack stop alone leaves BULLA at +193.
- **AGT, −147 $:** the cap is 54 % (17 fills, +80: 23.10 seven fills +52, 29.10 three fills +45; on 21.10 it saved 17 $), the stop family 46 % (one stop and one flush −46 against +4, block 5 fills +17).
- **The cap refuses the better-priced rungs.** It counts in rung order, so in a sweep it keeps the two rungs nearest the centre and refuses the deeper ones. Fills entered with two or more same-side positions already open are profitable on 8 coins in h6c (AIN 54 fills +339, Q 37 +167, AGT 18 +102, ARIA 32 +92, BULLA 10 +88, TRUTH 6 +43, IRYS 5 +13, EPIC +7) and lose on 3 (UAI 18 fills −1 132, PTB 3 −74, ICNT 4 −51). The cap is a premium paid by 8 coins for one event on one coin.
- **Single guards (the executor's own `risk-month.csv`):** AIN stop-only +735, cap +643, stack stop +401, one-price +822; BULLA cap +113, stack stop +193, one-price +173; AGT cap +17, stack stop +2, one-price +119.

**«Задвоены, затроены» — the mechanism the README does not give.** h6c is a per-coin mix of two entry kinds: a maker limit at the rung's level, and touch-then-turn (the rung is touched, the entry is a taker order at the first print after the price turns back; `next_entry_b`, `wick_h9_kernel.py:101–123`). Every rung the wick touched enters on the same turn print, at one price: AIN 31.10 04:16:38, five rungs with levels 0.19214 … 0.19624, all filled at 0.19594, +119 $. All 35 same-price groups are of this kind (one millisecond, different rungs). It is one decision with a size of N × 500 $, where N is the number of rungs the wick reached. Extra fills of these groups in h6c: AIN 22 fills +171 $, BULLA 7 +27, EPIC 12 +21, AKE 2 +11, PTB 3 +11, UAI 4 +21, ICNT 1 +8; LIGHT 3 fills −46. The one-price guard cuts the «реакцию на возврат» entry of the owner's own idea down to one rung.

## 3. Question 3 — what fires on the nonsense only

**First, what does not.** A stop on one position, in any unit of price, was replayed on the h6c fills from their MAE (model; the replay of the executor's own 2 × distance stop gives the same stop count as the stored `h6c+stop` run on all 12 coins checked, 9 / 5 / 23 / 4 / 21 / 2 / 4 / 19 / 2 / 1 / 0 / 0, and $ of the same sign on all 10 coins with a stop; the model is harsher on the good coins: AIN −432 against −302 measured, ARIA −116 against −62, UAI +805 against +854).

| stop | UAI | PTB | Q | IRYS | AIN | BULLA | AGT | ARIA | TRUTH |
|---|---|---|---|---|---|---|---|---|---|
| 2 × distance (N1) | 9 stops +805 | 5 / +2 | 23 / −65 | 4 / −328 | 21 / −432 | 2 / −7 | 4 / −136 | 19 / −116 | 2 / −39 |
| 1 × distance | 12 / +1 071 | 7 / +121 | 39 / −55 | 9 / −241 | 47 / −521 | 9 / −70 | 9 / −254 | 52 / −191 | 10 / −92 |
| 500 bps | 17 / +1 196 | 6 / +147 | 29 / −234 | 13 / −200 | 29 / −524 | 4 / −57 | 19 / −362 | 7 / −44 | 3 / −65 |
| 800 bps | 12 / +1 146 | 6 / +57 | 18 / −236 | 11 / −321 | 16 / −503 | 2 / −70 | 11 / −306 | 4 / −69 | 0 |
| 10 V | 10 / +1 372 | 6 / +37 | 21 / −167 | 3 / −270 | 22 / −313 | 1 / −21 | 5 / −159 | 5 / −80 | 5 / −66 |
| 15 V | 10 / +1 274 | 4 / −46 | 6 / +19 | 0 | 16 / −326 | 0 | 3 / −123 | 0 | 0 |
| 20 V | 10 / +1 177 | 2 / −44 | 6 / −2 | 0 | 12 / −311 | 0 | 2 / −122 | 0 | 0 |

V = the coin's own burst unit of that second (the `unit` column, the rung spacing). Every stop pays UAI about +800 … +1 370 $ once and takes −310 … −520 $ from AIN. At 800 bps only 1 of AIN's 16 stopped fills ended at or above zero, and the stop still costs −503 $: AIN's fills go 8 % against and come back to a small loss; UAI's do not. Price excursion alone cannot tell them apart. A stop in V spares IRYS, BULLA, ARIA and TRUTH (0 stops at 15 V) but not AIN and AGT.

**What does separate them (measured on h6c, per coin).**

(a) Distance of the entry from the centre in the coin's own unit. UAI 08.11 05:20:35: first rung 590 bps = 14.5 V from the centre, the later ones 20–33 V; V was 41 bps then, while UAI's profitable fills sit at V 80–150 bps. AIN's two best stacks enter at 2–8 V.

| fills entered 10 V or more from the centre | n | their h6c $ |
|---|---|---|
| UAI | 18 | −1 602 (08.11: 12 fills −1 512) |
| AGT | 22 | −73 |
| LIGHT | 4 | −61 |
| Q | 7 | −20 |
| ICNT | 2 | −12 |
| IRYS | 2 | +3 |
| PTB | 3 | +15 |
| AKE | 2 | +16 |
| BULLA | 7 | +18 |
| BR | 2 | +33 |
| AIN | 21 | +37 |

Neighbour thresholds 8 / 10 / 12 / 15 V: UAI −1 578 / −1 602 / −1 561 / −1 248; AIN +66 / +37 / −4 / +6; BULLA +56 / +18 / 0 / 0; AGT −21 / −73 / −52 / −10; BR +74 / +33 / +33 / 0. Flat between 10 and 15, no knife edge.

(b) The clock of the return. Fills out within 120 s carry the money on every coin; fills still open after 120 s lose on 9 of 10 coins.

| coin | out within 120 s: fills / $ | open longer: fills / $ |
|---|---|---|
| UAI | 15 / +191 | 23 / −1 661 |
| PTB | 10 / +24 | 13 / −289 |
| Q | 62 / +644 | 36 / −534 |
| IRYS | 9 / +267 | 14 / −223 |
| AIN | 108 / +1 142 | 57 / −162 |
| BULLA | 26 / +265 | 17 / −64 |
| AGT | 17 / +199 | 30 / −81 |
| TRUTH | 11 / +89 | 10 / −30 |
| ICNT | 8 / +34 | 7 / −68 |
| ARIA | 142 / +131 | 1 / +10 |
| EPIC | 28 / +68 | 0 |

120 s is a bucket edge read after the outcome. The price at second 120 is not in the fills, so an exit there is not counted.

(c) The centre following the price. New rungs entered after the centre had moved 1 V or more toward the price since the stack began: UAI 8 fills −872, ICNT 3 −28; AIN 19 +110, Q 12 +97, IRYS 2 +49, ARIA 10 +22, BULLA 2 +21, AGT 2 +16.

**Variants, ranked (each testable in one pass on the month; all are seen data, one month, one UAI event).**

1. **Entry gate in the coin's own unit, alone: no rung is filled 10 V or more from the live centre** (neighbours 8 / 12 / 15; no cap, no stop, no block). Model: UAI −1 469 → about +133, AGT +119 → +192, LIGHT −61 → 0, AIN +980 → +943, BULLA +201 → +183, BR +84 → +51, IRYS +45 → +42. It reads the print against the coin's own picture of that second, which is the owner's «в моменте на монете свои рисунки». Refuted if the re-run shows re-armed rungs filling later in the same fall, or if the gain is only 08.11.
2. **Drop the one-price guard; show a same-print turn group as ONE trade of N × 500 $.** It answers «почему задвоены» without forbidding the entry: AIN back +126 … +158, BULLA +27, EPIC +21. Whether N × 500 $ on one turn is idiocy is the owner's call; the data say it earns on 7 of 8 coins. A size limit per decision (N ≤ 2 or 3) is the variant beside it.
3. **A clock instead of a price stop: after T seconds without the return the stack takes no new rung and its target moves from the centre to break-even** (T = 60 / 120 / 300 as neighbours; a taker exit at T as a second arm). Not counted: needs the prints. The risk is AIN: its 57 slow fills end at only −162 $ together, a taker exit at T may sell their worst point.
4. **Stack stop in V from the stack's FIRST entry, 15 V (neighbours 10 / 20), without the window-long block; the side re-arms when the centre has caught the price.** Model per position: UAI +1 274, IRYS 0 stops (N1: −328), ARIA 0 (−116), TRUTH 0 (−39), BULLA 0, Q +19; still AIN −326, AGT −123, PTB −46. Better than 2 × distance on 5 coins, equal on AIN and AGT. The block alone costs AIN +222, IRYS +190, ARIA +60, Q +39, AGT +17 and saves UAI 110 $: removing it is the cheapest single repair of N1.
5. **Leg reading instead of the count cap: no new rung while the centre has moved 1 V or more toward the price since the stack's first entry.** Cuts UAI's second wave (8 fills −872) but not the first four fills (−666), costs AIN +110 and Q +97. Weaker than 1 alone; worth a run as 1 + 5.

Outsiders kept alive: cap 1 (17 episodes, UAI −157, PTB −96, ICNT +15, but AIN +322, BULLA +26, AGT −10); the cap of 2 alone (see False negative); K8 take 1 V + stop with the guards (UAI −8, IRYS +211, AIN +145).

## 4. Question 4 — nonsense still unnamed in the worst 30 trades

The worst 30 of h6c + all four guards (30th = −24 $) are the 29 class e fills plus AGT 23.10 23:19 (a stop, −24 against +1 in h6c). What the classes a–f do not name:

1. **The stop sells the wick's extreme.** 13 of the worst 30 are stop exits worse than the hold (the 12 of §1 and AGT 23.10 23:19); the owner's IRYS 23.10 23:10 short is −41 $ in h6c and −155 $ under the guard built for it (stop at −31 %, 174 s; h6c left at the centre 21 s later).
2. **The target comes to us at a loss.** All 697 h6c exits are a maker order at the live centre. A loss means the centre crossed the entry and the «take» became a loss exit; nothing marks that moment. 9 of the worst 30, untouched by every guard (§1, first row), held 178–532 s.
3. **The pair: two adjacent rungs fill together, one trade of 1 000 $.** 24 of the 29 deep losers come as 12 pairs (rungs 0 + 1 or 1 + 2, the same second or within 20 s, 0.2–1.5 % apart). The cap of 2 is used up by one print; it limits the count, not the size at one place.
4. **Whipsaw.** PTB 22.10: short 12:29 stopped (−38, −37), long 12:35 into the collapse (−60, −56). In h6c, entries on the other side within 15 min of a loser of 3 % or more: PTB 5 fills −203, Q 5 fills −122, AGT 1 fill +29.
5. **The same side of the same coin again, hours later.** IRYS shorts 23.10 19:18, 19:29, 23:10 and 24.10 05:25 while the coin went 0.0506 → 0.243 in four hours; Q longs 18.10 02:37, 13:10, 14:37; UAI long 09.11 06:15 the day after 08.11. Named, but a cool-down is not the cure: same-side entries within 6 h of a 5 % loser are IRYS 10 fills +78, AGT 2 +36, ARIA 10 +13, AIN 12 −33, Q 7 −218.
6. **A print outside the coin's own scale** (§3 a): UAI 08.11 entered 14.5–33 V from the centre. Class f names «one print, several rungs», not the distance.
7. **The guard's own race** (§1): 4 fills 6–15 ms old flushed by a stop already triggered.

## 5. Framing: his and ours

- «идиотизма сократил» — his. The measure «class episodes a + b + c + d + e, thresholds 1 s / 5 % / 10 %, fewest wins» — ours, and by it cap 1 (17) beats the published variant (43).
- «почему … задвоены» — his question is why. «Class d is nonsense, forbid it» — ours; it changes the object of his words (FIX below).
- «IRYSUSDT · 23.10 23:10» — his. The published layer makes that trade worse; the headline names only UAI.
- Cap 2 and 2 × distance for every coin — ours, one number for all; his idea is per coin, in the moment. The per-coin answer is §2: the cap helps UAI, PTB, ICNT, LIGHT, BLESS and costs 11 coins.
- The month only, per coin — kept.

## 6. FIX list (for the executor's README)

- `kb/task/TK-1125/data/wick-only/n1-nonsense/README.md:5` → add to the headline: IRYS 23.10 23:10 on the published layer −41 → −155 $; ARIA +141 → −47 and TRUTH +59 → −57; of the 43 remaining episodes b 10 and e 7 are made by the stop.
- `README.md:18` → add the mechanism of class d: touch-then-turn entry, every touched rung enters on one turn print; extra fills profitable on 7 of 8 coins (AIN +171 $).
- `README.md:39` → the choice rule «fewest episodes» selects cap 1 (17), not all four (43); state the candidate set or name cap 1.
- `README.md:123` → the figures «AIN −599, AGT −147, BULLA −126, Q −146» are the cost of all four guards, not of the stack stop; per coin: BULLA cap 72 %, AGT cap 54 %, AIN stop family 60 %.
- `README.md:139` (layer `wk-n1`) → the layer shows the stop-made losers; mark it as «all four guards, stop included», not as the cleaned strategy.

## 7. Development

What works and why. The cap at the fill instant does catch a one-print sweep (UAI 08.11: 15 fills of −1 027 $ refused); the stack leaving together does shorten a real collapse (UAI −335 → −108, Q 14:37 −185 → −75). Both act on the right event and on eleven wrong ones, because their unit is a count or the move's own size. The coin's own unit V and the clock of the return see the difference the count does not: UAI 08.11 was 14–33 V away and never came back inside 13 minutes; AIN's two best stacks enter at 2–8 V and are out in 5–82 s.

Next, in this order: (1) one pass on the month with the entry gate at 8 / 10 / 12 / 15 V alone and with the cap of 2; (2) the same pass without the one-price guard and without the window block; (3) the clock T = 60 / 120 / 300 s with the break-even target and with the taker exit; (4) the stack stop at 10 / 15 / 20 V from the first entry, re-arm when the centre catches the price; (5) leg reading 1 V, alone and with the gate. Each read per coin against h6c, with the count of stop-made losers beside the class counts. The unopened window 14.11–13.12 stays closed until one protocol is registered: every number here is fitted to one UAI event.

Not checked: any variant of §3 on the engine (all model); the gate on K8 take 1 V + stop and on the no-floor layer; whether V of 41 bps on UAI before the fall is a regular pre-collapse sign or one case; capital per coin under the variants.
