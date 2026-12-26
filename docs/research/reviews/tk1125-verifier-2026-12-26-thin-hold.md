# TK-1125, verifier: H-596, does the extreme hold where the book is thin

Head 46c23838ea0ed6e582f544b34b9ee70c0728253c, branch `t3/tk1125-thin-hold`; only what is new after fe3b8cdfd. Page `kb/task/TK-1125/thin-book.md`, code `looks/src/tipquotes/thin/hold.rs`. GC and Quality are a success on this SHA. Days read: 1 October - 18 December 2026 without 1 - 10 November (borders from those days only); 24 Dec not opened.

**RETURN: three texts, no rerun. Every figure stands: a thin book is run through within a second more often, 1.31, by the ratio and by plain dollars. What does not stand is the «why» and the next link built on it.**
1. **The last stick explains why the book is thin, not why the extreme gives way.** Where nobody had traded the span for an hour, a thin book gives way as well: 1.29 [1.03 .. 1.56] by the ratio, 1.27 [1.06 .. 1.49] by plain $.
2. **«Not the coin's individuality» is not told, not refuted.** Plain $ do carry most of it, and one dollar border works inside a coin as between coins; the usual's own weight is +0.11 [+0.00 .. +0.22].
3. **The next link, «thin and under 10 min», adds nothing here:** among the thin 36.6 against 35.7 of 100, 1.02 [0.90 .. 1.18].

- Scope vs owner words: «палки брались либо целиком, либо не брались» - the mark shifts odds (37 against 29 of 100) and does not sort sticks, as the page says; «тречить индивидуальность монеты/маркетмейкера» - not told either way, mend 2; «поверхностные выводы ложно положительные ложноотрицательные не нужны» - mends 1 and 2 are a false negative each, mend 3 a false lead.
- Speed first: own walk of all 26 542 moments 48 s on 4 threads, tables a few seconds; the page's reading (31 s) was not started again.

## The three mends, as ready texts
1. **«Attack», first line, and the card's «carried by coins with a stick under 10 min before».** «By the ratio the first second falls with the time since the last stick, 1.50 / 1.30 / 1.20 / 1.08 (under against over 10 min 1.21 [1.00 .. 1.48]); by plain $ it does not, 1.48 / 1.21 / 1.34 / 1.27 (1.00 [0.85 .. 1.21]; over an hour 1.27 [1.01 .. 1.57]). «Eaten and not put back» is shown for the thinness of the span. It is not the cause of the outcome: where no taker of the stick's side had traded in the span for an hour, thin / rest is 1.29 [1.03 .. 1.56] by the ratio, 1.27 [1.06 .. 1.49] by plain $ (1 523 fills). A book that stands thin without having been eaten lets the price through too.»
2. **«It is not the coin's individuality».** «Not told. Plain $ carry most of it: inside tenths of plain $ the ratio keeps 1.12 [1.00 .. 1.23]. The usual's weight is +0.11, at the edge of zero, and the frozen power sees no less than 0.14 - 0.21. The plain $ work inside one coin (1.24 [1.14 .. 1.37]) as between coins, so one dollar border does for all.»
3. **«Next».** Strike «and the time since the coin's last stick together: thin and under 10 min since». Write «the plain span $ alone; the time adds nothing among the thin (1.02 [0.90 .. 1.18]). Beside it, picked after the looks on seen days: **thick and quiet** (over 10 min since) as the good side for 60 s, live's 29.9 against 41.9 of 100, 0.71 [0.59 .. 0.84].»

Not blocking: `thin-rows.tsv` starts on 1 October, while the H-594 part says sticks from 24 September feed the history; the first day has a shorter history than named.

## Item 1. The first second: right
Own code (`hv.rs`): the outcome of every moment from the tick store, not of 100.
- 23 683 of 23 686 outcomes the same; the other 3 (4USDT, AINUSDT, SPELLUSDT) are not marked fills. My own ratio is equal in 23 686 of 23 686.

| 4 621 marked fills, thin / rest | page | mine |
|---|---|---|
| ratio, 1 s | 1.31 [1.19 .. 1.43] | 37.1 / 28.6: 1.30 [1.19 .. 1.42] |
| plain $, 1 s | 1.31 [1.20 .. 1.43] | 36.3 / 27.7: 1.31 [1.21 .. 1.45] |
| usual $, 1 s | 1.12 | 1.12 |
| ratio / plain $, 60 s | 1.23 / 1.29 | 1.23 [1.14 .. 1.31] / 1.29 [1.21 .. 1.39] |

