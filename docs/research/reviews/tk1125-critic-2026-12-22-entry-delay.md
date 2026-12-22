# TK-1125 critic: the entry at 4 ms instead of 50 ms, and the order in flight (22.12.2026)

Object: the sentence «at 4 ms the line earns +142 % of the deposit at the model price (+130 % with ties against us) instead of +78 %», PS-1483 / PS-1484, and the wording of PS-1485. Tables: `/data/tk1125/line-lat/run`, `/data/tk1125/line-lat2/run`. My replay of the order over the tick store is Rust (`/data/tk1125/critic-lat/src/main.rs` on srv), no engine run. $ = four grids / 4, one deposit of 500 $, 1 Oct – 18 Dec 2026, L read at 5 % and more **at the send**, model price.

**Verdict on the sentence: FIX.** The direction is real, the size is not proven. Both numbers rest on the engine taking back an order that is already on its way. With an order as an exchange treats it (post-only) my replay gives **about +399 $ (+80 %) or +650 $ (+130 %) at 4 ms, depending on how the robot reads the millisecond of the bounce, and only +123 … +185 $ (+25 … +37 %) at 50 ms.** So the larger error is in the old +78 %, not in the new number.
**Verdict on PS-1485: FIX, 7 amendments before the run (§ 7).** The two rules are the right ones; four things they leave open move MAIN by up to 250 $.

Replacement for the sentence: "By the rule of the engine 4 ms gives +142 % of the deposit at the model price (+130 % with ties against us), but that rule takes back an order already sent, and no exchange does. With a post-only order the replay gives about +80 % [25..143] for a robot that sends at the first print back and about +130 % [77..192] for one that reads the whole millisecond first; at 50 ms the same count gives +25 … +37 %, not +78 %. Being fast pays in both. 79 seen days, model price; the run of PS-1485 and the real book decide."

Scope vs owner words: «почему 50мс. у нас же задержка 4мс расширенная и можно подумать над снижением до 2 мс если это чето даст» - 4 ms is taken as given; for 2 ms see § 4. «рассчет на то что после тестов я встану в колокацию» - § 5 is the test for exactly that.
Speed first: stored fills and a replay of 10 160 orders under 52 rules in about half a minute on two threads; no engine lock.
Drop basis: 4 conditions, 4 checked as detectors, 0 only label (bounce of 2 000 $, of 10 000 $, in two milliseconds, robot reads the whole millisecond).
False positive: +374 $ at 50 ms falls to +123 [−6..264] with a real order, difference −250 $ [−431..−91]; +657 $ at 4 ms falls to +399 [124..714], difference −259 [−527..−13].
False negative: the gain of speed survives the real order: 4 ms less 50 ms is +276 $ [15..545] at the first print, +465 $ [275..690] with the whole millisecond; blows of 4 – 5 % turn from +0.71 to +1.65 $ a trade.

**How good the replay is.** It gives the engine's own fill (price and millisecond) in 99.6 – 100 % of the fills at 0, 2, 4, 5 and 50 ms; orders with no new extreme in flight end exactly as in the engine (2 521 of 2 521). Fills the engine never had (182 of 265 in the +399 row) have a **proxy exit**: the stop on the tape, the signal taken from a stored fill of the same blow. On known fills the proxy is 11 % too high on L, 7 % on M. For 10.5 trades a grid (+91 $ of the +399) no signal is known; they are closed after 10 s. My own margin for these sums is ± 15 % (a guess, not a measure).

## 1. The bounce: a real print back?
| fills of L at 4 ms | a grid | $ | wins |
|---|---|---|---|
| within 10 ms of the arrival | 66 | +338 | 67 % |
| later | 206 | +319 | 51 % |

- **It starts as one small buy inside the sweep and becomes real before we arrive.** Of the quick fills 83 % have the bounce print in the very millisecond of the extreme, with 61 $ in it (median). But by the arrival 78 prints for 14 500 $ stand 2 % back, in two or more different milliseconds in 98 % of the cases.
- The bounce print is a taker trade against the blow in 79 %, the rest are fills on the other side of a wide gap. At the arrival the price is under 1 % back in 26 % of them.
- **The gain survives a stricter bounce:** 4 less 50 ms is +200 $ [93..314] when 2 000 $ must print 2 % back, +139 [60..222] at 10 000 $, +201 [90..312] with prints in two different milliseconds (without a condition +283). The sums fall with it (657 → 514 / 430 / 562 $): no better entry, only a proof.

