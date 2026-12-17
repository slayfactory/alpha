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