My borders put 6 moments on the other side. Held still, first second:

| held | ratio | plain $ |
|---|---|---|
| step and way | 1.28 | 1.28 |
| the coin | 1.28 [1.17 .. 1.40] | 1.24 [1.14 .. 1.37] |
| the coin-day | 1.27 [1.14 .. 1.40] | 1.19 [1.08 .. 1.33] |
| the day's $ | 1.28 | 1.26 |

## Item 2. Bar 2: the weights right, the «no» is «not told»

| usual $'s weight, 1 s | [95 %] |
|---|---|
| all 4 613 (page +0.11 [-0.01 .. +0.22]) | +0.11 [+0.00 .. +0.22] |
| fine step / coarse step | +0.03 [-0.11 .. +0.16] / +0.12 [-0.01 .. +0.24] |
| live's fills | +0.21 [-0.03 .. +0.43] |
| 10 and more earlier moments | +0.11 [-0.04 .. +0.23] |
| inside coins of 10+ fills (4 141), the usual less the coin's mean | +0.10 [-0.04 .. +0.24] |
| under 10 min since the last stick | **+0.20 [+0.05 .. +0.34]** (60 s +0.18 [+0.06 .. +0.30]) |
| 10 min and more | -0.01 [-0.15 .. +0.15] |

- By its letter bar 2 is not met, and the page says so. The band's end moves across zero with the draw: this is an edge, not a no.
- **The 8 left out:** 4 of them go through in 1 s, all 8 are thin by the ratio. Put in at 100 $: usual +0.11 [+0.00 .. +0.23]. No change.
- **Inside one coin:** span less the coin's mean -0.31 [-0.39 .. -0.23], the coin's mean span $ -0.30 [-0.42 .. -0.20]. A dollar means the same inside a coin and between coins.

| double cut, no model, thin / rest | 1 s | 60 s |
|---|---|---|
| ratio inside thirds of plain $ | 1.12 [1.01 .. 1.24] | 1.07 |
| ratio inside tenths of plain $ | 1.12 [1.00 .. 1.23] | 1.06 |
| ratio in the low / middle / high third of plain $ | 1.31 [1.14 .. 1.52] / 0.95 / 0.98 | |
| plain $ inside thirds of the ratio | 1.20 [1.08 .. 1.33] | 1.16 |
| plain $ inside tenths of the ratio | 1.11 [0.99 .. 1.24] | 1.13 [1.04 .. 1.23] |
| live's: ratio inside plain / plain inside ratio | 1.05 [0.81 .. 1.38] / 1.45 [1.12 .. 1.96] | |

The ratio adds only where plain $ are already low. Two measures of one thing, plain $ the stronger.

## Item 3. The time since the last stick: a weak fall by the ratio, none by plain $

| thin / rest, 1 s | under 1 min | 1 - 10 min | 10 - 60 min | over 1 h |
|---|---|---|---|---|
| ratio | 1.49 | 1.30 | 1.18 | 1.08 |
| way and step held | 1.50 | 1.27 | 1.16 | 1.08 |
| number of earlier moments held | 1.48 | 1.29 | 1.17 | 1.09 |
| each bin by its own lower third | 1.58 | 1.22 | 1.24 | 1.16 |
| **plain $** | **1.48** | **1.21** | **1.34** | **1.27** [1.01 .. 1.57] |
| plain $, each bin by its own lower third | 1.35 | 1.20 | 1.35 | 1.40 |

- **It is not the way and not the count**; the fall itself is weak. Under against over 10 min: ratio 1.21 [1.00 .. 1.48], plain $ 1.00 [0.85 .. 1.21]. In one fit mark × time is +0.03 [-0.03 .. +0.10] and -0.01 [-0.07 .. +0.06].
- **Return wave, under 1 min:** 98 of 100 previous moments are the other side of the same burst. Where that wave's path crossed this span the ratio reads 1.75 [1.37 .. 2.31], else 1.27 [0.92 .. 1.74]. So the 1.50 leans on spans the same burst had just run through.
- **The next link, counted:** through in 1 s, thin and recent 36.6, thin and late 35.7, thick and recent 27.9, thick and late 27.4 of 100. The pair over the rest is 1.26 [1.15 .. 1.38]; plain $ alone are 1.31. On 60 s: 49.2 / 47.0 / 39.9 / 35.4; with plain in fifths, way and step held, recent over late is 1.03 [0.95 .. 1.12].

