# TK-1125 turbo-critic — limits at the wick ends of fast coins, exit on the return («сетка на возврат»)

Owner words (17.12.2026): «в общем подключай супер критика, пусть проверит эту стратегию.» · «задержка 4 мс но можно покрутить до 2 мс как базовую тк 2 мс для байбита нормально есличе в колокации».

The idea, verbatim: «идея изначальная такая что монеты часто ускоряются с высоким натром. очень высоким натром. и часто показывают свечи с очень длинными шпилями. мы можем вычислять такие монеты, строить там калман и что то типа границ/крокодила/стандартных отклонений по мад или как то еще. на основе отклонений будут разбросаны лимитки. лимитки следуют за ценой. задержка 4 мс. лимиток может быть сколько угодно много. можно приделать какую нибудь реакцию на возврат чтобы было за что зацепиться. нупример реакцией может быть повторяющийся объём или скорость ленты или затухание или что то еще надо придумать. это не должно быть переносимым это должно быть именно подгонкой потому что скорее всего это алгоритмические высеры одноразовые важно адаптироваться к ним в моменте на монете». Variants: «щас нет монет улетающих за 10 минут на 150%. но есть всплески которые мы можем отрабатывать на возврат сеткой»; a plain grid in a corridor — «это идиотизм»; breakout continuation — «нет».

Added while the review ran: «скорее всего без реакций на возврат это будет чудовищно плохо» · «я думаю что если это получится то мы из этого развернем и обратную стратегию» · «проверить можно ли движком например эмулировать движение лимиток, "виртуально", и подсовывать лимитки ТОЛЬКО на возврат. как защитную такую логику» · «вообще я думаю что надо поискать и те монеты где можно будет заранее выставляться на возврат. а где виртуальными лимитками».

His two drawings were opened: spikes up and down with limit boxes at the extremes and the exit on the way back; candles with long wicks, limits marked at the wick ends. **Neither drawing nor any sentence names a stop.**

Labels: измерено = a number of the sample below; модель = arithmetic on measured numbers; догадка = not counted. Fees: Bybit VIP 3 maker 1.4 / taker 3.5 bps a side (В-269), VIP 0 beside where it changes a sign. bps = of the notional of one filled limit («rung»).

## 0. Answer in one screen

**Partly: the object exists on the Binance tape and one side of it carries a plus that survived this first attack; nothing here is money yet.** (All измерено on seen data, one descriptive pass, cuts made after the look; § 2.)

1. **Best working variant first.** Buy limits resting in advance UNDER a falling wick, no stop inside the wick, exit by limit at the centre or after 10 minutes: +5.3 / +16.8 / +34.7 bps net per fill at 4 / 8 / 16 deviations (8 680 / 1 801 / 236 fills on 145 coin-days; positive coin-days 80 of 145 / 86 of 141 / 62 of 94; positive months 5 / 5 / 4 of 6), with every return faster than 4 ms thrown away as unreachable. Deep limits on a coin that is already moving (trailing 60-min range ≥ 10 %): 16 deviations +46.3 bps (355 fills, 49 of 85 coin-days), ≥ 30 %: +204.6 bps (68 fills, 18 of 27).
2. **His prediction about «без реакций … чудовищно плохо» is right for one design and wrong for another, and the difference is a stop he never drew.** With a stop one more band beyond the limit, the limit alone loses −26.5 / −75.2 / −50.8 bps per fill; 81 / 96 / 99 % of that loss is fills where one sweep ran through the limit AND the stop inside the same 2 ms. Without that stop the same limit alone is −1.2 / +5.9 / +48.7 bps (−5.8 / −5.5 / +6.9 with the fast returns thrown away). The wick is the sweep; a stop inside it sells the low of the wick.
3. **The return reactions, as we defined them, protect and do not earn.** A real order sent only after a reaction («виртуальные лимитки») removes the loss of the stopped design (−26.5 → −7.0 bps at 4 deviations) and leaves gross ≈ −1 … −3 bps: after a reaction is seen the rest of the path is a coin flip (return 0.49 against continuation 0.48 one second after the virtual fill). Without the inner stop the gated entry is worse than the resting limit at every level (−8 … −30 bps against −1.2 … +48.7).
4. **Latency.** Between 4 ms and 0.23 s nothing measurable changes on this object: outcomes come either inside 2 ms (out of reach of both 2 and 4 ms) or after a second. The one place where 2–4 ms against 0.23 s can decide is the exit after an instant return (3.4 / 4.6 / 8.9 % of fills, which carry all of the unbounded plus at 4 d and 8 d and 86 % of it at 16 d); it is not counted yet.
5. **One caveat that changes the decision.** Size. A resting limit is filled for sure only up to the money that traded BEYOND its level in that sweep; that number is not counted. If it is tens of dollars a wick, the plus is real and worthless at his deposit; it is the first count of § 7.
6. **Next.** § 7: the same pass with the exit armed at fill + 4 ms / 230 ms, the money beyond the level, a sort key without instant returns; then the Bybit tape, because every number here is Binance and his 2 ms is Bybit.

Two-axis cell: a **weak true positive at this definition for the buy side, not distinguishable from zero for the whole two-sided ladder** (a label; § 9 has the axis lines).

## 1. Framing check: whose words are inside the measure

