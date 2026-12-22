# TK-1125 critic: the reading of the MACD exit on event bars, PS-1479 (22.12.2026)

Object: § 7 of `kb/task/TK-1125/event-bars.md` @ efdd8e300, protocol `macd-exit/event-bars-prereg.md`, files `/data/tk1125/event-bars/full/`. Recount from the four `fills.tsv` with my own scripts (`/data/tk1125/critic-ebars/`): MAIN −830 [−1 301..−372] on 845.5 pairs (page −829.9), the time controls −291 and −368, equal.

**Verdict: the label «хуже» stands; four sentences around it change (§ 4). Next step for this exit: none.** The cause is one: in the rush the event clock runs four times faster than ours, and the rule leaves in the first second.

Scope vs owner words: «сначала мвп собирай на неделю или 2 или 3 или месяц» - done on 18 days, and the answer is large enough not to need a longer one.
Speed first: stored fills, four scripts of under a minute, no tape, no book, no engine run.
Drop basis: 2 conditions, 1 checked as a detector, 1 only label (checked: lots without a warm series; label: flow 36 «не посчитано»).
False positive: up to about 330 of the 830 $ may be the price of a speed nobody tuned, not of the event clock.
False negative: the ratio 12 : 104 : 42 was never tried on event bars; only their speed was.

$ a grid = four grids / 4, model price, 1 – 18 December (seen), bands over 19 days.

## 1. How much is the tuning?
- 12/104/42 is our 6/52/21 doubled, picked on the 250 ms clock on 79 days with these 18 inside. A control of the same age among event bars does not exist. **The nearest are the time controls: same periods, a speed nobody tuned.** They cost −291 and −368, about 330 $.
- **MAIN against them: −539 [−970..−120] below 125 ms, −453 [−943..31] below 500 ms, −496 [−884..−114] below their mean.** So about 40 % can be tuning, about 60 % is not.
- **The speed was scanned for the events too.** Three sizes, nine times from the smallest to the largest; the time clock got three speeds, four times. Best of three: trades −512, dollars −830, flow −916, price −1 599; time 0, −291, −368.
- **The slow event rows are no worse than an untuned clock:** trades k = 36 against 125 ms +131 [−642..887], dollars k = 36 +26 [−709..796]. «All 26 rows below the base» is true, but the base is the tuned one.

## 2. The cause in the trades: too early, not in a pause
A pause cannot give a signal: no prints, no bar. The lots of MAIN by when they leave against the base:

| leaves | lots | $ against the base | a lot, base → row | seconds held |
|---|---|---|---|---|
| **more than 5 s earlier** | **366** | **−776 [−1 211..−332]** | +0.71 → −1.41 | 10.4 → 1.0 |
| 1 – 5 s earlier | 65 | −46 | +4.03 → +3.32 | 8.1 → 4.0 |
| within 1 s | 82 | −72 | +1.87 → +0.99 | 7.4 → 7.7 |
| 1 – 5 s later | 93 | −200 [−282..−117] | +0.94 → −1.21 | 9.2 → 11.9 |
| 5 – 20 s later | 131 | −27 [−210..132] | +3.60 → +3.39 | 8.1 → 19.7 |
| more than 20 s later | 109 | +290 [139..462] | +3.45 → +6.11 | 9.4 → 52.4 |

- **By the density of the flow, calm to dense: +76 [−87..250], −85, −220, −601 [−982..−265].** Bars a second there: 2, 4, 7, 18; the 250 ms clock has 4. In the rush 12 bars are 0.7 s, so the rule takes the first small swing for the end. 22 % of all lots leave in the first second, of the base none.
- So the thesis fails in a precise way: it does see **an** end earlier, but not **the** end. After it the base earns 2.12 $ a lot more.
- **It is not speed alone.** In the dense quarter dollars k = 36 has 7 bars a second and loses −421, the 125 ms clock with 8 loses −86: difference −323 [−573..−68]. For trades k = 36 (5.8 bars) −157 [−460..169]. An event bar runs fastest right after the fill, exactly when the lot needs time.

## 3. What part works? Nothing that carries a rule
- **«Seconds in a loss 1.4 → 0.3» is the median and misleads.** The mean is the same, 3.80 → 3.74 s. The worst loss grows from −47.5 to −76.6 $, stops from 3 to 8 %. The median falls because many lots are cut in the first second.
- **The late lots (+290) cannot be had alone:** they are chosen by having lived. Leaving at the later of the two signals (clock in the rush, trades in the calm) gives, for four rows I looked at: dollars 12 0 [−223..245], trades 12 +29, trades 36 +109 [−631..845], dollars 36 +185 [−493..891]. Not visible.
- **X3's ratio at k = 36 is bought with wins.** All lots:

| X3 | $ | wins | win / loss | $ earned per 1 $ lost | without the 3 best trades a grid |
|---|---|---|---|---|---|
| base | +123 | 49 % | 1.51 [0.98..2.07] | 0.47 | +31, ratio 1.22 |
| dollars 12 | +74 | 39 % | 1.95 [1.32..2.68] | 0.24 | −19, 1.58 |
| trades 36 | +70 | 33 % | 2.43 [1.53..3.34] | 0.18 | −79, 1.78 |
| dollars 36 | +40 | 33 % | 2.26 [1.37..3.28] | 0.10 | −96, 1.68 |

 The ratio passes 1.5 of `В-369`, the money halves. X3's own difference −49 [−193..75] is «не видно»; X3 alone would say nothing.

## 4. The four sentences
1. Not «the clocks lose to the clock», but: **with 12/104/42 no event clock at three speeds reaches the 250 ms bar; about 330 of the 830 $ can be tuning, about 500 is not.**
2. Not «the thesis fails» alone: **in the rush the rule leaves at 1.0 s instead of 10.4 s; these 366 lots are −776 of the −830.**
3. Drop «seconds in a loss fall» from what works; the mean does not move.
4. X3: ratio up, money down, not visible; do not offer it as the way to the bar.

## Development
**None for this exit.** The protocol's next step (a bar by $ or after 250 ms, whichever comes first) was tied to a loss in the calm lots; the calm quarter is +76, the loss is in the rush, and that bar would be no slower there. The meta-label was tied to a direction; there is none. The opposite bar (never faster than 250 ms) has the ceiling of § 3, 0 to +185, across 0. Worth keeping for any other exit: a signal in the first 1 – 2 s after a ladder fill is almost always the first swing, not the end.
