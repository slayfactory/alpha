Written 17.12.2026 BEFORE the run. No outcome of 14.11 – 13.12.2026 has been opened by any pass of TK-1125 (fill counts included; the last date opened is 2026-11-13). Approval: turbo-critic PASS, `docs/research/reviews/tk1125-turbo-critic-2026-12-17.md` («Reading of pass 5»). Owner words: «как критик вернется - бери в разработку» · «вообще я думаю что надо поискать и те монеты где можно будет заранее выставляться на возврат. а где виртуальными лимитками» · «скорее всего без реакций на возврат это будет чудовищно плохо».

## 1. VESSELS row

A separate line (a strategy that trades the event itself), not a lever of the breakout trade. Vessels: wins = returns to the centre; small minuses = time-outs near the level; stops = the tail (no stop is set: fills that lose at least the distance to the centre); size = positions open at once × the limit. Reason: a taker sweep or a liquidation prints through a thin book far under its 30-s centre and the book refills (who pays: догадка, no feed shows him). Counted ceiling on seen data, line B at 500 $ a limit, at most 25 positions open at once (12 500 $): +6 172 $ on the 8 580 in-state coin-days of 12.12.2025 – 31.05.2026, +5 545 $ on 7 575 of the 8 575 of 06 – 13.11.2026 (модель: no queue, no impact, capacity = printed notional, Binance tape). Opposite direction: the continuation with a taker entry on the same fills; the sell mirror. Data that see the object: the Binance aggTrades tape (a strict print through the level).

## 2. Question and decision

Does a buy limit resting at least 4 % under the 30-s centre, one position per rung, at most 25 positions open at once, 500 $ a limit, earn more than zero net dollars a fill on days no pass has seen?

- Outcome 1 → the engine emulation of the record § 8.2 and a forward shadow on Bybit; the size question (one limit in $, how many at once, a stop) goes to the owner with lines A and B.
- Outcome 2 → nothing changes; this protocol reads again, cumulative from 14.11.2026, at 60 dates (to 12.01.2027) and at 90 dates (to 11.02.2027).
- Outcome 3 → the same two later reads; the report names what changed (fills a day, the depth distribution, the worst 5 coin-days by name). No new cut is chosen on these days.

Every outcome ends in development paths; none closes the idea.

## 3. Thesis

A sweep prints at least 4 % under the 30-s centre of a coin → a buy limit that was resting there is filled → the price comes back to the centre inside 10 minutes more often and farther than from a random moment of the same depth on the same coin-day → the exit at the centre pays.

## 4. Hypothesis and what would show it wrong

- H1: on the deciding row the net $ a fill on line B is above zero with the lower ends of both 90 % intervals above zero.
- Shown wrong at this definition and size: at the 90-date read the point is ≤ 0 — label «the plus of the 12 seen months is not in the 90 new days at this definition and size». A label of the reading; the lead and its seen numbers stay.

## 5. Data

Binance aggTrades, the tick store on srv (`/data/p42-tk599/tick-store`), 2026-11-14 … 2026-12-13 (30 dates), every coin-day of the 639-coin universe of passes 3 – 5, no pick and no draw (≈ 19 thousand coin-days). The state is not a selector: the level rule alone decides (control of pass 4: 0 fills at ≥ 4 % on 999 coin-days outside the in-state population). Seen data: ≤ 13.11.2026 (passes 1 – 5). The unseen days are read once per registered read (30 / 60 / 90 dates).

## 6. What is frozen

- Run code: `tools/p42/tk1125/pass5.py run` with `wick_armed.py` (`rearm = 2`) at commit 6c8f63cc5; the md5 of the LF form is recorded in the Chronicle entry before the start. Report: `pass5.py agg` plus the cap step `tools/p42/tk1125/critic_pass5.py::cap_admit` (the commit of the record). No parameter is chosen on the window.
- Centre = EMA of the prints, half-life 30 s; d = 1.4826 × MAD over 300 s; rungs k = 4 / 8 / 16; buy level = centre − k d. A rung is placed only where its level is ≥ 4 % (400 bps) from the centre.
- Fill = the first strict print through the level after a print not through it. One position per rung: a rung re-arms 4 ms after the exit print of its own position.
- Exit = a maker limit at the centre, armed at fill + 4 ms; no stop; time-out 600 s by taker; a fill open at the day end is marked to the last print, taker.
- Latency 4 ms. Fees maker 1.4 / taker 3.5 bps a side.
- Cap: the D1 fills of the whole window in time order; a fill at t is taken when fewer than 25 taken positions satisfy fill + 8 ms ≤ t < exit print + 8 ms (the bot learns a fill or an exit 4 ms late and its cancel or re-place lands 4 ms later). Applied to the one-position list (a skipped fill frees no later fill the list does not hold).
- Money: line B at a 500 $ limit: size = min(500 $, entry capacity, exit capacity for wins), losses in full.