| in the test | his / ours | decides? |
|---|---|---|
| coins with very high NATR, long wicks | his | — |
| «калман» → EMA of the last price on a 100-ms grid, half-life 30 s (a constant-gain Kalman) | ours | not varied |
| «стандартных отклонений по мад» → d = 1.4826 × rolling median of \|price − centre\| over 300 s, floor 2 bps | his word, our window | not varied |
| limits at 4 / 8 / 16 d, both sides, re-priced every 100 ms from data ≥ 0.1–0.2 s old | ours | level matters (deeper is better) |
| exit on the return → limit at the centre frozen at the fill | his word, our point | not varied (half-way exit not counted) |
| **a stop one band beyond the limit** | **ours — he named none** | **yes: 81–99 % of the loss of the limit alone** |
| time-out 600 s | ours | carries the tail (worst fill −82 % long, −99 % short) |
| reactions: «скорость ленты» / «затухание» → notional of the last 500 ms ≤ 25 % of its peak; taker side flips to ≥ 60 % of 1 s; price retraced 25 % (the price-alone twin) | his words, our cut points | no positive cell |
| «повторяющийся объём» | his | **not built** (the tape can see it: equal quantities at regular gaps) |
| «вычислять такие монеты» → trailing 60-min range at the fill (causal); day sample enriched by same-day file size (NOT causal) | ours | yes for the level of the numbers |
| a fill = the first print strictly through the limit | ours (the engine's `rre = 1` rule) | sure fills only; the wick end itself is a touch and is not counted |
| fees Bybit VIP 3 on Binance prints | В-269 | VIP 0 costs 1.5–2 bps per fill more |
| «подгонка в моменте» | his | **not tested**: every definition above is one fixed set for all coins |

The stop is an «ours» that changes the object → both readings were run and both are reported. **Three questions for the owner, through the coordinator:** (1) is there any stop on a filled limit, or only a time-out and a size cap? (2) what is one limit in dollars, and how many may be filled at once? (3) does it trade on Bybit only?

## 2. The sample (the «cheap read-only sample» of the brief; a description, not a trial)

`tools/p42/tk1125/wick_sample.py` (+ `mode_sort.py`, `lead_attack.py`, `nostop.py`), srv, one niced process, no engine, tick store `/data/p42-tk599/tick-store`, tables in `kb/task/TK-1125/data/`, event rows on srv `/data/tk1125/out*/events.npz`.

- Days 2026-06-01 … 2026-11-13; **days from 14.11.2026 were not opened** and stay unseen for this object.
- 160 coin-days planned: per month the 20 with the largest file size against the coin's own median (≤ 2 a coin; day range p50 119 %, p90 363 %) + 40 random control coin-days (day range p50 8 %). Pass 1 (stop one band beyond): 159 coin-days, 90 155 virtual fills, 455 s. Pass 2 (no stop): 145 coin-days (the 330-s deadline cut the last 15, random order), 22 048 virtual fills, 332 s.
- Seen data; about 100 cells looked at (3 levels × 2 sides × 4 range buckets × 4 sort buckets × stops × reactions × latencies); no cell is a test. No twin with a time shift was run; the null used is the driftless one (equal distances → 50 % returns, gross 0).
- What it does not model: size (one unit per fill, no impact), queue, the book, funding, margin, several rungs filled together, the exit order's own latency (bounded in § 3.3).

## 3. Measured

### 3.1 Limit alone with our stop one band beyond (pass 1, quote ≤ 0.2 s old, both sides)

| level | fills | returns n × bps | time-outs | continuations n × bps | gross / fill | net / fill | positive coin-days |
|---|---|---|---|---|---|---|---|
| 4 d (p50 106 bps from the centre) | 36 353 | 15 495 × +132.0 | 883 × +8.6 | 19 975 × −150.9 | −22.4 | −26.5 | 22 of 159 |
| 8 d (202 bps) | 7 454 | 2 542 × +234.7 | 819 × +35.0 | 4 093 × −289.8 | −71.1 | −75.2 | 56 of 155 |
| 16 d (357 bps) | 1 121 | 320 × +428.2 | 250 × +104.4 | 551 × −399.4 | −46.5 | −50.8 | 73 of 134 |

Negative in 6 of 6 months at 4 d and 8 d, 5 of 6 at 16 d; control coin-days −8.5 / −8.1 / −14.0 against enriched −28.6 / −82.3 / −54.7. A quote 0.2 s older changes nothing (−26.5 → −26.2, −75.2 → −74.5, −50.8 → −51.0).

**Where the loss sits** (`lead-attack` § 1): by the time from the fill to the outcome.

| level | outcome ≤ 2 ms: fills (continuations) | their net sum | share of the whole loss | outcome > 60 s: net / fill |
|---|---|---|---|---|
| 4 d | 4 868 (4 174) | −775 171 | 81 % | +15.7 (14 735 fills) |
| 8 d | 1 794 (1 595) | −537 454 | 96 % | +40.3 (3 479) |
| 16 d | 271 (210) | −56 517 | 99 % | +60.5 (555) |

One sweep takes the limit and the stop in the same 2 ms. That is adverse selection measured directly: the limit is filled by the very order that goes on. It is also exactly the long wick of his drawing — so a stop inside the wick is what loses, not the limit.

### 3.2 Limit alone with NO stop — his drawing (pass 2: exit at the centre or at 600 s)

| level | fills | returns n × bps | time-outs n × bps | return share | net / fill | worst fill | worst 5 / best 5 coin-days | positive coin-days |
|---|---|---|---|---|---|---|---|---|
| 4 d | 17 484 | 11 872 × +117.3 | 5 612 × −251.9 | 0.68 | −1.2 | −8 248 | −46 653 / +47 192 | 62 of 145 |
| 8 d | 3 902 | 2 099 × +217.1 | 1 803 × −240.0 | 0.54 | +5.9 | −9 928 | −41 606 / +42 966 | 77 of 142 |
| 16 d | 662 | 272 × +408.5 | 390 × −202.2 | 0.41 | +48.7 | −8 212 | −28 360 / +44 759 | 76 of 122 |

Tail read (VESSELS § 6; the farthest move against the fill before the outcome, in units of the limit's own distance from the centre): p50 1.00 / 0.78 / 0.57, p90 4.5 / 3.3 / 2.7, p99 13.2 / 10.3 / 13.3; share ≥ 2 distances 30 / 21 / 16 %, ≥ 5 distances 8 / 5 / 4 %. The worst fills are −82 % (a long) and −99 % (a short: the price doubled inside 10 minutes) of the rung. «щас нет монет улетающих за 10 минут на 150%»: on these 145 coin-days one doubled in 10 minutes against a filled short.

A stop at m distances by arithmetic on the same fills (модель: exit at the stop level itself, no gap, no re-arming — optimistic for the stop): 4 d never better than −0.9; 8 d +4.2 / +9.5 / +9.2 / +11.5 / +8.5 at m = 0.5 / 1 / 2 / 3 / 5 against +5.9 without; 16 d +50.0 … +71.8 against +48.7. A stop adds little and its real fill is worse than this row.

### 3.3 The same line when the exit cannot be instant

A return that comes within L ms of the fill cannot be taken: the exit limit does not rest before the fill. Bound: such a fill is counted flat at the level with fees paid.

| cut | fills | returns ≤ 4 ms | L = 4 ms: net / fill (sum) | L = 230 ms: net / fill | positive coin-days | VIP 0, L = 4 ms |
|---|---|---|---|---|---|---|
| 4 d all | 17 484 | 597 | −5.8 (−101 821) | −6.1 | 54 of 145 | −7.5 |
| 4 d buy under | 8 680 | 321 | **+5.3 (+46 023)** | +4.9 | 80 of 145 | +3.6 |
| 4 d sell over | 8 804 | 276 | −16.8 (−147 844) | −17.0 | 43 of 145 | −18.5 |
| 8 d all | 3 902 | 180 | −5.5 (−21 401) | −6.3 | 75 of 142 | −7.4 |
| 8 d buy under | 1 801 | 73 | **+16.8 (+30 213)** | +15.7 | 86 of 141 | +14.9 |
| 8 d sell over | 2 101 | 107 | −24.6 (−51 613) | −25.2 | 63 of 138 | −26.5 |
| 16 d all | 662 | 59 | +6.9 (+4 582) | +3.4 | 75 of 122 | +4.8 |
| 16 d buy under | 236 | 4 | **+34.7 (+8 195)** | +34.7 | 62 of 94 | +32.6 |
| 16 d sell over | 426 | 55 | −8.5 (−3 614) | −14.0 | 68 of 111 | −10.7 |
| 16 d, trailing 60-min range ≥ 10 % | 355 | 49 | +46.3 (+16 422) | +41.7 | 49 of 85 | +44.1 |
| 16 d, ≥ 30 % | 68 | 19 | +204.6 (+13 913) | +204.6 | 18 of 27 | — |
| 8 d, ≥ 30 % | 370 | 46 | +18.9 (+6 981) | +15.0 | 48 of 72 | — |

- The 597 / 180 / 59 instant returns are 3.4 / 4.6 / 8.9 % of the fills and carry +81 342 / +44 535 / +27 671 bps — more than the whole unbounded net at 4 d and 8 d, 86 % of it at 16 d. Whether they are money is not known (§ 4).
- By month, buy under, L = 4 ms (net sum, fills): 4 d +4 264 (1 564) · +16 993 (1 426) · +10 652 (1 360) · −1 680 (1 544) · +10 458 (1 580) · +5 335 (1 206); 8 d +8 185 · −2 975 · +10 521 · +8 646 · +194 · +5 642; 16 d −593 · −7 635 · +4 359 · +4 775 · +4 231 · +3 058.
- The side split is a cut after the look (1 of 2); it repeats at three levels and in 5 / 5 / 4 months of 6. Its mechanism is known here: the enriched days are mostly pump days and the simple-% tail is upward (VESSELS § 6: the same-coin twin has it too), so a short against a rise carries the −99 % tail and a long under a fall is bounded.

### 3.4 Limits alone against «virtual limits» (a real order only after a reaction)

Virtual fill = the print through the level; real entry = the first taker print on our side at reaction + L. Pass 1 (stop one band beyond), all ranges:

| level | limit alone | turn (price alone) 2 / 4 / 230 / 1000 ms | decay 2 / 4 / 230 / 1000 ms | flip 2 / 4 / 230 / 1000 ms | level → real entry, bps | return left |
|---|---|---|---|---|---|---|
| 4 d | −26.5 (36 353) | −10.8 / −8.2 / −6.8 / −7.6 | −7.0 / −7.1 / −7.2 / −7.3 | −6.4 / −7.0 / −7.1 / −7.7 | +4.3 … +10.6 | 0.92 – 0.98 |
| 8 d | −75.2 (7 454) | −25.9 / −18.9 / −7.0 / −9.8 | −7.4 / −7.4 / −8.5 / −8.4 | −8.1 / −8.8 / −9.1 / −9.2 | +11.4 … +26.5 | 0.90 – 0.95 |
| 16 d | −50.8 (1 121) | −61.9 / −49.5 / −14.6 / −20.6 | −18.6 / −18.6 / −22.2 / −24.4 | −19.4 / −22.1 / −22.3 / −19.4 | +31.9 … +68.7 | 0.84 – 0.92 |

Net bps per entry; 27–30 thousand entries at 4 d, 5 thousand at 8 d, 0.8 thousand at 16 d; gross of decay and flip −1 … −3 bps at 4 d and 8 d. A maker entry at the reaction price (filled only by a later print through it): −7.8 / −8.9 / −18.6 (decay), −7.3 / −9.8 / −23.6 (flip). Flip and decay at 4 ms by month: negative in every month except one cell (16 d decay, 08.2026).

Pass 2 (no stop), 4 ms / 230 ms: 4 d −8.1 … −9.4; 8 d turn −23.2 / −9.0, decay −10.5 / −12.3, flip −15.2 / −16.1; 16 d −45.7 / −9.2, −18.9 / −24.6, −28.5 / −30.5 — below the resting limit (−1.2 / +5.9 / +48.7) at every level.

Reading:
- The price of waiting is small: the real entry is 4–69 bps worse than the virtual level and 84–98 % of the return distance is still ahead. That is not what removes the plus.
- What the gate removes is the first milliseconds: the sweep (the loss of a stopped limit) AND the instant returns (the plus of an unstopped one). After them the path is symmetric: one second after the virtual fill, return 0.49 against continuation 0.48 (4 d), 0.43 / 0.41 (8 d), 0.32 / 0.37 (16 d).
- «как защитную такую логику»: it protects a design with a stop inside the wick. Against the unstopped resting limit it is a cost.
- The price-alone twin («turn») is as good as the tape reactions at 230 ms and worse at 2–4 ms: entering 2 ms after a bounce print buys the top of a bid–ask bounce (it fires within 4 ms in 34 / 51 / 57 % of the virtual fills).

### 3.5 One count, two strategies: the reverse

The reverse is the same row with the action turned over (enter WITH the move), counted in the same pass.

- At the level itself the reverse has the limit's lost gross: +22.4 / +71.1 / +46.5 bps a fill before fees — and 81–99 % of it is inside the first 2 ms, i.e. inside the sweep. On fills in a trending state (last-10 return share < 0.5): gross +42.8 / +127.1 / +189.4, of it +41.0 / +125.8 / +196.2 in outcomes ≤ 2 ms. A taker cannot have it at 2 ms or at 4 ms; an order resting as a stop-market gets the prices after the level, which this count does not price.
- Entered late, taker, take = the continuation level by limit, stop = the centre (pass 1): W = 1 s all unresolved −5.3 (29 612) / −5.3 (5 270) / +6.7 (787); **«no turn seen by 5 s»: continuation 0.59 / 0.52 / 0.49 against return 0.37 / 0.33 / 0.20, reverse net −5.0 (5 527) / +10.3 (827) / +93.9 (93)** — a lead at deep levels on small counts, found after the look. The absence of the tape reactions (decay, flip) sorts nothing at 5 s (they have fired in 89–99 % by then).
- Under no stop the sell-over limit loses −16.8 / −24.6 / −8.5: buying the rise through the upper band at the level would have that gross (+5 … +21 before fees, модель) — the up-side continuation he said «нет» to as the main idea; it stays the opposite direction of this row.

### 3.6 Sorting coins: rest in advance / virtual / skip

Sort keys measured from the past only:

| key (causal) | what it did | holds later on the same coin-day? |
|---|---|---|
| return share of the last 10 resolved virtual fills (pass 1, stopped design) | < 0.5 → ≥ 0.9: return share now 0.38 → 0.65 (4 d), 0.28 → 0.81 (8 d), 0.18 → 0.90 (16 d); net −46.9 → +56.2 (n 417), −131.4 → +192.9 (n 120), −194.0 → +436.0 (n 40) | monotone at all three levels |
| the same key, no stop, instant returns thrown away | ≥ 0.9: −12.8 (2 351) / +1.8 (251; 116 of them returned within 4 ms) / +123.4 (53 fills on 4 coin-days); ≥ 0.7: −6.3 (9 591) / **+18.0 (807; 47 of 75 coin-days)** / +121.0 (71 on 6 coin-days) | mostly gone: the key finds coins whose prints jump across the band inside milliseconds |
| first half of the coin-day (UTC) net > 0 → second half (pass 1) | −21.0 against −18.6 (4 d), −54.4 against −56.8 (8 d) | **no**: the state lives for about ten wicks, not for hours |
| trailing 60-min range (no stop, unbounded / L = 4 ms) | 16 d: < 3 % −148.4 (94) · 3–10 % +22.3 (212) · 10–30 % +38.6 (287) · ≥ 30 % +454.6 (68) / ≥ 10 % +46.3 · ≥ 30 % +204.6; 8 d: −37.2 · +4.7 · +6.1 · +76.4 / ≥ 30 % +18.9; 4 d: −14.4 · −2.3 · +4.6 · +5.1 / ≥ 30 % −12.9 | sorts the deep levels; this is his «очень высоким натром» |
| side of the move | § 3.3: falls +5.3 / +16.8 / +34.7, rises −16.8 / −24.6 / −8.5 | 5 / 5 / 4 months of 6 |
| distance of the level in bps | instant-continuation share 0.03 – 0.26 of the fills by distance (largest at 100–300 bps for 8 d) | not judged forward |

Not measured, visible on the tape: the size of the sweep in $ against the coin's median print, the share of one-print wicks, the bid–ask gap read from alternating taker sides, time since the previous wick, «повторяющийся объём». Not visible on the tape: the resting book, its refill, the queue.

Mode B (virtual + gate) has no positive cell yet except small after-the-look ones (stopped design, flip + 4 ms: last-10 share 0.5–0.7 at 8 d +7.2 on 1 035, 0.7–0.8 +30.6 on 280). As measured, the sort that works is **mode A against skip**: deep buy limits on a coin that is moving, skip the rest.

The honest count of the sort (§ 6): cut points fixed before the run; every fill is classed by the state known before it (prequential: predict, then update); the table is mode A / mode B / skip with fills and net per month and per coin-day; the key is built only on returns later than the exit latency.

## 4. Does our data see the object

| object | tick store (Binance futures tape, ms stamps, price, quantity, taker side, order of prints inside a ms kept) | verdict |
|---|---|---|
| a resting limit filled when the price trades THROUGH it | yes — any print beyond the level means the level was cleared, whatever the queue | **seen, for a small order** |
| the limit at the very end of the wick (his boxes at the extremes) | no — the extreme print is a touch; the fill depends on the queue | **not seen**; every number here is a limit the wick went through |
| how much could be filled there | the notional printed beyond the level in the sweep — on the tape, **not counted yet**; our own order shortens the wick | decides the money |
| an exit a few ms after the fill | the next prints are on the tape, but a print above the centre 2 ms after a sweep may be the other side of a torn-open spread, not a price we can sell at | **needs the book or the count of § 7.1** |
| reactions: tape speed, decay, taker-side flip, repeating quantity | yes, to the ms (trades only; a book reaction — bid refill — no) | seen |
| book depth before the wick, refill after | the vendor L2 (CryptoHFTData, 25–50 ms windows, one window behind the trade at p95; `docs/findings/event-data-fitness-2026-12-11.md` § 2.1) — not stored whole, a per-event extractor is needed; behind by more in stress hours | not used here; too coarse for a 2-ms question |
| stops of other traders, who the payer is | in no feed | never |
| the same object on Bybit | not in any store of ours | **not seen at all** |

The measured sentence «the limit alone at k d returns in 0.68 / 0.54 / 0.41 and nets −1.2 / +5.9 / +48.7 bps» is about small through-filled orders on Binance.

## 5. Latency: 2 ms, 4 ms, our 0.23 s; Binance data against Bybit colocation

- Entry of a resting limit needs no latency at all. Re-pricing the ladder 0.2 s later changes nothing at a 30-s centre (§ 3.1). So «лимитки следуют за ценой» at 2–4 ms is not what this design, as defined, pays for. A faster centre (seconds) was not tried; there it would.
- Reaction entries: 2 / 4 / 230 / 1000 ms give the same money to within 1 bp for decay and flip; the price-alone turn is worse when faster (§ 3.4). Decay cannot fire before 500 ms by construction; flip fires within 230 ms in 15–20 % of the fills.
- When things happen (pass 1): of all continuations 21 / 39 / 38 % are over within 2 ms and 22 / 40 / 39 % within 4 ms; of all returns 4 / 8 / 19 % within 2 ms; between 4 ms and 1 s only 1–9 pp more resolve. **2 ms against 4 ms is not visible in this object; neither reaches the 2-ms part.**
- Where latency may decide: the exit after an instant return (§ 3.3: +81 / +45 / +28 thousand bps sit there, unbounded). At 2–4 ms an ask placed inside a torn spread may be the best ask and be lifted; from srv (0.23 s model, `kb/task/TK-1056/data/v4/latency_components.txt`: RTT p50 237.7 ms, feed lag p50 115.7 ms) it arrives after the spread has closed. TK-1056 met the same wall on another object: the touch plus lived within 3 ms of the break print and was negative above 3.5 ms.
- **The mismatch.** All of the above is the Binance matching engine and its tape. A wick is a hole in one venue's book: on Bybit the same coin has another depth, other wicks at other moments, another list of coins. A box in Bybit colocation cannot be filled by a Binance wick and is ~0.2 s away from it. So Binance data can say «such objects exist and behave so»; the money, the sizes and the 2-against-4-ms question must be counted on the Bybit tape. The 2 ms is the wire to Bybit's gateway; the delay inside the exchange before an order is live is not known to us (догадка: a few ms more). Order-rate limits bound «лимиток может быть сколько угодно много» when each follows the price (догадка: tens of order messages a second per account by default; to be read from the Bybit rules before the design).

## 6. «Подгонка в моменте»: how to test it honestly

He wants a fit on the coin, not a transferable rule («это не должно быть переносимым это должно быть именно подгонкой»). Then the thing under test is the fitting procedure, and the unit is the fill that came after the fit.

1. **Time.** Everything used at time t comes from prints at or before t − L (centre, deviation, reaction windows, the coin's own fill history). The engine's rule «time only from event timestamps» holds. No day-level pick that uses the same day — the enriched sample here does exactly that and is labelled.
2. **Predict, then update (walk-forward inside the coin-day).** Each virtual fill is scored with the parameters as they stood before it, then enters the history. Fit window and judged fills never overlap; the first N fills of a coin-episode are fit only and earn nothing in the table.
3. **What the pre-registration fixes** (Chronicle, `chron.py psec add --prereg`, before any run): the adaptation algorithm and its meta-parameters — centre and deviation estimators with windows, the ladder, the state keys with cut points (range ≥ X %, last-N return share ≥ Y on returns later than L), the mode table (rest / virtual / skip), the reactions, the exit rule, the stop or its absence, the fill rule (through only, size ≤ the money beyond the level), the latency grid (2 / 4 / 230 ms), fees, the rung in % of the deposit and the cap on rungs filled at once (В-274: position = deposit), the causal coin selector, the months, the null, the reading rule. Never fixed: any per-coin value — those come from the fit.
4. **Months.** Meta-parameters may be looked for on 2025-07 … 2026-05 (not opened here); 2026-06 … 13.11 was opened once at these definitions (seen); **14.11 – 13.12.2026 and forward stay unseen for the final reading.**
5. **Nulls and twins in the same pass.** Driftless bound (equal distances → 50 %, gross 0); the same ladder shifted in time on the same coin-day; the opposite action (the reverse, § 3.5); the price-alone twin of every reaction; control coin-days without the selector.
6. **Reading.** Wins, time-outs and tail fills as separate lines with counts, per month and per coin-day; the worst fill and the worst 5 coin-days by name; the share of the result in the best month and the best 5 coin-days; means and tails, no medians; every cell looked at is counted.
7. **What a fit can fake.** A key that adapts to «returns» can simply learn the coins whose prints jump across a wide spread (§ 3.6: 116 of 251). The key must be built on outcomes the bot could trade.

## 7. The cheapest next counts (step 6 of the brief) — the card's «Next»

1. **Could kill it or open it; ≈ 1 h of an executor + ≈ 15 min on srv** (measured: 2.9 s per coin-day, one niced process; no engine). One more pass of `wick_sample.py` on the same 160 coin-days + 160 new random ones, no stop: (a) the exit armed at fill + 4 ms and + 230 ms, filled by a later print through it — replaces the bound of § 3.3; (b) the notional printed beyond the level inside the sweep = the largest order that would have been filled, per fill, by level — the capacity in $; (c) the last-10 key rebuilt on returns later than L; (d) buy side and sell side as separate lines; (e) a time-shift twin. Opens the pre-registration if the buy-under line stays above zero after fees in ≥ 4 of 6 months with the armed exit AND the money beyond the level is worth trading at his rung; if it is tens of dollars a wick, the object is real and carries no money at his size — say so and go to (3).
2. **How often a causal selector fires**: coin-hours with trailing 60-min range ≥ 10 % and ≥ 30 % per month over all coins (1-min bars `/data/bars/m42`, minutes) → fills a month → the ceiling of § 8 as a count.
3. **Bybit.** The public Bybit trade files for the same months, on srv (В-330), 20 coin-days first: the same pass. Until then no money sentence about his venue.
4. Then the pre-registration of § 6 and an emulation in the engine (§ 8.2).

## 8. The VESSELS row, the ceiling, the engine

### 8.1 The row

| field | content |
|---|---|
| line | a separate line (VESSELS § 3, last paragraph: a strategy that trades the event itself), opened by the owner's word; not a lever of the breakout trade |
| vessel | **wins** = returns to the centre (n, W): 0.68 / 0.54 / 0.41 of the fills × +117 / +217 / +408 bps; **small minuses** = time-outs that ended near the level; **stops** = the tail: time-outs average −252 / −240 / −202 bps, 8 / 5 / 4 % of the fills go ≥ 5 distances against, worst −82 % and −99 % of the rung; **size** = the money that trades beyond the level (not counted) |
| reason | a market order or a liquidation sweeps a thin book past its fair level; the book refills; who pays — the taker who swept (догадка; no feed shows him) |
| size of the move | buy under, exit armed late (bound): +5.3 / +16.8 / +34.7 bps a fill; 60 / 12 / 1.6 such fills per coin-day of the sample |
| ceiling | never-errs bound (returns only, hindsight): 8 d: 2 099 × +217 = +455 thousand bps on 145 coin-days = 31 % of a rung per coin-day; the plain always-fires number beside it: +5.9 a fill = 1.6 % of a rung per coin-day unbounded, −1.5 % with the bound. Three buy rungs together (bound): +84 431 bps on 145 coin-days = 5.8 % of a rung per coin-day → at a rung of 2 % of the deposit and 20 such coin-days a month ≈ +2.3 pp a month (модель on seen data, a side chosen after the look, no size limit; one crash with three rungs filled ≈ −5 % of the deposit). **The count that gives the real ceiling: $ beyond the level per wick × selector firings a month (§ 7.1 b, § 7.2).** |
| opposite direction | the reverse, § 3.5 — counted in the same pass; and exit ↔ hold (no stop against stop, § 3.1 / 3.2) |
| data | the tape for through-fills and reactions; the book for the wick end and the spread; Bybit tape for his venue |
| tail read | § 3.2 |
| stability metric (VESSELS § 7) | monthly net of the buy-under line and its count of negative months: 1 / 1 / 2 of 6 (sums in § 3.3); six months only |

### 8.2 Can the engine emulate virtual limits

The store gives what the emulation needs: event time in ms, price, quantity, taker side, the order of prints inside a ms (`src/breakout/store.rs`; reader in `tools/p42/tk986/ev_tape.py`). Through against touch is decidable; touch fills, queue and our own impact are not.

Pieces that exist: `src/breakout/tick/retest.rs` (`rre = 1`: a maker limit on the tick grid, live from a print + `lat`, filled by the first print strictly through it; `rre = 2`: a taker fill at the first print `lat` after a trigger) · `src/breakout/tick/maker.rs` (`mk_order`, tick from the tape via `ticksize.rs`) · `src/breakout/tick/ladder.rs` (several rungs, one pass over the tape, fixed arrays) · `src/breakout/tick/sim.rs` (`Cursor` over the tape) · `src/breakout/params.rs:256` (`lat_ms`).

Missing, to be written: a signal that is not the hourly level (`src/breakout/tick/sigs.rs` builds breakout signals only) — a rolling centre / deviation band per coin from the tape, integer prices; virtual-fill state per rung with no position; the reaction detectors (rolling notional and taker-share windows); an exit armed at fill + `lat`; the per-coin fill history for the mode table; hundreds of events per coin-day instead of a handful. All of it under the hot-path rules (no allocation per event, event time only, no `f64` for price). The counts of § 7 do not need the engine: the numba pass does a coin-day in 2.9 s.

## 9. Axis lines and owner-rule lines

False positive: the leader by net per fill (16 d, no stop, +48.7 bps, sum +32 253) — best 5 coin-days +44 759 = 139 % of the sum, best month 08.2026 +20 632 = 64 %, months positive 4 of 6, and with instant returns thrown away it is +6.9 (sum +4 582, months 3 of 6); the buy-under 8 d line (+16.8, sum +30 213, bound): best month 08.2026 +10 521 = 35 %, the last quarter (09–11.2026) +14 482 = 48 %, best 5 coin-days 61 % of the unbounded sum, top-10 fills not counted.
False negative: buy under at 4 d earns less per fill (+5.3 against +16.8) and is steadier: 8 680 fills, sum +46 023 (more than 8 d), 80 of 145 coin-days positive, one negative month of 6 (−1 680); the stopped design buys no steadiness: its worst 5 coin-days are −67 148 at 16 d against −28 360 without the stop; the gated lines lose 7–9 bps a fill, not counted for steadiness.
Scope vs owner words: «пусть проверит эту стратегию» → a critic record, a card and the one cheap sample the brief allowed, plus one table for each of his three later sentences; no engine run, no pre-registration, no page.
Speed first: two niced single-process passes on srv, 455 s + 332 s = 13.1 min of the 15 allowed, 2.9 s per coin-day, every later table re-read from stored event rows in seconds; the lever next is 8 processes or a bar prefilter.

## Development

- **What works and why.** A resting buy limit deep under a falling wick on a coin that is already moving: the sweep overshoots a thin book and the price comes back to the 30-s centre in 10 minutes more often than the distance pays against. The deeper the level and the wider the last hour, the more per fill (16 d: −148 → +22 → +39 → +455 bps by trailing range) and the fewer fills.
- **What does not, at these definitions.** A stop inside the wick; shorting rises on pump days; waiting for our three reactions; the whole two-sided ladder at 4 d.
- **Next variants, outsiders included.** (1) § 7.1: armed exit + capacity — first. (2) A faster centre and a short deviation window (seconds): there 2–4 ms may start to matter and the ladder truly follows the price. (3) The exit half-way to the centre and a time-out shorter than 600 s (26 / 18 / 20 % of the fills return within 60 s). (4) «повторяющийся объём» and a spread-state key as reactions — not built. (5) Mode B on a book reaction (bid refill) once a per-event book extractor exists. (6) The reverse at deep levels when no turn is seen for 5 s (+10.3 on 827, +93.9 on 93) and the up-side continuation that the sell-over loss implies. (7) The sell side with a size cap or only after the rise has stalled — the −99 % tail is the whole problem there. (8) The control coins: 16 d on quiet days +15.2 on 70 fills — do not drop it. (9) Bybit tape replay. (10) Per-coin fit proper (§ 6) — the owner's actual idea, not tested by any number above.
- **Not checked.** Size and impact, queue and touch fills, the book, funding, margin for many resting limits, several rungs filled in one crash, order-rate limits, Bybit, the time-shift twin, the top-10 fills, any day from 14.11.2026.


## Reading of pass 2 (17.12.2026; no run — arithmetic on the stored tables only)

Owner words: «как критик вернется - бери в разработку» · «скорее всего без реакций на возврат это будет чудовищно плохо» · «вообще я думаю что надо поискать и те монеты где можно будет заранее выставляться на возврат. а где виртуальными лимитками».

Read: pass 2 on `t3/tk1125-binance-resting-buy-limits` @ 7d76d370e (card section «Pass 2», `kb/task/TK-1125/data/pass2/armed-mk1.4-tk3.5.md`, `ceiling.md`, `hours.md`, `recon.md`, `tools/p42/tk1125/wick_armed.py`) and the Bybit pass on master (`kb/task/TK-1125/bybit/report.md`, `pairs.md`). The question put: is the pre-registration of § 6 on the unseen 14.11 – 13.12 still the next step, or is the object the choice of coin-days (sort keys, «mode A / mode B») first.

Units here: money per fill in % of the notional of one limit and in $ at a 1 000 $ limit (0.01 % = 0.10 $). «Tiny size» = one unit per fill, no capacity cap; line A / line B = the pass-2 size lines (A: size = min(limit, entry capacity), the exit always completes; B: a win is cut to the exit capacity, losses in full). Buy under, exit armed at fill + 4 ms, no stop, fees maker 1.4 / taker 3.5 inside, unless said. Labels: измерено / модель (subtraction or product of measured numbers) / догадка.

### R0. Answer

**Partly: pre-registration stays the next big step, but one count stands before it (≈ 1 h of an executor + ≈ 9 min of srv), and that count is not a sort of coin-days.** FIX for the reading, not for the pass (reconciliation 21 589 of 21 589 fills).

1. **Best working variant first.** A buy limit resting 8 deviations under the centre on a coin whose last-60-minute range is ≥ 10 % at the fill: +0.64 % of the limit per fill at tiny size (6.37 $ per 1 000 $; 908 fills, 79 of 119 coin-days, 5 of 6 months > 0; измерено, day-picked days); at a real 1 000 $ limit between +2.21 $ (line B) and +5.50 $ (line A) a fill. Beside it: 4 deviations +0.20 % (1.98 $; 4 260 fills, 6 of 6 months) but −1.00 $ … +1.35 $ at a 1 000 $ limit — the sign is set by the exit queue; 16 deviations +0.81 % (8.14 $; 109 fills, 4 of 6 months), +2.66 $ … +6.35 $. On the owner's venue the same wicks give the same line on the 20 shared coin-days (8 deviations +0.675 % Binance / +0.624 % Bybit; 60–75 % of fills paired within 1 s, 93–98 % of pairs end the same way), and the 4 ms arming costs nothing there.
2. **What the old / new split is.** Not a failed repeat. It is the coin's STATE at the fill: the fills made while the range was ≥ 10 % carry 107 / 89 / 89 % of the day-picked set's sum (4 / 8 / 16 deviations), and the random set holds 34 such hours against 1 462 (70 / 15 / 2 fills). Random quiet coin-days are the case he already named («это идиотизм»): −0.06 % a fill on both sides. The all-319 headline (+0.031 / +0.195 / +0.218 %) is a mix of two populations with our 159 : 160 weights and answers no question.
3. **The one caveat that changes the decision.** Every in-state number above comes from coin-days picked by their own day total. Those days hold 9.7 in-state hours each; the population holds 2.2 (19 184 hours on 8 721 in-state coin-days, 2026-06 … 13.11, `hours.md`) — the picked days are the 4.4 × long tail, known in advance to keep moving and, by the twin, to drift up. Whether the plus belongs to the state (tradable) or to the pick (not tradable) is **не посчитано**: 70 / 15 / 2 fills on un-picked days. The one unseen month must not be spent to find that out.
4. **Next count and its cost — R3.** The same pass on ≈ 1 000 coin-days drawn uniformly from the coin-days that have ≥ 1 in-state minute and were never opened; ≈ 1 h of an executor + ≈ 9 min of srv (модель: 172 s per 319 coin-days on 4 shards, measured), no engine. Then the pre-registration, with the selector cut it confirms or changes.
5. **Opposite direction — R4.** On the random set the continuation has nothing to take: the level's gross is within ±0.05 % of a limit either way and fees decide (≈ −0.05 … −0.12 % a fill, модель). The continuation with a gross is the up-side on a moving coin: the sell-over limit loses −0.36 % / −0.83 % a fill at 4 / 8 deviations (0 / 1 of 6 months), slowly, over the 10-minute hold — reachable by a taker; same caveat.
6. **His sentence** «скорее всего без реакций на возврат это будет чудовищно плохо»: by count it holds for two of three populations — quiet coins (−0.06 % a fill, 0 of 6 months at 4 deviations, a slow fee bleed) and shorts over rises on a moving coin (−0.36 / −0.83 %, tail −77 … −99 % of a limit) — and not for buys under falls on a moving coin (+0.20 / +0.64 / +0.81 %), under the caveat of item 3.

Two-axis cell: buy under on a moving coin — **a lead: a plus above the time-shift twin on day-picked days, not read on a tradable population** (unclear + class «found after the look»; my earlier «weak true positive» was a label of the mixed set and is withdrawn for it). Limits on any coin-day — a true minus at this definition, both sides. Labels, not closures.

### R1. The split opened (измерено; rows marked модель are subtractions of measured sums)

| population | fills 4 / 8 / 16 d | % of the limit per fill | $ per fill at 1 000 $, tiny size | months > 0 of 6 |
|---|---|---|---|---|
| all 319 coin-days (our mix) | 14 867 / 3 071 / 452 | +0.031 / +0.195 / +0.218 | +0.31 / +1.95 / +2.18 | 5 / 5 / 4 |
| day-picked 159 | 9 540 / 1 973 / 259 | +0.082 / +0.328 / +0.384 | +0.82 / +3.28 / +3.84 | 6 / 5 / 4 |
| random 160 | 5 327 / 1 098 / 193 | −0.062 / −0.042 / −0.005 | −0.62 / −0.42 / −0.05 | 0 / 3 / 5 |
| day-picked, range ≥ 10 % at the fill | 4 260 / 908 / 109 | +0.198 / +0.637 / +0.814 | +1.98 / +6.37 / +8.14 | 6 / 5 / 4 |
| day-picked, range < 10 % (модель) | 5 280 / 1 065 / 150 | −0.011 / +0.064 / +0.072 | −0.11 / +0.64 / +0.72 | not counted |
| random, range ≥ 10 % | 70 / 15 / 2 | +0.095 / +0.896 / no reading | — | no reading |
| random, range < 10 % (модель) | 5 257 / 1 083 / 191 | −0.064 / −0.055 / −0.073 | −0.64 / −0.55 / −0.73 | not counted |

- By range bucket, both sets (< 3 % / 3–10 % / 10–30 % / ≥ 30 %): 4 d −0.064 / +0.001 / +0.164 / +0.338 % (6 155 / 4 343 / 3 537 / 793 fills); 8 d −0.058 / +0.092 / +0.330 / +1.758 % (1 277 / 865 / 722 / 201); 16 d −0.115 / +0.162 / +0.212 / +3.937 % (211 / 130 / 90 / 21). Monotone at three depths; a cut found after the look.
- Size (day-picked, range ≥ 10 %, `ceiling.md`): at a 1 000 $ limit line A +1.35 / +5.50 / +6.35 $ a fill, line B −1.00 / +2.21 / +2.66 $; at a 10 000 $ limit, per 1 000 $ of it: A +0.55 / +2.57 / −0.80 $, B −2.34 / −1.67 / −4.05 $. The object carries about 500–1 000 $ a limit at 8 and 16 deviations; above that the exit capacity (p50 0.6–1.1 thousand $ at the centre) turns every depth negative on line B, and the big sweeps are the big losses.
- The side asymmetry lives only on the day-picked set: buy / sell +0.082 / −0.240, +0.328 / −0.516, +0.384 / +0.316 % there against −0.062 / −0.060, −0.042 / −0.049, −0.005 / +0.008 % on the random set. The time-shift twin (all 319, not split by set) says a long at a random moment beats a short by 0.09 / 0.18 / 0.10 % of a limit on these days — the days' own upward drift; the wick adds +0.067 / +0.239 / +0.053 % to the buy and takes 0.052 / 0.152 % from the sell at 4 / 8 deviations (+0.176 % at 16).
- The last-10 key on reachable returns sorts little (4 d: +0.003 / −0.004 / +0.069 / +0.042 % by bucket) and nothing on the random set (−0.037 / −0.087 / −0.052 / −0.041 %). The coin-day as a unit sorted nothing in pass 1 (first half → second half of the day −0.210 against −0.186 %, stopped design). So «mode A / mode B» by that key is not the object; the state is.
- The ceiling of `ceiling.md` at a 500 $ limit (8 d: +5.4 … +7.7 thousand $ a month = 1 080 … 1 540 % of one limit a month) multiplies a rate per fill measured on day-picked days by the hours of all coins; a number of that size is the mark of an uncounted part (the pick, the exit queue, many coins falling together, capacity and loss moving together). It is not a forecast and is not for the owner before R3.

### R2. Framing check of pass 2 (his / ours)

| in the measure | his / ours | decides? |
|---|---|---|
| «монеты … с высоким натром. очень высоким натром» → trailing 60-min range ≥ 10 % at the fill | his object, our cut (after the look) | yes — the whole plus |
| the 160 random coin-days | ours (my § 7.1) — «any coin-day» is a question he never asked | made the headline a mix |
| the all-319 line and its «5 / 5 / 4 of 6 months» | ours (weights 159 : 160) | yes — it reads as a pass of my § 7.1 gate, which did not name the set |
| day-picked set = top 20 a month by the day's own file size | ours, not causal | yes — the caveat |
| the range tag is read at the fill (`wick_armed.py:175`), so the fall that fills us is inside it (a 16-deviation level is p50 3.6 % from the centre) | ours | for «заранее выставляться»: the state must be known before the fall — a tag lagged 60 s / 600 s is not counted |
| no stop, exit at the centre, time-out 600 s, one fill per rung | his drawing / ours | recorded assumptions, unchanged |
| size = min(limit, printed notional), no queue | ours | line A / line B bracket it |

### R3. The count before the pre-registration (C1)

- **Population:** coin-days with ≥ 1 minute of trailing 60-min range ≥ 10 % (`/data/bars/m42`), 2026-06-01 … 13.11, the 319 opened ones excluded (≈ 8.6 thousand). **Draw:** uniform, month-stratified, fixed seed, ≈ 1 000 coin-days. Not ∝ in-state hours as the card's Next 2 says: that weights the long-state days twice (once by the draw, once by their fill count) and repeats the pick; if it is kept for thrift, each coin-day sum is divided by its draw probability.
- **Pass:** `wick_armed.py` unchanged, L 4 ms (L 230 beside), no stop. Expected (модель: 2.2 h a coin-day × the two measured rates): 4.4–6.4 thousand fills at 4 d, 1.0–1.4 thousand at 8 d, 130–165 at 16 d.
- **Rows:** (a) four vessels per depth and side by range bucket (3–10 / 10–30 / ≥ 30 %), per month, per coin-day, the worst fill and the sum without the best 5 coin-days and the top 10 fills; (b) the tag lagged 60 s and 600 s, and the state's age at the fill (< 10 min / 10–60 min / > 1 h in state); (c) an in-state twin — the same exits entered at a random in-state moment of the same coin-day (the 3 600-s shift leaves the state); (d) money lines A and B at 500 $ and 1 000 $ a limit; (e) the sell side and its reverse with a taker entry at the first print after level + 4 ms; (f) his «а где виртуальными лимитками»: the pass-1 reactions (decay, flip, price-alone twin) as a gated entry by range bucket and side; (g) from stored rows, seconds: the day-picked in-state fills split by the share of the day's prints already printed before the fill (< 50 % / ≥ 50 %), and the twin by set; (h) entry and exit capacity on the 20 Bybit coin-days already on srv.
- **Reading rule, written before the run (labels):** 8 d buy under in state > 0 after fees on line B at 1 000 $, in ≥ 4 of 6 months, above the in-state twin → the pre-registration takes the state as its selector. Plus only at ≥ 30 % or only on line A / 500 $ → the pre-registration of the smaller object (deep levels, 500 $ a limit; 215–380 coin-hours a month at ≥ 30 %). Not above the twin or ≤ 0 → «plus of the day pick, not of the state»: the lead stays, and the work is what of a big day is knowable early (state age, range bucket, sweep in $ against the coin's median print) on 2025-07 … 2026-05; the unseen month stays untouched in all three cases.
- **Then the pre-registration (§ 6) with these changes:** the unit is the fill after the state is known; the mode table is by state bucket and side (rest in advance / virtual / skip), buy side as the line and the sell side as its opposite row; money in lines A and B at the owner's limit; the in-state twin as the null; the Bybit tape for the money lines (instant returns are 3.0 / 4.1 / 10.7 % of returns on Binance and 0.1 / 0 / 0 % on Bybit), the Binance store for the selection.

### R4. The opposite direction

- **Random set (asked).** Fees inside the limit's line are ≈ 0.037–0.043 % a fill, so the level's gross is −0.025 / −0.002 / +0.037 % (buy under) and −0.023 / −0.009 / +0.051 % (sell over) at 4 / 8 / 16 d. The mirror trade (enter with the break, leave at the centre or at 600 s, taker both ways ≈ 0.07 %) nets ≈ −0.045 / −0.07 / −0.11 % and −0.047 / −0.06 / −0.12 % a fill = −0.45 … −1.20 $ per 1 000 $ (модель; entry at the level price, which a taker does not get). On quiet coin-days neither direction has a gross; both pay fees.
- **Moving coin, up-side (day-picked days).** The sell-over limit: −0.359 % (4 234 fills, 0 of 6 months) and −0.830 % (1 115, 1 of 6) at 4 / 8 d; the mirror «buy the break of the upper band» has ≈ +0.25 % / +0.72 % after taker fees = +2.5 / +7.2 $ per 1 000 $ (модель, entry at the level). Unlike the stopped design of pass 1 this is not the 2-ms sweep: arming the exit moves the sell line by 0.07 % at 4 d; the rest is 900 fills × −6.7 % at the 10-minute time-out. At 16 d the rise returns (+0.843 %, 263 fills, 4 of 6 months). His «я думаю что если это получится то мы из этого развернем и обратную стратегию» — it is row (e) of C1, counted in the same pass, not a separate line yet.

### R5. FIX list

- `kb/task/TK-1125.md:5` → title: replace «stays above zero in 5 / 5 / 4 of 6 months on all coin-days» with the state split (range ≥ 10 % at the fill +0.20 / +0.64 / +0.81 % of the limit on day-picked days; quiet coin-days −0.06 %).
- `kb/task/TK-1125.md:55` → Next 1: the gate of my § 7.1 named no set; it is read on in-state fills of un-picked coin-days (C1), not on «all 319».
- `kb/task/TK-1125.md:56` → Next 2: uniform draw over in-state coin-days (or inverse-probability weights), ≈ 1 000 coin-days, rows (a)–(h) of R3 and the reading rule above.
- `kb/task/TK-1125.md:47`, `kb/task/TK-1125/data/pass2/ceiling.md:3` → add «rate per fill from days picked by their own total; not a forecast».
- `kb/task/TK-1125.md:59` → the pre-registration follows C1; Bybit capacity (row h) before any money sentence about his venue.
- Owner-facing money: % of the limit and $ per 1 000 $ limit.

### R6. Axis lines and owner-rule lines (this reading)

False positive: the leader (8 d buy under, range ≥ 10 %, day-picked: +57 846 units of 0.01 % = 578 % of one limit over 908 fills) — best month 08.2026 43 % of the sum, last quarter 09–11.2026 38 %, the ≥ 30 % bucket 22 % of the fills and 60 % of the sum (both sets), best 5 coin-days 53 % (all 8 d buy under), top-10 fills not counted; 100 % of it sits on days picked by their own total (un-picked: 15 fills).
False negative: 4 d buy under in state earns +0.198 % a fill against +0.637 % and is steadier — 6 of 6 months, 4 260 fills, a larger sum (146 % of the 8 d sum), 80 of 124 coin-days — and loses on size (−1.00 … +1.35 $ a fill at a 1 000 $ limit against +2.21 … +5.50 $); 16 d on random days is > 0 in 5 of 6 months with −0.005 % a fill (one month, 35 fills, carries the minus); 16 d sell over in state +0.843 % (263 fills, 4 of 6 months) lives on the side that loses at 4–8 d.
Scope vs owner words: «как критик вернется - бери в разработку» → one reading of the two passes for the next step; no run, no table from srv, no pre-registration text, no page.
Speed first: n/a — nothing ran; pass 2 took 172 s for 319 coin-days on 4 shards against 787 s for the two runs of pass 1 (159 + 145 coin-days, one process), and C1 is sized on that rate (≈ 9 min for 1 000 coin-days).

### Development (after pass 2)

- **What works and why.** Buy limits resting under falls of a coin that is already moving, 8 deviations deep, about 500–1 000 $ a limit: the fall overshoots and comes back to the 30-s centre within 10 minutes; the wick adds +0.24 % of a limit over a random-moment long on the same days, and Bybit shows the same wicks with no instant-return artefact. Why it may be less: the days were picked by their own total.
- **What does not carry at these definitions.** Any coin-day (−0.06 % a fill, both sides); shorts over rises at 4–8 deviations on a moving coin; size above the exit capacity; the last-10 key as a mode switch.
- **Next variants, outsiders included.** (1) C1 — first. (2) The state as the mode table of his last sentence: ≥ 10 % → rest in advance; 3–10 % → deep levels only (+0.09 / +0.16 % at 8 / 16 d) or virtual; < 3 % → skip; the up-side → virtual or the reverse. (3) The exit in steps or half-way to the centre — the exit queue is the thin side at 4 d. (4) 4 d as the steady line at 500 $ a limit. (5) The reverse on the up-side at 4–8 d and the return at 16 d on the same coins. (6) A lagged state and the state's age — whether «заранее» is possible at all. (7) The ≥ 30 % bucket as a small separate object (215–380 coin-hours a month). (8) A faster centre, «повторяющийся объём», the book reaction — still not built. (9) The per-coin fit of § 6 — still his actual idea, still not tested.
- **Not checked.** The state on un-picked days; the twin by set and in state; a lagged tag; reactions by state; Bybit capacity and Bybit beyond 20 coin-days; several limits filled in one market-wide fall; queue, impact, funding, margin; the top-10 fills; any day from 14.11.2026.

## Reading of pass 3 (17.12.2026; a read-only count on the stored pass-3 and pass-2 events, no tape, no new fills)

Owner words: «как критик вернется - бери в разработку» · «вообще я думаю что надо поискать и те монеты где можно будет заранее выставляться на возврат. а где виртуальными лимитками».

Read: pass 3 on `t3/tk1125-unpicked-count` @ 1f0d7238f (card section «Pass 3», `kb/task/TK-1125/data/pass3/unpicked-mk1.4-tk3.5.md` §§ 1–11, `draw.json`, `recon.txt`, `tools/p42/tk1125/unpicked.py`). The pass-3 report prints the concentration as shares, not as names, so one count was made here: `tools/p42/tk1125/critic_pass3.py` on the stored events `/data/tk1125/out-unp` (1 000 un-picked coin-days) and `/data/tk1125/out-armed` (pass 2), output `kb/task/TK-1125/data/pass3/critic-reading.txt` (the pass-2 re-read is quoted in P1.5). Same units as R0: % of the notional of one limit per fill, $ at a limit of X $; line A / line B as in pass 2; L 4 ms, exit armed, no stop, fees maker 1.4 / taker 3.5 inside. Intervals: 90 % percentile bootstrap, 4 000 resamples; the unit is named. Labels: измерено / модель / догадка.

Questions put: (1) does the gate of § 6 / R3 hold, given the concentration, the interval method and the uncounted rows; (2) what goes into the pre-registration for 14.11 – 13.12, or which count comes first.

### P0. Answer

**Partly — FIX for the reading and the card, not for the pass** (draw uniform, reconciliation 8 of 8, the R3 rule decided by code as written → branch 2; that decision is right by the letter).

1. **What does not hold: the thesis cell as a state effect.** 8 d buy under, range ≥ 10 % at the fill: +0.422 % a fill, 1 256 fills. 48 % of its sum is ONE coin-day, AKEUSDT 18.07.2026 (82 fills, 78 wins, +254.7 % of one limit), and on that coin-day the time-shift twin earns the same (+247.8 %): a long entered an hour away with the same exits wins as often, so the wick adds +7 of +255 there. Another 18 % is USUSDT 22.08 (25 fills, 25 wins, +97.1 %; twin −35.7 % — a real wick day). Without the best 1 / 2 / 5 / 10 coin-days: +0.235 / +0.155 / +0.101 / +0.022 %. The 10–30 % bucket — 1 164 of the 1 256 fills — is +0.339 % with those two coin-days and +0.041 % without them (−0.019 % without the best 5). The last three months (09 – 13.11): −0.007 % a fill [−0.276, +0.250], 559 fills; the first three: +0.767 % [+0.253, +1.257].
2. **What holds: the ≥ 30 % part.** 8 d buy under, range ≥ 30 % at the fill: +1.474 % [+0.78, +2.26], 92 fills on 55 coin-days, 47 coins, 44 calendar dates; no coin-day above 13 % of the sum; 5 of 6 months; time-shift twin −0.365 %; line B at 1 000 $ +8.37 $ [+1.83, +16.31], 5 of 6 months. It repeats the pass-2 bucket (+1.758 %, 201 fills, R1) on coin-days nobody picked — the one cell of this task with a replication. With the state known 60 s BEFORE the fill: 82 fills, +1.091 % [+0.43, +1.80], 5 of 6 months, line B at 500 $ +3.19 $ [+0.22, +6.59]; 600 s before: 86 fills, +0.786 % [+0.20, +1.48].
3. **Best working variant, found in this reading (after the look — a lead, not a result).** The plus sorts by the level's own distance from the centre in % of price — a number known before the fill — in every state: buy under, level ≥ 4 % away, all rungs, any state: **+1.416 % a fill [+0.82, +2.03], 540 fills, 6 of 6 months, best coin-day 19 %, time-shift twin −0.03 %; line B +3.06 $ a fill at a 500 $ limit [+1.27, +4.76] and +4.01 $ at 1 000 $ [+0.71, +7.24], 6 of 6 months at every size 100 … 1 000 $; last three months +0.746 % [+0.23, +1.28]**. Levels nearer than 2 % are below zero in every state (−0.01 … −0.22 %, 60 thousand fills) but one small cell (1–2 % at range ≥ 30 %: +0.29 %, 165 fills, 91 % of it one coin-day). Re-read on the stored pass-2 events, where this cut had not been looked at: day-picked 159 coin-days +0.797 % [+0.21, +1.34], 671 fills, 5 of 6 months, line B +1.66 $ at 500 $. His «свечи с очень длинными шпилями» is this number more directly than the 60-min range is.
4. **The one caveat that changes the decision.** The 4 % cut was picked by me from 5 depth buckets × 4 states × 2 sides after seeing them, on the same 1 000 coin-days. The unseen month must not be spent on choosing between three cells (state ≥ 10 %, state ≥ 30 %, depth ≥ 4 %) when 7 575 coin-days of the seen months were never opened and cost ≈ 20 min of srv.
5. **So: one count first (P2, «pass 4»), then the pre-registration (P3).** The protocol text can be written in parallel; pass 4 fills two fields of it (the selector and the size).

Two-axis cells (labels, not closures): 8 d in state ≥ 10 % — **framed (our cut): a lead carried by two coin-days**, not distinguishable from zero in its 10–30 % part without them; the ≥ 30 % cell — **true plus at small n on seen months, replicated once**; level ≥ 4 % from the centre — **lead, found after the look, re-read once on other coin-days of the same months**.

### P1. Question 1 — the gate, opened

**P1.1 The sum by name (8 d buy under, range ≥ 10 % at the fill; измерено).**

| coin-day | fills | sum, % of one limit | share | wins / small / big | time-shift twin sum | in-state hours ≥ 10 % | day range |
|---|---|---|---|---|---|---|---|
| AKEUSDT 18.07 | 82 | +254.7 | 48 % | 78 / 3 / 1 | +247.8 | 14.5 | 53.7 % |
| USUSDT 22.08 | 25 | +97.1 | 18 % | 25 / 0 / 0 | −35.7 | 2.1 | 28.5 % |
| BRUSDT 19.10 | 16 | +23.8 | 4 % | 14 / 1 / 1 | +3.7 | 5.6 | 69.1 % |
| SIRENUSDT 14.06 | 18 | +21.7 | 4 % | 10 / 6 / 2 | +10.7 | 16.9 | 270.3 % |
| BTRUSDT 22.10 | 6 | +20.9 | 4 % | 5 / 1 / 0 | −2.6 | 3.0 | 57.8 % |
| worst: MAGMAUSDT 24.10 | 2 | −37.6 | | | | 8.1 | |
| worst: FOLKSUSDT 23.09 | 10 | −34.5 | | | | 4.6 | |

- By calendar date: 152 dates with a fill, the best 5 dates = 95 % of the sum (18.07 +252, 22.08 +157 — several coins in one market-wide fall). By coin: 211 coins, the best 5 = 85 %.
- AKEUSDT 18.07 is a 14.5-hour in-state day; the population mean is 1.9. It is the day pick's own kind of day (R0 item 3), met once in a uniform draw. Without it the 64 coin-days with ≥ 6 in-state hours read +0.070 % a fill (391 fills); the coin-days under 6 hours +0.317 % (783 fills; +0.20 % without USUSDT 22.08). The card's sentence «about two thirds of the day-picked 8 d value … belongs to the state, not to the pick» does not follow: without that one day the un-picked value is +0.235 %, 37 % of the day-picked +0.637 %.
- AKEUSDT's fills sit in the lowest bucket of the pass-2 last-10 key (67 of 82 at < 0.5, 15 with no history): at L 0 most of its returns come within 4 ms — the class of § 3.6 / § 6.7, a tape that jumps between the level and the centre. Whether that is a book one can rest in is **не посчитано** (the book, or the Bybit tape of the same coin-day; on the 20 shared coin-days Bybit had 0.1 % instant returns against 3–10 % on Binance).
- Pushed the other way: trimming only the best days is a one-sided cut. Without the best 5 AND the worst 5 coin-days the cell reads +0.221 %, and it stays +0.22 … +0.25 % for 1 … 20 trimmed from each end; 287 of 442 coin-days are positive. The body is positive at tiny size; it is not positive at a size: line B without the best 5 coin-days +0.03 $ a fill at 100 $, −0.06 at 200 $, −0.63 at 500 $, −1.99 at 1 000 $.
- By month, all | without the best 5 coin-days (% of one limit): +95 | +73 · +263 | +8 · +176 | +79 · −12 | −12 · +9 | −36 · −0.6 | −0.6 → 4 of 6 | 3 of 6. Both sides and all depths share the shape: 8 d both sides +0.674 % in 06–08 against −0.055 % in 09–11 (1 208 / 1 006 fills); 4 d both sides +0.106 / −0.107 %.
- 16 d buy under in state (+1.404 %, 254 fills): the same two coin-days hold 66 % (AKEUSDT 38 %, USUSDT 28 %); without them +0.555 %; last three months +0.130 % [−0.84, +1.04].

**P1.2 The interval method.** The unit is not the weak point: resampling coin-days gives [+0.102, +0.766], calendar dates [+0.057, +0.801] (163 dates), coins [+0.094, +0.763] (370 coins) — измерено. The weak point is what the interval answers. With one coin-day at 48 % of the sum, a resample holds that day 0, 1, 2 … times, and the lower end is simply the reading without it; the interval takes the frequency of such a day (1 in 1 000) from a single case. «> 0 in 99 % of resamples» is true for the mean of a population that contains such a day and says nothing on whether the plus is the state. As a measurement the interval stays; as a gate it cannot stand alone — the gate needs the share of the best coin-day and the halves of the window beside it (P2, P3).

**P1.3 Size.** Line B, 8 d in state, $ a fill [90 %, coin-days]: 100 $ +0.27 [+0.01, +0.55] · 200 $ +0.33 [−0.14, +0.79] · 300 $ +0.29 [−0.36, +0.94] · 500 $ +0.12 [−0.89, +1.08] · 1 000 $ −0.73 [−2.58, +1.06]; 3 / 3 / 3 / 3 / 2 of 6 months. The card's «the size at which the exit queue allows the plus is about 500 $» → by count the line is not distinguishable from zero from 200 $ up and carries ≈ 0.3 $ a fill at 100–300 $.

**P1.4 The uncounted rows of R3.** (c) the in-state twin — still needed, for the ≥ 10 % cell above all (its time-shift twin is +0.204 %, of which +0.197 % is AKEUSDT: without that day the twin is +0.007 % and real − twin +0.228 %); for the ≥ 30 % and the depth cells the time-shift twin is ≤ 0 (−0.365 %, −0.03 %), so the row can lower them, not remove the sign — догадка until counted; it goes into pass 4, which reads the tape anyway. (g) the share-of-the-day's-prints split — it was a way to ask the pick question on the day-picked set; the uniform draw asks it directly, the row is dropped. (h) Bybit capacity — unchanged: before any money sentence about his venue; a line of P3.

**P1.5 The depth in % (found here, after the look; измерено).** Buy under, all rungs, by the level's distance from the centre × the range 60 s before the fill (fills in brackets):

| level from the centre | range < 3 % | 3–10 % | 10–30 % | ≥ 30 % | all four columns, un-picked | day-picked (pass-2 events) |
|---|---|---|---|---|---|---|
| < 1 % | −0.083 (29 965) | −0.097 (19 878) | −0.062 (2 187) | −0.180 (59) | −0.09 | +0.029 (5 401) |
| 1–2 % | −0.222 (881) | −0.139 (4 709) | −0.010 (2 377) | +0.289 (165) | −0.10 | +0.064 (3 697) |
| 2–4 % | +0.039 (114) | +0.172 (1 129) | +0.009 (1 052) | +0.582 (162) | +0.12 | +0.300 (2 003) |
| 4–8 % | +1.334 (17) | +1.720 (185) | +1.201 (190) | +1.510 (91) | +1.46 | +0.572 (592) |
| ≥ 8 % | — | +4.407 (16) | −0.617 (24) | +0.152 (17) | +1.02 | +2.477 (79) |

- ≥ 4 %, un-picked: 540 fills, +1.416 % [+0.82, +2.03] by coin-day, [+0.64, +2.18] by date; months +108 / +234 / +277 / +51 / +90 / +5 (% of one limit), 6 of 6, and 6 of 6 without the best 5 coin-days (+55 / +86 / +86 / +51 / +90 / +5); best coin-day 19 % (AKEUSDT), best 5 dates 72 % (22.08 alone 33 %); without the best 5 coin-days +0.829 %; first / last three months +1.795 / +0.746 %. Money, $ a fill, line A | line B: 100 $ +1.28 | +0.99 · 500 $ +5.62 | +3.06 [+1.27, +4.76] · 1 000 $ +9.90 | +4.01 [+0.71, +7.24].
- ≥ 3 %: 1 247 fills, +0.866 %, but +0.172 % without the best 5 coin-days and line B at 500 $ in 3 of 6 months; ≥ 2 %: 2 997 fills, +0.356 %, last three months +0.090 %. The step is between 2–4 % and 4–8 %.
- Day-picked events (cut not looked at there before): ≥ 4 % 671 fills, +0.797 % [+0.21, +1.34], 5 of 6 months, best coin-day 17 %, line B +1.66 $ at 500 $ and +1.50 $ at 1 000 $, last three months +1.440 %; there the state still sorts inside the depth (≥ 4 % at range 3–10 / 10–30 / ≥ 30 %: −0.185 / +0.281 / +1.378 %, 46 / 290 / 335 fills). Random 160 coin-days: 9 fills ≥ 4 % — quiet days do not reach such levels.
- Sell over, ≥ 4 %: un-picked +0.882 % [+0.23, +1.54], 4 of 6 months, last three months +0.081 %; day-picked +0.005 %, 2 of 6. It does not repeat — the long side only.
- Size of the object (модель: 540 fills per 1 000 coin-days × 8 575 coin-days over 5.45 months ≈ 850 fills a month; × line B at 500 $): ≈ 2.6 thousand $ a month [1.1, 4.1] at a 500 $ limit. Found after the look, Binance tape, capacity = printed notional, no queue, limits filled at once not capped (22.08 holds a third of the sum) — a scale, not a forecast, and not for the owner before pass 4.
- The coin's own history (pass-2 last-10 key, L 4 ms), 8 d buy under in state without AKEUSDT 18.07: no history +0.143 % (824) · < 0.5 +0.166 % (125) · 0.5–0.8 +0.533 % (160) · ≥ 0.8 +0.801 % (65); at 4 d flat (−0.18 / 0.00 / −0.06 / −0.02 %). A slope at 8 d only, 225 fills in the upper two buckets — a description for the «virtual» row, nothing more.

**P1.6 The gate, in one line.** R3 branch 1 is not met by its own cell (line B at 1 000 $ −0.73 $, 2 of 6 months) and branch 2 is — but its object in the card («deep levels in state ≥ 10 %, ≈ 500 $ a limit») is wider than what the counts carry. What carries is the ≥ 30 % state (replicated) and, behind it, the depth of the level in % (a lead). The pre-registration is not opened on «8 d in state ≥ 10 %».

### P2. The count first: pass 4 (≈ 1 h of an executor + ≈ 20 min of srv, no engine)

- **Coin-days:** all 7 575 in-state coin-days of 2026-06-01 … 13.11 that the seed-1127 draw left (8 575 − 1 000), no new draw — never opened, same months. Beside it a control: 1 000 coin-days drawn uniformly from the coin-days with NO in-state minute (do levels ≥ 4 % get hit there at all). Time (модель from 161 s per 1 000 coin-days on 8 shards, measured): ≈ 20 min + ≈ 3 min.
- **Pass 4b, the time axis (≈ 6 min of srv):** the tick store begins 2025-12-12 (measured by `ls`, BTCUSDT; § 6.4's «2025-07» was wrong), so 2025-12-12 … 2026-05-31 gives 5.6 never-opened months: 2 000 coin-days drawn uniformly from the in-state population of those months. It answers the one thing pass 4 cannot — whether +0.77 % in 06–08 against −0.01 % in 09–11 is a decay or two samples of noise.
- **Code:** `unpicked.run` unchanged (columns X hold the lagged tags), plus the in-state twin (R3 row c: the same exits entered at a random in-state moment of the same coin-day) and the twin at a random moment whose level would be ≥ 4 % from the centre; the cells of `critic_pass3.py`; § 4 of the report prints the best and the worst 5 coin-days by name with their twins and the shares by calendar date.
- **Three cells, fixed now (trial counter 3; everything else is description):** D = buy under, every rung whose level is ≥ 4 % from the centre at the fill, any state · S = buy under 8 d, range ≥ 30 % 60 s before the fill · W = buy under 8 d, range ≥ 10 % at the fill (the thesis cell of pass 3).
- **Reading rule, written before the run (labels):** a cell «holds» when all four are true — net a fill > 0 with the lower end of the 90 % coin-day interval > 0; line B at 500 $ > 0 in ≥ 4 of 6 months; the last three months > 0; real above its in-state twin. Holds → a «rest in advance» row of the pre-registration. Positive, but the last three months ≤ 0 or not above the twin → a «virtual» row (kept, gated, described — not rested in advance). ≤ 0 → out of the table at this definition (true minus at this size and definition), the lead and its numbers stay in the card.
- **What the bar sees (модель: interval width of this reading ÷ √7.575; 80 % power at a 5 % one-sided error = 2.5 standard errors):** D ≥ +0.33 % a fill (≈ 4 100 fills expected), S ≥ +0.37 % (≈ 620), W ≥ +0.18 % (≈ 9 500). Pass 3 read +1.42 / +1.09 / +0.42 %; W without its two coin-days +0.16 % — below the bar, which is the honest state of that cell.
- **Limits of pass 4:** same calendar months as pass 3 — it tests coin-days, not time; 22.08 and 18.07 will show again on other coins. Time is pass 4b and then the unseen window.

### P3. Question 2 — the pre-registration for 14.11 – 13.12.2026 (Chronicle, `chron.py psec add --prereg`; written while pass 4 runs, registered after it, before any outcome of the window is opened — fill counts included)

| field | content |
|---|---|
| object | resting buy limits under a fall, exit on the return; the unit is the fill; the selector is known before the fill |
| coin-days | every coin-day of the 639-coin universe in 14.11 – 13.12.2026, no pick and no draw (≈ 19 thousand; ≈ 50 min of srv on 8 shards, модель); the tick store holds the window to 13.12 (measured by `ls`), the state is computed from the tape, so no bars are needed |
| selector, deciding cell | the cell that «holds» in pass 4; if D and S both hold — D (levels ≥ 4 % from the centre, rungs 4 / 8 / 16 d, any state; nearer rungs are not placed), S as the second row; if only S — S; if neither — no registration on this object, P4 |
| mode table (his «заранее … а где виртуальными») | rest in advance: levels ≥ 4 % · virtual (real order only after the gate): levels 2–4 % gated by range ≥ 30 % 60 s before, and by the coin's own last-10 key ≥ 0.5 — two described rows · skip: levels < 2 % (un-picked −0.09 / −0.10 %; day-picked +0.03 / +0.06 % at tiny size and line B below zero) · the up-side: not placed; reported as the opposite row |
| fills and exit | as passes 2–3, unchanged: strict through-print, one fill per rung at a time, exit = maker limit at the centre armed at fill + L, no stop, time-out 600 s by taker; the stop is the owner's open question (card), a stopped variant is a described row, not the cell |
| latency | 4 ms; 2 ms and 230 ms beside |
| fees | maker 1.4 / taker 3.5 bps a side (the card's main line); 2 / 5.5 beside |
| money | line B at a 500 $ limit (size = min(500 $, entry capacity, exit capacity for wins), losses in full); line A, 100 $ and 1 000 $ beside; the largest number of limits open at once and their sum in $ (В-274) |
| venue | the Binance store decides (the only reconciled pipeline); the Bybit tape of the same coin-days is a required companion line (row h: entry and exit capacity there) — a different sign is the label «venue split» and no money sentence about Bybit |
| null and opposite | the in-state / same-depth twin; the continuation with a taker entry on the same fills |
| **the number that decides** | **net $ a fill on line B at a 500 $ limit in the deciding cell, with its 90 % interval over coin-days (the interval over calendar dates beside)** |
| outcome 1 | lower end > 0 → «true plus on unseen days at 500 $ a limit» → the engine emulation of § 8.2 and a forward shadow on Bybit; the money question goes to the owner with lines A / B |
| outcome 2 | point > 0, interval covers 0 → «not distinguishable in one month (the bar sees ≥ X $)»; the same protocol reads again at 60 and 90 days of new data, nothing else changes — written in advance, so it is not a second try |
| outcome 3 | point ≤ 0 → «the plus of the seen months did not carry into the month»; the lead stays with its pass-3 / pass-4 numbers; next is what changed (fills a day, the depth distribution, the 5 worst coin-days by name) — no new cut on this window |
| report lines | wins / small / big losses with counts; by week and by calendar date; the best 5 and the worst 5 coin-days by name with their twins; the share of the best coin-day and of the best date; top-10 fills; the worst fill; the D × state table; cells S and W as rows; no medians; trial counter = 1 |
| not in it | the per-coin fit of § 6 (predict, then update) — still his actual idea, still without an algorithm; it enters as its own protocol when one is written |

What the bar of the window can see (модель: normal approximation from the pass-3 interval of cell D on line B at 500 $, one standard error ≈ 1.06 $ per 1 000 in-state coin-days; the window holds ≈ 1 000–1 600 of them): outcome 1 needs ≈ +2.1 … +2.6 $ a fill for an 80 % chance; if the truth is the pass-3 value (+3.06 $) outcome 1 comes in ≈ 90 % of cases, if it is half of that (the rate of the last three months) in ≈ 45 %. So outcome 2 is a likely honest result of one month, and the 60 / 90-day rule is part of the protocol, not an afterthought.

### P4. If pass 4 holds none of the three

The object «limits resting in advance» is then not registered at these definitions; what stays measured: the ≥ 30 % cell of passes 2–3 and the depth table as leads. The work goes to the «virtual» side of his sentence (the real order only after the coin showed returns: the last-10 slope at 8 d, the fall-made-the-state fills — 97 fills, +1.645 %, 5 of 6 months — and a reaction gate by depth bucket), on 2025-12 … 2026-05; the unseen window stays untouched.

### P5. Framing check of pass 3 (his / ours)

| in the measure | his / ours | decides? |
|---|---|---|
| «монеты … с очень высоким натром» → trailing 60-min range ≥ 10 % at the fill | his object, our cut | yes for the thesis cell; after this reading the cut is no longer the best sorter |
| «свечи с очень длинными шпилями» → level ≥ 4 % from the 30-s centre | his words, our number (picked after the look from 5 buckets) | yes — the lead of P1.5; pass 4 tests it |
| 8 deviations as the one thesis cell | ours (the pass-2 leader) | yes — it put the two coin-days into the headline |
| line B at 1 000 $ as the gate size (my R3) | ours; he named no size (the card's open question) | yes — branch 1 against branch 2 |
| population = coin-days with ≥ 1 in-state minute by the bars | ours (thrift of the run) | no for the cells in state; hides whether deep levels are hit elsewhere → the control draw of P2, all coin-days in P3 |
| the tag read at the fill (previous 100-ms bin) | ours | for «заранее»: the lagged tag is the one a resting order can use — S is defined on it |
| interval = percentile bootstrap over coin-days | ours | reads «> 0» with one coin-day at 48 % (P1.2) |
| no stop, exit at the centre, time-out 600 s, one fill per rung | his drawing / ours | recorded assumptions, unchanged |
| mode table of the card's Next 4 («≥ 10 % rest in advance at 8 / 16 d») | ours | not carried by the counts for 10–30 % → P3 |

### P6. FIX list

- `kb/task/TK-1125.md:5`, `:24` → after the un-picked 8 d number add: 48 % of its sum is one coin-day (AKEUSDT 18.07, its time-shift twin earns the same), 18 % another; without the two +0.16 %; the ≥ 30 % cell +1.47 % (92 fills) is the part that repeats pass 2.
- `kb/task/TK-1125.md:81` → the object of branch 2 is «range ≥ 30 % known 60 s in advance (82 fills, +1.09 %)» and the depth lead, not «deep levels in state ≥ 10 %».
- `kb/task/TK-1125.md:83` → «about 500 $» → line B is not distinguishable from zero from 200 $ up for 8 d in state (P1.3).
- `kb/task/TK-1125.md:85` → drop «about two thirds of the day-picked 8 d value … belongs to the state, not to the pick»; put the split of P0 items 1–3; the mode table by the level's distance.
- `kb/task/TK-1125.md:132` → Next 2 = pass 4 and 4b of P2 (rows c and h inside; row g dropped).
- `kb/task/TK-1125.md:134` → Next 4 = the pre-registration of P3 after pass 4; the deciding cell is not «8 d in state ≥ 10 %».
- `tools/p42/tk1125/unpicked.py:310` → § 4 prints the best / worst 5 coin-days by name with twins and the shares by calendar date (§ 6 item 6 of this record asked for names).
- `docs/research/reviews/tk1125-turbo-critic-2026-12-17.md:189` (§ 6 item 4, mine) → the store begins 2025-12-12, not 2025-07.

### P7. Axis lines and owner-rule lines (this reading)

False positive: the leader of pass 3 (8 d buy under, range ≥ 10 %, un-picked: +530 % of one limit over 1 256 fills) — last quarter 09 – 13.11.2026 −0.8 % of the sum (−4.1 over 559 fills), best month 07.2026 50 %, best coin-day 48 % (its twin earns the same), best 5 coin-days 79 %, best 5 calendar dates 95 %, top-10 fills 20 %. The lead of this reading (level ≥ 4 %, +765 % over 540 fills) — last quarter 19 %, best month 36 %, best coin-day 19 %, best 5 coin-days ≈ 51 % (модель from +0.829 % without them), best 5 dates 72 %, top-10 fills not counted; 100 % of it is a cut found after the look.
False negative: 8 d at range ≥ 30 % earns a quarter of the leader's sum (+136 % against +530 %) and is steadier on every vessel line — 5 of 6 months against 4, big losses 8 of 92 fills (9 %) against 175 of 1 256 (14 %), no coin-day above 13 %, line B > 0 at every size in 5 of 6 months against 2–3; 4 d at ≥ 30 % (+0.395 %, 415 fills, 5 of 6 months) is positive where 4 d in state is −0.032 %, and loses on size (line B −0.84 $ at 1 000 $); 8 d sell over in state has the same body as the buy side (+0.249 % without the best and worst 5 coin-days against +0.221 %) with 3 of 6 months and no repeat on day-picked days (−0.830 %).
Scope vs owner words: «как критик вернется - бери в разработку» → one reading, one read-only count on stored events (the names the report did not print, the depth table), the spec of the next count and the content of the pre-registration; no tape run, no registration, no page, no card edit.
Speed first: four passes of `critic_pass3.py` over the stored events, each under 100 s on srv (niced, no tape); pass 3 itself ran 161 s on 8 shards against the base 172 s for 319 coin-days on 4; pass 4 is sized on that rate (≈ 20 min for 7 575 coin-days).

### Development (after pass 3)

- **What works and why.** Buy limits far under the centre — a level ≥ 4 % of price away, or a coin already ≥ 30 % in range — on any coin-day of the population: a fall that deep overshoots and comes back to the 30-s centre inside 10 minutes; +1.4 … +1.5 % of the limit a fill at tiny size, line B positive up to 1 000 $ a limit, in every month of six, and the same on day-picked days (+0.80 %). The depth is known before the fill, so this is the «заранее выставляться» half of his sentence. Why it may be less: the 4 % cut is one look old; all months are seen; a third of the sum is one date; capacity and the exit queue are a model; nothing on Bybit beyond 20 coin-days.
- **What does not carry at these definitions.** 8 d in state 10–30 % without two coin-days (+0.04 %); every level nearer than 2 % in every state; 4 d in state; shorts over rises (no repeat between the sets); the continuation on the same fills (5 of 6 cells below zero); size above ≈ 200 $ a limit for the wide cell.
- **Next variants, outsiders included.** (1) Pass 4 and 4b — first. (2) The grid defined in % of price beside deviations: rungs at 4 / 6 / 8 % under the centre (his «лимиток может быть сколько угодно много»). (3) The AKEUSDT kind of day as its own object — 78 of 82 wins, both sides, returns inside 4 ms: a wide-spread saw; is it a book one can rest in (the book, Bybit), and can the first fills of a day tell it — his «алгоритмические высеры одноразовые … адаптироваться к ним в моменте». (4) The «virtual» rows: the last-10 slope at 8 d, the fall-made-the-state fills, reactions by depth bucket. (5) Levels 2–4 % at range ≥ 30 % (+0.582 %, 162 fills) as the nearer rung of the same grid. (6) The exit in steps for the wide cell, where line B loses from 200 $. (7) Shorts ≥ 4 % over a rise on un-picked days (+0.88 %, 4 of 6 months) — alive on one set only. (8) Limits filled at once on a market-wide date: a cap and its cost. (9) The per-coin fit of § 6 — still not tested.
- **Not checked.** The in-state and same-depth twins; pass 4 / 4b; the worst fill and top-10 fills of the depth cell; the lagged tag at ≥ 30 % beyond 60 / 600 s; Bybit capacity and Bybit beyond 20 coin-days; queue, impact, funding, margin; the book; any day from 14.11.2026.

## Reading of pass 4 (17.12.2026; a read-only count on the stored events of passes 4, 3 and 2 — no tape, no new fills)

Owner words: «как критик вернется - бери в разработку» · «вообще я думаю что надо поискать и те монеты где можно будет заранее выставляться на возврат. а где виртуальными лимитками» · «скорее всего без реакций на возврат это будет чудовищно плохо».

Read: pass 4 on `t3/tk1125-pass4` @ d4abc86b2 (card section «Pass 4», State, Next; `kb/task/TK-1125/data/pass4/pass4-mk1.4-tk3.5.md` §§ 1–8; `tools/p42/tk1125/pass4.py`, `wick_armed.py`). One count was made here: `tools/p42/tk1125/critic_pass4.py` on `/data/tk1125/out-p4` (sets a, b), `/data/tk1125/out-unp` (pass 3) and `/data/tk1125/out-armed` (pass 2); outputs `kb/task/TK-1125/data/pass4/critic-reading.txt`, `critic-reading-p3.txt`, `critic-reading-p2.txt`. Units as before: % of the notional of one limit per fill, L 4 ms, exit armed, no stop, fees maker 1.4 / taker 3.5 inside; line B at a 500 $ limit; intervals = 90 % percentile bootstrap over the coin-days of the set, 2 000 resamples. Labels: измерено / модель / догадка. Every split of this section was made after the look: a description and a lead, not a trial of the three cells.

Questions put: (1) register D on 14.11 – 13.12 as a «virtual» row, register nothing, or a different object — and the number that decides; (2) the development paths ranked by ceiling × chance against his three sentences, the next count for the first one, its size and its srv cost.

### Q0. Answer

**FIX — a different object, and one count before the window.** The pass is clean as run (draw, reconciliation 16 of 16, the rule decided by code as written). What does not stand is the sentence read off it — «no cell holds».

1. **The number that decides (измерено).** The line «L 4 ms» is not «one fill per rung at a time». The fill code re-arms a rung on the first-passage (L 0) outcome (`wick_armed.py:5`), so at L 4 ms the same rung is filled again while its earlier position is still open. In cell D on set a that is **698 of 4 368 fills (16 %) on 73 coin-days: −4.209 % a fill, −2 938 % of one limit — against the cell's whole sum of +2 074 %**. Up to 146 positions of the cell are open at once on one coin-day (148 over the set, 22.08.2026); the line «the largest number of limits open at once» that P3 asks for (В-274) is not in the report. The same holds for the other two cells: W — 770 stacked fills −3.646 %, the other 8 415 **+0.297 % [+0.221, +0.374], 6 of 6 months**; S — 98 stacked −6.984 %, the other 641 **+0.649 % [+0.148, +1.180], 5 of 6 months**.
2. **Cell D with the rung free (the tool's own rule taken at the latency of the line), four samples:**

| D, same rung free at L 4 ms | fills | net / fill [90 %] | months > 0 | last three months | best coin-day / month / top-10 fills | line B at 500 $ (months > 0) | real − same-depth twin |
|---|---|---|---|---|---|---|---|
| set a, 7 575 coin-days, 06 – 13.11.2026 | 3 670 | +1.366 % [+1.027, +1.723] | 5 of 6 | +1.251 % | 11 % / 52 % / 5 % | +3.51 $ (5 of 6) | +1.483 % |
| set b, 2 000 coin-days, 12.2025 – 05.2026 | 743 | +0.447 % [−0.002, +0.869] | 4 of 6 | +0.314 % | 10 % / 52 % / 28 % | +0.68 $ (3 of 6) | +0.837 % |
| pass 3, 1 000 un-picked coin-days | 491 | +1.084 % [+0.688, +1.462] | 6 of 6 | +0.957 % | 10 % / 28 % / 22 % | +2.94 $ (6 of 6) | — |
| pass 2, 319 day-picked coin-days | 645 | +0.571 % [−0.066, +1.194] | 4 of 6 | +1.352 % | 25 % / 48 % / 49 % | +0.84 $ (3 of 6) | — |

   On set a the four conditions of the written rule read true, true, true, true for this line; on set b (not the rule's set) the first is false by 0.002 points and line B is positive in 3 of 6 months. It is an approximation from the stored list: a bot holding one position per rung can also take fills that the L 0 machine did not list (it was «in a position» of its own) — their number and sign are **не посчитано**; the exact number needs the fill code changed and the tape read again.
3. **Pushed the other way: the stack is not «the loser», it is both tails.** Stacked D fills: set a −4.209 % (698), set b +4.550 % (21), pass 3 +4.251 % (52), pass 2 +4.977 % (35). The best coin-days of D on set a are stacks too (HFTUSDT 07.08: 88 fills, +1 043.5 %; MITOUSDT 23.10: 86 fills, +583.8 %), and so are the worst (1000000BOBUSDT 05.10: 151 fills, −1 629 %, the time-shift twin −1 907 %; UAIUSDT 21.09: 90 fills, −1 388 %). The 8 coin-days with more than 30 D fills hold −1 474 % on 594 fills, 4 of them positive. This is the AKEUSDT kind of day of P1.1: a tape that jumps between the level and the centre. His «скорее всего без реакций на возврат это будет чудовищно плохо» is measured exactly there: −4.2 % a fill on the refills of set a.
4. **The steadiest line of the task — the first D fill of a coin-day:** set a +0.969 % [+0.751, +1.178] (1 840 fills, 5 of 6 months, last three +1.045 %, best coin-day 1 %, line B +2.68 $, 5 of 6 months) · set b +0.960 % [+0.490, +1.408] (361, 6 of 6, +0.580 %, 3 %, +3.44 $, 6 of 6) · pass 3 +0.935 % [+0.471, +1.377] (241, 6 of 6, +1.173 %, 6 %, +3.15 $, 6 of 6) · pass 2 +0.515 % [−1.206, +1.799] (111). The one-sided trim of the card («without the best 5 coin-days −0.034 %») is half of the picture: without the best 5 and the worst 5 coin-days D reads +0.964 % on set a and +0.787 % on set b; 1 253 of 1 840 coin-days with a fill are positive.
5. **So — question 1.** Not «D as a virtual row»: that row has no gate, so it would spend the unseen month on the stacked object under another name, and the month cannot read it (the bar of the window for D as measured is +0.68 % by the noise of set b and +3.0 % by the noise of set a — модель, 2.5 standard errors scaled to ≈ 1 900 in-state coin-days — against a reading of +0.5 %). Not «nothing»: the plus is in four samples once the refills are taken out. **A different object: D with one position per rung at the latency of the line, counted exactly on coin-days never opened (pass 5, Q2), then registered on 14.11 – 13.12 by P3.** For that object the bar of the window is ≈ +0.7 … +1.1 % a fill (модель, the same scaling) against readings of +0.45 … +1.37 %.

Two-axis cells (labels, not closures): D as measured — **not distinguishable from zero on set a, the sign of its mean set by 73 coin-days of refills**; the rule's label «virtual» is true by the letter and stands on a line that is not the tool's stated object · D with the rung free — **plus at tiny size in four samples, found as a correction after the look, exact machine not run** · S — **the «what holds» of my pass-3 reading (P0 item 2) did not repeat**: −0.363 % at 739 fills, +0.649 % with the rung free on set a, −0.034 % on set b · W — **plus at tiny size only**: +0.297 % with the rung free, line B +0.15 $ a fill, 2 of 6 months.

### Q1. The count, opened (cell D, buy under; set a | set b | pass 3; измерено)

| what the bot knows before the fill | set a | set b | pass 3 |
|---|---|---|---|
| no D position of the coin open | +1.243 % [+0.978, +1.518], 3 402, 6 of 6 | +0.474 % [+0.089, +0.861], 707, 4 of 6 | +0.937 % [+0.547, +1.299], 465, 6 of 6 |
| ≥ 3 D positions of the coin open | −5.607 %, 546 fills on 37 coin-days, sum −3 061 % | +6.069 %, 10 | +4.725 %, 31 |
| no outcome of the cell seen yet on the coin-day (resting blind) | +0.930 % [+0.603, +1.229], 2 093 | +1.092 % [+0.558, +1.615], 388 | +1.146 % [+0.683, +1.595], 267 |
| the last visible outcome was a return | +0.397 % [−3.556, +3.750], 1 158 | +0.199 % [−0.695, +1.076], 159 | — |
| the last visible outcome was a time-out | −0.297 %, 1 117 | −0.127 %, 217 | — |
| ≥ 1 visible time-out so far on the coin-day | −0.707 %, 1 634 | −0.236 %, 291 | +1.322 %, 208 (pass 2: +0.833 %, 492) |
| the rung's last-10 key ≥ 0.8 / < 0.5 | +2.912 % (354) / −4.767 % (325) | +0.135 % (49) / +0.676 % (43) | — |
| range 60 s before < 10 % (the fall makes the state) | +1.920 % [+1.443, +2.337], 1 573, 4 of 6, real − twin +1.642 % | +0.946 % [+0.419, +1.437], 232, 6 of 6, +1.262 % | +1.887 % [+0.941, +2.761], 218 |
| range 60 s before ≥ 10 % (already in state) | −0.352 % [−1.882, +1.084], 2 775, real − twin +0.022 % | +0.392 % [−0.242, +0.962], 532 | +1.098 %, 322 |
| the coin's earlier coin-days of the cell: sum > 0 / ≤ 0 | +1.598 % (2 607) / −1.923 % (1 421) | +0.726 % (320) / +0.487 % (172) | — |
| the same, ≥ 3 earlier coin-days with a fill | +1.237 % / −2.326 % | +0.692 % (176) / +1.564 % (74) | — |
| rung 4 d / 8 d / 16 d | +1.836 / +0.131 / +0.093 % | +0.209 / +0.767 / +0.570 % | — |

- **A seen return does not sort the next fill.** The cheapest form of «реакция на возврат» that the stored events hold — the coin has just shown a return on this cell — reads below the blind first fill in both sets (+0.40 against +0.93 %; +0.20 against +1.09 %). The kill rule (no order after a seen time-out) is negative-side only on sets a and b and fails on passes 3 and 2. The last-10 key sorts on set a and not on set b. The tape kind of reaction (volume, tape speed, decay inside the wick) is not in the events: **не посчитано**.
- **The state before the fill is reversed against pass 3's S.** At a level ≥ 4 % away the plus sits where the coin was quiet a minute earlier — the sudden wick, his «свечи с очень длинными шпилями» — in three samples; «already in state» is where the refills are (real − twin +0.022 % on set a). By month on set a (range < 10 %): +332 / −11 / +1 727 / +615 / +452 / −94; without the best and the worst 5 coin-days +1.967 % (set b +1.137 %).
- **The coin's name sorts on one set only.** Set a splits hard by the coin's own earlier record, set b does not, and with ≥ 3 earlier coin-days set b is reversed. Halves of set a: 43 coins with ≥ 5 D fills in each half, 29 keep the sign (23 of 29 after a positive half, 8 of 14 positive after a negative one), rank correlation +0.16; on the sell side 5 of 15 and −0.26. UAIUSDT is four of the worst coin-days (21.09, 03.11, 06.11, 07.11).
- **Sell over, level ≥ 4 %, no position of the coin open:** set a +0.980 % [+0.683, +1.274] (1 972 fills, 5 of 6 months, last three +0.216 %), set b +0.847 % [+0.432, +1.243] (474, 6 of 6); first fill of the coin-day +0.715 % / +0.650 %. The mirror is alive as a second row; its refills on set a: 201 fills with ≥ 3 open, −5.324 %.

### Q2. Question 2 — the paths, ranked by ceiling × chance (ceilings are модель: fills of the set scaled to its population and month count × line B at 500 $, Binance tape, no queue)

| # | path, in his words | what the counts carry | ceiling | chance |
|---|---|---|---|---|
| 1 | «заранее выставляться на возврат»: a limit ≥ 4 % under the centre while the rung holds no position — the first touch | four samples of one sign (Q0 items 2, 4); the first fill of a coin-day +0.97 / +0.96 / +0.94 % | ≈ 1.0 thousand $ a month in both half-years for the first fill of a coin-day; 0.4 (set b) … 2.7 (set a) thousand $ a month for every free-rung fill | the highest of the four; the exact fill machine and a never-opened set are missing |
| 2 | «реакция на возврат … повторяющийся объём или скорость ленты или затухание» as the trigger of the REFILL; «виртуальными лимитками» | the refills hold both tails: −2 938 % on 698 fills (set a), +490 % on 108 fills (the three other samples); outcome-based proxies do not sort (Q1) | the largest per coin-day (HFTUSDT +1 043 %, MITOUSDT +584 % kept; 1000000BOBUSDT −1 629 %, UAIUSDT −1 388 % avoided), on ≈ 1 % of coin-days | не посчитано — needs the tape; by his own words a fit in the moment, so its test is § 6 (predict, then update) |
| 3 | a real order only on the return, for the first touch too | not counted at this depth; pass 1 read it below the resting limit at 4 / 8 / 16 d. By arithmetic the return IS the distance to the target, so an order placed after it starts keeps less of it | below path 1 for the first touch; it is the mode of path 2 | lower than 1 until a count says otherwise |
| 4 | «поискать и те монеты где … заранее … а где виртуальными» — a per-coin mode | set a only (+1.60 / −1.92 %), not set b, rank correlation of the halves +0.16 | small beside 1 | low at this definition (the coin's own earlier sum) |

**What the counts say to his sentence about coins:** the split «rest in advance / virtual» is carried by the moment on the coin, not by the coin's name — rest in advance on a rung that is free, strongest when the coin was quiet a minute before; virtual (track, no real order until a reaction) on a rung whose earlier position has not come back and on a coin already in state; skip levels nearer than 2 % (−0.082 % over 466 418 fills on set a, −0.037 % on set b).

**The next count — pass 5 (path 1, with path 2 described in the same tape read).**

- **Code (≈ 1.5 h of an executor):** in `wick_armed.run` the rung re-arms on the outcome of the latency of the line (+ L), not on the first-passage one — a state per latency; columns: positions of the rung and of the coin open at the fill, the largest number open at once over the set and its sum in $ at 500 $ a limit (В-274), the count of fills the L 0 list did not hold. Reconciliation: a coin-day with no stacked fill gives the stored list unchanged (3 803 of 7 575 in set a) — 16 of them checked. At every skipped refill (rung busy) the reactions of pass 1 (`wick_sample.py`: repeating volume, tape speed, decay), known before that print, are stored as description columns.
- **Coin-days:** (i) deciding — all 6 580 in-state coin-days of 2025-12-12 … 2026-05-31 that no pass has opened (population 8 580 − 2 000 of set b), no draw: ≈ 18 min of srv (модель: 0.165 s a coin-day on 8 cores, measured in pass 4 as 1 745 s for 10 574; 8 shards — 16 gave × 1.02); (ii) beside — the 4 597 coin-days of sets a and b with ≥ 1 stacked fill (3 772 + 825), ≈ 13 min: the three cells of pass 4 under the corrected machine, the written rule decided again by code on set a. Together ≈ 31 min of srv, no engine.
- **Cell, fixed now (trial counter 1 new; D, S, W of pass 4 stay 3):** D1 = buy under, every rung whose level is ≥ 4 % from the centre at the fill, any state, one position per rung at L 4 ms. Described rows, not cells: the first D1 fill of a coin-day; range 60 s before < 10 % / ≥ 10 %; the skipped refills with their reaction columns; the sell mirror; S and W under the same machine.
- **Reading rule, written before the run (labels):** the four conditions of P2 unchanged, on set (i) with its own six months and the same-depth twin; D1 «holds» on (i) AND on the corrected set a → the deciding cell of P3, «rest in advance». Positive with the last three months ≤ 0 or not above the twin → «virtual». ≤ 0 → out at this definition. What the bar sees on (i) (модель: the interval of this reading ÷ √(6 580 / 2 000), 2.5 standard errors): ≥ +0.37 % a fill.
- **Then P3, with these edits:** object and the row «fills and exit» — one position per rung at the latency of the line; mode table — rest in advance: D1; virtual: the refill of a busy rung and the coin already in state (described, with the reaction columns); skip: levels < 2 %; the two gated 2–4 % rows leave the registration (set a −0.446 % / −0.061 %); the number that decides is unchanged (net $ a fill on line B at 500 $, 90 % interval over coin-days); the report prints the largest number of positions open at once and their sum in $.

### Q3. Framing check of pass 4 (his / ours)

| in the measure | his / ours | decides? |
|---|---|---|
| «лимиток может быть сколько угодно много» → a rung refilled without limit while its position is open (146 at once on one coin) | his words allow many limits; refilling ONE level into an open position is ours (a side effect of the L 0 re-arm) | **yes — it sets the sign of all three cells on set a** → pass 5 runs one position per rung; the stacked line stays beside it as his «сколько угодно много» variant |
| no stop, exit at the centre, time-out 600 s | his drawing / ours; his open question in the card | yes for the refills (a stack times out together); unchanged, recorded |
| the reading rule's set = set a (months 06 – 11.2026) | ours (my P2) | yes: set b reads the opposite order of the two halves; pass 5 puts the rule on never-opened coin-days of the other half-year |
| S = «range ≥ 30 % 60 s before» as a cell | ours (my P0 item 2) | it pointed at the state where the refills live; the lagged range sorts the other way at this depth (Q1) |
| the trim «without the best 5 coin-days» | ours | one-sided; both ends +0.964 % |
| the first fill «of a coin-day» | ours (the UTC day boundary) | a description only; D1 has no day boundary |
| «virtual» as the label of «positive, last three months ≤ 0» | ours (my P2 rule) | the label named a mode that has no gate; registering it is registering the resting cell (Q0 item 5) |
| population by the 1-min bars; control 0 fills in 999 coin-days | ours | no — the control answers it: levels ≥ 4 % are not reached outside the population |

### Q4. FIX list

- `kb/task/TK-1125.md:133` → after «one fill per rung at a time» add: at the first-passage (L 0) outcome; at L 4 ms the same rung is refilled while its position is open — D on set a 698 of 4 368 fills, up to 146 positions at once on one coin-day.
- `kb/task/TK-1125.md:151` → beside the labels of the rule: with the rung free D +1.366 % [+1.027, +1.723] (5 of 6 months, line B +3.51 $), S +0.649 % [+0.148, +1.180], W +0.297 % [+0.221, +0.374]; the stacked fills −4.209 / −6.984 / −3.646 %; the labels are those of the stacked line.
- `kb/task/TK-1125.md:152` → «without the best 5 coin-days −0.034 % a fill» → add: without the best and the worst 5 +0.964 % (set b +0.787 %); 1 253 of 1 840 coin-days with a fill are positive.
- `kb/task/TK-1125.md:158` → weak points: the L 4 ms line stacks fills on one rung; the largest number of positions open at once was not printed (148 on 22.08.2026).
- `kb/task/TK-1125.md:160` → «What does not carry … S, W» → S and W are below zero only with the refills; the state 60 s before sorts D the other way (< 10 %: +1.920 / +0.946 / +1.887 %); the per-coin split is on set a only.
- `kb/task/TK-1125.md:165` → Next 2: no registration of D as a «virtual» row; pass 5 of Q2 first, then P3 with the edits of Q2; `:167` → Next 4 joins pass 5 (the reaction columns at the skipped refills).
- `tools/p42/tk1125/wick_armed.py:5` → the re-arm of a rung follows the outcome of the latency of the line (a state per latency), or the report names the stack; `tools/p42/tk1125/pass4.py:279` (`agg`) → print positions open at the fill and the largest number open at once with its $.
- `docs/research/reviews/tk1125-turbo-critic-2026-12-17.md:400` (P2, mine) → the bar «D ≥ +0.33 % a fill» was 4.5 times too small (measured +1.506 %): it was scaled from a sample with no stack day; `:411` (P3, mine) → «one fill per rung at a time» at the latency of the line.

### Q5. Axis lines and owner-rule lines (this reading)

False positive: D as measured on set a (+2 074 % over 4 368 fills) — last quarter 09 – 13.11.2026 −94 % of the sum (−1 958), best month 08.2026 164 %, best coin-day 50 %, best 5 coin-days 107 %, top-10 fills 11 %. D with the rung free on set a (+5 012 % over 3 670 fills) — last quarter 38 %, best month 52 %, best coin-day 11 %, top-10 fills 5 %; on set b last quarter 44 %, best month 52 %, top-10 fills 28 %; 100 % of it is a correction found after the look, on a list the corrected machine did not make.
False negative: the first D fill of a coin-day earns 36 % of that sum on set a (+1 783 %) and is steadier on every line — best coin-day 1 % against 11 %, best month 44 % against 52 %, set b 6 of 6 months against 4 and line B 6 of 6 against 3, the same value in three un-picked samples (+0.969 / +0.960 / +0.935 %) against +1.366 / +0.447 / +1.084 %; W with the rung free (+0.297 %, 6 of 6 months, best coin-day 6 %) loses on size (line B +0.15 $, 2 of 6 months); the sell mirror with no position open (+0.980 % set a, +0.847 % set b) has its last three months of set a at +0.216 %.
Scope vs owner words: «как критик вернется - бери в разработку» → one reading and one read-only count on stored events (what the bot knows before a fill; the same lines on the pass-3 and pass-2 events), the call on the registration, the ranked paths, the spec of the next count; no tape run, no registration, no page, no card edit.
Speed first: `critic_pass4.py` over the stored events of passes 4, 3 and 2 — 81 s for the three on srv (one niced unit, no tape); pass 4 itself 1 745 s on 16 shards = × 1.02 of the base, the 16-shard lever added nothing on 8 cores; pass 5 is sized on that rate (≈ 31 min).

### Development (after pass 4)

- **What works and why.** A buy limit resting ≥ 4 % of price under the 30-s centre, taken when the rung holds no position: the first print that deep overshoots and comes back inside 10 minutes — +0.94 … +0.97 % of the limit for the first such fill of a coin-day in three un-picked samples, +0.45 … +1.37 % for every free-rung fill in four, line B positive at 500 $; strongest when the coin was quiet a minute before (+0.95 … +1.92 %). This is the «заранее выставляться» half of his sentence, and it does not need a reaction. Why it may be less: the correction is one look old and read off a list the corrected machine did not make; set b gives a third of set a's value and line B in 3 of 6 months; queue, impact and the book are a model; Binance tape only.
- **What does not carry at these definitions.** The refill of a rung whose position is still open, taken blind (−4.2 % a fill on set a) — his «чудовищно плохо» without a reaction; a seen return as the gate of the next fill; the kill rule after a seen time-out (2 of 4 samples); the range ≥ 30 % state as a selector at this depth; the coin's own record as a mode switch (one set of two); levels nearer than 2 %; W at any size above tiny.
- **Next variants, outsiders included.** (1) Pass 5 — first. (2) The refill with a tape reaction as its trigger (repeating volume, tape speed, decay), described on never-opened coin-days inside pass 5, then its own protocol by § 6 — predict on the first refills of a coin-day, update, score the later ones; the saw days (HFTUSDT 07.08, MITOUSDT 23.10 against 1000000BOBUSDT 05.10, UAIUSDT 21.09) are its material. (3) The first touch from quiet as its own row (range 60 s before < 10 %; with no position and no seen time-out +2.015 % [+1.734, +2.281] on set a, +0.968 % on set b, +1.772 % in pass 3). (4) The sell mirror on a free rung — positive in both half-years. (5) A cap on positions per coin and per date (148 at once on 22.08) with its cost. (6) Levels 2–4 %: +0.245 % on set b (5 of 6 months), −0.164 % on set a — the same machine may move it. (7) The exit in steps where line B is thin (set b +0.68 $). (8) The per-coin fit of § 6 — still his actual idea, still without an algorithm; the coin's name as a prior stays an outsider (+0.16).
- **Not checked.** The exact one-position machine (fills hidden by the L 0 list); the tape reactions at this depth; the peak number of positions under the corrected machine and its $; a stop; Bybit beyond 20 coin-days and Bybit capacity; queue, impact, funding, the book; any day from 14.11.2026.

## Reading of pass 5 (17.12.2026; a read-only count on the stored events of passes 5 and 4 — no tape, no new fills)

Owner words: «как критик вернется - бери в разработку» · «вообще я думаю что надо поискать и те монеты где можно будет заранее выставляться на возврат. а где виртуальными лимитками» · «скорее всего без реакций на возврат это будет чудовищно плохо».

Read: pass 5 on `t3/tk1125-pass5` @ 7add46a87 (card section «Pass 5», State, Next; `kb/task/TK-1125/data/pass5/pass5-mk1.4-tk3.5.md` §§ 0 – 8; `tools/p42/tk1125/pass5.py`; the diff of the report step b76e98921 → 6c8f63cc5). One count was made here: `tools/p42/tk1125/critic_pass5.py` on `/data/tk1125/out-p5` + `/data/tk1125/out-p4`, output `kb/task/TK-1125/data/pass5/critic-reading.txt` (sections A – H). Units as before: % of the notional of one limit per fill, L 4 ms, one position per rung, exit armed, no stop, fees maker 1.4 / taker 3.5 inside; line B at a 500 $ limit; intervals = 90 % percentile bootstrap, 4 000 resamples, the unit named. H1 = sets i + b together = the whole in-state population of 12.12.2025 – 31.05.2026 (8 580 coin-days). Labels: измерено / модель / догадка. Every split of this section was made after the look: a description and a lead, not a trial.

Questions put: (1) does the gate hold given the concentration, the 144 positions open at once and the non-independence of sets b and i; (2) if yes, the exact pre-registration for 14.11 – 13.12.2026.

### T0. Answer

**PASS — the gate holds, and the registration text is written: `kb/task/TK-1125/prereg-window-2026-12-17.md`.** The deciding line changes in one place against the card's Next 2: it carries a cap of 25 positions open at once (12 500 $ at a 500 $ limit) and is read with two intervals, over coin-days and over calendar dates.

1. **The number that decides (измерено).** With at most 25 positions open at once the cell D1 reads **+0.759 % a fill [+0.538, +0.978] on the whole first half-year (3 260 fills) and +0.849 % [+0.430, +1.301] on set a (3 455 fills)**; line B at 500 $: **+1.89 $ a fill [+0.86, +2.92] and +1.61 $ [+0.26, +3.06]**; the intervals over dates are [+0.71, +3.03] and [+0.16, +3.10] $. Line B is positive in 5 of 6 months in each half-year, the last three months read +0.653 % and +0.991 %, real − same-depth twin +1.175 % and +1.064 %. All four conditions of the written rule stay true under the cap and under the wider unit of noise. Without the cap the two half-years differ by a factor of 1.8 (+0.777 % against +1.364 %); with it they read the same.
2. **The concentration (question 1 a).** On set i the month 04.2026 is the busiest month, not a richer one: 43 % of the fills at +1.136 % a fill, below 01.2026 (+1.217 %) and 02.2026 (+1.452 %); without it +0.675 % a fill and line B +1.57 $. On set a the date 22.08.2026 holds 41 % of the sum and 52 % of the line-B money; without it +0.880 % a fill and +1.76 $. The interval over dates keeps the lower end above zero on both sets without any cap (i: +0.874 % [+0.579, +1.172]; a: +1.364 % [+0.560, +2.196]). What the trim also shows: without the best 10 % of dates line B is below zero on all three sets (−0.29 / −0.52 / −2.06 $ a fill) — the money comes on about one date in ten; without the best 5 and the worst 5 dates the cell reads +0.824 % (i) and +0.629 % (a).
3. **The 144 positions (question 1 b).** The peak is a plus moment, and that is the problem with it. Moments when ≥ 10 coins are filled inside the same 10 minutes: 10 on set a (463 fills, +6.2 % a fill, **+9 706 $ of the +12 608 $ of line B = 77 %**) and 3 on the first half-year (93 fills, +1 225 $ of +6 415 $). 12 of the 13 were positive; the one below zero (−78 $, 13 coins) is the first ten minutes of the 22.08 fall, and on each of their 10 dates these moments sum above zero. A market-wide fall that does not come back inside 10 minutes is not in the 12 months, so the sample prices this tail at zero. The cap is the answer the counts allow: it costs 56 % of set a's line-B money (+5 545 $ against +12 608 $) and 4 % of the first half-year's (+6 172 $ against +6 415 $). Fills where the coin is alone in its 10 minutes carry the rest: +0.747 % and +2.11 $ a fill (2 457 fills, first half-year), +0.555 % and +0.99 $ (2 666 fills, set a).
4. **Sets b and i (question 1 c).** They are one population split at random, so the honest unit of the first half-year is the two together: +0.777 % [+0.557, +0.995] over coin-days, [+0.503, +1.053] over dates, line B +1.96 $ [+0.93, +2.99]; the rule reads «HOLDS» on it too. The gap i − b (+0.427 points) is inside the noise of the draw: 17 % of 4 000 random splits of the same size give a gap as large, and a random 2 000 of the 8 580 reads between +0.37 % and +1.16 % in 90 % of the draws. Set b is neither a failed replicate nor an independent one.
5. **The one caveat that changes the decision: one month is too short for this line.** The 12 seen calendar months read by the rule of the window give outcome 1 (lower end above zero) in 4, «not distinguishable» in 6, at or below zero in 2 (03.2026 −4.23 $ a fill, 07.2026 −0.95 $); of the 279 seen 30-day windows outcome 1 comes in 94 and a point ≤ 0 in 42. The registration therefore says «expected: unclear» before the run and carries the reads at 60 and 90 dates inside it.

Two-axis cell (a label, not a closure): D1 with one position per rung — **true plus at tiny size in both half-years on coin-days never opened (set i is clean of both looks: the 4 % cut and the one-position correction); at 500 $ a limit a plus under the capacity model, lower end above zero by both units; unseen days not read; the correlated-loss tail not in the sample.**

### T1. The count, opened (измерено; `critic-reading.txt`)

**Noise by the unit (D1, no cap):**

| set | fills | dates with a fill | net / fill [coin-days] | [dates] | line B at 500 $ / fill [coin-days] | [dates] | dates above zero |
|---|---|---|---|---|---|---|---|
| i, 6 580 coin-days | 2 531 | 170 of 171 | +0.874 % [+0.620, +1.125] | [+0.579, +1.172] | +2.33 $ [+1.14, +3.50] | [+1.04, +3.63] | 113 of 170 |
| a, 7 575 | 3 741 | 166 of 166 | +1.364 % [+0.973, +1.780] | [+0.560, +2.196] | +3.37 $ [+2.08, +4.72] | [+0.70, +6.20] | 115 of 166 |
| b, 2 000 | 743 | 143 of 171 | +0.447 % [+0.025, +0.858] | [−0.002, +0.907] | +0.69 $ [−1.31, +2.61] | [−1.46, +2.85] | 91 of 143 |
| H1 = i + b, 8 580 | 3 274 | 171 of 171 | +0.777 % [+0.557, +0.995] | [+0.503, +1.053] | +1.96 $ [+0.93, +2.99] | [+0.75, +3.12] | 110 of 171 |
| all three, 16 155 | 7 015 | 337 of 337 | +1.090 % [+0.861, +1.344] | [+0.644, +1.593] | +2.71 $ [+1.86, +3.59] | [+1.18, +4.39] | 225 of 337 |

**By month: share of the fills and the rate (D1, no cap):**

| | month 1 | 2 | 3 | 4 | 5 | 6 |
|---|---|---|---|---|---|---|
| H1, 12.2025 – 05.2026: fills (share), net / fill | 307 (9 %), +0.338 % | 364 (11 %), +1.337 % | 402 (12 %), +1.288 % | 358 (11 %), −0.572 % | 1 346 (41 %), +1.053 % | 497 (15 %), +0.450 % |
| a, 06 – 11.2026 | 715 (19 %), +0.729 % | 530 (14 %), −0.005 % | 943 (25 %), +3.004 % | 601 (16 %), +1.085 % | 727 (19 %), +1.321 % | 225 (6 %), +0.618 % |

Without one month the cell reads +0.585 … +0.943 % on H1 and +0.811 … +1.590 % on set a (line B +1.20 … +2.72 $ and +1.51 … +4.08 $). 10 of the 12 months are above zero.

**The cap on positions open at once** (first come in time; a fill is taken when fewer than K taken positions are known open, knowledge and cancel 8 ms late; an approximation from the one-position list):

| set | K | capital at 500 $ | fills taken | net / fill [coin-days] | line B sum | line B / fill [coin-days] | [dates] | months B > 0 | best date share | dates with a skip |
|---|---|---|---|---|---|---|---|---|---|---|
| H1 | 10 | 5 000 $ | 3 216 (98 %) | +0.704 % [+0.476, +0.925] | +5 522 $ | +1.72 $ [+0.68, +2.74] | [+0.58, +2.84] | 5 of 6 | 7 % | 2 |
| H1 | **25** | 12 500 $ | 3 260 (100 %) | **+0.759 % [+0.538, +0.978]** | +6 172 $ | **+1.89 $ [+0.86, +2.92]** | [+0.71, +3.03] | 5 of 6 | 10 % | 1 |
| H1 | none | 18 000 $ (36 at once) | 3 274 | +0.777 % [+0.557, +0.995] | +6 415 $ | +1.96 $ [+0.93, +2.99] | [+0.75, +3.12] | 5 of 6 | 13 % | 0 |
| a | 10 | 5 000 $ | 3 384 (90 %) | +0.769 % [+0.340, +1.235] | +4 202 $ | +1.24 $ [−0.14, +2.73] | [−0.19, +2.73] | 4 of 6 | 29 % | 7 |
| a | **25** | 12 500 $ | 3 455 (92 %) | **+0.849 % [+0.430, +1.301]** | +5 545 $ | **+1.61 $ [+0.26, +3.06]** | [+0.16, +3.10] | 5 of 6 | 25 % | 3 |
| a | 50 | 25 000 $ | 3 549 (95 %) | +0.968 % [+0.565, +1.401] | +7 188 $ | +2.03 $ [+0.71, +3.44] | [+0.44, +3.58] | 5 of 6 | 22 % | 1 |
| a | none | 72 000 $ (144 at once) | 3 741 | +1.364 % [+0.973, +1.780] | +12 608 $ | +3.37 $ [+2.08, +4.72] | [+0.70, +6.20] | 5 of 6 | 41 % | 0 |

Every lower cap reads lower on both sets, so the cap is not a selected cell: the richest row is «none». At 10 positions the line-B interval of set a covers zero.

**Where the money sits: fills by the number of coins filled in the same 10 minutes (no cap; line B at 500 $):**

| coins at once | H1: buckets · fills · net / fill · line B sum | a: buckets · fills · net / fill · line B sum |
|---|---|---|
| 1 | 2 294 · 2 457 · +0.747 % · +5 172 $ | 2 410 · 2 666 · +0.555 % · +2 649 $ |
| 2 – 4 | 285 · 689 · +0.343 % · −216 $ | 217 · 586 · +1.257 % · +343 $ |
| 5 – 9 | 6 · 35 · +1.901 % · +234 $ | 4 · 26 · +0.136 % · −90 $ |
| ≥ 10 | 3 · 93 · +4.364 % · +1 225 $ | 10 · 463 · +6.225 % · +9 706 $ |

**The 12 seen months read by the rule of the window** (D1 at 25 positions, line B at 500 $ a fill, 90 % over the coin-days of the month; the month's sum as a share of 12 500 $ — модель: capacity = printed notional, no queue, Binance tape, set a = 88 % of its population):

| month | 12.2025 | 01.2026 | 02 | 03 | 04 | 05 | 06 | 07 | 08 | 09 | 10 | 11 (13 days) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| line B / fill | +0.41 $ | +3.83 $ | +4.59 $ | −4.23 $ | +3.05 $ | +0.54 $ | +1.93 $ | −0.95 $ | +3.26 $ | +2.61 $ | +0.49 $ | +2.34 $ |
| outcome | 2 | 1 | 1 | 3 | 1 | 2 | 2 | 3 | 2 | 1 | 2 | 2 |
| sum, share of 12 500 $ | +1.0 % | +10.7 % | +14.8 % | −12.1 % | +32.8 % | +2.2 % | +11.0 % | −4.0 % | +18.4 % | +12.0 % | +2.8 % | +4.2 % |

Outcome 1 / 2 / 3: 4 / 6 / 2 at 25 positions; 5 / 5 / 2 with no cap by the coin-day interval and 4 / 6 / 2 by the date interval; 3 / 6 / 3 at 10 positions. Rolling 30-day windows at 25 positions: outcome 1 in 69 of 142 (H1) and 25 of 137 (a); point ≤ 0 in 24 and 18. Money path by date at 25 positions: the longest run below the earlier high 37 dates (H1) and 34 (a); the largest draw-down −1 728 $ (ends 28.03.2026) and −994 $; the worst date −485 $ and −805 $; dates above / below zero 105 / 66 and 105 / 61.

**The report step changed after the run began:** the diff touches the twin of rows S and W (in-state) and the wording of the combined label. For D1 the four conditions are computed as in the header written before the results; its real − twin (+1.296 % / +1.448 %) is far from the border the change could move. The label is not affected.

### T2. Question 2 — the pre-registration

The text, ready for `python tools/chron.py psec add P-TK1125-wick-limits --new-title "П-TK1125 · Buy limits resting under a wick, one position per rung: the unseen window 14.11 – 13.12.2026" --heading "1. The window 14.11 – 13.12.2026 — written 17.12.2026 BEFORE the run" --body-file kb/task/TK-1125/prereg-window-2026-12-17.md --prereg`: **`kb/task/TK-1125/prereg-window-2026-12-17.md`** (sections 1 – 12 of the protocol template). What it fixes and why:

| field | content | why |
|---|---|---|
| object | a buy limit resting ≥ 4 % under the 30-s centre, rungs 4 / 8 / 16 d, one position per rung, any state | the cell of pass 5, unchanged; the run code is the committed one (6c8f63cc5), no new machine before the window |
| coin-days | every coin-day of the 639-coin universe, 14.11 – 13.12.2026, no pick, no draw | the object carries no day label; the control of pass 4 found 0 fills outside the in-state population |
| cap | 25 positions open at once = 12 500 $; rows «none» and 10 beside | capital and the tail of T0 item 3; 25 leaves H1 untouched (1 date with a skip) and cuts the three mass dates of set a; the richest row is «none», so the cap cannot flatter |
| exit | maker limit at the centre armed at fill + 4 ms, no stop, time-out 600 s by taker | unchanged; the stop is the owner's open question |
| fees, latency | maker 1.4 / taker 3.5; 4 ms; 2 / 5.5 and 2 ms, 230 ms beside | unchanged |
| the number that decides | net $ a fill on line B at 500 $ on the capped row, 90 % intervals over coin-days and over the 30 dates | money at his size; the date interval because up to 144 fills share one date |
| outcome 1 | point > 0, both lower ends > 0 → «plus on unseen days at 500 $ a limit and 25 positions at once» → engine emulation (§ 8.2), forward shadow on Bybit, the size question to the owner | |
| outcome 2 | point > 0, an interval covers zero → «not distinguishable in N dates» → the same protocol reads again at 60 and 90 dates, cumulative | 6 of 12 seen months read so |
| outcome 3 | point ≤ 0 → «a month at or below zero»; at the 90-date read → «the plus of the 12 seen months is not in the 90 new days at this definition and size» | 2 of 12 seen months, 42 of 279 windows; one such month is not a refutation |
| beside any outcome | real ≤ same-depth twin → «plus, not distinguishable from the day's move»; three looks ≈ 0.10 chance of a false outcome 1 (модель) | |
| trial counter | 1 (the task's counter 4 → 5) | |
| cost | ≈ 1 h of srv on 8 shards (модель from 2 075 s per 11 225 coin-days), report ≈ 3 min, no engine | |

### T3. Framing check of pass 5 and of the registration (his / ours)

| in the measure | his / ours | decides? |
|---|---|---|
| one position per rung | ours (the correction of pass 4); his «лимиток может быть сколько угодно много» is the stacked line | yes; the stacked line stays beside (set a: +0.134 % on the stacked coin-days against +1.352 %) and its refills are the «virtual» row |
| the 4 % cut | ours, found on pass 3 (set a's months); set i is the first sample after it | no longer: set i holds it without the look |
| 25 positions at once, 500 $ a limit | ours; his answer to «one limit in dollars and how many at once» is still open | yes for the money (set a: +12 608 $ → +5 545 $); the question goes to him with the table of T1, the registration does not wait — rows «none» and 10 are in it |
| first come in time under the cap | ours | small on H1; on set a it decides which 25 of 144 fills are kept — a first-come bot is the plain reading |
| no stop, time-out 600 s | his drawing / ours; his open question | yes for the tail: 281 of 2 531 fills lose at least the distance to the centre, −11.70 % each |
| «без реакций на возврат это будет чудовищно плохо» | his | measured both ways: on a free rung, no reaction, +0.76 … +0.85 % a fill; on the refill of a busy rung, no reaction, −4.2 % (698 refills, set a) and −0.33 % (128, set i). His sentence is true of the refill, not of the first touch |
| «заранее … а где виртуальными» as a property of the coin | his | the counts put the split in the moment, not in the name (Q2): rest in advance on a free rung, virtual on a busy one; the per-coin mode stays an outsider |
| the interval over coin-days as the unit | ours (pass 4 rule) | understates on set a: [+0.973, +1.780] against [+0.560, +2.196] over dates; the registration requires both |
| the month as the unit of the window | ours | yes: one month reads outcome 1 in 4 of 12; the 60 / 90-date reads are written in |

### T4. FIX list (card text; none blocks the registration)

- `kb/task/TK-1125.md:189` → after the pooled +0.777 %: [+0.557, +0.995] over coin-days, [+0.503, +1.053] over dates; the gap i − b is inside the noise of the draw (17 % of random splits).
- `kb/task/TK-1125.md:189` → «Bar of the window (модель …) ≈ +0.70 % … +1.21 %» → the seen months read by the rule: outcome 1 / 2 / 3 = 4 / 6 / 2 at 25 positions; the scaled coin-day bar understates the noise of a month.
- `kb/task/TK-1125.md:195` → «one month carries the sum of D1 on set i» → 04.2026 is the busiest month (43 % of the fills at +1.136 % a fill, below 01.2026 and 02.2026); without it +0.675 %.
- `kb/task/TK-1125.md:195` → «144 positions … a sizing question that no number of this pass settles» → the cap table of T1 (25 positions: +0.759 % / +0.849 %, line B +1.89 / +1.61 $ a fill); moments with ≥ 10 coins at once hold 77 % of set a's line-B money, 12 of 13 positive in 12 months (all 10 dates).
- `kb/task/TK-1125.md:195` → add: without the best 10 % of dates line B is below zero on all three sets.
- `kb/task/TK-1125.md:202` → Next 2: the text is `kb/task/TK-1125/prereg-window-2026-12-17.md`; the deciding number is line B at 500 $ under 25 positions with both intervals; reads at 30 / 60 / 90 dates.
- `kb/task/TK-1125.md:205` → Next 5: «a cap on positions … with its cost» is counted; add the stress date (Development 2).
- `kb/task/TK-1125.md:207` → the owner question gets its numbers: 25 positions × 500 $ is ours; 10 / 25 / 50 / none = 5 000 / 12 500 / 25 000 / 72 000 $.
- `docs/research/reviews/tk1125-turbo-critic-2026-12-17.md:424` (P3, mine) → «outcome 1 comes in ≈ 90 % of cases» was about twice too hopeful: the seen months give 5 of 12 with no cap; `:417` → both intervals decide, not the coin-day one alone.

### T5. Axis lines and owner-rule lines (this reading)

False positive: D1 on set i (+2 212 % over 2 531 fills) — last quarter 03 – 05.2026 58 % of the sum, best month 56 % (with 43 % of the fills), best date 11 %, top-10 fills 10 %, without the best 10 % of dates +0.240 % a fill and line B −0.29 $. D1 on set a (+5 103 % over 3 741 fills) — last quarter 34 %, best month 56 %, best date 41 % (52 % of line B), moments with ≥ 10 coins at once 77 % of line B, top-10 fills 4 %; with 25 positions at once the best date falls to 25 % and the cell to +0.849 %. The plus of a mass moment has no minus twin in the sample (12 of 13 ten-minute moments positive, all 10 of their dates).
False negative: the first D1 fill of a coin-day is steadier and not lower per fill — H1 +0.824 % [dates +0.515, +1.152], line B +2.22 $; set a +0.951 % [+0.333, +1.604], +2.57 $ — and loses 47 % and 62 % of the line-B sum (+3 394 $ against +6 415 $; +4 728 $ against +12 608 $). The capped row loses 4 % and 56 % of the sum and makes the two half-years equal. The quiet-minute row (range 60 s before < 10 %) is higher per fill on both sets (+0.934 % / +1.958 %; line B +2.97 / +6.78 $) with 29 % and 37 % of the fills. The fills alone in their 10 minutes: +0.747 % / +0.555 %, 81 % and 21 % of the line-B sum.
Scope vs owner words: «как критик вернется - бери в разработку» → one reading, one read-only count on stored events (the unit of noise, the cap, the seen months by the rule of the window), the registration text; no tape run, no registration made, no card edit, no page.
Speed first: `critic_pass5.py` over the stored events — 117 s on srv, one niced unit, no tape; pass 5 itself 2 075 s on 8 shards for 11 225 coin-days (× 1.12 of the base: two machines per tape read); the window is sized on that rate (≈ 1 h).

### Development (after pass 5)

- **What works and why.** A buy limit resting ≥ 4 % under the 30-s centre on a free rung: +0.76 % (first half-year) and +0.85 % (second) of the limit a fill at no more than 25 positions at once, line B +1.89 and +1.61 $ at 500 $, 10 of 12 months above zero, above the same-depth twin by more than one point — the plus is the wick, not the day. It is the «заранее выставляться» half of his sentence and it needs no reaction. A coin filled alone in its 10 minutes carries it in both half-years (+0.75 / +0.56 %); market-wide falls add a large and so far one-sided extra that needs capital. Why it may be less: the capacity model (a strict print is a fill whatever the queue), no crash in the 12 months, one month in six at or below zero, Binance tape only.
- **Next variants, outsiders included.** (1) Register the text and run the window (≈ 1 h of srv); reads at 60 and 90 dates as written. (2) A stress date before any money sentence: the frozen machine on the largest market-wide fall the public tape holds before the store begins (догадка: 10 – 11.10.2025; one or two dates of the universe, a download plus ≈ 3 min of srv) — the minus twin of 22.08.2026 that the sample lacks; it touches no unseen day. (3) The refill with a tape reaction as its own protocol (§ 6): the skipped refills below the earlier fill's volume read +6.4 % (50) against −4.7 % at or above it (669) — too few dates to read, the right material. (4) The first fill of a coin-day and the quiet-minute row as registered described rows — steadier per fill. (5) The cap rule itself: first come is the plain one; a cap per date or one that keeps the deepest rungs is a variant with its own count. (6) The exit in steps where line B is thin (fills with 2 – 4 coins at once: +0.343 % at tiny size, −216 $ on line B in H1). (7) The sell mirror (+0.463 % on i, +0.949 % on a, last three months of a −0.180 %). (8) Levels 2 – 4 % and the per-coin fit of § 6 stay outsiders.
- **Not checked.** A market-wide fall with no return inside 10 minutes; the cap inside the fill machine (a skipped fill frees the rung); order and re-quote limits for three resting limits on 639 coins; queue position, impact, the book, funding; Bybit beyond 20 coin-days; the date interval under the cap month by month; any day from 14.11.2026.

## Reading of the window (17.12.2026; read 1 of the registered protocol, 30 dates; a read-only count on the stored events of the window and of passes 5 and 4 — no tape, no new fills)

Owner words: «как критик вернется - бери в разработку» · «вообще я думаю что надо поискать и те монеты где можно будет заранее выставляться на возврат. а где виртуальными лимитками» · «скорее всего без реакций на возврат это будет чудовищно плохо».

Read: `t3/tk1125-window` @ 134f4ce2a — the card (window section, State, Next), `kb/task/TK-1125/prereg-window-2026-12-17.md`, `prereg-window-driver-2026-12-17.md`, Chronicle PS-1416 / PS-1417 / L-1009 / L-1010, `kb/task/TK-1125/data/window/` (report, run facts, seen checks), `tools/p42/tk1125/window.py` (the label and the «only through such moments» step). One count was made here: `tools/p42/tk1125/critic_window.py` on `/data/tk1125/out-win` + `out-p5` + `out-p4`, output `kb/task/TK-1125/data/window/critic-reading.txt` (sections A – G for the window W, for H1 = sets i + b and for set a; then «Coins, forward»). Units as before: % of the notional of one limit a fill, L 4 ms, one position per rung, no stop, fees maker 1.4 / taker 3.5 inside; line B at a 500 $ limit; intervals 90 % percentile bootstrap, 4 000 resamples, [coin-days] [dates]. The three samples together are 367 dates (171 + 166 + 30). Labels: измерено / модель / догадка. Every split of this section was made after the look: a description and a lead, not a trial; no cut is chosen on the window (registered § 2).

Questions put: (1) is the reading by the registered rule correct and honest about the deviations, and what does outcome 3 mean here; (2) the development paths ranked by ceiling × chance against his words, the next count of the top one.

### W0. Answer

**The label stands: outcome 3 by the registered rule, line B at 500 $ under 25 positions −0.26 $ a fill [−2.65, +1.98] [−2.96, +2.67], 704 fills, sum −182 $ (измерено; reproduced here from the stored events by a second code path: the same fills, sum and both intervals). FIX — six lines of the card text (W4); none changes the label or a measured number.**

1. **What the label says and what it does not.** The point is at zero and the read is too short to place it: the seen rate (+1.89 and +1.61 $ a fill) is inside both intervals, and so is zero. The registered sentence is exactly this — «a month at or below zero (2 of 12 seen months, 42 of 279 seen 30-day windows)» — a reading that a line with the seen rate gives about one month in six or seven. It is neither a refutation of the seen plus nor a confirmation; the protocol reads again at 60 and 90 dates.
2. **The minus opened (измерено).** The window is the seen monthly rate less two tail events. Without the worst coin and the worst date the capped row reads **+2.02 $ a fill [−0.13, +3.98] [−0.24, +4.08], +1 137 $ on 563 fills** — the seen half-years give +1 083 and +1 002 $ per 30 dates. The two events: **BULLAUSDT, 51 fills, −766 $** (the coin with the most earlier D1 fills of all 411 seen coins, 228), and **the first ten minutes of the fall of 04.12 (22:40 UTC, 113 coins): the 25 fills the cap takes read −7.3 % a fill, −845 $**; the date as a whole −595 $. A leave-out of the worst always flatters: the same two leave-outs move the seen half-years from +1.89 to +2.23 $ and from +1.61 to +2.09 $. The size of one tail event is the same in every sample (worst coin −511 / −655 / −766 $, worst date −485 / −805 / −595 $); a half-year holds them inside +6 000 $, one month does not.
3. **What works.** (a) The wick, not the day: real − same-depth twin +0.352 % under the cap, +0.667 % without it; the twin alone is −0.200 %. (b) The shallow fill with the coin alone: levels 4 – 6 % with at most two other coins filled in the minute before read +0.571 % and +1.63 $ a fill (475 fills) — above both seen half-years (+0.93 and +0.43 $). (c) **Coins that are filled rarely.** By the coin's own earlier D1 fills, classes fixed on the earlier data and read forward, twice: coins with fewer than 50 earlier fills read **+3.84 $ a fill (H1 → a, 3 419 fills) and +3.37 $ [+1.48, +5.23] [+0.55, +4.95] (H1 + a → window, 593 fills)** without a cap; coins with 50 or more read **−1.60 $ (322 fills) and −3.37 $ [−7.97, +0.77] [−8.16, +1.88] (296 fills)**. Under the cap of 25 on their own fills the rarely-filled coins read +2.12 $ [+0.76, +3.65] [+0.65, +3.70] on set a (+6 703 $ against +5 545 $ for all coins) and **+1.47 $ [−0.95, +3.64] [−1.04, +4.23], +677 $ on the window (against −182 $)** — outcome 2 by the same rule instead of 3. This is the first count that answers his «те монеты где можно будет заранее выставляться … а где виртуальными» by the name of the coin (W1, table «Coins»).
4. **What the cap costs.** +1 185 $ in the window (+1 003 $ without a cap), all of it on one date: without 04.12 the two rows are the same 609 fills, +413 $. The fall of 04.12 is two waves 25 minutes apart. On the first (22:40, 120 fills on 113 coins) the uncapped line loses −1 344 $ and the capped one −845 $: the cap saves +499 $. On the second (23:05, 117 fills on 91 coins) the uncapped line makes +1 803 $ and the capped one +224 $: the cap gives up +1 579 $. The uncapped plus of the two waves (+459 $) is their difference, and it needs 58 000 $ open at once instead of 12 500 $. Per dollar of the largest capital in use the cap of 25 is the better row on both seen half-years (+49 % against +36 %; +43 % against +18 %) and the worse one on the window (−1.5 % against +1.7 %). The registered label reads 3 at every cap from 5 to 50 positions and 2 at 100 and with none.
5. **His sentence «без реакций на возврат это будет чудовищно плохо», measured.** On the window a resting limit with no reaction reads zero at his size, not «чудовищно»: +0.152 % a fill under the cap. It is true in two places: the first minute of a market-wide fall (the first 10 fills of each of the two waves −4.7 % a fill, −22.91 $; on the 11 seen mass moments the same first fills read +3.0 … +3.2 %) and a coin that falls alone (levels ≥ 10 % with at most two other coins filled in the minute before: 22 fills, −5.9 %, −664 $; on the seen half-years +2.4 and +3.6 %). The refill of a busy rung, where the sentence was true on seen data (719 at −3.953 %), reads +3.367 % on the window's 44 — the sign is not stable there.

Two-axis cell (a label, not a closure): D1 under 25 positions on unseen days — **not placed at 30 dates: the point is at zero, the seen rate and zero are both inside the interval; the minus is two tail events of the size every seen sample holds; the correlated-loss tail that the 12 seen months lacked is now in the sample once (−1 344 $ in ten minutes without a cap).**

### W1. The count, opened (измерено; `critic-reading.txt`)

**The cap on positions open at once, the window:**

| K | capital at 500 $ | fills | net / fill [coin-days] [dates] | line B / fill [coin-days] [dates] | line B sum | sum / capital | label |
|---|---|---|---|---|---|---|---|
| 5 | 2 500 $ | 653 | +0.163 % [−0.502, +0.743] [−0.510, +0.812] | −0.03 $ [−2.57, +2.32] [−2.86, +2.70] | −20 $ | −0.8 % | 3 |
| 10 | 5 000 $ | 669 | +0.149 % [−0.495, +0.722] [−0.524, +0.809] | −0.08 $ [−2.59, +2.22] [−2.92, +2.74] | −54 $ | −1.1 % | 3 |
| **25** | 12 500 $ | 704 | **+0.152 % [−0.480, +0.704] [−0.479, +0.801]** | **−0.26 $ [−2.65, +1.98] [−2.96, +2.67]** | −182 $ | −1.5 % | 3 |
| 50 | 25 000 $ | 763 | +0.213 % [−0.375, +0.728] [−0.394, +0.801] | −0.08 $ [−2.33, +1.98] [−2.53, +2.65] | −63 $ | −0.3 % | 3 |
| 100 | 50 000 $ | 871 | +0.625 % [+0.111, +1.088] [−0.218, +1.124] | +0.97 $ [−1.06, +2.85] [−1.54, +2.94] | +849 $ | +1.7 % | 2 |
| none | 58 000 $ (116 at once) | 889 | +0.677 % [+0.174, +1.130] [−0.215, +1.190] | +1.13 $ [−0.87, +2.97] [−1.44, +3.01] | +1 003 $ | +1.7 % | 2 |

The same row on the seen half-years, sum / capital: H1 +110 % at 10, +49 % at 25, +36 % with none (18 000 $); set a +76 % at 10, +43 % at 25, +28 % at 50, +19 % at 100, +18 % with none (72 000 $). The cost of the cap of 25 over the 367 dates is +8 491 $ at a 500 $ limit (+243 / +7 063 / +1 185 $), 86 % of it on two dates (22.08: +6 090 $; 04.12: +1 185 $).

**The gap of the window opened (line B at 500 $):**

| fills | n | net / fill | line B / fill | line B sum |
|---|---|---|---|---|
| in the two ten-minute moments with ≥ 10 coins, taken by the cap | 56 | −1.926 % | −11.09 $ | −621 $ |
| in those moments, skipped by the cap | 181 | +2.555 % | +5.97 $ | +1 080 $ |
| outside them, taken | 648 | +0.332 % | +0.68 $ | +439 $ |
| outside them, skipped (the same date) | 4 | +8.106 % | +26.19 $ | +105 $ |

91 % of the gap (+1 080 of +1 185 $) is the 181 fills skipped inside the two moments of one date. The report's line «No: the uncapped row is not above the capped one only through such moments» is what the registered code prints: it compares the uncapped fills outside the moments (+544 $) with the whole capped sum (−182 $), and the capped sum carries the −621 $ of the moments. Like for like, outside the moments the two rows differ by +105 $.

**Fills of a mass moment by their time rank inside it (no cap):**

| rank | window (2 moments): n · net / fill · line B sum | H1 (3 moments) | set a (8 moments) |
|---|---|---|---|
| 1 – 10 | 20 · −4.730 % · −458 $ | 30 · +3.223 % · +248 $ | 80 · +3.029 % · +891 $ |
| 11 – 25 | 30 · −0.609 % · −196 $ | 45 · +4.690 % · +660 $ | 68 · +4.109 % · +1 104 $ |
| 26 – 50 | 50 · −0.035 % · −58 $ | 18 · +5.452 % · +317 $ | 74 · +5.386 % · +1 565 $ |
| 51 – 100 | 100 · +2.931 % · +744 $ | — | 51 · +6.660 % · +1 416 $ |
| > 100 | 37 · +4.763 % · +428 $ | — | 190 · +8.539 % · +4 729 $ |

In all three samples the later fills of a mass moment are richer than the first ones and sit on deeper levels (5.1 → 7.0 % on the window, 5.7 → 8.7 % on set a). A first-come cap takes the poorest fills of the moment in every sample; on the seen data they were still plus, on 04.12 they were not. Of the 13 mass moments of the 367 dates (consecutive buckets joined) 12 are above zero without a cap; the one below is 04.12 22:40 (−1 344 $).

**Where the rate changed: depth of the level × other coins filled in the 60 s before (no cap; n · net / fill · line B / fill):**

| | window | H1 | set a |
|---|---|---|---|
| share of the fills at 4 – 6 % / 6 – 10 % / ≥ 10 % | 67 / 28 / 5 % | 73 / 23 / 5 % | 68 / 24 / 7 % |
| 4 – 6 %, 0 – 2 other coins | 475 · +0.571 % · +1.63 $ | 2 310 · +0.479 % · +0.93 $ | 2 367 · +0.495 % · +0.43 $ |
| 6 – 10 %, 0 – 2 | 157 · −0.278 % · −0.91 $ | 724 · +0.902 % · +2.35 $ | 771 · +0.703 % · +1.43 $ |
| ≥ 10 %, 0 – 2 | 22 · −5.895 % · −30.19 $ | 156 · +2.446 % · +8.57 $ | 188 · +3.637 % · +7.66 $ |
| any depth, ≥ 10 other coins (sum) | 198 · +2.04 % · +822 $ | 48 · +4.87 % · +738 $ | 339 · +7.06 % · +7 967 $ |

The depth distribution did not change (the registered § 2 asks the report to name it at outcome 3; the card does not). The fills per date did not change (23.5 against 19.1 and 20.8). What changed is the rate of the deep fill on a coin that falls alone, and the first wave of one market-wide fall.

**Coins, forward (classes by the coin's earlier D1 fills, fixed on the earlier set; line B at 500 $; no cap, then the same fills under the cap of 25 applied to the whole list):**

| earlier D1 fills of the coin | H1 → a: coins · fills · net / fill · B / fill [coin-days] [dates] · B sum · B / fill under the cap | H1 + a → window |
|---|---|---|
| none | 116 · 617 · +2.819 % · +8.61 $ [+4.30, +13.51] [+2.56, +13.46] · +5 313 $ · +6.75 $ | 19 · 27 · +3.775 % · +10.47 $ [+1.44, +16.85] [−6.20, +16.02] · +283 $ · +5.10 $ |
| 1 – 9 | 169 · 1 183 · +1.620 % · +3.73 $ [+1.51, +5.70] [+0.26, +6.90] · +4 415 $ · +1.40 $ | 99 · 190 · +1.347 % · +3.45 $ [+0.80, +6.21] [−1.32, +5.39] · +656 $ · +1.78 $ |
| 10 – 49 | 67 · 1 619 · +0.867 % · +2.10 $ [+0.85, +3.35] [+0.16, +4.35] · +3 395 $ · +0.94 $ | 80 · 376 · +0.997 % · +2.82 $ [+0.17, +5.32] [−0.21, +5.65] · +1 061 $ · +1.91 $ |
| ≥ 50 | 12 · 322 · +0.136 % · −1.60 $ [−6.04, +2.92] [−6.42, +3.25] · −515 $ · −3.27 $ | 37 · 296 · −0.442 % · −3.37 $ [−7.97, +0.77] [−8.16, +1.88] · −997 $ · −4.03 $ |
| ≥ 50 without its worst coin (LABUSDT −611 $; BULLAUSDT −766 $) | 247 fills · +0.39 $ · under the cap −1.65 $ | 245 fills · −0.94 $ · under the cap −1.38 $ |
| fewer than 50, the cap of 25 on their own fills | 3 160 · +0.968 % · **+2.12 $ [+0.76, +3.65] [+0.65, +3.70]** · +6 703 $ · label 1 | 460 · +0.592 % [+0.084, +1.052] [+0.072, +1.150] · **+1.47 $ [−0.95, +3.64] [−1.04, +4.23]** · +677 $ · label 2 |
| fewer than 50, no cap | 3 419 · +3.84 $ [+2.54, +5.26] [+1.18, +6.49] · +13 123 $ · 136 at once | 593 · +3.37 $ [+1.48, +5.23] [+0.55, +4.95] · +1 999 $ · 90 at once · label 1 |

The rate falls with the number of earlier fills in both steps, four classes in the same order. The often-filled coins were not losers on the earlier data: the 12 of H1 held 30 % of its fills and +2 422 $ of its +6 415 $; the 42 of H1 + a held 53 % of the fills and +6 184 $ of +19 023 $. Forward they stop paying — BULLAUSDT is among the two worst coins of the class in both steps (−477 $ on set a, −766 $ on the window). The other class families printed beside (five families looked at, 14 rows): three or more earlier big losses reads the same way (+0.77 $ on a and −1.37 $ on the window against +3.36 and +4.69 $ for coins with none); the sign of the coin's earlier line-B sum carries weakly (window +1.76 against −1.27 $; set a +2.52 against +1.92 $); the 20 worst coins by earlier money do not carry on set a (+2.73 $). The name of a past loser does not sort the coins; how often the coin is filled does. Mechanism (догадка): a coin whose price goes 4 % under its 30-s centre every other day is not wicking, it is that volatile or it is falling, and the return to the centre is no longer the base case. Weak sides of this count: the threshold of 50 is a count over histories of unequal length (171 and 337 dates), not a rate; the window was looked at through these classes once, so it is no longer blind for this family; the cap is exact only in the two «own fills» rows.

**A far stop** (closed by taker when the farthest print against the fill reaches S % of the entry; no slippage and the cap list unchanged: модель; line B / fill · sum):

| S | window, cap 25 | H1, cap 25 | set a, no cap | fills stopped (window / H1 / a) | worst fill |
|---|---|---|---|---|---|
| 3 % | +0.10 $ · +73 $ | −0.25 $ · −810 $ | −0.26 $ · −977 $ | 366 / 1 686 / 1 931 | −3 % |
| 5 % | +0.09 $ · +61 $ | +0.06 $ · +211 $ | +0.15 $ · +552 $ | 259 / 1 117 / 1 311 | −5 % |
| 10 % | +0.45 $ · +316 $ | +1.00 $ · +3 269 $ | +1.09 $ · +4 065 $ | 106 / 445 / 557 | −10 % |
| 20 % | +0.11 $ · +78 $ | +1.58 $ · +5 154 $ | +2.50 $ · +9 338 $ | 25 / 103 / 125 | −20 % |
| 30 % | +0.04 $ · +28 $ | +1.76 $ · +5 729 $ | +3.04 $ · +11 382 $ | 10 / 32 / 33 | −30 % |
| none | −0.26 $ · −182 $ | +1.89 $ · +6 172 $ | +3.37 $ · +12 608 $ | — | −84 / −61 / −52 % |

A stop at 3 – 5 % brings the line to zero in every sample (it closes 320 … 877 fills that would have returned). A stop at 20 – 30 % costs 7 – 26 % of the seen money and limits the worst fill; on the window it adds +210 … +260 $. It is an insurance with a price, not a lever; the numbers answer his open question on the stop.

**Lines A and B at 500 $.** Under the cap: line A +0.98 $ a fill, line B −0.26 $; the 262 exits at the centre are entered at 458 $ on average and leave 395 $ after the exit capacity, 22 of them under 100 $. The seen half-years read the same cut (464 → 389 $; 443 → 356 $). The opposite sign of the two lines is a sum near zero, not a thinner exit.

**The registered text against the run.** The universe rule (a coin with ≥ 60 day files, a file ≥ 20 000 bytes) was registered in PS-1417 before the listing and gave 15 558 coin-days on 521 coins; «≈ 19 thousand» and «639 coins» in § 5 were this critic's arithmetic (639 × 30), wrong, and the card and L-1010 say so. 27 coin-days (0.17 %) skipped by the loader, listed by name. The report ran once. The reads at 60 and 90 dates wait for the dates in the store. A coin younger than 60 day files is outside the universe in every pass.

### W2. Question 2 — the paths, ranked by ceiling × chance (ceilings are модель: line B at 500 $, Binance tape, no queue, the money of the named sample)

| # | path | his words | ceiling | chance | cost |
|---|---|---|---|---|---|
| 1 | **Mode by the coin's own fill history**: rest in advance on coins that are filled rarely; often-filled coins get no resting order (virtual or skip) | «те монеты где можно будет заранее выставляться … а где виртуальными» — his, by the name of the coin | under the cap of 25: +859 $ on the window (−182 → +677 $), +1 158 $ on set a (+5 545 → +6 703 $) | two forward steps of the same sign, four classes in one order in both; no capital added; the threshold is not yet a rate and the window is no longer blind for it | stored events, ≈ 10 min of srv |
| 2 | **Stress dates of a market-wide fall** (the frozen machine on the largest falls of the public tape before the store begins) | none (ours); it prices his «чудовищно плохо» where it was measured true | no money of its own: it sizes the tail (−845 $ under the cap, −1 344 $ without, in ten minutes, once in 13 moments) and decides path 3 | high: a few dates add several mass moments to the 13 | a download + ≈ 15 min of srv; a registration |
| 3 | **The cap against capital, and which fills get the slots** (first come takes the poorest fills of a mass moment in all three samples) | his open answer on «one limit in dollars and how many at once» | +1 185 $ on the window, +7 063 $ on set a, +243 $ on H1 — at 58 000 … 72 000 $ instead of 12 500 $; «deep levels only while ≥ 3 … 10 other coins were filled in the last minute» under the cap: +714 … +939 $ on the window, −6 … −13 % on H1, −5 … +2 % on set a | the sign of the big moments rests on 2 dates of 367 (22.08, the second wave of 04.12); per dollar the cap of 25 is the better row in 2 samples of 3 | counted here; the next number is path 2 |
| 4 | **The refill of a busy rung with a tape reaction** (the return reaction as the trigger) | «виртуальными лимитками», «реакций на возврат» — his | ≈ +360 $ on the window (44 refills at +8.17 $; with a turn 26 at +15.20 $, without 18 at −1.99 $) | low so far: the blind refill changed sign (−3.953 % on 719 seen, +3.367 % on 44); the reaction rows hold 1 – 42 fills on 2 – 7 dates | stored events (§ 6 of the record); its own protocol |
| 5 | **A real order only on the return** (the first touch is virtual everywhere) | «без реакций на возврат это будет чудовищно плохо» — his | up to the two places where his sentence is true: the first wave of a fall (−845 $) and the deep fill of a coin falling alone (−664 $) | low as a general rule: measured below the resting limit on pass 1 (§ 3.4), the continuation with a taker entry −0.079 % on the window; open only inside those two places | a new machine and a tape pass over ≈ 460 coin-days |

Path 1 goes first: it is his sentence, it needs no capital, it is the only path with two forward steps behind it, and it does part of the work of path 5 without a new machine (the coin that falls alone is, in the window, the often-filled coin). Path 2 goes second and runs beside it: it is cheap, it touches no unseen day of the forward read, and the owner's size question (path 3) should not go to him before it.

**The next count for path 1** (executor; `Type: run`; stored events only — `/data/tk1125/out-win`, `out-p5`, `out-p4`; no tape; ≈ 40 min of an executor + ≈ 10 min of srv, one niced unit; base: `critic_window.py` 468 s for sections A – G on three sets with the intervals, 96 s for the coin step):
1. At every D1 fill the column the bot knows: the coin's D1 fills in the trailing 30 / 60 / 90 days (the uncapped list, ending 8 ms before the fill) and the coin's coin-days in the sets over the same span, so the class is a rate.
2. The whole row of thresholds (no pick): the fill is taken when the trailing count is under X, X = 5 / 10 / 20 / 30 / 50 / none; then the first-come cap of 25; line B at 500 $ and the net % with both intervals; fills, months above zero, the worst coin and the worst date, the largest number open at once.
3. Month by month over the 13 calendar months (12.2025 … 12.2026): the label of the registered rule on every month for the row «all coins» and for each X — how many months each X moves and in which direction; the first 90 days of the store have no full history and are printed apart.
4. The opposite side beside: the often-filled coins alone, and their fills by depth and by the reaction columns of `R0` where they are refills — the material for «а где виртуальными».
5. The reading rule written in the report header before the numbers: the lead «holds» when the row under X is above the row «all coins» in both half-years and on the window by line B per fill and the neighbouring X on each side read the same sign; otherwise «not held».

Registration: the count itself needs none — every day in it is seen data, it is a description. A claim needs one: an amendment of P-TK1125 (`chron.py psec add --prereg`, amends PS-1416) written before any date after 13.12.2026 is listed — one new deciding row «D1 on coins with a trailing count under X, 25 positions, line B at 500 $», read by the same three-outcome rule on the new dates alone at the dates of the registered 60- and 90-date reads (14.12.2026 – 12.01.2027, – 11.02.2027); the trial counter goes 5 → 6. The registered D1 row keeps its cumulative reads unchanged.

**Path 2, sized:** dates by a rule written before the download — the five dates of 01.01 – 11.12.2025 with the largest ten-minute fall of BTCUSDT on public 1-minute bars (10 – 11.10.2025 is expected among them: догадка); the frozen machine and the report of the window on every coin-day of those dates (≈ 2 000 – 2 500 coin-days; ≈ 6 min of srv at the measured 0.147 s a coin-day, ≈ 15 min if the tapes of a fall are three times heavier: модель; the download size is not measured — the first command of the executor is the listing with sizes). Rows: cap 25 first come, no cap, cap 25 with «deep levels only while other coins fall», a far stop of 20 %. It needs its own short registration (an amendment section before the dates are listed): unseen data, described rows, the reading written before — per wave, the sign and the sum of each row, and how many waves read below zero. The trailing history of path 1 does not exist on those dates; path 1 is not read there.

### W3. Framing check of the window reading (his / ours)

| in the measure | his / ours | decides? |
|---|---|---|
| 25 positions at once, first come in time | ours | yes for the label: 3 at every cap up to 50, 2 at 100 and with none; the cap binds on one date of 30 |
| 500 $ a limit | ours (his answer is open) | yes: line B at 100 $ +0.10 $ a fill, at 1 000 $ −2.00 $; line A +0.98 $ |
| the universe: every coin with ≥ 60 day files, every coin-day | ours (PS-1417) | yes, and against his sentence: he asked to look for «те монеты»; the registered row rests a limit on every coin, the often-filled ones included (296 of 889 fills, −997 $) |
| no stop, time-out 600 s | his drawing / ours; his open question | yes for the worst fill (−84 %), little for the sum (W1) |
| one position per rung | ours | no: the stacked line beside reads the same on the free rungs (+0.671 % on 887) |
| the month as the unit of a read | ours | yes: outcome 3 is one month in six or seven for a line with the seen rate |
| «без реакций … чудовищно плохо» | his | true in two places (W0 item 5), not of the first touch in general |
| the card's «what changed is the market-wide fall (04.12 …; 05.12: 40 fills on 14 coins) with no return» | the executor's | half right: 04.12 is two waves, the first without a return and the second with one; 05.12 is one coin — BULLAUSDT, 3 fills, −170.3 % of the date's −162.2 % |

### W4. FIX list (card text; none changes the label or a measured number)

- `kb/task/TK-1125.md:209` → after «The uncapped row is not above the capped one only through moments … (by code)»: like for like, 91 % of the gap (+1 080 of +1 185 $) is the 181 fills the cap skips inside the two moments of 04.12; the cap binds on that date only (without it both rows are the same 609 fills, +413 $); first wave −1 344 $ without a cap and −845 $ with it, second wave +1 803 $ and +224 $.
- `kb/task/TK-1125.md:211` → add the depth distribution the registered § 2 asks for at outcome 3: 67 / 28 / 5 % of the fills at 4 – 6 / 6 – 10 / ≥ 10 % against 73 / 23 / 5 % and 68 / 24 / 7 % seen; the rate changed at the deep levels with the coin alone (≥ 10 %: −5.9 % on 22 fills against +2.4 and +3.6 %).
- `kb/task/TK-1125.md:213` → «the first-come cap decides which 25 of 116 fills of that fall are kept» → add: the first fills of a mass moment are the poorest in all three samples (W1); and the weak point the list lacks: one coin, BULLAUSDT, 51 fills, −766 $ — without it the capped row reads +0.89 $ a fill, without it and 04.12 +2.02 $.
- `kb/task/TK-1125.md:215` → «what changed is the market-wide fall inside the window (04.12 …; 05.12: 40 fills on 14 coins) with no return inside the exit» → two tail events: the first wave of 04.12 (the second wave returned) and one coin, BULLAUSDT (05.12 and 16.11 are its dates); «the uncapped line stays positive» → positive through the second wave of one date.
- `kb/task/TK-1125.md:219` – `:223` → Next: 1 = the count of W2 (mode by the coin's own fill history, stored events) and beside it the stress dates with their registration; then the amendment for the forward row; the refill with a tape reaction and the exit side after them; the download of the dates from 14.12.2026 for the registered 60-date read.
- `kb/task/TK-1125.md:225` → the owner questions get their numbers: the cap table of W1 (sum / capital on the three samples), the far-stop table; and one new question for him after the count of W2: which coins get a resting limit.

### W5. Axis lines and owner-rule lines (this reading)

False positive: the window's capped row (+107.1 % of one limit over 704 fills, line B −182 $) — best date 69 % of the net sum, best five coin-days 133 %, top-10 fills 94 %, the last week 99 %; the money sum is below zero, so no share of it is a share of a plus. The uncapped row (+1 003 $): the second wave of 04.12 is 180 % of it (+1 803 $), without that date +413 $. The lead of this reading (coins with fewer than 50 earlier fills, cap 25, +677 $ on 460 fills): its date and coin concentration is not computed; its interval covers zero on the window [−0.95, +3.64]; five class families were looked at and this is the one that orders both steps.
False negative: the rows that were steadier on the seen data did not stay so — the first fill of a coin-day +2.22 / +2.57 $ seen, −0.46 $ on the window; the quiet-minute row +2.97 / +6.78 $ seen, +0.01 $ (175 fills). Steadier here and not lower: the rarely-filled coins under the cap — lower end of the date interval +0.65 $ against +0.16 $ on set a with a larger sum (+6 703 against +5 545 $), 460 fills against 704 on the window with +677 against −182 $. A far stop of 20 % loses 17 % (H1) and 26 % (set a) of the money and cuts the worst fill from −52 … −84 % to −20 %. The caps of 5 and 10 lose less than 25 on the window (−20 and −54 $ against −182 $) and 11 … 37 % of the seen money.
Scope vs owner words: «как критик вернется - бери в разработку» → one reading of the registered read, one read-only count on stored events (the cap row, the gap opened, the coin's own history forward, a far stop), the ranked paths and the next count sized; no tape run, no registration made, no card edit, no page.
Speed first: `critic_window.py` on the stored events — 468 s (three sets, every interval 4 000 resamples over up to 15 531 coin-days) and 96 s (the coin step), one niced systemd unit on srv, no tape; the window run itself 2 291 s on 8 shards for 15 558 coin-days (0.147 s a coin-day against the base 0.185).

### Development (after the window)

- **What works and why.** The wick is there on unseen days at the seen rate of fills and above its same-depth twin (+0.352 % under the cap, +0.667 % without). It pays where the coin is rarely filled (+3.37 $ a fill on 593 fills of the window, +3.84 $ on set a, forward both times) and at the shallow levels with the coin alone (+1.63 $ a fill on 475). It does not pay on coins whose price is 4 % under the centre every other day (−3.37 $ on 296 fills), and the first minute of a market-wide fall can lose (−845 $ under the cap, once in 13 moments). Under the registered row these parts sum to zero in this month.
- **Next variants, outsiders included.** (1) The count of W2: the coin's trailing fill count as the mode switch, the whole row of thresholds, month by month — then its forward row by an amendment before the next dates are listed. (2) The stress dates with their registration — the size of the first wave on falls outside the 367 dates. (3) After (2): the cap rule with the numbers of both («deep levels only while other coins fall», a reserve of slots for the later fills) and the size question to the owner with the cap and stop tables. (4) The registered 60- and 90-date reads of the unchanged row (a download of the dates from 14.12.2026). (5) The refill with a tape reaction on the often-filled coins — the place where «виртуальными» has material (the 719 + 44 refills, `R0`). (6) A real order only on the return, inside the two places where his sentence is true. (7) A far stop at 20 – 30 % as insurance, with a slippage model. (8) The exit in steps (line A − line B on the exits at the centre: +869 $ on the window); the sell mirror (+0.492 % a fill, line B −0.17 $); new listings under 60 day files (outside the universe; the coins with no earlier fill read highest: +10.47 and +8.61 $ a fill); levels 2 – 4 % stay outsiders.
- **Not checked.** The coin mode as a rate and month by month (the count of W2); the concentration of its plus by date and coin; whether the often-filled class is a few collapsing coins or a state any coin passes through; a market-wide fall on dates outside the 367; the cap inside the fill machine (a skipped fill frees the rung); slippage of a stop in a fall; queue position, impact, the book, funding; Bybit on these dates; any date after 13.12.2026.

## Reading of coin mode (17.12.2026; a read-only count on the cache of `coin_mode.py` — the stored D1 fills of H1, a and the window; no tape, no new fills, no date after 13.12.2026)

Owner words: «как критик вернется - бери в разработку» · «вообще я думаю что надо поискать и те монеты где можно будет заранее выставляться на возврат. а где виртуальными лимитками» · «скорее всего без реакций на возврат это будет чудовищно плохо».

Read: `t3/tk1125-coin-mode` @ 8fcbb290f — the card (section «Coin mode …», State, Next), `kb/task/TK-1125/data/coin-mode/coin-mode-report.md` and `run-facts.md`, `tools/p42/tk1125/coin_mode.py` (the column, the cap, the rule, the shuffle), this record («Reading of the window», W2 and «The next count»). One count was made here: `tools/p42/tk1125/critic_coin_mode.py` (`count`, `count2`, `count3`, `refills`) on `/data/tk1125/coin-mode/cache.npz` and `/data/tk1125/out-p5`, output `kb/task/TK-1125/data/coin-mode/critic-reading.txt` (sections A – L). Units as before: line B at a 500 $ limit a fill, the first-come cap of 25, L 4 ms, no stop, fees inside; P = the 277 dates 12.03 – 13.12.2026 (H1c + a + W), seen = H1c + a; intervals 90 %, 4 000 resamples. Labels: измерено / модель / догадка. Every split of this section was made after the look: a description and a lead, not a trial.

Questions put: (1) does a coin-mode switch survive the multiple-comparison and scale problems — what exactly is there, and what is noise; (2) the next step ranked by ceiling × chance against his words, one next count with its size, srv cost and registration.

### M0. Answer

**FIX — the card text (M4); no measured number of the executor changes. His reading is honest: as the column was built, the switch is not above a random thinning of the same size (1 of 15 rows hold against 0.76; reproduced here with 2 000 shuffles: the largest of the 15 lifts on P is reached by 25.4 % of the shuffles). But that column mixes three things, and opened they read differently. What is there: a sorter of coins by their own fill history BEFORE the day — per fill, not in money.**

1. **The column opened (измерено, E and H of `critic-reading.txt`).** «The trailing count to the fill» = the coin's history before the day + the place of the fill inside the day. (a) **Which coin** — every fill of the day of a coin with fewer than 5 own D1 fills in the 30 / 60 / 90 days before the day: **+2.55 / +3.31 / +3.61 $ a fill under the cap against +1.36 $ for all fills, a lift of +1.20 $ [+0.29, +2.14] / +1.95 $ [+0.65, +3.26] / +2.26 $ [+0.59, +3.89] over dates**, above the baseline in each of H1c, a and W at every lookback (H1c +0.03 / +0.45 / +0.74, a +1.49 / +2.55 / +3.01, W +2.72 / +3.05 / +3.38 $). (b) **The place inside the day** — the coin's first 5 fills of a day whatever its history: a lift of −0.27 $ on P (H1c +0.28, a −0.67, W +0.16); no lift. (c) **Thinning under the cap** — a random class of the same size per date gives +0.37 / +0.58 / +0.77 $ a fill by itself (fewer fills, the cap binds less, the dates with many rarely-filled coins are the rich ones).
2. **Multiple comparisons, with the coin-day as the unit.** The class permuted among the coin-days with a fill of the same date (2 000 permutations; the 15 rows as one family, the largest standardised lift against the largest of each permutation): **3.5 % on P, 9.8 % on the seen months alone, 6.0 % on the window; 8 of 15 rows are above the baseline in all three samples against 1.85 by permutation (6.6 %)**. The executor's own column with only the coin permuted (the order inside the day kept): 2.6 % on P, 11.7 % on seen. Three definitions of the column were tried (rate, trailing count, before the day): times three the pooled figure is about 10 %. So: above chance inside its family, not established — in-sample, and the window is not blind for this family.
3. **The ladder.** Before the day the lift falls with the threshold at the two longer lookbacks: L 60: +1.95 / +1.15 / +0.54 / +0.46 / +0.06 $ at X = 5 / 10 / 20 / 30 / 50; L 90: +2.26 / +1.43 / +0.74 / +0.60 / +0.41 $. A dose, not one cell. At L 30 the lift sits in X = 5 and 10 (+1.20, +0.55 $) and is about zero above them.
4. **Two coins are half of it.** Without the best coin of the sample (HFTUSDT, one coin-day 07.08.2026: 61 fills, +2 254 $ = 27 % of the money of the all-fills row) and the worst (BULLAUSDT, −1 150 $) the lift reads **+0.61 / +1.18 / +1.26 $**; the ladder keeps its order at L 60 and 90. Over resampled coins the lift at X = 5 is [+0.24, +2.20] / [+0.58, +3.25] / [+0.50, +3.86].
5. **No money is added — the caveat that changes the decision.** The row before the day keeps +7 673 / +7 731 / +6 887 $ of the +8 501 $ of all fills on P with 48 / 37 / 30 % of the fills (H1c +1 366 against +3 137 $, a +5 479 against +5 545 $, W +828 against −182 $); without the two coins +5 350 / +5 435 / +4 550 $ against +7 376 $. Months with the sum above zero: 10 of 13 with the switch and 10 of 13 without. The class left out still earns: +0.57 $ a fill, +1 913 $ on P without a cap (+3 022 $ seen, −1 109 $ on the window). The switch says where the money per fill is thin and the tail is fat; it is not a lever on the sum.
6. **What separates the two classes (J).** On P at L 30 they are the same size and have the same wins: rarely-filled 3 395 fills, 1 260 exits at the centre for +26 974 $; often-filled 3 349 fills, 1 197 exits for +25 843 $. The whole gap is in the time-outs below −2 % of the limit: **669 fills, −23 042 $ against 845 fills, −33 064 $** (below −10 %: 131 · −10 820 $ against 231 · −18 762 $). The often-filled coin returns to the centre as often; when it does not, it is deeper. And the class is a state, not a name: all 137 coins of it were in the other class on other days (274 coins were never in it).
7. **Noise.** The count of «held» rows (1 of 15) as a measure of the switch — it tests a column that carries the day-order part; the rate column (7 of 15: the exposure is the frame of the stored coin-days, 0.382 / 0.494 / 0.057 fills a coin-day); the thresholds 10 – 50 of the trailing count (lift on P −0.08 … −0.39 $ at L 30; on the window they are the BULLAUSDT leave-out, as the card says); the lookback of 30 days on H1c (+0.03 $); the place of the fill inside the day (its sign is one coin-day: the later fills of HFTUSDT 07.08 are +2 493 $; without it +12 / +1 837 / −109 $ on H1c / a / W).

Two-axis cell (a label, not a closure): «rest in advance only on rarely-filled coins» — **per fill: a candidate true plus, in-sample, 3.5 % inside its family and about 10 % across the column definitions; in money: not placed, the sum is the same or lower on 277 dates and the months are no steadier.** His sentence «без реакций на возврат это будет чудовищно плохо», by class: on the rarely-filled coins a resting limit with no reaction reads +2.55 $ a fill; on the often-filled ones +1.02 $ on the seen months and −2.79 $ on the window (levels ≥ 10 %: −31.72 $ a fill on 16) — true of the often-filled coins in the window month, and the material for a reaction is their 845 deep time-outs.

### M1. The count, opened (измерено; `critic-reading.txt`)

**The executor's column against two nulls (lift on P under the cap, X = 5; observed · mean of the null · share of the shuffles at or above):**

| L | fills of the same date shuffled (his null) | coin-days of the same date permuted, the order inside the day kept | lift [90 % over dates] |
|---|---|---|---|
| 30 | +0.63 · +0.37 · 25.9 % | +0.61 · −0.21 · 1.2 % | +0.63 $ [−0.49, +1.65] |
| 60 | +1.44 · +0.58 · 5.1 % | +1.43 · +0.08 · 0.1 % | +1.44 $ [+0.12, +2.66] |
| 90 | +1.62 · +0.77 · 7.8 % | +1.62 · +0.02 · 0.1 % | +1.62 $ [+0.18, +2.94] |
| the 15 rows as one family: P / seen / W | 25.4 % / 59.8 % / 1.5 % | 2.6 % / 11.7 % / 4.7 % | |
| X = 5 above the baseline in H1c, a and W at all three L | 14.5 % of the shuffles | 2.4 % | |

The two nulls answer two questions. The first asks whether the class beats any class of the same size per date: it does not (a random one gains +0.4 … +0.8 $ a fill from the cap and from the dates). The second asks whether it matters WHICH coin carries the history, the unit being the coin-day: it does. The first null also breaks what the real column has — the fills of one coin-day share a class and the class takes the first fills of the day — so it is the stricter reading of the switch as built and the looser reading of the coin.

**The class «count < 5» opened, no cap (n · line B a fill · sum):**

| L | sample | taken: history before the day < 5, fill among the first of the day | left out: the later fills of the day of a rarely-filled coin | left out: an often-filled coin (history before the day ≥ 5) |
|---|---|---|---|---|
| 30 | H1c | 720 · +1.88 $ · +1 354 $ | 180 · +0.07 $ · +12 $ | 1 214 · +1.46 $ · +1 771 $ |
| 30 | a | 1 612 · +4.40 $ · +7 091 $ | 399 · +10.45 $ · +4 171 $ (without HFTUSDT 339 · +5.42 $ · +1 837 $) | 1 730 · +0.78 $ · +1 347 $ |
| 30 | W | 462 · +4.81 $ · +2 221 $ | 30 · −3.64 $ · −109 $ | 397 · −2.79 $ · −1 109 $ |
| 30 | P | 2 794 · +3.82 $ · +10 667 $ | 609 · +6.69 $ · +4 074 $ | 3 341 · +0.60 $ · +2 008 $ |
| 60 | P | 2 140 · +4.64 $ · +9 924 $ | 510 · +6.86 $ · +3 496 $ | 4 094 · +0.81 $ · +3 329 $ |
| 90 | P | 1 759 · +4.73 $ · +8 327 $ | 402 · +8.28 $ · +3 327 $ | 4 583 · +1.11 $ · +5 095 $ |

The trailing count drops two groups: the often-filled coins (thin: +0.60 … +1.11 $ a fill) and the later fills of a day of a rarely-filled coin — the richest group of the three on P (+6.69 … +8.28 $ a fill, +3 327 … +4 074 $), whose sign is set by set a (H1c +0.07 / −4.17 / −5.38 $ a fill at L 30 / 60 / 90; W −3.64 / +2.69 / +12.61 $ on 30 – 37 fills). That is why the executor's row keeps 55 – 62 % of the money and the row before the day 81 – 91 %.

**The class known before the day, the whole ladder (cap 25; fills · B a fill · B sum · lift [over dates] · share of the coin-day permutations at or above the lift):**

| L | X | H1c | a | W | P |
|---|---|---|---|---|---|
| 30 | 5 | 900 · +1.52 $ · +1 366 $ · +0.03 · 17.2 % | 1 770 · +3.10 $ · +5 479 $ · +1.49 · 9.0 % | 337 · +2.46 $ · +828 $ · +2.72 · 1.6 % | 3 007 · +2.55 $ · +7 673 $ · **+1.20 [+0.29, +2.14]** · 1.2 % |
| 30 | 10 | +0.51 · 4.9 % | +0.48 · 51.0 % | +0.91 · 17.7 % | 4 008 · +1.91 $ · +7 652 $ · +0.55 [−0.12, +1.21] · 9.2 % |
| 30 | 20 / 30 / 50 | +0.01 / −0.05 / −0.27 | −0.09 / −0.05 / −0.01 | +1.18 / +1.50 / −0.08 | +0.10 / +0.13 / −0.09 (sums +7 172 / +7 985 / +7 512 $) |
| 60 | 5 | 705 · +1.93 $ · +1 364 $ · +0.45 · 13.7 % | 1 330 · +4.15 $ · +5 523 $ · +2.55 · 3.5 % | 303 · +2.79 $ · +845 $ · +3.05 · 0.8 % | 2 338 · +3.31 $ · +7 731 $ · **+1.95 [+0.65, +3.26]** · 0.1 % |
| 60 | 10 | +0.48 · 11.7 % | +1.56 · 4.8 % | +1.05 · 17.6 % | 3 360 · +2.50 $ · +8 403 $ · +1.15 [+0.31, +1.97] · 1.5 % |
| 60 | 20 / 30 / 50 | +0.09 / −0.06 / −0.33 | +0.76 / +0.62 / +0.15 | +0.64 / +1.12 / +0.66 | +0.54 / +0.46 / +0.06 (sums +8 252 / +8 942 / +7 898 $) |
| 90 | 5 | 647 · +2.22 $ · +1 437 $ · +0.74 · 8.4 % | 1 016 · +4.61 $ · +4 688 $ · +3.01 · 5.9 % | 244 · +3.12 $ · +762 $ · +3.38 · 0.5 % | 1 907 · +3.61 $ · +6 887 $ · **+2.26 [+0.59, +3.89]** · 0.1 % |
| 90 | 10 | +1.00 · 2.4 % | +1.85 · 6.6 % | +0.87 · 23.6 % | 2 871 · +2.79 $ · +8 000 $ · +1.43 [+0.42, +2.45] · 0.2 % |
| 90 | 20 / 30 / 50 | +0.24 / −0.08 / −0.35 | +1.07 / +0.87 / +0.65 | +0.53 / +1.24 / +1.35 | +0.74 / +0.60 / +0.41 (sums +8 425 / +9 100 / +9 342 $) |

All fills: 6 273 · +1.36 $ · +8 501 $ (H1c +3 137 $, a +5 545 $, W −182 $). The family of 15: 3.5 % (P), 9.8 % (seen), 6.0 % (W), 15.5 % (H1c), 11.7 % (a). The only rows whose sum is above all fills are the far end of the long lookback — leave out only the coins with 30 or 50 and more fills in the 90 days before the day: +599 and +841 $ on 277 dates (lift +0.60 [+0.07, +1.14] and +0.41 [+0.01, +0.81], permutation 1.5 % and 1.8 %); without HFTUSDT and BULLAUSDT they read −560 and +208 $ against all fills.

**Leave-outs, months, the window by halves (X = 5 before the day):**

| L | lift on P | without BULLAUSDT | without the 3 worst coins of all fills | without HFTUSDT and BULLAUSDT | months of P with the lift above zero | the 13 months: lift above zero · the row's sum above zero (all fills 10) | the window 14 – 28.11: row / rest | 29.11 – 13.12: row / rest |
|---|---|---|---|---|---|---|---|---|
| 30 | +1.20 | +0.97 | +0.82 | +0.61 | 6 of 10 | 8 · 10 | 119 · +3.45 $ / 138 · −5.37 $ | 218 · +1.92 $ / 259 · −1.42 $ |
| 60 | +1.95 | +1.73 | +1.48 | +1.18 | 6 of 10 | 8 · 9 | 99 · +4.19 $ / 158 · −4.72 $ | 204 · +2.11 $ / 300 · −1.14 $ |
| 90 | +2.26 | +2.01 | +1.74 | +1.26 | 8 of 10 | 10 · 9 | 86 · +2.35 $ / 171 · −3.12 $ | 158 · +3.54 $ / 353 · −0.93 $ |

Month by month at L 30 (row | all fills): 03.2026 −1 152 | −1 513 $, 05.2026 −129 | +270 $, 06.2026 +19 | +1 377 $, 07.2026 −708 | −505 $, 08.2026 +3 081 | +2 299 $, 10.2026 +1 388 | +345 $, 11.2026 +1 145 | +810 $, 12.2026 +108 | −464 $. The switch moves the last three months up and 05 – 07.2026 down: it turns 12.2026 above zero and 05.2026 below it; 03.2026 and 07.2026 stay below.

**The scale problem.** The trailing history of the seen samples is cut by the frame (coin-days with an in-state minute that passes 2 – 3 had not opened), so the same X is a wider class there than on full coverage. Inside the window the history goes from 25 % full coverage (first half, L 30) to 71 % (second half): the row reads above the rest in both halves at every lookback (table above), the class is 46 % and 59 % of the fills. The sign does not turn with the scale; the size of X on the exact scale is not calibrated by any sample. For a forward row the problem ends by itself at L 30: from 14.12.2026 the 30 days before the day lie inside the window, which holds every coin-day. The fill-in run over 15.10 – 13.11.2026 (≈ 38 min of srv, card Next 3) is needed only if a lookback of 60 or 90 days enters a registered row.

**The 847 against 719 refills — reconciled (`refills`):** skipped refills (buy, level ≥ 4 %) of pass 5 by its group: set i 128 at −0.326 %, the stacked coin-days of a 698 at −4.209 %, of b 21 at +4.550 %. The card's 719 at −3.953 % are a + b (the stacked coin-days); the cache of the coin-mode count adds the 128 of set i: 847.

**The two classes at L 30, no cap (who is in them, where the losses sit):**

| sample | class | coins | coin-days with a fill | fills | B a fill | sum | exits at the centre | time-outs with net ≤ −2 % | of them ≤ −10 % | levels ≥ 10 % |
|---|---|---|---|---|---|---|---|---|---|---|
| seen | < 5 | 386 | 1 580 | 2 903 | +4.38 $ | +12 724 $ | 1 060 · +22 949 $ | 565 · −19 857 $ | 111 · −9 406 $ | 207 · +25.62 $ |
| seen | ≥ 5 | 127 | 1 139 | 2 952 | +1.02 $ | +3 022 $ | 1 051 · +22 621 $ | 730 · −28 020 $ | 195 · −15 588 $ | 175 · +6.43 $ |
| W | < 5 | 223 | 306 | 492 | +4.29 $ | +2 112 $ | 200 · +4 025 $ | 104 · −3 185 $ | 20 · −1 414 $ | 24 · +19.34 $ |
| W | ≥ 5 | 38 | 154 | 397 | −2.79 $ | −1 109 $ | 146 · +3 222 $ | 115 · −5 045 $ | 36 · −3 174 $ | 16 · −31.72 $ |
| P | < 5 | 411 | 1 886 | 3 395 | +4.37 $ | +14 836 $ | 1 260 · +26 974 $ | 669 · −23 042 $ | 131 · −10 820 $ | 231 · +24.97 $ |
| P | ≥ 5 | 137 | 1 293 | 3 349 | +0.57 $ | +1 913 $ | 1 197 · +25 843 $ | 845 · −33 064 $ | 231 · −18 762 $ | 191 · +3.23 $ |

**The time from the fill to the exit at the centre (what an order placed only after a reaction could still take; P, no cap):** often-filled coins — under 1 s 54 exits · +1 078 $, 1 – 10 s 33 · +692 $, 10 – 60 s 228 · +5 036 $, 60 – 600 s 882 · +19 036 $: **93 % of the win money comes later than 10 s after the fill, 74 % later than a minute**; rarely-filled — 172 · +3 086 $ / 109 · +2 388 $ / 210 · +4 329 $ / 769 · +17 171 $ (80 % and 64 %). On this cell the return is slow. The earlier measurement against the gate (§ 3.4: the gate removes the instant returns, on deviation levels of day-picked coin-days) does not carry over as it stands: here there is time to wait for a reaction.

### M2. Question 2 — the paths, ranked by ceiling × chance (ceilings are модель: line B at 500 $, Binance tape, no queue, P = 277 dates)

| # | path | his words | ceiling | chance | cost |
|---|---|---|---|---|---|
| 1 | **A reaction on the return at the D1 touch, by coin class**: the limit is virtual, the real order goes in only after a tape reaction; the often-filled coins first, the rarely-filled beside | «виртуальными лимитками», «реакций на возврат», «скорее всего без реакций на возврат это будет чудовищно плохо» — his, and he expects it to be the core | the deep time-outs: −18 762 $ (often-filled) and −10 820 $ (rarely-filled) at net ≤ −10 %, −33 064 and −23 042 $ at ≤ −2 % — up to +2 030 and +1 170 $ per 30 dates for the ≤ −10 % bucket alone (an upper bound: every such fill avoided, every win kept) | not measured on this cell. For: 93 % of the win money exits later than 10 s after the fill; the classes differ in the deep time-outs only. Against: on deviation levels the gated entry was below the resting limit (§ 3.4); the «turn» known before a refill does not sort the 685 refills of often-filled coins on P (−4.013 % with, −3.550 % without) | one executor ≈ 2 h + ≤ 8 min of srv (tape of 3 828 coin-days) |
| 2 | **The forward row of the switch** (rest in advance only on coins with fewer than 5 own D1 fills in the 30 days before the day) | «те монеты где можно будет заранее выставляться» — his | per fill +1.20 … +2.26 $ (+0.61 … +1.26 $ without two coins); in money −828 $ on 277 dates for this row (−828 … +841 $ over the ladder), +1 010 $ on the window; the worst coin −653 instead of −1 198 $ (no cap) | 3.5 % inside its family, ≈ 10 % across the definitions, 9.8 % on the seen months; forward twice before by the cumulative class (W1 of the window reading) | no srv; ≈ 20 min of text; the first number at the 60-date read (dates to 12.01.2027) |
| 3 | **Stress dates of a market-wide fall** | none (ours) | no money of its own; sizes the tail (−845 $ under the cap, −1 344 $ without, once in 13 moments) and decides path 4 | high | a download + ≈ 15 min of srv; a registration |
| 4 | **The cap against capital** | his open answer on the size | as in W2: +1 185 $ (W), +7 063 $ (a) at 58 000 … 72 000 $ | the sign of the big moments rests on 2 dates of 367 | counted; the next number is path 3 |
| 5 | **A real order only on the return everywhere** | «подсовывать лимитки ТОЛЬКО на возврат» — his | — | — | it is the «rarely-filled beside» column of path 1: one count answers both |

Path 1 goes first. It is his core sentence; its ceiling is the largest number on the table (the deep time-outs are −29 582 $ against a net +16 749 $ of all fills without a cap on P); it is the «а где виртуальными» half of his coin sentence, which this count left as «skip»; and one fact measured here raises its chance on this cell — the return is slow. The switch (path 2) is not a count: it is a registration that costs no srv and yields no number for four weeks; it is written beside path 1, before any date after 13.12.2026 is listed.

**The next count: the reaction on the return at the D1 touch** (executor; `Type: run`; no engine; no registration — every date is seen data, a description).
- **Data.** The Binance prints of the tick store `/data/p42-tk599/tick-store`: every coin-day of 12.12.2025 – 13.12.2026 is on srv (passes 3 – 5 and the window ran from it). His reactions — «повторяющийся объём», «скорость ленты», «затухание» — are tape reactions: the data see the object. Not used and not checked: the book. Bybit: 20 coin-days in `/data/bybit-tape`, no date of the window — no sentence about Bybit. The stored events carry the reaction columns only for the 891 skipped refills (`R0`); for a first touch the tape is read again. The store was not listed past 13.12.2026 here.
- **Size.** The D1 touches are the stored fills: 7 904 on 3 828 coin-days with a fill (1 505 of them hold a fill of an often-filled coin; 3 822 fills). Srv: ≤ 8 min on 8 niced shards (модель: ≤ 1 s a coin-day with a fill; the window averaged 0.147 s over all coin-days, 2 291 s for 15 558).
1. At every stored D1 fill (the virtual touch at `ti`, the registered level) read the prints of (ti, ti + 600 s] and the reaction columns as known at each instant, by the definitions of `wick_sample.py` used for `R0`, anchored at the touch: tape decay (`dtA ≥ 500 ms` and `v500 ≤ 0.25 × peak`), with-us flip (`n1k ≥ 5` and `wus ≥ 0.6`), repeating volume (`v500` against the peak), and the price-alone twin «turn» (retrace ≥ 25 %). The cut points are the ones already in `coin_mode.refill_rows`; no new cut.
2. The real order, only on the return: at the first instant a reaction is true + 4 ms — (a) a taker buy; (b) a maker buy at the last print, filled only by a later print through it. Exit as registered: a maker limit at the centre of the touch, time-out by taker 600 s after the touch; fees 1.4 / 3.5, line B at 500 $. A touch with no reaction earns 0.
3. Rows: 4 reactions × 2 entries, beside the resting limit (the stored fill) and «skip» (0) on the same touches; by class (the count before the day under 5 / at or above 5, L 30), by H1c / a / W / P, by depth 4 – 6 / 6 – 10 / ≥ 10 %. The measure is the money sum of the row on the class, since a skipped touch earns nothing: against the resting sum and against zero.
4. Twins in the same pass: «wait only» — the same delay after the touch with no condition (separates the reaction from the wait); the reaction instant shifted to another touch of the same coin-day.
5. Printed for every row: how many of the deep time-outs (net ≤ −10 %: 231 + 131 on P) are still entered and their sum; how many of the exits later than 10 s are kept and at what entry price against the level; months, the worst coin, the best date and coin share.
6. The reading rule written in the report header before the numbers: a reaction row leads on a class when its sum is above the resting sum and above zero in each of H1c, a and W and above its «wait only» twin; otherwise not held. Rows tried go into the counter of the family (8 + twins).

**Beside it, the amendment for the switch** (`chron.py psec add --prereg`, amends PS-1416; the coordinator or the executor; before any date after 13.12.2026 is listed): one new deciding row — «D1 as registered, a resting limit only on a coin with fewer than 5 own D1 fills (the uncapped list of the frozen machine: fills the bot sees on the tape whether or not it holds the order) in the 30 days before 00:00 UTC of the date; every fill of that date; 25 positions; line B at 500 $» — read by the same three-outcome rule on the new dates alone at the registered 60- and 90-date reads; the trial counter 5 → 6; the registered row keeps its reads. Described beside, not deciding: the lift against the registered row with its interval over dates, the ladder 10 / 20 / 30 / 50, the lookbacks 60 and 90 (mixed coverage, said so), the trailing-to-the-fill column, the class left out. Why these two numbers and not the best cell: 30 days is the one lookback whose history is at full coverage on every new date — it is the weakest of the three in-sample (+1.20 $ against +1.95 and +2.26); 5 is the lowest rung of a ladder that falls with X. What to expect (догадка from the window): ≈ 11 fills a date, so one 30-date read of the row has an interval of about ± 2.4 $ and most likely reads outcome 2; the count used here took the 30 days before the coin's first fill of the day, the amendment's «before 00:00» differs by the part of the oldest day. If the reaction count gives a row, it enters by a second amendment before the same listing.

### M3. Framing check of the coin-mode count (his / ours)

| in the measure | his / ours | decides? |
|---|---|---|
| the trailing count runs to the fill (the fills of the same day are inside) | ours — this critic's spec (W2 item 1) | yes: his word is «заранее» — a class known before the day; the column as built also switches a coin off in the middle of its day, and that part has no lift and costs 26 – 32 % of the money. His reading is run here beside ours (M1) |
| the often-filled coin gets nothing («virtual or skipped») | his «а где виртуальными» — measured as skip only | yes: «virtual» is not measured at all yet; it is the next count |
| line B a fill as the number that reads the rule | ours | yes: per fill the row is above, in money it is the same or below |
| the ladder 5 … 50, the lookbacks 30 / 60 / 90 | ours | 5 is the edge of the ladder; nothing below it was read |
| the rule «held» with the neighbour and three samples | ours (this critic's spec) | yes for the count 1 of 15: the lowest rung has one neighbour, and the column carries the day-order part |
| the rate column | ours (this critic's spec) | no: on these samples its exposure is the frame, not the coin |
| the cap of 25 first come, 500 $ | ours; his answer is open | yes for the size of every lift under the cap: a thinner list gains +0.4 … +0.8 $ a fill from the cap alone |
| the fills of the uncapped list as the coin's history | ours | no: the bot sees them on the tape; said in the amendment row |
| «без реакций на возврат это будет чудовищно плохо» | his | true of the often-filled coins in the window month (−2.79 $ a fill, −1 109 $), not of the rarely-filled ones (+2.55 $ under the cap) and not of the seen months (+1.02 $) |

### M4. FIX list (card text; no measured number of the executor changes)

- `kb/task/TK-1125.md:223` → after the caveat on the shuffle: the column is the coin's history before the day plus the place of the fill inside the day; the first part reads +2.55 / +3.31 / +3.61 $ a fill (lift +1.20 [+0.29, +2.14] / +1.95 [+0.65, +3.26] / +2.26 [+0.59, +3.89]) and keeps 90 / 91 / 81 % of the money, the second has no lift (−0.27 $), and a random class of the same size gains +0.37 … +0.77 $ from the cap and the dates; the coin-day permutation of the family of 15: 3.5 % on P, 9.8 % on the seen months.
- `kb/task/TK-1125.md:224` → «the trailing count does not reproduce the cumulative class» → it does once the day-order part is taken out: before the day the ladder falls with X at L 60 and 90 (+1.95 … +0.06, +2.26 … +0.41 $).
- `kb/task/TK-1125.md:227` → «the skipped-refill list … is not reconciled with the 719 of the card» → reconciled: 719 = the stacked coin-days of a and b (698 + 21); the 847 add the 128 refills of set i (−0.326 %).
- `kb/task/TK-1125.md:229` → «the part that reads above … is the rarest class» → add: half of the lift is two coins (HFTUSDT 07.08.2026 +2 254 $, BULLAUSDT −1 150 $: +0.61 / +1.18 / +1.26 $ without them); the row adds no money (+7 673 against +8 501 $) and no month above zero (10 of 13 both); the two classes have the same wins (+26 974 and +25 843 $) and differ in the time-outs below −2 % (−23 042 against −33 064 $); «the exact count at full coverage (≈ 38 min)» → needed only for a lookback of 60 or 90 days; at 30 days the forward history is exact from 14.12.2026.
- `kb/task/TK-1125.md:236` – `:240` → Next: 1 = the reaction on the return at the D1 touch by coin class (M2, the next count); beside it the amendment for the row before the day (L 30, X 5), written before any date after 13.12.2026 is listed; then the stress dates with their registration; the fill-in run of 15.10 – 13.11.2026 leaves Next 3.
- `kb/task/TK-1125.md:244` → the owner question «which coins get a resting limit» gets its numbers: the coins with fewer than 5 own fills in the 30 days before the day — +2.55 $ a fill against +1.36 $, 90 % of the money, half the fills, the worst coin −653 instead of −1 198 $ (no cap); the others earn +0.57 $ a fill and hold the deep time-outs (−33 064 $) — the place for the virtual limit.
- `kb/task/TK-1125/data/coin-mode/coin-mode-report.md:14` → rows tried in the family: 44 + 15 (the ladder before the day) + 3 (the first 1 / 2 / 5 fills of a coin-day) = 62; corrected inside each family of 15 by the permutation, not across the definitions.

### M5. Axis lines and owner-rule lines (this reading)

False positive: the leader «before the day, L 30, X 5» (P, cap 25, +7 673 $ on 3 007 fills) — the last quarter of the dates (from 05.10.2026) 35 % of its sum, the best month (08.2026) 40 %, the best date 30 %, the best coin HFTUSDT 30 % (one coin-day), top-10 fills 13 %; its lift +1.20 $ a fill falls to +0.61 $ without HFTUSDT and BULLAUSDT and is above zero in 6 of 10 months of P; the family share 3.5 % is in-sample, about 10 % across the three column definitions, 9.8 % on the seen months alone. The executor's leader (trailing count < 5, L 30, +4 908 $): last quarter 54 %, best month 42 %, best date 9 %, best coin 7 %, top-10 fills 13 %; its lift is reached by 25.9 % of the shuffles.
False negative: the all-fills row is as steady by its own months (10 of 13 above zero, the same as with the switch) and holds +828 $ more on P (+8 501 against +7 673 $); the switch is steadier only in the tail coin (−653 against −1 198 $, no cap) and the last three months. The trailing-count row is the least concentrated (best date 9 %, best coin 7 %) and loses 42 % of the money. The far rungs of the long lookback (leave out only coins with ≥ 30 or ≥ 50 fills in 90 days) are the only rows above all fills in money (+599, +841 $) with a small lift (+0.60, +0.41 $) — and without the two coins they read −560 and +208 $. The class left out is not a loss: +1 913 $ on P, +3 022 $ on the seen months.
Scope vs owner words: «как критик вернется - бери в разработку» → one reading of the coin-mode count and one read-only count on its cache (two nulls, the class opened, the ladder before the day, leave-outs, the refill reconciliation, the time to the exit); the paths ranked and one next count sized; no tape run, no registration made, no card edit, no page.
Speed first: `critic_coin_mode.py` on the cache — 75 s (`count`: 2 × 2 000 shuffles), 40 s (`count2`: 2 000 permutations), under a minute each for `count3` and `refills`, 8 niced processes on an idle srv (load 0.19), no tape; base: the executor's null 15 s for 2 × 500 shuffles. The proposed fill-in run of 38 min is taken out of Next (not needed at L 30).

### Development (after coin mode)

- **What works and why.** The coin's own fill history before the day sorts the money per fill: +2.55 … +3.61 $ a fill on the coins with fewer than 5 fills in the last 30 – 90 days against +1.36 $ for all, in all three samples, with a ladder that falls with the threshold. Mechanism (measured, not a guess any more): both classes return to the centre equally often (1 260 and 1 197 exits, +26 974 and +25 843 $); the often-filled coin differs in what happens when it does not return — 845 time-outs below −2 % for −33 064 $ against 669 for −23 042 $. It is a state a coin passes through (all 137 often-filled coins were rarely-filled on other days), which is why a class fixed in advance can follow it. The return is slow (93 % of the win money later than 10 s), which leaves room for a reaction.
- **Next variants, outsiders included.** (1) The reaction on the return at the D1 touch, by class (M2) — the «virtual» half of his sentence and the place of the largest number on the table. (2) The forward row of the switch by amendment, L 30, X 5, before the next dates are listed. (3) The stress dates with their registration. (4) The far rungs of the long lookback (leave out only the coins with ≥ 30 … 50 fills in 90 days) — the only rows that add money; they need the fill-in run of 15.10 – 13.11.2026 for an exact forward history. (5) The later fills of a day of a rarely-filled coin (+6.69 $ a fill on 609, one coin-day is 61 % of it) — the refill question on the good class; its material is in the pass of (1). (6) A larger limit on the rarely-filled class in place of the slots the switch frees — the one way the switch could become money; it needs the exit capacity by class. (7) The registered 60- and 90-date reads, the cap rule after the stress dates, a far stop as insurance, the exit in steps, the sell mirror — as in the window reading.
- **Not checked.** The reaction at a first touch (no stored column); the history at full coverage before 14.11.2026 and X on the exact scale; the classes on Bybit; the switch inside the fill machine (a coin switched off frees its rungs and its slots); the draw-down of the row against all fills; the queue, impact and the book; whether the deep time-outs of the often-filled class cluster in the mass moments; any date after 13.12.2026.

## Reading of the per-coin fit (17.12.2026; a read-only count on the stored tables of `coin_fit.py` — no tape, no new fills, no date after 13.11.2026)

Owner words: «идея изначальная такая что монеты часто ускоряются с высоким натром. очень высоким натром. и часто показывают свечи с очень длинными шпилями. мы можем вычислять такие монеты, строить там калман и что то типа границ/крокодила/стандартных отклонений по мад или как то еще на основе отклонений будут разбросаны лимитки лимитки следуют за ценой. задержка 4 мс. лимиток может быть сколько угодно много можно приделать какую нибудь реакцию на возврат чтобы было за что зацепиться нупример реакцией может быть повторяющийся объём или скорость ленты или затухание или что то еще надо придумать это не должно быть переносимым это должно быть именно подгонкой потому что скорее всего это алгоритмические высеры одноразовые важно адаптироваться к ним в моменте на монете свои рисунки» · «Причем тут средние. Я де говорил средних тут нет. Тут берется монета и заранее подстраивается» · «видишь еще рождается классификация шпилец шпили так сказать "в отсечку", со сломом структуры графика, и просто шпили с мгновенным возвратом в секундную условно свечу» · «надо поискать и те монеты где можно будет заранее выставляться на возврат а где виртуальными лимитками». During this reading: «46 монет не могут быть выборкой. ищи рычаги» · «это дохуя монет» · «ой даже не 46 а 145» · «это почти весь двигающийся рынок» · «мы можем взять топ 20 монет по волатильности за которыми следим, и выбирать из них которые торгуются» · «объём вообще любой мне кажется от ляма» · «опять ты блять в средние числа уводишь зачем. судя по выводу.»

Read: `t3/tk1125-coin-fit` @ 2e6397c62 — the card (sections «Step 0 …», «Per-coin fit …», Next), `kb/task/TK-1125/data/coin-fit/report.md`, `run-facts.md`, the tables, `kb/task/TK-1125/data/setups/`, `tools/p42/tk1125/coin_fit.py` (the kernels line by line), `coin_fit_agg.py` (the columns). One count was made here: `tools/p42/tk1125/critic_coin_fit.py` on `bursts-traded.csv`, `controls.csv`, `setups/events.csv`, output `kb/task/TK-1125/data/coin-fit/critic-reading.txt` (sections A – G). Unit of this reading: one traded burst WINDOW of the fit (coin, time GMT+4, class, what the fit did, $ at 500 $ a position, fees inside); the class is the actual class of the window's burst (ex post). No per-fill mean and no pooled total is used as the reading: a sum below is a count of named windows with their money.

Questions put: (1) where the money goes — class, depth, exit, coin; does the simulator do what he said; (2) the levers, each by the bursts it changes and its price in $ on the same bursts where the stored output has it; one next count.

### F0. Answer

**FIX — the card text (F5); no measured number of the executor changes (the fit −7 155 $ on 6 856 fills and the class sums reproduce from the stored table).**

- **What the fit got right and wrong, by windows.** 1 175 windows were traded. 766 were won (+35 564 $), 240 ended between 0 and −50 $ (−2 603 $), **169 ended below −50 $ and carry −40 115 $ — every one of the 169 holds a 600-s time-out (0 of 169 without one)**. The minus is not the grid and not the returns: it is 169 windows where a position was held 10 minutes without a stop through a move that did not come back, up to about −56 % of a position a time-out (ESPORTS 25.05.2026 15:47: 4 fills, 3 time-outs, −843 $; B 05.09.2026 10:18: 6 fills, 6 time-outs, −1 365 $).
- **It is not only class B.** Of the 169: B 28 windows −9 635 $; C 103 windows −22 479 $; the 23 «no class» windows −6 308 $; A 15 windows −1 693 $. The class is attached to the catalogued wick, and the worst C windows are breaks of the WINDOW around a wick that itself returned (ESPORTS 25.05: the wick back 183 % at 60 s, the window −843 $ on the wick's side; BTR 11.08.2026 08:53; XNY 23.10.2026 20:28; AGT 03.11.2026 16:56). «В отсечку» as coded sees 28 of the 169.
- **Lever 1, the selector, splits right from wrong better than the class does.** 118 of the 169 losing windows (−29 761 $) are on a coin whose previous burst was more than 72 h before; 23 of the 28 B tails and 19 of the 23 «no class» tails are there. The fit on the windows where the coin's previous burst was ≤ 72 h before: **+8 573 $ on 560 traded windows, coins up 55 / down 23, months up 10 of 12, days up 174 / down 58**; on the other 615 traded windows **−15 728 $, coins 38 / 58, months 3 of 12**. Found after the look (about 45 selector cuts in 9 families were looked at, `critic-reading.txt` B – C); the windows are chosen by the outcome; the stored windows are under 1 % of the hours such a rule would rest (F2 row 1, the caveat that decides).
- **«Top 20 by volatility» alone does not split them; «которые торгуются» does.** NATR rank ≥ 0.966 before the candle (≈ top 20 of 592, the live-coin count per date is not in the table): 808 bursts on 110 coins, the fit −5 605 $ (37 / 41). Inside the top 20 with a burst in the last 72 h: +3 451 $ (27 / 20); inside the top 20 without one: −9 057 $ (35 / 37). Under his «a handful at a time»: the ≤ 72 h set is 3 coins a day (9 days in 10 at most 5, never above 8) against 6 a day (up to 20) for the 145.
- **The simulator is a narrower version of his sentence (F3):** no tape reaction at all (one trigger, a 25 % retrace, and it is not a reaction: 13 of the 30 worst windows were virtual limits filled on the bounce of a break); no fit «в моменте» (a burst of the same episode is not used, 772 of 2 192 bursts have the previous one over 7 days back); the exit does not follow the price (target frozen at the entry second, no stop); the selector is «почти весь двигающийся рынок».

### F1. The cases (измерено; `critic-reading.txt` D)

Columns: coin · first event GMT+4 · wick side · depth % · actual class · class predicted from the coin's earlier bursts · time since the coin's previous known burst · NATR rank before the candle · what the fit chose · fills · time-outs · $ on the wick's side · $ on the other side · $ of the window · how far back at 30 – 60 s (1 = at the centre).

**The 30 worst traded windows:**

| coin | time GMT+4 | wick | depth % | class | pred | prev burst | rank | chosen | fills | time-outs | $ wick side | $ other side | $ | back at 60 s |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| B | 05.09.2026 10:18 | up | 59.1 | B | C | > 30 d | 0.983 | resting f 1 | 6 | 6 | −1 366 | 0 | −1 365 | 0.14 |
| PLAY | 31.05.2026 13:02 | down | — | none | C | 117 h | 0.979 | resting f .5 | 7 | 7 | 0 | −1 161 | −1 161 | — |
| PLAY | 29.03.2026 01:12 | up | 33.8 | B | C | > 30 d | 0.992 | resting f 1 | 12 | 5 | −925 | 51 | −874 | 0.15 |
| BTR | 11.08.2026 08:53 | up | 4.3 | C | C | > 30 d | 0.962 | virtual f .5 | 11 | 5 | −871 | 1 | −870 | 0.92 |
| ESPORTS | 25.05.2026 15:47 | down | 9.2 | C | C | 19 h | 0.998 | resting f 1 | 4 | 3 | −843 | 0 | −843 | 1.83 |
| TUT | 09.08.2026 11:16 | down | 30.0 | C | C | 132 h | 0.998 | virtual f 1 | 25 | 8 | −748 | −80 | −827 | 0.21 |
| AGT | 08.05.2026 05:49 | up | 34.5 | B | A | 10 h | 0.971 | virtual f 1 | 5 | 5 | −773 | 0 | −773 | 0.20 |
| NAORIS | 22.06.2026 01:42 | up | 23.4 | C | A | 242 h | 0.920 | resting f .5 | 10 | 5 | −753 | 2 | −751 | 0.10 |
| EVAA | 12.07.2026 04:34 | up | 5.3 | C | C | 62 h | 0.998 | virtual f .5 | 6 | 6 | 0 | −704 | −704 | 1.33 |
| AIO | 31.07.2026 08:50 | down | 22.7 | B | C | 187 h | 0.985 | resting f .5 | 9 | 8 | −647 | 0 | −647 | 0.19 |
| CLO | 07.05.2026 13:28 | up | 34.1 | B | C | > 30 d | 0.936 | resting f .5 | 6 | 5 | −593 | 0 | −593 | 0.27 |
| BULLA | 25.01.2026 14:25 | down | 7.5 | C | C | 23 h | 0.960 | resting f .5 | 14 | 10 | 0 | −535 | −535 | 1.04 |
| ONG | 20.08.2026 17:31 | up | 15.1 | C | C | 59 h | 0.932 | virtual f 1 | 8 | 8 | −529 | 0 | −529 | 0.17 |
| KOMA | 07.09.2026 14:09 | down | — | none | A | 287 h | 0.979 | virtual f 1 | 9 | 7 | 2 | −525 | −523 | — |
| AKE | 30.04.2026 02:57 | up | 17.1 | C | C | 150 h | 0.969 | resting f .5 | 9 | 5 | −519 | 0 | −519 | 0.37 |
| POWER | 23.02.2026 23:56 | down | 15.3 | C | C | 5 h | 0.992 | resting f 1 | 18 | 13 | −354 | −161 | −514 | 0.36 |
| XPIN | 17.08.2026 09:09 | down | 10.1 | C | C | 170 h | 0.961 | resting f .5 | 10 | 7 | −498 | 0 | −498 | 0.17 |
| AIOT | 28.05.2026 06:42 | down | 21.1 | B | C | 333 h | 0.988 | resting f 1 | 7 | 7 | −477 | 0 | −477 | 0.35 |
| AGT | 03.11.2026 16:56 | up | 8.1 | C | A | 111 h | 0.998 | resting f .5 | 19 | 6 | −473 | 0 | −473 | 0.86 |
| TAC | 29.06.2026 11:22 | down | — | none | C | 644 h | 0.911 | resting f 1 | 8 | 8 | 0 | −471 | −471 | — |
| BLUAI | 11.03.2026 00:32 | up | 13.0 | B | C | 688 h | 0.937 | virtual f 1 | 8 | 8 | −458 | 0 | −458 | 0.20 |
| 1000RATS | 31.07.2026 17:57 | up | 22.3 | C | C | 426 h | 0.902 | virtual f 1 | 6 | 6 | −455 | 0 | −455 | 0.12 |
| HEI | 06.06.2026 10:13 | up | 12.3 | B | C | 126 h | 0.971 | virtual f 1 | 5 | 5 | −439 | 0 | −439 | 0.25 |
| XNY | 23.10.2026 20:28 | up | 3.2 | C | C | 54 h | 0.980 | virtual f 1 | 8 | 8 | −425 | 0 | −425 | 1.18 |
| BR | 14.04.2026 18:25 | down | 8.1 | C | C | 218 h | 0.942 | virtual f .5 | 9 | 5 | 0 | −421 | −421 | 1.47 |
| AIN | 16.03.2026 12:09 | down | 4.6 | C | C | 36 h | 0.992 | resting f .5 | 14 | 10 | 0 | −418 | −418 | 0.74 |
| C | 18.09.2026 20:19 | down | 3.4 | C | C | > 30 d | 0.983 | resting f 1 | 22 | 6 | 3 | −421 | −418 | 1.62 |
| SWARMS | 21.05.2026 11:52 | down | 12.5 | B | C | 357 h | 0.969 | virtual f 1 | 9 | 9 | −414 | 0 | −414 | 0.13 |
| 1000000BOB | 06.09.2026 16:07 | down | 2.6 | C | C | > 30 d | 0.965 | resting f 1 | 7 | 7 | 0 | −408 | −408 | 0.86 |
| BLUAI | 08.08.2026 10:29 | up | 12.1 | C | C | 549 h | 0.911 | virtual f 1 | 12 | 8 | −412 | 5 | −407 | 0.45 |

What the 30 say, case by case:
1. **A break on a coin that was quiet (the previous burst over 5 days back, the price never back to half):** B 05.09 (a +59 % run sold on all rungs, six positions held 600 s each), PLAY 29.03, CLO 07.05, AIO 31.07, AIOT 28.05, BLUAI 11.03, SWARMS 21.05, HEI 06.06, and NAORIS 22.06, 1000RATS 31.07, XPIN 17.08 (coded C, back 0.10 – 0.17). The ladder there is quantiles of bursts weeks or months old; the first burst after a long silence is the start of a new move, not a repeat of the coin's drawing. The predicted class was C on 10 of the 11 and A on one: the earlier share does not see it (the executor's AUC 0.50 for B holds).
2. **The centre lost the price (the «no class» rows PLAY 31.05, KOMA 07.09, TAC 29.06; the same picture in EVAA 12.07, BULLA 25.01, BR 14.04, AIN 16.03, C 18.09, 1000000BOB 06.09):** all the money is lost on the OTHER side, 5 – 10 time-outs a window. The Kalman innovation is clipped at 4 sigma, so in a real run the centre moves at most 0.2 sigma a second and stays behind; the ladder of the far side is then inside the run, is filled rung after rung, and its target (the centre of the entry second) is behind the price. «No class» is exactly this: the wick's extreme is on the wrong side of the centre (depth ≤ 0, 83 bursts). On the 83 the resting ladder forced on every window (v0) loses −25 007 $ of its −31 407 $; the fit traded 34 of them, −5 136 $.
3. **A wick that returned inside a window that broke (ESPORTS 25.05, BTR 11.08, XNY 23.10, AGT 03.11 — back 0.86 … 1.83 at 60 s, yet −425 … −870 $ on the wick's own side):** the loss is another leg of the same hour, held to the time-out. The class of the catalogued wick does not describe the window's money.
4. **The virtual limit did not protect (13 of the 30: BTR, TUT, AGT 08.05, EVAA, ONG, KOMA, BLUAI twice, 1000RATS, HEI, XNY, BR, SWARMS):** a 25 % retrace from the low happens inside a break as well, the real order goes out on the bounce and is held 600 s.
5. **Hot coins fail too (ESPORTS 19 h, AGT 08.05 10 h, EVAA 62 h, BULLA 23 h, ONG 59 h, POWER 5 h, XNY 54 h, AIN 36 h):** the selector does not replace the exit.

**The 15 best traded windows:**

| coin | time GMT+4 | wick | depth % | class | pred | prev burst | rank | chosen | fills | time-outs | $ wick side | $ other side | $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| H | 22.08.2026 09:15 | up | 20.0 | C | C | 26 h | 0.987 | resting f .5 | 50 | 0 | 967 | 136 | 1 103 |
| SIREN | 22.03.2026 21:24 | up | 31.5 | C | C | 10 h | 0.996 | resting f .5 | 24 | 3 | 348 | 100 | 448 |
| LAB | 04.06.2026 13:38 | down | 18.7 | C | C | 35 h | 0.935 | resting f .5 | 19 | 4 | 430 | 0 | 430 |
| SKYAI | 20.04.2026 12:17 | down | 8.2 | C | C | 15 h | 0.969 | virtual f 1 | 124 | 5 | 227 | 182 | 409 |
| PTB | 23.10.2026 12:31 | down | 17.7 | A | C | 3 h | 0.970 | virtual f .5 | 13 | 0 | 403 | 2 | 405 |
| VANRY | 03.08.2026 07:40 | down | — | none | C | 118 h | 0.964 | virtual f 1 | 17 | 8 | 393 | −21 | 372 |
| LAB | 01.06.2026 05:04 | up | 15.1 | A | C | 31 h | 0.992 | resting f 1 | 8 | 0 | 370 | 0 | 370 |
| 币安人生 | 22.08.2026 09:12 | down | 16.2 | C | C | 1 h | 0.919 | resting f .5 | 21 | 0 | 354 | 0 | 354 |
| TRADOOR | 11.04.2026 13:34 | up | 6.9 | C | C | 1 h | 0.988 | resting f .5 | 87 | 0 | 155 | 192 | 346 |
| MYX | 22.08.2026 09:16 | up | 12.1 | A | C | 612 h | 0.917 | resting f .5 | 23 | 0 | 233 | 109 | 343 |
| FHE | 22.08.2026 09:13 | up | — | none | C | 526 h | 0.940 | resting f .5 | 51 | 3 | 278 | 58 | 336 |
| LAB | 02.06.2026 17:19 | up | 8.6 | C | C | 35 h | 0.989 | resting f .5 | 17 | 0 | 330 | 0 | 330 |
| PTB | 22.08.2026 09:14 | up | — | none | C | 69 h | 0.925 | resting f .5 | 15 | 0 | 62 | 261 | 324 |
| HMSTR | 22.08.2026 09:11 | down | 36.8 | C | C | > 30 d | 0.934 | resting f .5 | 22 | 3 | 239 | 60 | 299 |
| 4 | 22.08.2026 09:14 | up | 9.4 | A | C | 200 h | 0.972 | resting f .5 | 20 | 0 | 68 | 230 | 298 |

What the 15 say: (a) **a series on one coin while it is in its burst** — LAB 01.06 / 02.06 / 04.06 (three windows 31 – 35 h apart, +370 / +330 / +430 $), SIREN 22.03 (10 h), SKYAI 20.04 (15 h, 124 fills), TRADOOR 11.04 (1 h, 87 fills), PTB 23.10 (3 h): the ladder is fresh, the wick comes back, the rungs re-arm and are filled again — his «на монете свои рисунки» in the stored money; (b) **one market-wide minute, 22.08.2026 09:11 – 09:18 GMT+4**: 7 of the 15 (H, 币安人生, MYX, FHE, PTB, HMSTR, 4), 19 bursts in 20 minutes (24 bursts on 19 coins that day), +3 455 $ of the fit — there the coin's history does not matter (MYX 612 h, FHE 526 h, HMSTR over 30 days) and both sides pay; (c) the exit half-way (f .5) is the chosen one on 12 of the 15 and the time-outs are 0 on 9.

The stood-aside windows (1 017): forced, they would be −22 845 $; the worst it skipped — TAC 07.07.2026 19:08 (no class, −1 960 $), B2 19.09.2026 12:04 (no class, −1 669), BULLA 05.09.2026 07:03 (B, −1 457), Q 27.09.2026 00:25 (−1 069), VELVET 24.08.2026 15:52 (−1 057); the best it missed — MITO 23.10.2026 12:35 (+6 345 forced, +13 053 as resting f 1: the one window that carries the executor's «A leg» and the plain ladders of the hot set).

### F2. The levers, each by the windows it changes (prices измерено on the stored table unless marked; every price is «found after the look»)

| # | lever | windows it changes (named from F1) | price on the same bursts | what it does not see / the count that prices it |
|---|---|---|---|---|
| 1 | **The selector known before the decision: the coin showed the setup in the last 72 h** («выбирать из них которые торгуются»), inside the watchlist | drops 615 traded windows on 97 coins: 118 of the 169 tails (−29 761 $) — B 05.09, PLAY 29.03 and 31.05, BTR 11.08, TUT 09.08, NAORIS 22.06, AIO 31.07, CLO 07.05, KOMA 07.09, AKE 30.04, XPIN 17.08, AIOT 28.05, AGT 03.11, TAC 29.06, BLUAI twice, 1000RATS, HEI, BR, C, SWARMS, 1000000BOB (22 of the worst 30) — and 371 won windows (+15 394 $) with them: MYX, FHE, HMSTR, 4 of 22.08, VANRY 03.08; keeps the 8 hot failures of F1 item 5 | the fit −7 155 → **+8 573 $** (560 windows, 79 coins traded; coins 55 up / 23 down; months 10 of 12; without 22.08.2026 +6 575 $); by band: ≤ 6 h +2 530 (34 / 10), 6 – 24 h +2 782, 24 – 72 h +3 261 (41 / 18), 72 – 168 h −3 525 (37 / 25), 7 – 30 d −6 706 (34 / 41), > 30 d −5 497 (33 / 29); of the 84 coins with both kinds of windows the hot ones are above the cold on 62 | the windows are chosen by the outcome and are ≈ 1 200 coin-hours; the rule rests 72 h after EVERY burst = 187 560 coin-hours of the catalogue (72 292 at 24 h) — the other 99 % of the hours are not counted (the 764 control windows that fall in such hours: +271 $, 6 tails, worst −284 $; a sample of quiet hours, not all hours). **The next count (F4).** |
| 1a | top 20 by volatility, the rank alone | rank ≥ 0.966: keeps 426 traded windows (808 bursts on 110 coins), among them B 05.09, PLAY twice, ESPORTS, TUT, AGT twice, EVAA, AIO, AIOT, KOMA, AKE, C, HEI, XNY, AIN, POWER, SWARMS (18 of the worst 30) | −5 605 $ (37 / 41); with lever 1 inside it +3 451 (27 / 20), without −9 057 (35 / 37); below the top 20 with lever 1 +5 122 (55 / 16); ≥ 0.98 −1 787, ≥ 0.99 −2 103, ≥ 0.995 −2 317 | the rank is taken before the candle of the first event, the grid was armed 60 min earlier; the count of live coins per date is not stored; volume: the 60-min quote volume × 24 is under 1 M $ on 11 of the 2 192 bursts — the floor changes nothing here (the stored column `q60`) |
| 2 | **The exit when the structure breaks after the fill** (a stop or a cancel in the moment; his «в отсечку») | the 169 tail windows, all with time-outs (B 28 · −9 635; C 103 · −22 479; none 23 · −6 308; A 15 · −1 693); in the hot set 51 windows · −10 354 $ (ESPORTS 25.05, AGT 08.05, EVAA, BULLA, ONG, POWER, XNY, AIN) | not readable: the path after the fill is not stored. Bound: the 681 windows that hold any time-out sum −24 966 $, the 494 without one +17 812 $; a time-out in the worst 30 costs −40 … −281 $ of a 500 $ position | count: for every fill the largest adverse move and the time under water before the return (by class and by lever 1), then exits «out when K sigma beyond the fill for T s» (K 3 / 6 / 10, T 1 / 5 / 30) and a hard stop 5 / 10 / 20 % with slippage, each row with the won windows it cuts named |
| 3 | The side against the run switched off while the centre is clipped (the «no class» picture) | 68 traded windows with an other-side loss beyond −50 $ (their windows sum −14 989 $): PLAY 31.05, KOMA, TAC, EVAA, BULLA, BR, AIN, C, 1000000BOB | bound: the other side of the wick is −8 698 $ of the fit and the wick's side +1 543 $; short −7 988, long +833; **inside the hot set both sides are up (long +4 871, short +3 702; other side −250 $)** — after lever 1 this lever is about the hot failures only | count: seconds with the innovation clipped ≥ N in a row → no orders on the far side; the gain and the clip fitted per coin |
| 4 | Grid depth | not readable by window (the rung is not in the burst table) | the fit by rung: rungs 1 – 3 (15 / 30 / 50 % of the coin's earlier depths) −8 432 $ on 5 473 fills, rungs 4 – 5 +1 277 $ on 1 383 fills | count: the rung table split by lever 1 and by class, the depth in sigma (the quantiles differ per coin) |
| 5 | A reaction before the real order | the 345 windows where the virtual limit was chosen (67 coins): −7 178 $, 60 tails −15 166 $; the 830 resting windows +23 $ | the 25 % turn against the resting limit on the same windows, by case: better by > 50 $ on 20 B windows (+2 145) and 15 «none» (+3 681), worse on 25 A (−3 389) and 38 C (−9 117); on the 345 chosen windows the two differ by 83 $ | no tape reaction exists in the simulator; count: the executor's 3b (repeat / decay / speed at the return per coin), read on the named breaks — does the reaction stay silent on B 05.09, AGT 08.05, TUT 09.08, BLUAI 11.03 |
| 6 | Size by class | predicted A: 237 bursts on 27 coins | the fit there −1 452 $; the resting ladder +5 537 $ = MITO (9 bursts +12 853 $), without the three best coins −7 948 $ | a larger size buys one coin's one day; after levers 1 and 2 |
| 7 | Latency 4 → 2 ms | the 265 exits taken by a taker at arming (+2 315 $) and the virtual taker entries | not stored; the entry does not depend on it: the fill at the extreme is 441 of 564 A bursts with and without the touch-fill, the level is set once a second | count: the same run with 2 and 1 ms (114 s each); my reasoning, not a verdict: near zero |
| 8 | First fill only | the many-fill windows: on the won side SKYAI 20.04 (124 fills), TRADOOR 11.04 (87), FHE 22.08 (51), H 22.08 (50); on the lost side TUT 09.08 (25), C 18.09 (22), AGT 03.11 (19), POWER 23.02 (18) | not in the burst table; the trade rows of the srv shards hold it (entry time, side, rung) — a read without a new simulation | my reasoning: it cuts the series of F1 (a) more than the tails (4 – 12 fills each) |

Levers the executor's table must add (not in the list he was given): **(a)** lever 1 as written — hours since the coin's previous burst 6 / 24 / 72 / 168 inside «top 20 by NATR, volume ≥ 1 M $», on ALL hours of the armed coin (F4); **(b)** the ladder fitted «в моменте»: from the bursts of the current episode (the last 72 h, the burst 30 min ago included) against all earlier ones; **(c)** the target on the live centre (the exit follows the price) against the centre frozen at the entry second; **(d)** lever 3 (the far side off while the centre is clipped); **(e)** the rung table by lever 1 and class; **(f)** every lever row twice — hot (≤ 72 h) and the rest — with the windows of F1 it changes named, no pooled per-fill number as the row's reading.

### F3. Framing check: his words against the simulator (his / ours)

| his words | what the simulator does | whose · what is missing |
|---|---|---|
| «мы можем вычислять такие монеты» · «топ 20 монет по волатильности … которые торгуются» · «объём … от ляма» | every coin with ≥ 5 earlier catalogue bursts: 145 coins over 11 months, 6 a day, up to 20 | ours; decides: «это почти весь двигающийся рынок». No watchlist, no «shows it now» condition |
| «строить там калман» | a local level, gain 0.05 for every coin, innovation clipped at 4 sigma | ours; the gain is not fitted per coin; the clip loses the price in a run (83 bursts, F1 item 2) |
| «границ/крокодила/стандартных отклонений по мад» | sigma = 1.4826 × the median innovation of 1 800 s; a rung = a quantile of the coin's earlier depths × sigma | ours; the fitted column is the depth, which Step 0 found not repeating per coin (rho 0.05); the column that repeats (the speed of the return, rho 0.25) is only in a contrast rule |
| «лимитки следуют за ценой» | the level is recomputed each second, active 4 ms later | his on the entry; the exit does not follow: the target is frozen at the entry second, no stop, 600 s |
| «лимиток может быть сколько угодно много» | 5 rungs a side, one position a rung | ours, narrower; rungs 1 – 3 carry the minus |
| «реакцию на возврат … повторяющийся объём или скорость ленты или затухание» | one trigger: a 25 % retrace from the low | ours; no tape reaction. The half he said decides («скорее всего без реакций на возврат это будет чудовищно плохо») is not in the count |
| «именно подгонкой … адаптироваться к ним в моменте на монете» · «заранее подстраивается» | walk-forward: the ladder and the choice of 4 variants from bursts known ≥ 80 min before, of any age | «заранее» his; «в моменте» missing: the same episode is not used, 772 of 2 192 bursts have the previous one over 7 days back, 193 over 30 days |
| «шпили "в отсечку", со сломом структуры … и … с мгновенным возвратом в секундную … свечу» | A / B / C by thresholds on the catalogued wick, after it | ours (thresholds); B sees 28 of the 169 tails; the class is not known while the order rests and nothing acts on it in the moment |
| «где можно будет заранее выставляться на возврат а где виртуальными» | per burst the best of resting / virtual × 2 exits by the last 8 windows | his question, answered in part: resting chosen on 830 windows (+23 $), virtual on 345 (−7 178 $); no coin is shown to keep its mode |
| — | windows 60 min before … 10 min after a burst that is known to come | ours; an upper bound (the executor says so) |

Measurement (the rigid part), read in the code: the level at a print uses the centre, sigma and last price of the latest second boundary ≥ 4 ms before it (`machines`, `grid_filter`: prints before the boundary only); a known burst is closed 20 min before the decision, so its window's money is final; a resting fill needs a print strictly through the level and is booked at the level's price, the touch-fill twin adds 474 $ on the forced ladder; the virtual taker enters at the first print after 4 ms with no spread (optimistic, the executor's weak point 3). No look-ahead found. The overlap trim was found after the first full run and is reported.

### F4. The next count (one), ranked first by ceiling × chance against his words

**Hot watchlist on all hours.** Each hour: the top 20 coins by trailing NATR with 24-h volume ≥ 1 M $ (his selector); of them ARMED = a catalogue wick of that coin in the last H hours, H = 24 and 72 (two rows, both printed); an armed coin is traded on EVERY hour while armed — no window chosen by a burst to come; the ladder from the bursts of the current episode and the earlier ones (lever (b) as a twin row); the fit, the simulator and the constants as they are. Output: one row per armed episode (coin, start GMT+4, hours armed, fills, $, the tail windows named), the count of episodes up / down, coins armed at a time; beside it on the same decode the adverse-move columns of lever 2 (the path is read anyway). Reading rule written before the run: «holds» = the episodes' money above zero with episodes up > down and ≥ 8 of 12 months up at H = 24 and at H = 72; «a lead» = one H only; otherwise the money was in the outcome-chosen window and lever 2 goes first. Size: ≤ 72 292 coin-hours at H = 24 and ≤ 187 560 at H = 72 before the top-20 cut (the stored run read ≈ 16 000 coin-hours in 114 s on 8 shards) → about 9 and 22 min of wall on srv (модель, linear in tape hours), one niced unit; seen data ≤ 13.11.2026, descriptive, nothing registered, the trial counter unchanged; a positive row is «found after the look» and needs its own registration on dates after 13.12.2026.

Ranking of the three paths of the brief: (1) the per-coin mode in his words of today — the watchlist with «shows it now» — first: the largest stored price (a swing of 15 728 $), 22 of the worst 30 windows, and it is what he said three times during this reading; chance: open — the outcome windows are the unknown, which is exactly this count. (2) Recognising the break in the moment (exit / cancel): second and on the same decode — it is the only lever that touches the hot failures and all 169 tails; bound −40 115 $, price unknown until the path is read. (3) The return reaction per coin as the trigger: third as a count of money (the 25 % turn moved 83 $ on its own windows), first as a missing part of his idea — it is read on the named breaks and series of F1, not as a new pooled row.

### F5. FIX list (card and report text; no measured number changes)

1. `kb/task/TK-1125.md:277` and `kb/task/TK-1125/data/coin-fit/report.md:14` → beside «46 up / 56 down / 43 flat» add the windows: 766 won +35 564 $ · 240 small −2 603 $ · 169 tails −40 115 $, all 169 with a time-out; a pointer to the case tables (`critic-reading.txt` D). The coin count is not a selection (owner: «46 монет не могут быть выборкой»).
2. `kb/task/TK-1125.md:279` → «B −8 219 (391)» is the resting ladder forced on every window, by span; say so, and add the fit's own by window: B 54 traded windows −9 699 $ (28 tails), C 761 windows −592 $ (103 tails −22 479 $), A 326 windows +8 272 $, no class 34 windows −5 136 $.
3. `kb/task/TK-1125.md:281` item (4) → «most of the loss is … positions entered in the hour before and after the bursts» is measured for v0 only (−60 089 $); for the fit the span split is not in the tables — say «v0», and add what the 83 «no class» bursts are (the wick's extreme on the wrong side of the centre; v0 −25 007 $ on them, 80 % of its −31 407 $).
4. `kb/task/TK-1125.md:278` → after «70 coins mostly resting, 27 mostly virtual» add the money by the chosen mode (resting 830 windows +23 $; virtual 345 windows −7 178 $) and that the 25 % turn is ours, not the reaction of his words.
5. `kb/task/TK-1125/data/coin-fit/report.md:216` (best 5 examples) → say that HUSDT and FHEUSDT are the market-wide minute 22.08.2026 09:11 – 09:18 GMT+4 (19 bursts in 20 minutes, +3 455 $ of the fit).
6. `kb/task/TK-1125.md:291` (Next 3b) → put the count of F4 before it; 3b is read on the named breaks.
7. `kb/task/TK-1125.md:283` (Development) → add lever 1 with its caveat (found after the look, outcome windows) and the exit that does not follow the price.

### F6. Axis lines and owner-rule lines (this reading)

- **Cell.** The executor's cell «true minus at this definition» holds for the 145-coin object and is honest; it is a minus of the object «every moving coin, a 10-minute hold without a stop», not of his idea. The hot-set plus is a **lead** (found after the look), not a true plus.
- False positive: the leader of this reading is the fit on the ≤ 72 h windows, +8 573 $: the last quarter (09 – 11.2026) +1 777 $ = 21 %; the best single month (06.2026) +3 228 $ = 38 %; the 10 largest windows +4 519 $ = 53 %; the 3 best days +3 461 $ = 40 % (22.08.2026 alone +1 998 $); the 3 best coins +3 299 $ = 38 %; about 45 cuts were looked at; the windows are chosen by the outcome and cover under 1 % of the hours the rule would rest.
- False negative: lower in $ and steadier — ≤ 6 h: +2 530 $ on 101 windows (6 043 $ less than the leader), coins 34 / 10, months 9 of 12, tails 11 · −1 629 $ = 38 % of its won money against 51 % for the leader; below the top 20 and hot: +5 122 $ (3 451 $ less), coins 55 / 16, tails 40 % of the won money against 62 % for the top 20 and hot (+3 451 $) — the volatility rank is the less steady half; ≥ 5 bursts in the last 7 days: +4 542 $ on 201 bursts, coins 24 / 7; rungs 4 – 5 alone +1 277 $ on 1 383 fills; resting only (830 windows) +23 $ against −7 178 $ for the virtual ones.
- Scope vs owner words: the executor's count is narrower than his sentence (F3: no tape reaction, no «в моменте», the exit does not follow, the selector is the whole moving market) and says «descriptive»; this reading is the minimal one his words of today ask: levers, case by case, no pooled mean as the reading, one next count.
- Speed first: n/a — nothing ran on srv; a pure-python read of three stored tables, under 5 s; the executor's wall 192 s against the base 232 s is in his run facts.

### Development (after the per-coin fit)

- **What part works and why (my mechanism, to be checked by F4).** A coin that showed the wick in the last days keeps showing the same drawing for a while: the ladder is fresh, the wick returns, the rungs re-arm (LAB 01 – 04.06, SIREN 22.03, SKYAI 20.04, TRADOOR 11.04, PTB 23.10); breaks are rarer there (36 B and 24 «none» in 1 031 hot bursts against 68 and 59 in 1 161 of the rest). A market-wide flush pays on any coin and both sides (22.08.2026 09:11 – 09:18). The per-coin choice with «stand aside» is worth keeping: in the hot set it is +8 573 $ where the best variant forced on every window is −865 $ without the one MITO window.
- **What loses and why.** The first burst after a long silence is a new move, and the ladder there is old; a clipped centre in a run puts the far side inside the move; the exit waits 600 s with no stop; the retrace trigger fires on the bounce of a break.
- **Next variants, outsiders included.** (1) F4, the hot watchlist on all hours, H 24 and 72, with the in-episode ladder twin. (2) The exit by the path — K sigma for T s, a hard stop, the target on the live centre — read on the 51 hot tails by name. (3) The tape reaction of 3b read on the named breaks and the named series. (4) The far side off while the centre is clipped; the gain and the clip per coin. (5) Deep rungs only inside the hot set. (6) The market-wide minute as its own object (the coin's history does not matter there: ≥ 3 other coins with a burst in the last hour — 140 bursts, the fit +3 145 $, coins 29 / 12). (7) The cold set is not thrown away: it is where «the other way» (with the break) has its material — B 05.09, PLAY 29.03, CLO 07.05, AIO 31.07 by name; the executor's +85 $ at 300 s on 171 B bursts was the whole class, not the quiet-coin breaks. (8) Size by class, 2 ms, first fill only — after (1) and (2).
- **Not checked.** All hours of an armed coin (F4); the path after a fill; the rung by window; the fit's money by span; Bybit; the book, queue and impact of the virtual taker; whether minutes like 22.08.2026 09:11 are seen before they happen; any date after 13.11.2026.

## Reading of the levers (items 1–3) (17.12.2026; a read-only count on the stored lever tables — no tape, no new fills, no date after 13.11.2026)

Owner words: «щас просто сделай все чтобы это было быстро» · «что значит висели 600 секунд?))) зачем?)» · «опять ты блять в средние числа уводишь зачем» · «топ 20 монет по волатильности за которыми следим, и выбирать из них которые торгуются» · «объём вообще любой мне кажется от ляма» · the idea: «монеты часто ускоряются с высоким натром … показывают свечи с очень длинными шпилями … лимитки следуют за ценой. задержка 4 мс. лимиток может быть сколько угодно много можно приделать какую нибудь реакцию на возврат … это не должно быть переносимым это должно быть именно подгонкой потому что скорее всего это алгоритмические высеры одноразовые важно адаптироваться к ним в моменте на монете свои рисунки».

Read: `t3/tk1125-levers` @ 1c69242cb — the card section «Levers on the per-coin fit …» and Next, `kb/task/TK-1125/data/levers/levers-report.md`, the casebook tables, `exit-family/`, `tools/p42/tk1125/levers.py` line by line (kernel, selector, exits), `levers_agg.py` (choice of the variant, the «aside» filter), `coin_fit.py` (the filter, the constants), `setups.py` (the wick definition); the item-4 diff of `levers.py` @ 3081efd49 (gates, Kalman settings). Decision record В-331. One count made here: `tools/p42/tk1125/critic_levers.py` on `casebook-fills.csv`, `setups/events.csv`, the per-rule episode files and the four stored changed-fill files → `kb/task/TK-1125/data/levers/critic-reading.txt` (sections A – E, X1 – X6). Every number below is measured (измерено) on those stored tables unless marked; every cut was made after the look; no per-fill average is used as a reading.

### L0. Answer

**FIX** (card text and two aggregation columns; no measured number of the executor changes; the label «holds» stands as written — for this simulator with the 600-s hold).

1. **Leaks: none found** in the watchlist, the arming, the ladder, the centre, the choice of the variant, the coin's p50 / p90 (L1).
2. **The +16 766 $ is two different things.** The limit AT a catalogue wick (the fill within 2 s of the wick's extreme): 272 fills, +3 533 $, coins 36 up / 2 down, episodes 69 up / 2 down, 11 of 11 months up, losing fills 15 (−249 $) — this is his picture, and it is clean. The other 7 501 fills farther than 10 min from any catalogue wick: +11 846 $ with −30 660 $ of the −35 658 $ lost at time-outs — a grid on an armed coin's ordinary moves, where the hold earns and loses. Episodes: the best 70 of 563 sum to the whole total; coins: the best 38 of 99 (L2).
3. **«Why 600 s»: the hold beyond 10 s is almost a wash.** Exits within 10 s of the fill: 1 879 fills, +13 145 $. Everything held longer: slow returns +31 339 $, time-outs above zero +7 940 $, time-outs below zero −35 658 $ → **+3 621 $** net; positive on 351 episodes (+17 600 $), negative on 184 (−13 979 $). The clock rules do not collect the +13 145 $ because the clock exit is a taker into the open wick and the rung re-arms at once (22 300 fills against 8 512 at 1 s) — not because the hold is worth 600 s (L2).
4. **The lever table does not show a lever alone.** Every row re-chooses the variant of each window on the lever's own history money. Placebo: «latency 2 ms» (+8 045 $) — in the 162 changed episodes with the same number of fills the change is **+46 $**; the other +7 999 $ sits in 222 episodes whose fill set changed (UAIUSDT episode 31: 6 fills → 80, +21 → −830 $). A row under about ±8 000 $ is not told apart from a moved choice until the row is also printed with the base's choice frozen (stored data, aggregation only) (L3).
5. **Every stop tested lies inside the coin's own ladder** (the rung-1 stop is shallower than rung 5 on 1 710 – 2 174 of the 2 174 windows with a fill): the grid sells rung 1 where it buys rungs 3 – 5. The −27 799 $ and −26 048 $ rows say nothing about a stop past the wick; none was tried (L3).
6. Of the six assumptions the code isolates two in the kernel (frozen target, 25 % retrace), tests the side cleanly in item 4, and does not isolate rung re-arm, flat size, the Kalman gain (the ladder stays in the old sigma units) or «armed early» (the 30-sigma gate opens after rung 1 is passed). Seven more assumptions of ours are named in L3.

### L1. Item 1 — look-ahead (code, line by line)

| object | where | reading |
|---|---|---|
| top-20 list | `levers.py` `coin_series` / `rank_table` / `gate_masks` | NATR of an hour boundary = the 180 candles before that minute (`cs[idx] − cs[idx − LOOK]`), volume = the 1 440 candles before it; the second u uses the row of its own hour. No look-ahead. |
| the wick | `setups.py` (event from the candle's own o / h / l / c, the rank from candles before it), `tk = (minute + 1) × 60 000` | known at the candle close; the arming count `(u − W, u]`. No look-ahead. |
| ladder, class, centre | `known_mask` (last event + 20 min ≤ D), `grid_filter` (y[s] = last print before u_s) | causal. |
| the variant of a window | `coin_fit_agg.choose`: earlier burst windows with last event + 20 min ≤ D | every exit of those windows is closed by then (window end + 600 s). Causal. |
| the coin's p50 / p90 | `coin_return_times`: wicks with `tk + 600 s ≤ D`, capped at 600 s | from earlier wicks only. No look-ahead. |
| exit rules | `exit_trade2` | the time-out exit at the first print at or after fill + T + 4 ms; a stop at the first print 4 ms after the stop print. No look-ahead. |

Small, no money expected: the tick is the gcd of the prints AFTER D (`tick_of`); a position still open at the end of a ≤ 2-h window is not seen by the next window (a rung can hold two). Not a leak but a limit of the object: the wick that arms an episode is known at its candle close, so it is never traded itself — 283 catalogue bursts fall in armed time, 103 have a fill, against 1 016 catalogue events of coins on the list.

### L2. Item 2 — the +16 766 $ opened (`critic-reading.txt` A – E, X1 – X5)

**By coin, episode, month.** 99 coins: 76 up +18 295 $ / 23 down −1 529 $; the best 3 +4 817 $, the best 10 +9 822 $, the best 38 alone = the total. 563 episodes with a fill: 412 up +27 333 $ / 151 down −10 567 $; the best 10 +5 234 $, the best 70 alone = the total, the other 493 sum to zero. Months (by the fill): 12.2025 −11 $ (6 fills); 01 +1 272; 02 +57; 03 +2 115; 04 +1 987; 05 +527; 06 +2 478; 07 +900; 08 +2 363; 09 +2 219; 10 +2 758; 11 +102 (to 13.11). Without its best 3 episodes a month reads: 02 −421, 11 −540, 05 +55, 07 +38, the other seven +333 … +1 660.

**By the distance of the fill to the nearest catalogue wick extreme of the coin.**

| the fill is | fills | $ | time-outs below zero $ (−35 658 in all) | coins | episodes |
|---|---|---|---|---|---|
| within 2 s of a wick extreme | 272 | +3 533 | −249 | 38 (36 up / 2 down) | 71 (69 / 2) |
| 2 – 60 s before or after | 222 | +1 083 | −947 | — | — |
| 1 – 10 min | 538 | +303 | −3 803 | — | — |
| farther than 10 min | 7 501 | +11 846 | −30 660 | 96 (69 / 27) | 539 (396 / 143) |

By the time since the coin's last wick: ≤ 1 h 797 fills +4 749 $ (tails −2 894 $; coins 54 / 15, episodes 134 / 36, months 10 / 1); 1 – 6 h 2 720 fills +5 094 $ (tails −9 560 $); 6 – 24 h 5 013 fills +6 925 $ (tails −23 197 $ = 65 % of the tail money; coins 57 / 24, months 9 / 3). At the wick itself the money is even across the rungs (77 / 69 / 60 / 43 / 23 fills, +753 / +753 / +871 / +708 / +448 $), best 3 coins +1 295 $. All fills by rung: rung 1 5 128 fills +5 423 $ with tails −18 686 $; rung 2 1 881 +4 799 (−8 371); rung 3 833 +2 709 (−4 492); rung 4 460 +2 362 (−2 649); rung 5 231 +1 473 (−1 461). Buy 4 211 fills +8 378 $, sell 4 322 fills +8 388 $.

Not counted: whether the «far» fills sit at wicks the catalogue does not list (below 2 %, below 5 candle ranges, a coin under the 90 % rank) — the median fill is 3.4 % from the centre, so they are real excursions, and the centre lags in a run; the tape around them was not opened.

**The 600-s hold, per episode.** By the exit: the maker at the target 5 231 fills +42 413 $, the taker at arming 175 +2 071 $, the time-out 3 127 −27 718 $ (1 064 above zero +7 940, 2 063 below −35 658). Split at 10 s from the fill: fast 1 879 fills +13 145 $ (positive on 289 episodes, on 68 coins); held longer +3 621 $ (L0.3). 381 episodes hold a tail, 282 of them hold slow wins too: the card's sentence «the same episodes carry the slow wins and the tails» is confirmed by count. The tail money −35 658 $: the worst 10 episodes −8 334, 20 −13 203, 50 −21 863, 100 −29 197 (ARIAUSDT 09.04 −1 382 $ of time-outs beside +774 $ of slow wins; NFPUSDT 30.06 −968 / +529; ESPORTSUSDT 16.06 −885 / +497; UAIUSDT 07.11 −878 / +167; POWERUSDT 23.02 −745 / +149). Even at the wick itself only 81 of the 257 winning fills return within 1 s of the fill (+981 $); 38 more in 1 – 10 s, 63 in 10 – 60 s (+1 213 $), 37 in 60 – 600 s, 38 at the time-out (+604 $) — and 194 of the 272 fills come BEFORE the extreme, so a clock from the fill starts before the wick has turned.

**«Short exits cut the winners» — per coin, not only in the sum.**

| rule | coins better / worse than the base | episodes better / worse | on base-up episodes $ | on base-down episodes $ | the coin keeps its sign: better in both halves / worse in both (coins with ≥ 4 changed episodes) |
|---|---|---|---|---|---|
| exit at 1 s | 28 (+2 372) / 84 (−22 760) | 237 / 502 | −27 487 | +7 099 | 6 / 46 of 68 |
| exit at 10 s | 39 / 74 | 298 / 456 | −19 748 | +8 735 | 8 / 31 of 68 |
| exit at 30 s | 53 (+5 876) / 60 (−9 662) | 310 / 383 | −15 363 | +11 577 | 12 / 20 of 66 |
| the coin's own p90 | 38 / 64 | 276 / 420 | −20 714 | +9 886 | 5 / 24 of 64 |

It holds per coin for the 1 – 3 s clocks (84 of 112 coins worse) and is an even split at 30 s (53 / 60). On the SAME fills only (own p90, 5 217 changed fills): tails +19 763 $, wins −26 725 $, net −6 218 $; per coin the tails cut exceed the wins lost on 28 of 94 coins. By the wick: on the fills within 2 s of a wick the p90 clock cuts 4 tails (+21 $) and costs 118 wins −934 $; 2 – 60 s: +295 / −1 839 $; 1 – 10 min: +2 588 / −2 452 $ (the only band where it pays); farther: +16 860 / −21 499 $. A per-coin choice of the clock from the coin's own past does not carry: of the coins the rule helped in the earlier half of their episodes it helps in the later half on 6 of 15 (1 s), 8 of 23 (10 s), 12 of 29 (30 s), 5 of 21 (p90).

Two facts the card's exit table hides. (a) The size of each row is mostly not the same fill: exit at 1 s −20 388 $ = same fills −5 681 $ (wins −23 063, tails +16 860, small +522) + 4 248 base fills with no counterpart (+8 602 $ lost) + 18 036 fills that exist only under the rule (−6 105 $). (b) «The coin's own p50 / p90» is close to a constant: p50 is at the 1-s floor on 1 576 of 2 906 windows (median 1.0 s), p90 has median 10.5 s and quartiles 7.0 / 15.5 s — the rows repeat the 1-s and 10-s rows (−2 323 against −3 622 $; +5 937 against +5 752 $); the time is from the EXTREME to HALF back (`half_s`), the clock runs from the FILL to the FULL target (the centre for the f = 1 variants).

### L3. Item 3 — the six assumptions and the ones not in the list

**The lever rows include a re-chosen variant** (`levers_agg.decide` on `h_money` of the same lever). Changed episodes with the same number of fills against the rest (`critic-reading.txt` X6): latency 2 ms +46 $ on 162 / +7 999 $ on 222; live-centre target −1 853 $ on 324 / +1 130 $ on 286; ladder × 0.75 +169 $ on 22 / +3 280 $ on 645; turn 10 % +161 $ on 152 / +627 $ on 52; base + «aside» +46 $ on 35 / −1 595 $ on 280 (a filter that only drops fills shows 3 312 fills that the base does not have, +3 998 $, and loses 1 124 base fills, +3 730 $, in 347 windows with no fill under the rule). That the fill set moves through the choice is my reading of the code (a 2-ms shift cannot make 80 fills of 6); the check is the same table with the choice frozen.

| assumption | lever in the code | isolated? |
|---|---|---|
| grid armed early, both sides | item 4: «burst side only» (the side of the last wick ≤ 24 h, `apply_gate`), «moving» (60-s range ≥ 30 / 60 sigma) | side: yes in the kernel. «Early»: no — median rung depths are 17.0 / 25.9 / 37.2 / 50.9 / 67.1 sigma, rung 1 is shallower than 30 sigma on 2 103 of 2 174 windows, and a rung is not placed while the price is through its level: the gate opens after the first leg has passed rungs 1 – 2 (a late entry), it does not test «no grid at rest». The stored fills already read «early»: the table by hours since the last wick (L2). The 60 min before a burst exists only in the history windows that feed the choice. |
| rung re-arm | none in the kernel (`i = kx + 1`); «aside» and «first fill only» at the aggregation | no. «Aside» = re-arm off + a moved choice + a «break» that includes the 1 064 time-outs above zero (+7 940 $) + off until the end of an arbitrary ≤ 2-h window, with the fills entered before the exit instant kept. Needed: a cool-down per rung after a taker exit (T s, or until the price is back at the centre). |
| flat 500 $ | size by expected class only (A × 2: +1 520 $, 53 episodes, coins 14 / 2; B never occurs) | no size by rung. Linear in the stored fills, no run needed: the money by rung is in L2. |
| frozen centre target | `P_LIVE` | yes in the kernel; the row is −723 $ with the choice inside. |
| one Kalman gain | item 4: 8 (gain, sigma window) settings, each for all coins | no. The ladder is `depth_sig` of the earlier bursts in the sigma of the BASE filter (the attrs table is not recomputed): another sigma window rescales the ladder in the same row. And each row is still one gain for every coin; the per-coin gain needs the gain among the variants the coin's own history chooses. |
| 25 % retrace | `P_TURN` 10 / 50 %, volume repeat, tape decay | yes in the kernel for the virtual variants; one threshold for all coins (thr 1.0 / 0.5, lag 500 / 2 000 ms), the per-coin choice of the reaction is not there (Next 3b). |

**Ours, harmful or untested, not in the list.**

1. **Stops inside the ladder.** Hard stop 4 / 8 / 16 sigma past the fill: the rung-1 stop is shallower than rung 5 on 2 174 / 2 174 / 2 160 of 2 174 windows (shallower than rung 2 on 1 891 / 1 186 / 249). «Price stop 1 × / 2 × the wick depth» is 1 × / 2 × the fill's OWN distance from the centre: for rung 1 shallower than rung 5 on 2 132 / 1 710 windows, for rung 2 on 1 807 / 751. Untested: one stop for the side past the deepest rung (past the coin's deepest known wick).
2. **The clock starts at the fill and means «the full target not reached»**; untested: a clock from the turn (the extreme is known once the price is X off it), or a path rule (a new extreme after the fill).
3. **Arming needs an earlier catalogue wick in 24 h AND ≥ 5 earlier bursts of the coin.** The first wick of a chain is never traded; 145 fitted coins of the 465 that were on the list, 210 coins had a wick while on the list, 99 filled. His selector has no such condition and his object is «одноразовые … адаптироваться к ним в моменте». The condition «armed after a wick» is the turbo-critic's F4, not his. Untested: the top 20 on every listed hour with the ladder from the same hours' deviations for a coin without 5 bursts.
4. **Armed for a flat 24 h.** 6 – 24 h after the last wick: 5 013 fills, +6 925 $, 65 % of the tail money.
5. **The ladder is the quantiles of earlier wick DEPTHS** (Step 0: the depth does not repeat per coin, rho 0.05; the speed does) and has five rungs («лимиток может быть сколько угодно много»); rung 1 holds 5 128 of 8 533 fills and 52 % of the tail money.
6. **Levels are re-decided once a second** while his latency is 4 ms («лимитки следуют за ценой»); a rung that is through at the second boundary is out for the whole second. Effect not counted.
7. **Latency 2 ms is not a lever**: «задержка 4 мс» is his number, and the row is the placebo above. It stands in Next 3a4 as a lever to combine.

### L4. FIX list (card `kb/task/TK-1125.md` @ 1c69242cb and the aggregation; no measured number changes)

1. `levers_agg.py` + the lever table (card :312 – :364, report «Levers on the main selector») → print every row twice: the base's variant per window frozen / the variant re-chosen; read a lever on the frozen column. Stored shards, aggregation only.
2. Card :364 and Next 3a4 (:398) → «latency 2 ms +8 045 $ (57 / 30)»: add +46 $ on the 162 same-fill-count episodes, +7 999 $ on 222 with a changed fill set; take it out of the list to combine (4 ms is the owner's).
3. Card :310 → add the split by the distance to a catalogue wick (table of L2) and by the hours since the last wick; say that the arming wick itself is never traded (283 bursts in armed time, 103 with a fill).
4. Card :368 → add: exits within 10 s 1 879 fills +13 145 $; held longer +31 339 + 7 940 − 35 658 = +3 621 $, 351 episodes up / 184 down.
5. Card :366, :379 – :380, report rows 32 – 33, 45 – 46 → rename «price stop k × the wick depth» to «k × the fill's own distance from the centre» and add the ladder counts (L3.1) for it and for the sigma stops (:325 – :327); add «no stop past the ladder was tried».
6. Card :366, :377 – :378 → the coin's p50 is the 1-s floor on 1 576 of 2 906 windows, p90 median 10.5 s (7.0 / 15.5); extreme-to-half time on a fill-to-target clock.
7. Card :382 and weak point (7) (:386) → «break exit» of the «aside» filter includes the 1 064 time-outs above zero; aside lasts to the end of a ≤ 2-h window; exit at 1 s alone = same fills −5 681 $ + base-only +8 602 $ lost + rule-only −6 105 $.
8. Card :384 → after «a clock cuts both» add the per-coin table of L2 (84 of 112 coins worse at 1 s, 53 / 60 at 30 s) and that the per-coin choice of the clock does not carry between the halves.
9. Item 4 (before its run is read): the Kalman rows with the ladder recomputed in the row's own sigma; the «moving» threshold in units of the ladder or of the rest range, not 30 / 60 sigma; a re-arm cool-down and a side stop past rung 5 as kernel settings.

### L5. Axis lines and owner-rule lines (this reading)

- **Cell.** «Holds» stays the label of the simulator row (top 20, armed 24 h and 72 h, the 600-s hold); inside it the wick fills (272, +3 533 $, 36 / 2 coins, 69 / 2 episodes, 11 of 11 months) are the part that matches his sentence; the far-from-wick grid (+11 846 $ against −30 660 $ of tails) is a different object that the hold carries. No verdict on trading: seen data, no queue, no impact, nothing registered.
- False positive: the leader in $ is the whole row, +16 766 $: the best 3 coins 29 %, the best 10 episodes 31 %, the last quarter (09 – 11.2026) +5 079 $ = 30 %, four months near zero without their best 3 episodes (02, 05, 07, 11); the largest lever «latency 2 ms» is a moved choice (+46 $ on the same fill sets).
- False negative: lower in $ and steadier — the fills within 2 s of a wick: +3 533 $ (13 233 $ less than the row), losing fills 15 of 272, coins 36 / 2, every month up (02 +14 $); the fills ≤ 1 h after a wick: +4 749 $, tails −2 894 $, coins 54 / 15, months 10 / 1. Hidden by the sum: the exit within 10 s carries +13 145 $ of the +16 766 $.
- Scope vs owner words: the executor's section answers his selector and his «зачем 600 секунд» and is honest about the base being ours; it is wider than his sentence in one place (it arms a coin for 24 h and reads the whole grid as the result — his object is the wick) and narrower in three (the first wick of a chain is never traded; a coin needs 5 earlier bursts, against «одноразовые … в моменте»; levels move once a second against «лимитки следуют за ценой. задержка 4 мс»). «Latency 2 ms» contradicts his number. This reading adds no new object: counts and sums per coin, per episode, per month, per wick distance; no average as a reading.
- Speed first: nothing ran on srv; `critic_levers.py` reads six kinds of stored tables on the PC, wall 8 s (measured). For the executor: FIX 1 – 4 and 6 – 8 are aggregation or text (no tape; the aggregation pass is 248 s – 6 min, card :388); only FIX 9 needs the kernel (the exit-family run of 8 settings took 351 s). The first run's 1 094 s against the 192-s base carries its «Slow:» reason in the card.

### Development (after the levers)

- **What works and why (my reasoning, not a verdict).** A resting limit that a wick prints through is filled at the tip and the wick pays it back: 257 of 272 such fills win, on 36 of 38 coins, in every month. The same ladder left on an armed coin for a day also earns on ordinary swings, but only while it may wait.
- **What loses and why.** The wait: the fills far from a wick hold 86 % of the tail money; the clock does not fix it because it sells into the open wick, starts before the turn and lets the rung buy again; the stops sit inside the ladder.
- **Next, by ceiling × chance.** (1) The frozen-choice columns — minutes, decides how every row is read. (2) The wick part as its own row: armed short after a wick (≤ 1 h: +4 749 $, tails −2 894 $) and, untested, the first wick of a chain — the top 20 on every listed hour, the ladder from the same hours. (3) The exit by the path with a rung cool-down and one side stop past rung 5, read on the named tail episodes (ARIAUSDT 09.04, NFPUSDT 30.06, ESPORTSUSDT 16.06 and 07.06, UAIUSDT 07.11, POWERUSDT 23.02) and on the named slow winners (BRUSDT 16.09, SIRENUSDT 21.03, TRADOORUSDT 09.04). (4) Size by rung from the stored fills.
- **Not checked.** What the far fills are on the tape; the queue and the impact of a taker exit; any frozen-choice number (the placebo is a proxy by fill count); the 1-s decision grid; the item-4 run itself; Bybit; any date after 13.11.2026.

## Reading of the break signal (17.12.2026; a read-only count on the stored arrays of `breaks.py` — no tape, no new fills, no date after 13.11.2026)

Owner words: «некоторые открывают сделки, уходят в плюс и потом обратно в минус. это хуета какая то» · «некоторые сделки пересиживают стоп, что в целом может быть и нормально» · «что значит висели 600 секунд?))) зачем?)» · «скорее всего без реакций на возврат это будет чудовищно плохо» · «опять ты блять в средние числа уводишь зачем» · arrived during the reading: «трейлы надо сделать и какие нибудь выходы по возврату к калману или под него» · the idea: «монеты часто ускоряются с высоким натром … свечи с очень длинными шпилями … лимитки следуют за ценой. задержка 4 мс. лимиток может быть сколько угодно много можно приделать какую нибудь реакцию на возврат чтобы было за что зацепиться нупример реакцией может быть повторяющийся объём или скорость ленты или затухание … это не должно быть переносимым это должно быть именно подгонкой … важно адаптироваться к ним в моменте на монете свои рисунки».

Read: `t3/tk1125-break-signal-return` @ 218b2322a — the card section «Break signal at the return», `kb/task/TK-1125/data/breaks/` (rules, tails-and-wins, by-wick-distance, walkforward, mfe, hold, auc, the per-fill files), `tools/p42/tk1125/breaks.py` line by line (features, rules, walk-forward, no time-out, protect), the lever table of the landed levers run for the exits already tried with re-fills. One count made here: `tools/p42/tk1125/critic_breaks.py` on the stored `fills-sorted.pkl`, `feat.npz`, `hold.pkl`, `protect.npz` of srv → `kb/task/TK-1125/data/breaks/critic-reading.txt` (sections A – O; 4 s). Every number below is measured («измерено») on those arrays unless marked; every cut of mine was made after the look — a description, not a trial; no per-fill average is a reading (a «$ a position» below is a sum divided by its count, given only next to the sum).

### B0. Answer

**FIX** (card text, one walk-forward family, one exit model; the executor's fixed-rule numbers reproduce and stand).

1. **«Protecting profit loses» is real as money per coin and per episode, but the loss is not «protection costs the slow wins»: it is the first second after the fill.** Breakeven after +10 bps: 7 195 stops, −10 763 $; 5 412 of them fire within 1 s of the fill and give up 10 925 $; the 1 783 later ones give up −162 $ (a gain). The same in every one of the 11 stop rows: the stops that fire after 10 s of age change each row by −145 … +633 $ (800 – 1 400 stops), those after 60 s add to every row (+16 … +820 $) (B1).
2. **The 1 805 fills are not a state a stop can use.** «+10 bps after fees» is reached by 8 222 of 8 533 fills; 6 417 of them close in plus (+52 428 $) and 1 805 in minus (−31 572 $) — 87 % of all 2 081 losing fills. The way from the entry to the target is 139 bps at the median (42 – 453 at p10 – p90): +10 bps is under a quarter of the way on 7 746 fills. In the trade's own units: 1 044 losing fills went ≥ half of the way first (−16 139 $; 608 tails −15 213 $), 266 went ≥ 90 % of it (−4 902 $) — and 6 320 winning fills passed the same half-way state (+51 813 $) (B1).
3. **Look-ahead: the tape features and the stop decisions are clean; two places are not.** (a) The walk-forward families with the «no time-out» option read that option's outcome at the base exit while the position is still open (3 117 fills; known later by 4 138 s at p50, 5.6 days at most): «everything» +3 569 $ becomes **−5 685 $** (margin 0) and −7 700 $ (margin 100) when a fill enters the history only after its no-time-out exit; «hold vs no time-out» −1 360 → −4 437 $; «everything» without that option +58 $ (coins 15 up / 36 down). The verifier found the same independently (coordinator's note); these are the sizes. (b) The partial take fills inside the first 4 ms after the fill, before the limit can rest: 2 020 of 7 346 takes (50 % row, +777 $ of its −337 $) and 3 161 of 8 031 (25 % row, −2 019 $) (B2).
4. **What an open position is still worth depends on where it stands, and the rule family cut the wrong side.** From the taker mark at 60 s to the base exit: positions deeper than half a rung depth beyond the entry +2 378 $ (1 113 positions, 582 tails among them), positions within half a rung depth of the entry −1 759 $ (3 392, 731 tails), positions past half of the way −74 $ (732). The executor's price rules cut on a NEW EXTREME (the deep ones) and «no progress x < 0.1» puts the deep and the hovering in one bucket. His two sentences are both in the data: «пересиживают стоп, что в целом может быть и нормально» — the deep ones pay for the wait; «уходят в плюс и потом обратно в минус» — the hovering ones do not (B3).
5. **«Зачем 600 секунд»: after 60 s the hold is a wash in money and the whole growth of the tails.** Holding on from 60 s: +546 $ on 5 237 positions (54 coins up / 44 down); from 120 s +561 $, from 300 s +465 $. The 1 347 tails are all time-outs: marked −12 092 $ at 60 s, −34 019 $ at 600 s; the 3 174 wins still open at 60 s add +23 041 $ over the same stretch (B3).
6. Next lever by ceiling × chance: B4.

### B1. Item 1 — the protect exits opened (`critic-reading.txt` A, B, F)

**The money of one row, opened (breakeven after +10 bps).** Stops 7 195 of 8 533 fills: 5 310 wins (their +43 264 $ becomes +892 $), 1 204 tails (+30 239 $), 681 small minuses (+1 370 $). The stopped positions were worth +10 819 $ under the base and +56 $ stopped.

| stop row | stops | change $ | within 1 s of the fill: stops / given up $ | 1 – 10 s | after 10 s: stops / given up $ | coins up / down |
|---|---|---|---|---|---|---|
| breakeven +10 bps | 7 195 | −10 763 | 5 412 / 10 925 | 972 / −103 | 811 / −59 | 30 / 68 |
| breakeven +30 | 5 707 | −9 203 | 3 499 / 9 587 | 911 / 60 | 1 297 / −444 | 30 / 68 |
| breakeven +100 | 2 660 | −5 003 | 1 355 / 3 954 | 364 / 1 597 | 941 / −548 | 25 / 61 |
| trail +20, 25 % back | 7 365 | −10 275 | 5 337 / 10 494 | 1 068 / −335 | 960 / 116 | 29 / 70 |
| trail +50, 25 % back | 5 863 | −8 482 | 3 436 / 7 708 | 1 035 / 963 | 1 392 / −190 | 25 / 72 |
| trail +50, 75 % back | 4 872 | −8 009 | 2 748 / 6 838 | 812 / 1 681 | 1 312 / −510 | 28 / 68 |

(«given up» = base $ minus stopped $ of those positions; a negative number is a gain. The other five rows are in section F of the file and read the same.)

**Which mechanics of the 13 exits made them lose (for the trailing / Kalman-exit module now being built):**

1. **Armed from the first print after the fill.** 51 – 75 % of the stops of every row fire in the first second, and that second holds 79 – 102 % of the row's loss. A fill happens inside a burst of prints: on 2 020 fills a print half of the way to the target comes within 4 ms of the fill print. The «best profit so far» and the «back to breakeven» are the two sides of that burst, not a move that came and went. A position stopped in the first second gives up 1.97 – 2.92 $ — more than a fresh fill earns (16 766 $ / 8 533 = 1.96 $): the stop removes the fast return, the part that pays (exits of the base within 1 s: 1 054 fills, +8 020 $).
2. **The threshold in bps, not in the fill's own way.** +10 / +30 bps are under a quarter of the way on 7 746 / 4 797 fills; the rung depth is 211 bps at the median. A breakeven stop armed only after ≥ half of the fill's own way (the smallest grid X that is ≥ half of the way; 5 564 fills have one): −1 512 $ instead of −5 003 … −10 763 $ (stops 1 915: wins 1 506 −6 009 $, tails 218 +4 125 $).
3. **One print is the trigger.** After a «back to breakeven» print the print 4 ms later is above breakeven again on 3 523 of the 7 195 stops (+10 row): the trigger was one low print. A long's stop sells at the bid, so the modelled exit (the next print, either side) flatters the stop there; the real row is worse, not better.
4. **The stop sits at the entry — where the ladder buys.** A position back at its entry after +10 … +100 bps is worth +1.50 … +1.88 $ on from there (10 763 $ / 7 195 … 5 003 $ / 2 660), a fresh fill +1.96 $: «it was in profit» leaves no mark on what follows; the stop sells for zero what the limit beside it would buy.
5. **The trail distance is a share of the profit from the entry**: armed at +20 bps, «25 % back» is 5 bps — inside one print's jump on a coin whose way is 139 bps.
6. **A taker on a print for a maker's target**: 2.1 bps × 500 $ = 0.105 $ a stop, 755 $ of the 10 763 $ (model) — the fee and the 4 ms are NOT the cause.
7. **Same fills**: a stopped win is lost whole; in the kernel the rung re-arms and may buy again (the clock exits with re-fills read worse, 22 300 fills; unknown for a stop that fires after 10 s).
8. **One X / Y for every coin and every rung** (the walk-forward only chooses among the 13 fixed rows by the coin's whole history: −1 417 / −1 270 $).

**Per coin / per episode.** The loss is broad, not three coins: 25 – 30 coins up against 61 – 72 down, episodes 124 – 167 up / 269 – 394 down in every stop row; the coin's own earlier fills do not find the coins where a stop pays (walk-forward «protect only» −1 417 $, coins 11 up / 31 down). So «a fixed stop from the first print loses on most coins» is measured; «protecting profit cannot pay» is NOT — no row armed by age, sized in the fill's own units or exiting as a maker exists yet.

**The cure that is in the tables: take the profit nearer, not a stop behind it.** The partial rows doubled (the whole position leaves at q of the way, a maker): at 50 % of the way +16 093 $ (−673 $; coins 36 up / 61 down), tails 1 347 → 746, tail money −34 019 → −19 030 $, wins 6 452 → 7 458; far from a wick +1 489 $ (tails 1 207 → 663), within 2 s of a wick extreme −1 449 $ (the pin returns the whole way). At 25 % of the way −7 630 $. Both carry the 4-ms flaw of item 3 (b). With re-fills the levers run read «exit half way» +543 $, «fixed 100 bps» +1 677 $, «live centre» −723 $ — the same flat surface.

### B2. Item 2 — look-ahead (code, line by line)

| object | where | reading |
|---|---|---|
| x, b, e, D, sh, sc, R | `breaks.py` `fill_features` | prints with t ≤ fill + a only (`searchsorted(t, tt, "right")`), the pre-window (te − w, te]; the cut exit = the first print at or after tt + 4 ms; a cut exists only when that print is before the base exit. Clean. |
| the coin's p50 / p90, the own-profile gates | `tc50` / `tc90` of the window | from earlier wicks only (read in the levers section). Clean. |
| breakeven / trail | `protect_fill` | the running best is taken BEFORE the deciding print (`Mp`), the exit is the first print ≥ decision + 4 ms. Clean in time; the arming from the first print is a model choice (B1), not a leak. |
| partial take | `protect_fill`, the `part` branch | the limit «rests from the fill»: a print through it at any t > te fills it. **Not clean**: 2 020 / 3 161 takes inside 4 ms. The base's own maker exit waits (no base exit before 4 ms: 0 fills at 0 – 4 ms, 293 at 4 – 10 ms). |
| MFE | `protect_fill` | every print up to and including the base exit: a description (the exit print of a win is inside it); not used by a rule. |
| walk-forward, 24 rules / clock / signal / protect | `walk_forward`: earlier fills with base exit ≤ the fill's time | a cut exit is never later than the base exit. Clean. |
| walk-forward with «no time-out» | the same history rule on `usd_nt` | **look-ahead**: 3 117 fills are still open at their base exit. As run +3 569 / +1 310 $ (the option chosen on 3 728 fills, +2 580 $); known when over −5 685 / −7 700 $ (chosen on 4 438 fills, −5 333 $; without the best 3 coins −7 866 $); «hold vs no time-out» −4 437 / −6 423 $. |
| wick distance, class A / B / C | `stage_fills` | ex post (the catalogue wick is known at its candle close, the fill is at the extreme): a split of a table, never a filter of a rule. «At the wick» cannot be traded as a condition without a live proxy. |

The executor's fixed-rule table, the random cuts and the wick split reproduce (base 16 765.91 $; «everything» as run 20 335 $; at the wick 2 of 44 rows above zero, both «no time-out»).

### B3. Item 3 — what is still ours, and what the open position says (`critic-reading.txt` D, E, K, N, O)

**The hold by age (same fills, a taker at the age).** Time-out 10 / 30 / 60 / 120 / 300 / 600 s: 8 463 / 12 482 / 16 220 / 16 205 / 16 301 / 16 766 $; tail money −14 724 / −17 969 / −19 699 / −23 770 / −29 969 / −34 019 $. No time-out 8 932 $ (682 positions never back, −67 403 $). The money is made in the first minute (base exits within 60 s: 3 291 fills, +24 457 $) and the positions not back by then are already −8 276 $ at the mark; 60 → 600 s adds +546 $ and −21 927 $ of tail.

**What an open position is still worth (final $ of the base minus its taker mark at the checkpoint), by where it stands (x in rung depths toward the centre):**

| age | deeper than 0.5 beyond the entry | within 0.5 of the entry | past half of the way |
|---|---|---|---|
| 1 s | 541 positions, +3 215 $ | 6 652, +8 821 $ | 280, −4 $ |
| 10 s | 913, +3 851 $ | 5 195, +4 811 $ | 535, −359 $ |
| 30 s | 1 077, +4 171 $ | 4 065, −282 $ | 705, +395 $ |
| 60 s | 1 113, +2 378 $ | 3 392, −1 759 $ | 732, −74 $ |
| 120 s | 1 205, +1 868 $ | 2 764, −1 360 $ | 592, +53 $ |

The deep positions are worth holding at every age (coins 30 – 46 up / 12 – 35 down per bin; at 120 s the shallower deep bin is even, 34 / 35); the hovering ones are worth nothing from 30 s on. By flow and tape speed no bin separates (flow against ≥ 0.85 at 1 – 10 s: +214 … +443 $ left — a cut there loses). The AUC table of the report (x at 120 s 0.17, i.e. 0.83) is the time-out's own echo — the price at 120 s against the price at 600 s — not a signal: the money statistic is the row against its random cut.

**The row that the table points at (seen after the look; a lead):** at 60 s a position within half a rung depth of the entry leaves as a taker, the rest keep the base: +1 759 $ (18 525 $), coins 47 up / 48 down, tails 1 347 → 903, tail money → −20 814 $, 0 months below zero; no persistence by coin (coins up in the first half of their fills: second half −260 $). Its mirror (cut the deep ones at 60 s): −2 379 $, at 30 s −4 171 $. Money-neutral by coin, a third off the tails — the same shape as the nearer target.

**The framing check («his» / «ours»).**

| condition | whose | effect |
|---|---|---|
| «in profit» = +10 / 30 / 50 bps | ours (his: «уходят в плюс» on a chart) | 96 % of fills qualify; in his sense (≥ half of the way) 1 044 fills, −16 139 $ |
| the reaction read on a clock from the FILL, used only to EXIT | ours (his: «реакцию на возврат чтобы было за что зацепиться» — a hook on the return) | a rung-0 fill precedes the extreme; the entry use is in the earlier sections, not here |
| «no progress» = x < 0.1; a new extreme = a break | ours | joins the deep (+) and the hovering (−); the price rules cut the paying side |
| thresholds fixed for all coins; the fit = a choice among fixed rows by ≥ 20 earlier fills of the coin, any age | ours (his: «в моменте», «одноразовые», «на монете свои рисунки») | no threshold fitted, no fit inside the episode |
| five rungs, 500 $ each | ours (his: «лимиток может быть сколько угодно много») | $ a fill by rung 0 … 4: 1.06 / 2.55 / 3.25 / 5.13 / 6.37 (sums 5 423 / 4 799 / 2 709 / 2 362 / 1 473 $ on 5 128 / 1 881 / 833 / 460 / 231 fills; coins 69 / 30 … 38 / 13) — the ladder stops where the fill pays most |
| a taker on the next print, either side | ours | flatters a stop (B1.3) |
| same fills, the variant frozen | ours, declared | no re-fill, no stand-aside |
| the end of the no-time-out hold = the last wick + 24 h | ours | 682 marks, −67 403 $ |

### B4. FIX list (card `kb/task/TK-1125.md` @ 218b2322a, `breaks.py`)

1. `kb/task/TK-1125.md:398` (item 1) → add the scale and the other side: the way to the target 139 bps at the median, +10 bps under a quarter of it on 7 746 fills; 6 417 fills through the same +10 bps state close in plus (+52 428 $); in shares of the way: ≥ 50 % then minus 1 044 fills −16 139 $, ≥ 90 % 266 fills −4 902 $.
2. `kb/task/TK-1125.md:402` (item 3) → replace «the slow wins are the same fills as the open-profit tails» by the split by the age of the stop (table B1) and state the partial rows' 4-ms flaw (2 020 / 3 161 takes).
3. `kb/task/TK-1125.md:406` (item 5), `walkforward.csv`, `breaks.py:355` → the «no time-out» column enters a fill's history at `t_exit_nt`; the rows «everything» and «hold vs no time-out» re-stated (−5 685 / −7 700 and −4 437 / −6 423 $); the phrase «does not beat the hold except in the family of 38 options» (`:408`) goes.
4. `breaks.py:992-1000` → the partial-take limit rests from fill + 4 ms.
5. `kb/task/TK-1125.md:404` (item 4) → one line: the price rules cut the positions that are worth the most on from the checkpoint (table B3); the AUC table is not a money statistic.
6. `kb/task/TK-1125.md:410` (weak points) → the wick distance and the class are ex post (a split, not a filter); the taker exit on either side's print flatters a stop.
7. The new trailing / Kalman-exit module → arm by age (rows at ≥ 1 s and ≥ 10 s beside «from the first print»), distances in the fill's own units (share of the way, rung depths, the sigma of the moment), a trigger that is not one print, every order 4 ms after its cause, the exit at / short of the centre as a resting maker limit, every row printed by the age of its exit and by wick distance, the «no time-out» column never in a walk-forward history before its exit.

### B5. Axis lines and owner-rule lines (this reading)

False positive: the only row above its random cut, «flow against ≥ 0.85, no progress» +289 $ — its 10 best fills are +1 007 $ (348 % of the sum), its best month +471 $ (163 %; 7 of 12 months up), the last quarter of the fills +218 $ (75 %), coins 40 up / 51 down, coins up in the first half of their fills 40 → second half +411 $ with 14 up / 21 down; the walk-forward «everything» +3 569 $ is −5 685 $ without the look-ahead (100 % of its edge).
False negative: three lower or equal rows are steadier inside the vessels and lose at most 4 % of the money (the band row gains) — «clock 60 s» −546 $ (tails 1 347 → 1 155, tail money −34 019 → −19 699 $, months below zero 1 → 0), the whole exit at 50 % of the way −673 $ (tails → 746, tail money → −19 030 $, wins 6 452 → 7 458), the 60-s band row +1 759 $ (tails → 903, −20 814 $; seen after the look); «no time-out» loses 7 833 $ and is the only row up at the wick (+242 $, 9 coins up / 1 down).
Scope vs owner words: the executor's count is his three sentences and no more — «уходят в плюс и потом обратно в минус» (MFE, 13 exits), «что значит висели 600 секунд» (no time-out, clocks), «реакцию на возврат» (24 tape rules) — but narrower in three places: profit in bps not in the trade's way, the reaction only as an exit on a clock from the fill, the fit not «в моменте»; my part is one reading and one read-only count, no tape run, no card edit, no page.
Speed first: the executor's pipeline about 5 min on 4 niced processes against the 16-min base of one levers run; `critic_breaks.py` 4 s on the stored arrays, no tape.

### Development (after the break signal)

- **What works and why (my reasoning, not a verdict).** The fill is paid in its first minute (+24 457 $ of exits within 60 s) and deeper pays more (1.06 → 6.37 $ a fill from rung 0 to rung 4; a position ≥ half a rung depth under water is still worth +2 378 … +4 171 $ at 10 – 60 s). A wick limit wants the whole way back and no exit rule (272 fills, 15 losers; every rule ≤ 0 there).
- **What loses and why.** The position that hovers near its entry after 30 – 60 s (−1 759 $ on from 60 s, 731 of the 1 347 tails stand there) and the stretch 60 → 600 s as a whole (+546 $ for −21 927 $ more tail). A stop from the first print loses the fast return; a stop on a new extreme sells the deep positions.
- **Next, by ceiling × chance.** (1) **Trailing and exits at / short of the Kalman centre, built by FIX 7** — ceiling in money about ±2 000 $ (the exit surface is flat: 14 994 – 18 525 $ over the cells with a time-out ≥ 120 s and a target ≥ half of the way, the band row included), ceiling in the vessel large (tail money −34 019 → about −19 000 … −21 000 $, tails −33 … −45 %); chance high for the vessel, low for money; first rows: target at 50 % and 75 % of the way to the LIVE centre for the far fills with the whole way kept where the move into the fill was fast (a live proxy of the wick), the 60-s band exit as a maker, a trail armed after 10 s in rung depths. (2) **More and deeper rungs, size by depth** («лимиток может быть сколько угодно много») — the gradient by rung is monotone on 5 rungs and the deep positions hold the remaining value; size 0.5 / 1 / 1.5 / 2 / 2.5 on the same fills +3 214 $ on 0.84 of the notional (coins 73 up / 26 down) with the worst episode −799 against −578 $ and 3 months below zero against 1; rungs 5 – 8 need the kernel (new fills; ceiling not counted: the count that decides = fills beyond rung 4 at the same spacing). (3) **The fit of the reaction in the moment** — thresholds per coin from the fills of the SAME episode, the reaction anchored at the extreme (time since the last new extreme), read first on the hovering positions at 30 – 120 s where the state has material (3 392 positions at 60 s); the flow row's lift over its random cut is +1 431 … +3 961 $, its persistence by coin weak — chance low to medium. (4) Outsiders that stay alive: «no time-out» on the wick part only (+242 $, 9 / 1 coins); a 60 – 120 s time-out in the kernel with re-fills (same money on a tenth of the holding time; levers 120 s −630 $, 30 s −2 876 $).
- **Not checked.** Any stop armed by age (the stored arrays hold only the first trigger); the exits as makers; re-fills after any exit of this section; the bid / ask at a stop; rungs beyond the fifth; a permutation null for my rows (the band, the size by rung, the breakeven after half of the way are single looks); Bybit; any date after 13.11.2026.
