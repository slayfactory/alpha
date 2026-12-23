# TK-1125 critic: entry on the pullback after the blow (exploratory scan) — FIX

Date 22.12.2026. Object: `kb/task/TK-1125/macd-exit/turn-entry/` on `t3/tk1125-two-set-run` (README, `tik.py`, `late.py`, `stops.py`), data in srv `/data/tk1125/top-loss/`. My scripts and logs: srv `/data/tk1125/critic-turn/` (`b.py` claim, `t.py` / `t2.py` prints, `c1.py` stops, `c2.py` / `c3.py` neighbours, `c4.py` full warm-up, `d.py` ladder, `f.py`, `g.py`). $ = sum of 4 phases / 4, one 500 $ order. All numbers measured on Oct 1 – Dec 18 2026; every split below was found after the look. No engine run.

**Verdict: FIX before it goes to the owner.** The arithmetic is right: I get +916 $ and +8.8 bps again. The sentence over it is not:

1. It is not an entry on a pullback. It is a market order about 100 ms after the first ladder fill.
2. All of the plus comes from sitting through a loss for up to 10 s, which В-363 item 1 excludes as a proposal.
3. It is a weaker copy of the ladder's own trade.

## Corrected sentence

> A market order about 100 ms after the first ladder fill, exit MACD 12/104/42, makes +916 $ a phase only if the 0.1 % stop sleeps for 10 s. With the stop awake at once it loses 497 $. 39 % of the trades go deeper than 1 % against us. On the same blows the first ladder lot with the same exit earns twice as much a lot (12.7 against 6.3 bps). The owner's idea, waiting for a real pullback, is hardly tested by this row.

## 1. Causality and artefacts

No look-ahead found. The faults are in what the trigger is and in how the price is taken.

| check | count |
|---|---|
| scan recomputed | +916.2 $; entry price equal on 100 % of events |
| exit on 0.25-s bars with at least 35 s of warm-up and no 60-s limit | +917 $ [+291..+1 518], +625 / +77 / +215 |
| grid index `k` | right: the bar that contains the entry; exits are read from the next bar |
| stop fill | last print up to 100 ms after the 50-ms bar that crossed; a gap is paid. The stop ends 5 % of the trades |
| day edges | 0 events lost, 0 exits past the end of the tape |
| 60-s limit | 0 forced exits |

- **The trigger is not a pullback (`tik.py`, `back>=.1`).** It fires in the same millisecond as the first fill at the median, and within 5 ms on 88 % of the events. One print the other way inside the sweep is enough. With no trigger at all (an order about 100 ms after the first fill) the same exit and stop give +698 $ [+93..+1 300]. The trigger adds +219 $ [+116..+318], and part of that may be the different price convention of the control (last print before, against first print after).
- **Fill side.** On 42 % of the events the first print after 100 ms is on the side that is cheap for us. Taking the first print of our own taker side at both ends, with the scan's cost, gives +817 $ (+7.9 bps): Oct +593, Nov +55, Dec +169. So this costs about 100 $, not the result.
- **Pessimistic bound, not an estimate:** the worst own-side print within 200 ms of the order gives -1 195 $ at 7 bps. The tape shows no order book, so the fill of a 500 $ market order in a sweep stays open.
- **Latency.** With the same exits, order delay 100 / 200 / 300 / 500 / 1 000 ms gives +916 / +316 / +228 / +260 / +593 $. Two thirds go with 100 ms more, and the curve is not monotone, so it is noisy.
- **Cost text.** README says «7 bps + 2 ticks». The code charges 7 bps + twice the slip measured at the LADDER's exit (mean 3.2 bps, median 1.1, max 424). With 10 bps of fees instead of 7 the result is +605 $, November -20.

## 2. Selection and bands

- **Nothing later than the first fill picks the events.** The fill count is used only for the «6+» split.
- **The book is not the one named.** `grid.py` takes cell **4034 (rule P WITH re-entry)**, not 4000. Of 2 077 events a phase 1 390 are first fills of cell 4000 and give +440 $. The other 687 are not in cell 4000 and give +477 $. The README's «+2 278 $, 4 911 lots» is cell 4034; cell 4000 is +1 705 $ on 3 493 lots.
- 94 events a phase start while the previous trade on the same coin is still open (+110 $): two orders at once, not one.
- **The four phases are clones.** 8 308 trades are 3 282 distinct blows. The band resamples 3-day blocks with all phases together, so cloning does not narrow it: mine is [+269..+1 576]. It rests on 27 blocks (19 positive), and neighbouring blocks correlate +0.30, so it is somewhat too narrow.
- **The money is not on the blows every phase sees.** Blows seen by all four phases (919) give +0.2 bps. Blows seen by one or two phases (1 664) give +28 to +29 bps. The result depends on where the window grid falls; the reason is not counted.
- By month +613 / +92 / +212; 9 of 12 weeks are positive.