## 2. Can our order be there and be filled?
- **Volume is no obstacle.** In 98 % of the quick fills more $ than ours are printed beyond our price in the very millisecond of the fill (later fills: 84 %, 97 % within 1 s). All filling prints are takers against us. 98 % of the quick fills had prints at our price first: it is a level of the book, not a gap.
- **Ties:** 29 of the 66 quick fills sit in the millisecond of the arrival, +147 $; with 5 for 4 the line loses 48 $ in my count (coordinator: 59).
- **The archive is sound at this scale.** The exchange documents its aggregate trades as merged over 100 ms, which would make a count in ms meaningless. Checked on 18 hours of raw trades (market trades only; insurance and ADL rows are not in the archive): 155 blows, 5 rules each, **762 of 775 rows equal**, the same $ to the fourth digit where the raw file is whole.
- The robot cannot use that aggregate stream live; it needs the raw trades or the best bid / ask.

### The order in flight (question b)
| first order at 4 ms | L, first print | L, whole ms | M, first print | M, whole ms |
|---|---|---|---|---|
| orders a grid | 444 | 596 | 840 | 827 |
| no new extreme in flight, rests | 49 % | 63 % | 40 % | 62 % |
| new extreme printed, price back above: **rests at the old extreme** | 39 % | 26 % | 47 % | 28 % |
| price beyond at the arrival: crosses / is rejected | 12 % | 10 % | 14 % | 10 % |

At 50 ms the shares are nearly the same (L 47 / 39 / 14 %): the take-back is not a matter of 50 ms, most new extremes come in the millisecond of the bounce.

| L, model $ | engine | post-only, first print | post-only, whole ms |
|---|---|---|---|
| 2 ms | +917 | +914 [487..1398] | +946 [563..1407] |
| **4 ms** | +657 | **+399 [124..714]** | **+650 [383..960]** |
| 5 ms | +609 | +441 | +693 |
| 8 ms | | +216 [73..369] | +419 [183..667] |
| 10 ms | | +142 [−39..339] | +253 [31..489] |
| 20 ms | | +45 | +286 |
| 50 ms | +374 | +123 [−6..264] | +185 [10..367] |

- M: 4 ms +735 by the engine, +788 [320..1394] and +991 [584..1467] post-only; 50 ms +370, +335, +343. M loses nothing by the real order, L does.
- Where L loses: orders resting at an old extreme fill a median 0.5 % worse than the engine's and earn 23 $ on 111 trades; the 96 trades after a rejection carry 380 of the 399 $. **The rejection works as the filter, the resting order at the old extreme is the cost.**
- The plain limit at 4 ms: +310 $ if the cross is priced at the last print, +168 [−65..436] at our own limit. The last print is a sell at the bid; the ask is higher.

## 3. Who carries the gain (L, 4 less 50 ms, coordinator's rule)
- 245 avalanches change; the band by avalanche (+164..477) is hardly wider than by 3-day blocks (+178..468). The ten largest give 155 of 320 $, the ten worst take 95.
- Coins: POWER 66, AIN 59, EVAA 34, IRYS 29, Q 29; without these five +103 $. Months +121 / +74 / +89, both sides plus. The level at 4 ms without its ten best avalanches is 442 of 657 $. **Not a few coins, not a few days.**
- The post-only row at 4 ms: without AGT, POWER and Q +143 of 399 $; months +245 / +98 / +56. Thinner.

## 4. Why 0 pays less than 2, and is 2 a step?
- At 0 ms 215 of 290 fills come in the millisecond of the bounce or the next one, at 2.06 $ a trade: the order catches the first small print back while the price still falls. At 2 ms those are taken back and the order waits for a lower extreme: 2.97 $ a trade. **The delay of the engine is partly a filter «the extreme has stood for N ms», not only a delay.**
- **2 against 4 on L is two coins:** +260 $ in my count, AGT and POWER give 205; without them +54 [−110..215], and December gives 198. On M +533, without the two +229 [37..429]. The step lies between 2 and 3 ms (+272), which is the width of the time stamp. Answer to his question: «probably on M, not shown on L».