| row | cell | cap | size | role |
|---|---|---|---|---|
| deciding | D1: buy under, every rung with level ≥ 4 % from the centre, any state | 25 positions (12 500 $) | line B, 500 $ | the one trial |
| beside | D1 | none (print the largest number open at once and its $) | line B, 500 $ | described |
| beside | D1 | 10 positions (5 000 $) | line B, 500 $ | described |
| beside | D1 first fill per rung per coin-day; first fill of the coin-day; range 60 s before < 10 % / ≥ 10 % | 25 | line B, 500 $ | described |
| beside | D1 at line A; at 100 $ and 1 000 $; latency 2 ms and 230 ms; fees 2 / 5.5 | 25 | as named | described |
| «virtual» (described, no real order in this protocol) | the refill of a busy rung on the stacked machine (`rearm = 0`), with the reaction columns known before its print: repeating volume, tape speed, decay, with-us share, retrace | — | % of one limit | described |
| skip | levels nearer than 2 % (seen: −0.082 % over 466 418 fills on set a) | — | — | not placed |
| opposite | sell over, level ≥ 4 %; the continuation with a taker entry on the D1 fills | 25 | line B, 500 $ | described |
| null | the same-depth twin (the same exits entered at a random moment of the coin-day whose level would be ≥ 4 % away) | — | % of one limit | condition of the label |

Mode table for his sentence: rest in advance = D1 on a free rung; virtual = the refill of a busy rung and a coin already in state (described rows above); skip = levels nearer than 2 %.

## 7. Metrics

**The number that decides: net $ a fill on line B at a 500 $ limit on the deciding row, with two 90 % intervals — over the coin-days of the window (every coin-day, fills or not) and over its 30 calendar dates.** Percentile bootstrap, 4 000 resamples, ratio of sums.

Report lines: fills, coin-days and dates with a fill; net % of one limit a fill with both intervals; wins / small losses / big losses (net ≤ −distance) with the count and the average of each, no medians; the sum in $ and as a share of 12 500 $ (модель); by week and by date; dates above zero; the largest draw-down in $ by date; the best 5 and the worst 5 coin-days and dates by name with their twins; the share of the best coin-day, of the best date and of the top-10 fills; the worst fill; fills by the number of coins filled in the same 10 minutes (1 / 2 – 4 / 5 – 9 / ≥ 10) with the sum of each; the largest number of positions open at once without the cap and its $; real − same-depth twin; the Bybit tape of the coin-days with a D1 fill as a companion line when it is on srv (a different sign = the label «venue split», no money sentence about Bybit).

## 8. Trial budget

1 (the deciding row). The counter of the task stands at 4 (D, S, W, D1) and becomes 5. Every other row is a description.

## 9. What the bar can see (seen data, the deciding row; измерено)

- Whole half-years: +1.89 $ a fill [+0.86, +2.92] over coin-days, [+0.71, +3.03] over dates (12.2025 – 05.2026, 3 260 fills); +1.61 $ [+0.26, +3.06], [+0.16, +3.10] (06 – 13.11.2026, 3 455 fills).
- The 12 seen calendar months read by this rule: outcome 1 in 4, outcome 2 in 6, outcome 3 in 2 (03.2026 −4.23 $ a fill, 07.2026 −0.95 $). The 279 seen 30-day windows (step one day): outcome 1 in 94, point ≤ 0 in 42.
- **Expected: unclear.** One month is too short for this line: outcome 2 is the most likely reading of the first read even if the seen value is true. The reads at 60 and 90 dates are part of this protocol, not a second try. Three looks with a 90 % interval: the chance that a line with no edge reads outcome 1 at one of them is ≈ 0.10 (модель).
- Dumb rule beside: the same-depth twin (seen: −0.42 % / −0.08 % a fill).

## 10. Analysis plan

Speed: the committed run on 8 niced shards, one shard per core, one systemd unit each, MemoryMax 7G (base: 2 075 s per 11 225 coin-days, measured; ≈ 1 h for the window, модель); the report ≈ 3 min; wall time in the report. Reconciliation before any number: the identity check of pass 5 (one-position events = stacked events on coin-days with no stacked fill) on 48 coin-days of the window; stacked fills among the one-position fills = 0. Intervals as § 7. No split of the window is used to choose anything.

## 11. Reading rule (labels; no label kills or crowns)

At each read (30 / 60 / 90 dates, cumulative), on the deciding row:

- **Outcome 1** — point > 0 and the lower ends of both intervals > 0 → «plus on unseen days at 500 $ a limit and 25 positions at once».
- **Outcome 2** — point > 0 and an interval covers zero → «not distinguishable in N dates (6 of 12 seen months read so)».
- **Outcome 3** — point ≤ 0 → «a month at or below zero (2 of 12 seen months, 42 of 279 seen 30-day windows)»; at the 90-date read the label of § 4.
- Beside any outcome: real − same-depth twin ≤ 0 → «plus, not distinguishable from the day's move»; the uncapped row above the capped one only through moments with ≥ 10 coins filled at once → said so with the capital it needs.

The development paths (what part works, why, the next variants, outsiders included) go into the report.

## 12. Deviations

Filled in along the way.
