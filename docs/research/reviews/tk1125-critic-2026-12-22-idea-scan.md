# TK-1125 critic: idea scan over wins and losses of the MACD rule P book, 22.12.2026

**Verdict: FIX, 9 items.** The counts reproduce. The entry pair survives as a lead, not as "calm market". The exit gains shrink by a quarter (10-s timer) to 70 % (half way / 300 s) once the book's own stop, order size, busy rungs and a real limit price are in, and part of what is left is sitting through a loss, which the owner has forbidden.

Read: `t3/tk1125-two-set-run` @ 677c194bd, `kb/task/TK-1125/macd-exit/idea-scan/`, `tools/p42/tk1125/idea_scan_{feats,exits}.py`. Recomputed on srv from cell 4034 of `/data/tk1125/two-set/p*/fills.tsv` and the tick store. Oct 1 - Dec 18 2026, LYN out. No other cell of the two-set run was opened, no engine run, no closed month. My scripts and outputs: `kb/task/TK-1125/macd-exit/idea-scan-critic/` (analysis only, not a base for a backtest, В-339). All figures are measured, $ per phase, unless marked. Brackets are a 5 - 95 % day bootstrap.

Owner words: «я хочу штобы ты поштормил на основе минусов всех и плюсов и посмотрел че можно сделать» · «это че похоже на то что мы ищем? похоже на мпульс?» · «до середины макди - одни настройки а после середины, именно на трейле другие настройки, чуть пошире чтобы тренд шел медленнее чем первоначальный импуль». Two orders came during the review: «таймер мне совсем не нравится. лучше макди покрути или еще какие такие идеи индикаторные, или какую нибудь синтетику сам умную придумай» · «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже». So timers are controls here, never proposals.

## 1: done. The filters: numbers hold, one of them is not known when the order is placed

| filter | positions | lots | net | loss | worst 50 | Oct / Nov / Dec |
|---|---|---|---|---|---|---|
| book | 2 077 | 4 911 | +2 278 | -11 705 | -5 657 | 414 / 556 / 1 308 |
| hour <= 3 %, README | 1 115 | 2 642 | +2 674 | -5 243 | -3 350 | 980 / 740 / 954 |
| the same, at the placement second, each rung judged alone | 1 123 | 2 654 | +2 641 | -5 306 | -3 384 | 936 / 719 / 986 |
| m5 >= 187 bps, README (to the fill price) | 1 236 | 2 848 | +2 729 | -7 511 | -4 430 | 903 / 783 / 1 043 |
| m5 to the last print before placement, own 40 % cut (88 bps) | 1 276 | 3 010 | +2 035 | -7 437 | -4 239 | 869 / 179 / 987 |
| **level** at least 187 bps beyond the price 5 s before placement, each rung alone | 1 532 | 3 430 | +2 896 | -8 988 | -5 037 | 1 048 / 689 / 1 159 |
| both, README | 679 | 1 603 | +2 604 | -3 396 | -2 589 | 1 120 / 806 / 678 |
| **both in the placement form** | 827 | 1 876 | +2 776 | -4 011 | -2 932 | 1 249 / 684 / 843 |

- The hour trend is clean: moving it to the placement second changes 33 $.
- `m5` as written is not known at placement. Measured to the last print before it, the filter earns 243 $ less than the book, so most of `m5` is the jump into our order.
- It does not need that measurement. The order's own price is known when it is placed, so the engine can ask "is this rung at least 1.87 % beyond the price of 5 s ago?" and not place it otherwise. That form agrees with the README's (rank correlation 0.97) and keeps the result. It is a rule about where a rung may stand, not a detector of an impulse.
- Not modelled: a rung refused in one second may be placed and filled a second later. Only the engine can say.
- **The gain is not money.** Both filters add +348 $ [-1 353 ... +2 392] on wick events, the hour filter alone +419 [-1 077 ... +2 107]. What changes is the loss (-11 705 to -3 396) and the return per dollar (9.4 to 32.7 bps). In December the pair earns 678 against the book's 1 308: the dropped half made +630 there. "+ in every month" is true and hides this.