## 5. What the tape cannot show, and the smallest live test
- **The feed is late in exactly these milliseconds.** Event time less trade time is a stamp, not a delivery. Received less trade time in the same raw files: in 19 blows with 1 000 prints and more in the last 24 ms the prints arrive 3.5 ms later than in the seconds before (median), over 2 ms in 13 of 19, over 200 ms in 5. The reader stood about 125 ms away, so the 200 ms are its own line and not the exchange. In small blows nothing (0.0 ms). If 3 – 4 ms remain in colocation, 4 ms are really 8, and the table above gives +216 … +419 $ there.
- Not on the tape either: the queue of the matching engine for orders in a sweep; a rejected post-only comes back as an error (-5022) and costs one more round trip before the next order. Order limits are no matter: 9.5 sends a day, six at most in a blow.
- **Test 0, no orders, no money:** listen to the raw trades and the best bid / ask from the server in colocation for three days, about 20 blows of 4 % a day; write received less trade time in the last 24 ms. Over 2 ms in the median: read the line at 8 ms.
- **Test 1:** 100 post-only orders of the smallest lot (about 6 $) on blows of 2.5 % and more, some 40 a day, so three days; about 20 fills with a stop near 1 %, **a loss of about 2 $ at worst.** Written for each: the exchange's time of the order less the time of the bounce print, rejected or not, filled or not against the replay. 100 orders give the share that arrives within 4 ms to ± 10 points. It is money and his decision; do not start it without his word.

## 6. Which conclusions to read again at 4 / 4, by the chance to flip
1. **The 5 % border.** Blows of 4 – 5 %: 50 ms +0.71 $ a trade [−0.82..2.39]; 4 ms +1.65 [0.03..3.19]; post-only with the whole ms +2.50 [1.22..3.75], no less than the 5 % ones (difference −0.09 [−1.43..1.21]). The meta-label on small blows stands on the same ground: its fills change.
2. **The lists A / B / C.** They were split by differences of 0.5 – 2 $ a trade, and half of the money at 4 ms comes from fills that did not exist at 50.
3. **The life of the order and the quiet minute.** With a real order 39 % rest at an old extreme and 28 % of the blows see a rejection: what is sent next, and until when, becomes a main key.
4. **The stop of a quarter.** Quick fills go 0.49 % further in the first second (median), the others 0.83 %.
5. The exit (12 / 104 / 42, no timer): least, 4 against 100 ms moves 27 $.

## 7. PS-1485: amendments, exact text
The three rules «in the very ms of the arrival counts as before it», «four grids» and «the better of the two is not picked» are right.
1. **What the robot has read when it sends** (moves MAIN by +252 $ [73..436]): "Two readings, both printed: `first` = it sends at the first print 2 % back (MAIN, as registered); `whole` = it reads all prints of that millisecond and sends only if the price is still 2 % back from the lowest of them. `whole` costs a robot up to 1 ms, so its row is also given at 5 ms. MAIN stays `first`: the critic has seen both sums."
2. **The 5 % of L is read at the send:** "The size of the blow is the largest 1 s move up to the bounce print, never up to the arrival." In the engine `max1s` runs to `t_order`; read that way 650 first orders a grid pass at 4 ms instead of 444, 206 of them only by prints that came after the send.
3. **After a rejection:** "The next bounce is counted from the lowest print up to the arrival; a print 2 % back from it that is already there sends the next order at once. The deposit is free between a rejection and the next send."
4. **The order at the old extreme:** "It stays where it was sent; its wave is counted from the extreme it was sent for; a later extreme neither moves it nor takes it back." Beside it, no rule: the count and $ of these fills.
5. **The price of a cross:** «the price of that moment, never worse than the limit» → "at the model price our own limit, plus the taker fee; at the real price the ask of the book at the arrival, never worse than the limit". The real-price read also decides rest / cross / reject anew by the best ask at the arrival, not by the last print, and prints how many change.
6. **«Holds»:** «at least half of today's rule at 4 / 4 (709 $ at the model price)» → "at least half of today's rule at 4 / 4, both at the real price". As written a sum at the real price is held against half of a model sum, 354 $; the replay less 0.17 – 0.30 $ a trade is 320 – 355 $, so the label would be thrown by the unit.
7. **The correction to him does not hang on MAIN:** «Does not hold … then every number of the line told to the owner so far is corrected to him the same day» → "In every case the numbers told so far (+78 %, +142 %) are replaced the same day by the rows bx=2 at 50 / 100 and 4 / 4, with their bands." The 50 / 100 row falls by 250 $ whatever MAIN says.

## Development
- The rejection is worth more than the resting order: after a rejection 96 trades earn 380 $, at an old extreme 111 trades earn 23 $. Next look, one key: a robot that takes its order back itself as soon as it sees a new extreme (its own cancel, one delay later), against leaving it. It is the engine's take-back in a form a robot can really carry out.
- The filter inside the delay deserves its own key: «the extreme has stood for N ms» with the arrival fixed at 4 ms. It separates being fast from being patient, which the curve of PS-1484 mixes.

Sources for § 2 and § 5: [aggregate trades of the futures API](https://developers.binance.com/docs/derivatives/usds-margined-futures/websocket-market-streams/Aggregate-Trade-Streams), [error codes](https://developers.binance.com/docs/derivatives/usds-margined-futures/error-code).