## 3. Is it «пересидка»?

**Yes by mechanism.** By the letter, the 10-s stop is the book's own and В-363 bans only the variants without it.

| stop 0.1 % beyond the extreme, awake after | $ a phase | mean MPU, bps | worst 1 %, bps |
|---|---|---|---|
| at once | -497 | -66 | not recounted |
| 1 s | -279 | -78 | -532 |
| 3 s | +126 | -96 | -694 |
| 5 s | +397 | -107 | -827 |
| 7 s | +707 | -116 | -782 |
| 10 s (the claim) | +916 | -122 | -792 |
| never | +1 034 | -128 | not recounted |

- The dollars rise with the time allowed under water. The claim is 89 % of the «no stop» control, and its stop ends only 5 % of the trades.
- The stop awake at once would close 1 062 trades a phase. It takes -4 132 $ on them, the claim -2 719 $. That +1 413 $ is the whole difference and is more than the claim itself. 36 % of those trades come back to plus.
- **Deeper than 1 % against us: 807 trades (39 %), net -3 029 $.** 243 of them came back and closed in plus: +1 712 $. Without those the claim is negative.
- The В-363 item 2 split, against the current exit 6/52/21 (+144 $): 12/104/42 adds +772 $, of which **+629 $ [+220..+1 074] on trades in minus** and +143 $ [-87..+364] on trades in plus. Only the last part counts for the exit.
- A fixed stop from our own price, awake at once: -100 bps -728 $, -200 bps -22 $, -300 bps +309 $ [-227..+856], -400 bps +441 $.
- Leaving when the MACD has not come above 0: after 3 s -735 $, 5 s -235 $, 8 s +406 $.

Against the ladder's first lot on the same blows the tail is the same, not worse:

| | bps | MPU | worst 1 % | deeper than 1 % |
|---|---|---|---|---|
| taker | +6.4 | -109 | -734 | 36.5 % |
| first lot, cell 4000 (exit 6/52/21) | +3.4 | -114 | -797 | 36.6 % |
| first lot, cell 4005 (exit 12/104/42) | +12.7 | -133 | -837 | 42.6 % |

The stored book sits too: in cell 4000, lots deeper than 1 % that came back give +2 341 $, against a net of +1 705 $. So this is a property of the 10-s window in the whole family, not of this entry alone.

## 4. Neighbours and the number of cells

I recounted 234 cells: 13 triggers × 3 latencies (20 / 50 / 100 ms) × 3 exits × 2 stops.

| exit | the book's stop: positive, all three months positive, median $ | stop at once: positive, median $ |
|---|---|---|
| 6/52/21 | 27 of 39, 11, +208 | 0 of 39, -772 |
| 12/104/42 | 39 of 39, 30, +986 | 1 of 39, -497 |
| 24/208/84 | 39 of 39, 8, +1 163 | 2 of 39, -437 |

- **The direction holds across trigger, latency and slow exit, and turns over with the stop.** The lever is the stop's sleep plus the slow exit, not the entry.
- The cells are close to one trade repeated, so 39 of 39 is not 39 confirmations.
- **The longer the wait, the less money:** no new extreme for 100 ms +277 $, for 250 ms +203 $ (100-ms order, exit 12/104/42). A real rebound of 100 bps (median wait 241 ms with the order) keeps +1 029 $, months +714 / +130 / +184. That row is closer to his words than the 10 % one.
- As the best of 234 cells, +916 $ has p = 0.07 (95 % of the luck-only maxima lie below 1 003 $). Alone it has t = 2.6. The README's full count (13 × 4 × 4 × 10) is larger, so 0.07 is the kind side.
- The MACD beats a plain 10-s clock with the same stop by +316 $ [-1..+628].

## 5. New money or the ladder again?

Mostly the ladder again, at a lower rate.

| | $ | $ per 1 000 $ traded | correlation with the taker, by 3-day block | by blow |
|---|---|---|---|---|
| taker (the claim) | +916 | 0.44 | | |
| cell 4000 | +1 705 | 0.49 | +0.27 | +0.54 |
| cell 4005 (exit 12/104/42) | +4 088 | 1.17 | +0.55 | +0.71 |
| 4000 + taker | +2 621 | 0.47 | | |
| 4005 + taker | +5 004 | 0.90 | | |