## 2: done. Not only volatility, coin or day; the hour filter alone does not survive the search

The four phases are the same wicks: 8 308 positions are 2 982 events. I shuffled the event results (1 500 - 2 000 draws).

| | one look, p | best of the family, p |
|---|---|---|
| hour <= 3 %, inside day x hour range | 0.009 | 0.70 of 351 filters |
| m5 >= 40 % cut, the same | 0.045 | 1.00 of 351 |
| both, inside day x hour range | < 0.001 | **0.046** of 784 pairs |
| both, inside coin | < 0.001 | **0.027** of 784 pairs |

- So the pair is more than coin, day or volatility choice: a random filter of its size inside the same strata gives about +1 000 $, the pair gives +2 626. After the search about p 0.03 - 0.05 is left. That excludes the thresholds and exits tried beside it, and the 3 % line was picked on these events.
- All the money is in the crossing: both +2 603, impulse only +123, hour only +71, neither -520.
- **"Calm market" is the wrong name.** 465 of the 1 117 kept positions had moved more than 3 % the other way in that hour, and they earn as much per position (2.44 $) as the quiet ones (2.36 $). The filter says "not already running toward our wick".
- It is not monotonic: 3 - 5 % +87, 5 - 8 % -552, above 8 % +69 $.
- Known before? The registered trend filter (PS-1424, PS-1428; H-454 ... H-461) read the 60-minute move without its sign, in units of the coin's own volatility, by per-coin quantiles: 0 of 94 and 0 of 87 cells held. The sign toward the wick is new, the hour window is not. The impulse length is close to H-061 («не ясно»). `chron.py known --vessel small-minuses` has no signed-trend row.
- Fragile side of the book, not of the filter: wicks that filled in all four phases lose -988 $ (1 089 positions), those that filled in one to three make +3 265. The money sits in fills that depend on a quarter of a second. The pair is positive in each group (+530 / +657 / +744 / +671).
- **His own trade.** IRYSUSDT short 24.10: +19 % in the hour before, 4.0 - 8.1 % in the last 5 s at the first lot. The impulse filter keeps it, the hour filter drops it. That is the question to show him: is a spike on top of a 19 % run "ours"?

## 3: done. The late exits: what is left after an honest count

| step | timer 10 s, gain over the book | half way back, else 300 s |
|---|---|---|
| README | +3 218 | +13 490 |
| own fill, filled size, 2 ticks on a taker exit | +2 562 | +13 666 |
| + a busy rung is not filled twice | +2 488 [+1 328 ... +3 715] | +9 405 |
| + the book's own stop (0.1 % past the extreme after 10 s) | cannot act | +5 793 [+3 753 ... +7 848] |
| target rounded to the tick, print strictly beyond it, volume for the whole position (without the busy-rung step) | - | about +4 070 |

- The README's caveat points the wrong way. Fills of deeper rungs during a longer hold are already in the book as positions of their own; the error is that the *same* rung is counted twice while it is still held (696 lots a phase at 300 s).
- "On touch against through" could not differ in the README: the target was not rounded to a tick, so touch and through give the same figure. With a real tick price the volume condition costs 300 - 540 $ on the exits of section 5.
- Random entry times on the same coin and side, 1 - 30 minutes after: -8.4 bps at 10 s against +10.7 on our first lots. The bounce is real and not coin drift. (Random times *before* the wick lose about 90 bps because they walk into it; that arm is not a control.)
- October and November carry it: the 10-s timer adds +1 419 / +1 023 / +47 $ by month.
- It agrees with what was known: 5 to 10 s is +12.5 bps for 20 bars = 0.6 bps a bar (earlier: 0.5), and rule T against its own holds shuffled between lots is -953 $ = -3.9 bps a lot (earlier: -3.8 against a timer). The gain is hold time, not a better signal.

**Sitting through a loss (his ban).** At the plain MACD break 67 % of lots are in plus; the rest are in minus. Gain over the plain break, by the lot's state there:

| late exit | gain | from lots in plus | from lots in minus | closed earlier by the limit | MFE / MAE, bps (plain 93 / -79) |
|---|---|---|---|---|---|
| timer 10 s | +2 620 | +1 691 | +959 | -30 | 124 / -107 |
| half way back, else 20 s | +4 559 | +1 932 | +1 708 | +919 | 134 / -110 |
| half way back, else 300 s | +4 136 | +1 927 | +1 290 | +919 | 188 / -124 |

- 31 - 37 % of the gain comes from holding losers, and MAE grows by 35 - 57 %. **These three are «пересидка» and are not candidates.**
- Clean form for any later exit: a lot in minus at the plain MACD break leaves there, only a lot in plus is held on. The timer then keeps +1 661 of +2 620.

## 4: done. Money and risk
- Peak notional of the book is 8 000 $ and 5 000 $ on one coin. Longer holds do not raise either: 8 000 for the 10-s timer, 6 000 - 6 500 for the half-way exit (its limit closes many lots earlier).
- Worst position: -457 $ in the book, -490 at 10 s, -598 for half way / 300 s without a stop, -580 with it. Worst 50: -5 657, -6 107, -9 766, -7 617.
- Funding: rates are stored for 4 of the 103 coins, so the cost is «не посчитано». 0.8 - 0.9 % of lots held up to 300 s cross a 4 h or 8 h mark, about 43 lots a phase.
- Margin of the long holds: «не посчитано», needs the engine's marks.

## MFE / MAE of the kept and dropped lots (engine's own columns, weighted by $)

| | lots | net, bps | MFE | MAE | MFE / MAE | MAE, worst 5 % | share of MFE kept |
|---|---|---|---|---|---|---|---|
| book | 4 911 | 9.4 | 128 | -134 | 0.95 | -472 | 0.07 |
| hour kept / dropped | 2 642 / 2 269 | 20.5 / -3.5 | 121 / 135 | -126 / -144 | 0.96 / 0.94 | -419 / -527 | 0.17 / -0.03 |
| m5 kept / dropped | 2 847 / 2 064 | 19.3 / -4.5 | 157 / 87 | -155 / -105 | 1.01 / 0.83 | -529 / -347 | 0.12 / -0.05 |
| both kept / dropped | 1 603 / 3 308 | 32.7 / -2.0 | 147 / 118 | -146 / -128 | 1.00 / 0.92 | -461 / -475 | 0.22 / -0.02 |

- The hour filter lowers MAE, mainly the far tail. The impulse filter raises MFE and MAE together: bigger moves, not safer ones.
- MFE / MAE moves only from 0.95 to 1.00 for the pair, and in December it is 0.90 kept against 1.09 dropped. The path of the trade is hardly better; the kept lots simply give back less of it. **The larger lever is the exit: the book keeps 7 % of its run-up.**
- The MAE of section 3 and 5 is sampled every 0.25 s from 100 ms after the fill, so it is shallower than the engine's. Compare it only within its own table.

## 5: done. What deserves a registered run: signal exits, not timers

I looked at 25 signal exits, one pass, seen days: MACD variants, trails, order flow, trade intensity, a dollar clock. Control: the same exit's hold times shuffled between lots of the same coin. My plain MACD break matches the stored exit within 0.3 s on 94 % of lots (net 2 216 against 2 278). "Limit" is the resting half-way order, tick-rounded and with volume.