## Item 4. «Eaten by the last stick and not put back»: shown for the thinness, refuted as the cause of the outcome

| last trade in the span by takers of the stick's side, before the stick | thin, of 100 | span / usual |
|---|---|---|
| within 60 s | 54.2 | 0.68 |
| 1 - 10 min | 38.0 | 0.90 |
| 10 - 60 min | 22.6 | 1.16 |
| nobody for an hour | 16.7 | 1.44 |

- **Thinness:** eaten over not eaten, way, step and time held, 2.17 [1.98 .. 2.36] (10 min). The time since the stick falls from 1.75 to 1.09 [1.01 .. 1.17] once the last trade in the span is held. That is a cause with its trace, not only a fit.
- **Outcome, the count that refutes it:** thin / rest where the span was **not** eaten. If «eaten» carried it, this is 1.0.

| through in 1 s, thin / rest | ratio | plain $ |
|---|---|---|
| nobody for an hour (1 523 fills) | 34.0 / 26.4: **1.29 [1.03 .. 1.56]** | 32.8 / 25.9: **1.27 [1.06 .. 1.49]** |
| nobody for 10 min | 1.29 [1.10 .. 1.49] | 1.35 [1.17 .. 1.54] |
| traded within 10 min | 1.28 | 1.25 |

- So dollars missing without having been eaten work the same. Whether a maker took them away or never stood there is not seen in these rows: it needs the span's $ in the seconds before the stick, in the same coin.

## Item 5. Live's 1 173 fills

| of 100 | thin / rest by plain $ | thin recent | thin late | thick recent | thick late | recent / late among the thin |
|---|---|---|---|---|---|---|
| through in 1 s | 24.1 / 16.7: 1.44 [1.17 .. 1.79] | 24.2 | 23.8 | 18.6 | 15.0 | 1.02 [0.73 .. 1.51] |
| beyond in 60 s | 43.9 / 34.2: 1.28 [1.12 .. 1.49] | 45.5 | 40.1 | 38.8 | 29.9 | 1.13 [0.90 .. 1.49] |

- **Plain $ part them, the time does not on 1 s.** The ratio by time is 0.97 / 1.46 / 1.85 / 0.79 on live's fills: not the pattern of the third of the way.
- On 60 s the time adds a little: recent over late inside plain thirds and step 1.22 [1.03 .. 1.45]; plain in fifths, way and step held 1.17 [0.99 .. 1.39].
- **A path (picked after the looks, seen days): thick and quiet against the rest.** Live's 60 s 0.71 [0.59 .. 0.84]; October 0.69 [0.52 .. 0.89], 11 November - 18 December 0.73 [0.57 .. 0.91]; 1 s 0.68 [0.51 .. 0.88]; third of the way, 60 s, 0.78 [0.71 .. 0.85], but on 1 s in October only 0.95 [0.80 .. 1.12]. It names lots to make larger, not lots to drop; no money counted.

## Order, texts of the two earlier records, merge
- **Order:** bars and power pushed 07:05:36 UTC (84e60ed62), the fit's mend 07:07:00, outcomes written 07:10:32, reading pushed 07:11:11. The mend is named on the page.
- **Critic's eight and the verifier's five texts:** 13 of 13 are in the page.
- **Merge:** with `t3/tk1125-enter-at-once` conflicts only in `kb/task/TK-1125.md` and `looks/src/tipquotes/mod.rs`.

## Not checked
- The vendor's raw book files: span $ are from the branch's rows. My cuts of items 2 - 5 were made after the reading: they describe, they are not a bar. No day after 18 December was read.

Readers and outputs: `kb/task/TK-1125/thin-hold-verify/` (`hv.rs` the walk, `ht.rs` the tables, `cmp / main / fit / double / since / eaten / next / more.txt`). All figures are measured.