- Where the 4000 position lost, the taker lost 2 030 $; where it won, the taker won 2 476 $. It does not cover the ladder's bad blows.
- Drawdown by 3-day block: 4000 -456 $, with the taker -469 $; 4005 -383 $, with the taker -360 $. The sum does not deepen it (one realization).
- **The exit is the bigger lever.** Moving the ladder from 6/52/21 to 12/104/42 adds +2 383 $ on the same number of lots. The taker adds 916 $ for 2 077 more orders. That exit gain needs the В-363 item 2 split as well; it is not counted here.
- On the 1 375 shared blows with the same exit, the first ladder lot makes +833 $ and the taker +432 $. A resting order gets a better price and pays less.

## FIX list

1. `turn-entry/README.md:5` → name the cell: 4034 with re-entry; give the 4000 subset (+440 $ of 916) beside it.
2. `turn-entry/README.md:10` → rename the entry «about 100 ms after the first ladder fill» and add the row without a trigger (+698 $).
3. `turn-entry/README.md:11` → put the stop titration and «+1 712 $ from trades deeper than 1 % that came back» beside the plus; mark the row «not a proposal under В-363 item 1».
4. `turn-entry/README.md:5` → cost text: 7 bps + twice the ladder's measured exit slip; add the own-side print result (+817 $) and the latency row.
5. `turn-entry/tik.py:16` → measure the blow and the pullback on time or bars (at least 100 ms after the last extreme, or in bps), not on one print inside the sweep.
6. The pass over the tape is Python (`tik.py`, `g50.py`): a scan only. Any number that becomes a base comes from the Rust engine (В-339).

## Development

What works: after a deep blow the price returns, on average +10 bps gross at 5 s, +19 at 10 s, +25 at 30 s from this entry, and a slow MACD takes more of it than a fast one. What does not work yet is separating the blows that go on falling without waiting them out.

First in the Rust engine, in this order:

1. **The ladder's own exit first:** cell 4005 against 4000, split into positions in minus and in plus (В-363 item 2). It is the largest amount here, and the lots are already stored, so no run is needed for the split.
2. **A real pullback entry as a rung type:** rebound of 50 / 100 bps, or no new extreme for 50 / 100 ms and then a rebound. Stop awake at once or after 1 – 3 s, latency 100 / 200 / 300 ms, own-side fills, cells 4000 and 4034. Print the grid of the stop's sleep, never the 10-s row alone.
3. **A limit order on the pullback instead of a market order:** the taker pays 13.5 bps of cost and gross is about 22. Count the missed fills.
4. **The size of the blow as a label:** blows over 250 bps in the last second give +587 $ of the 916 on 17 % of the events (+32.9 bps, but MPU -184). Blows of 60 – 100 bps give -34 $. Check it as a label on unseen days.
5. **Why blows seen by one or two phases pay +28 bps and those seen by all four pay 0:** compare depth and the position inside the window. This may be worth more than the entry itself.
6. **Outsiders that stay:** a fixed stop at -300 / -400 bps awake at once (+309 / +441 $, worst 1 % -541 / -597); exit 24/208/84 (+1 108 $, December -33); the taker on blows where the ladder was NOT filled, which these data do not see.

Not checked: the order book at the entry, blows without a ladder fill, other months, a sum of ladder and taker under one position limit.

The count that decides: item 2 in the engine on days not yet read, stop awake within 3 s. Cost of the run: not counted.

## Record lines

False positive: of the claim's 916 $ the best month (October) holds 67 %, December 23 %, November 10 %; top-10 trades of 8 308 14 %, top-40 44 %; the best 3-day block 19 %; trades deeper than 1 % that came back 187 %.
False negative: 6/52/21 when the trade is in minus and 12/104/42 when in plus, which looks at the outcome and is a bound and not a rule, gives +287 $, MPU -106; the fixed -300 bps stop makes 607 $ less than the claim with worst 1 % -541 against -792; the 100-bps rebound makes 113 $ more, with months +714 / +130 / +184.
Scope vs owner words: «на этой заходить когда откат пошел» is only nominally tested: the 10 % trigger fires inside the sweep, before a pullback exists; the 100-bps and quiet-time rows are nearer. «макди привязать к импульсу и смену тренда как заход» was scanned apart (-1 036 $ with the stop at once). «запрещено пользоваться пересидкой» is not met by the claimed row. MPP and MPU stand beside the dollars, as he asked.
Speed first: no engine run; stored 50-ms and 0.25-s grids reused; the tape pass took 22 s on 4 processes, the claim's recount 9 s; the neighbour cells were split into two parallel parts.
Drop basis: 4 conditions, 0 checked as detectors, 1 only label. Rejecting: the ladder of cell 4034 was filled (ours; removes every blow without a fill, count unknown), re-entry on (ours; adds 687 events a phase), the trigger found within 15 s (ours; removes 0 for the 10 % trigger, 135 a phase for 100 bps). Label: 6+ fills (-272 $, shown, not removed).
Cell on the two axes: framed / lead. The plus is real at this definition and comes from the stop's sleep, not from the entry.