| exit | net | loss | worst 50 | Oct / Nov / Dec | over the book | over own holds shuffled |
|---|---|---|---|---|---|---|
| plain MACD break + limit | +3 135 | -10 981 | -5 296 | 1 097 / 822 / 1 216 | +857 [+248 ... +1 565] | +39 |
| MACD, 30 % off its peak + limit | +4 588 | -11 359 | -5 385 | 1 757 / 1 295 / 1 536 | +2 309 [+1 359 ... +3 362] | +661 [+181 ... +1 178] |
| **MACD of the money flow, 30 % off its peak + limit** | +5 654 | -12 104 | -5 783 | 2 553 / 1 561 / 1 540 | +3 376 [+1 957 ... +4 917] | +835 [+129 ... +1 575] |
| **trade rate fades + limit** | +4 329 | -9 877 | -4 847 | 1 795 / 1 306 / 1 228 | +2 051 [+935 ... +3 292] | +1 570 [+968 ... +2 213] |
| rule T + limit | +4 838 | -13 569 | -5 916 | 2 011 / 1 769 / 1 057 | +2 560 | -729 |

- *Money flow*: the same 6 / 52 / 21 on 0.25-s bars, fed with cumulative buys minus sells in $ in place of the price.
- *Trade rate fades*: prints per bar, 6-bar average over 52-bar average, has been above 1.2 and falls below 0.8.
- Search cost: 25 rules, 34 with the limit variants. The trade-rate exit is 3.7 standard errors above its control, about p 0.004 after 34 looks (normal approximation). The flow MACD is 2.2 errors, which does not survive the count alone; what speaks for it is that its neighbours 0 / 30 / 50 % all stand above their control.
- Less useful at my one setting: give-back trails of 50 % and 33 % (-2 025 / -1 301 against own holds) and a MACD on a dollar clock (-1 277 ... -1 773).
- Late order: +250 and +500 ms change the net of the two bold exits without the limit by less than 300 $.

**With his ban applied** (a lot in minus leaves at the plain break):

| | net | loss | worst 50 | Oct / Nov / Dec | over the plain break | MFE / MAE |
|---|---|---|---|---|---|---|
| plain break | +2 216 | -11 726 | -5 688 | 438 / 556 / 1 222 | | 93 / -79 |
| plain break + limit | +3 135 | -10 981 | -5 296 | 1 097 / 822 / 1 216 | +919 [+322 ... +1 653] | 85 / -76 |
| flow MACD + limit | +4 413 | -11 637 | -5 226 | 1 783 / 1 343 / 1 287 | +2 196 [+1 328 ... +3 167] | 101 / -78 |
| trade rate + limit | +3 898 | -9 918 | -4 745 | 1 646 / 1 056 / 1 196 | +1 682 [+701 ... +2 753] | 76 / -70 |

**Two cells for a registered run, both in Rust, both with the ban built in:**
1. **MACD of the money flow, 30 % off its peak, + half-way limit.** The nearest to «лучше макди покрути».
2. **Trade rate fades, + half-way limit.** The only one with less loss and a smaller MAE than the book.

- Controls, in the same pass: plain MACD break + the same limit · the price MACD at 30 % off its peak + limit (does flow add anything to price?) · the same exit with its own holds shuffled inside the coin. A timer appears only as this control.
- Bar, four phases together: the 5 % end of the day bootstrap above 0 against the plain break + limit *and* against the shuffled holds, with MAE (mean and worst 5 %) no deeper than the plain break.
- Refuted at this definition if the gain over plain + limit is <= 0, or if it equals the shuffled holds, or if it comes from lots in minus.
- What the bar can see: about 1 400 $ (rate) and 2 100 $ (flow) a phase on 79 days (2.8 standard errors, before the ban). My look gives +1 278 and +763 over plain + limit, so on these days the run checks fills, stop and re-entry. It is not a proof. A proof needs days nobody has tuned on, and which ones is the owner's word.
- The entry pair rides along as a label in the placement form (two columns per lot), not as a refusal. Filtered to it, the exits without the limit and before the ban give +3 795 (flow) and +2 716 (rate) against 2 776: inside the pair the rate exit adds nothing in money.

## FIX list (`kb/task/TK-1125/macd-exit/idea-scan/README.md`)
- F1 `:9` heading -> "a sharp impulse when the hour was not already running toward the wick"; delete "calm market"; add 465 of 1 117.
- F2 `:9-20` -> add the placement form; say that `m5` to the fill price is not known at placement.
- F3 `:18` -> add: the gain in money is +348 [-1 353 ... +2 392]; December 678 against 1 308; the four phases are 2 982 events, not four tests.
- F4 `:19` -> replace the shuffle line with the family figures: hour alone p 0.70, the pair p 0.03 - 0.05.
- F5 `:23-31` -> replace the table with section 3 here: filled size, stop, busy rung, tick-rounded target.
- F6 `:24` -> "later rungs are not modelled" -> "the same rung is counted twice while it is held".
- F7 `:28-31` -> mark timers and half way / 20 s / 300 s as controls and as «пересидка» (31 - 37 % of the gain from lots in minus), not as ideas.
- F8 add MFE / MAE of kept and dropped lots.
- F9 `idea_scan_exits.py` -> a Python pass over the tape; no figure of it (or of my scripts) goes into a protocol before the Rust port (В-339).

## Record lines
Scope vs owner words: partly. He asked for ideas from wins and losses, and the scan gives them; "calm market" and the 3 % line are ours; the late exits crossed his later ban; the 25 signal exits here answer his order given during the review.
Speed first: passes took 30 - 87 s on 3 - 6 processes with `nice`; prices after each fill were stored once and reused, so the later readings took seconds.
Drop basis: 3 conditions, 0 checked as detectors, 0 only label. LYN out is his and rejects trades. The hour <= 3 % (962 positions a phase) and `m5` >= 187 bps (841) are ours, not checked on his episodes, and both reject: make them labels first. On his one named trade they disagree.
False positive: the pair's best month carries 43 % of its net, the last 20 days 27 %, the top 10 positions a phase 26 % (book: 57 / 59 / 35 %). Flow MACD + limit: best month 45 %; without the limit, minus its 3 best coins, +1 345 of +3 029 is left.
False negative: the hour filter alone keeps 70 $ more than the pair with 64 % more positions, and is steadier by month (980 / 740 / 954); the trade-rate exit earns 1 325 $ less than flow and has 2 227 $ less loss; the price MACD at 30 % off its peak is the steadiest by month (1 757 / 1 295 / 1 536) and 1 066 $ below flow.
Axis cell: the entry pair is a weak true+ on seen days (p 0.03 - 0.05 after the search); the late exits claim true+ and are partly false+ (stop, double count, «пересидка»); the signal exits are true+ candidates, not confirmed.

## Development, ranked
1. **Exit on fading trade rate, with the ban.** My reasoning, not measured: the burst of trades drives the bounce, and when it is over nothing pushes the price on. Bank neighbour: H-110 («не работает», another strategy). Next: thresholds 1.0 - 1.5 / 0.6 - 0.9; $ or signed $ in place of the print count.
2. **MACD on money flow.** My reasoning, not measured: flow can turn before the price does. Next: his two settings on flow, the first set to the middle and a wider one on the trail; the coming H-465 reading decides whether the second set is worth carrying over.
3. **"Slom" as a turn of the hump, not one weaker bar.** Price MACD 10 - 70 % off its peak is above the book at every step (+693 ... +1 867); above its own shuffled holds only up to 40 % (+219 ... +603), so past that it is hold time. This is the open question 6 of the two-set amendment, now with a number to show him. Bank neighbour: H-118 (dropped, another strategy).
4. **The half-way limit on its own**: +857 $ with the plain break, less loss and a smaller MAE. The cheapest lever here, and it needs no signal.
5. **Entry pair as size, not as refusal**: a full lot when both hold, a smaller one otherwise. The dropped half earned +630 in December.
6. **Absorption** (buyers at 60 % or more of the last second and the price does not move): +1 238 over its own holds, all three months, but MAE -104. Try it only on lots in plus.
7. **Not measured, needs the order book**: the touch refilling behind the price, the spread closing after the burst, the imbalance at the best prices. The prints cannot show these.
8. Outsiders kept: the dollar-clock MACD (one bar size tried; the bar was fixed at the speed of the impulse, so it left after 2 - 5 s) and trails measured from the coin's own noise rather than from the bounce.
