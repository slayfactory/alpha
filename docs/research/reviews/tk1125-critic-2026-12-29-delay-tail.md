# TK-1125 critic: H-636, the tail of the delay

Reviewed: `kb/task/TK-1125/delay-tail.md` @ 71400da94 (`t3/tk1125-delay-tail`). The numbers of the page are the verifier's matter and are not recounted. Verdict: **FIX, texts only: five sentences below, no row of the page moves.**

Owner: «хорошая тема для тестов» · «типа отработка p99» · «ну да у нас очевидно считается не avg p99 а терминальный хвост» · «меня интересует всегда просадка и риск ревард» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии» · «Ну вот видишь в любом случае быстрее чем ты планировал».

Row = largest fall % of 500 $ / risk-reward / $. February - July | 1 October - 18 December 2026, seen days, version 4 with a third off, launch brake.

**Best working variant: the whole road of 4 ms, 7.1 / 1.98 / 4 366 | 7.1 / 2.15 / 1 372.** With the measured tail in it (model, count 2): 7.4 / 1.91 / about 4 000 | 7.2 / 2.04 / about 1 170. The edge stands, the tail takes 8 | 15 % of the $.

Scope vs owner words: «просадка и риск ревард» -> the far stop's and the legs' sentences left out risk / reward, it is added here and changes both; «терминальный хвост» -> the 4 ms row is a middle, so the row with the measured tail stands beside it; «ищем взлом» -> the paths are ranked by $ and fall per hour, nothing is dropped. The owner's 3 ms for the order is his number, the 0.6 ms is ours (measured, quiet minutes): the headline of 4 ms rests on ours.
Speed first: no engine pass. The feed's record read in 13 s, the November minutes in 96 s (Rust, srv). The page's own reader was started with the new lateness and stopped after 9 minutes without a row (28 | 8 minutes on a free machine; srv was short of memory for another task); a mix over the stored rows took its place in under a second.
Drop basis: n/a — the page removes no trade, coin or cell; the late draw moves lots between stored cells, `LYNUSDT` was out before.
False positive: October holds 55 % of the $ of October - December and April 27 % of February - July (row «order's way as measured»); the ten best lots 7 | 22 % (February - July | October - December; critic of the launch page, 6 ms, no brake). So the autumn's $ lean on one month, the delay does not change that.
False negative: «entry 7, exits 4» is the lower-$ row that keeps risk / reward (1.92 | 2.18) and loses 993 | 293 $; «exits 7» keeps the $ and loses risk / reward (1.85 | 2.01). The steadier leg to protect is the exit, and the page names only the entry.
Axes: "4 ms at the middle" = true plus. "4 ms is the plan, tail included" = false plus by 8 | 15 % of the $. "The entry loses the most" = true plus by $, false plus by risk / reward. "Everybody on the feed is late, so late costs less" = false plus on the only stored days that can see it. "Far stop at 3 distances" = false plus as a cheap guard, true plus as a cap.

## What I counted (analysis only; counts 1 and 3 in Rust, srv `/dev/shm/tk1125-critic-tail/{feed,drift}.rs`, gone at a reboot; the feed was first read in Python and read again in Rust, the same numbers)

**1. The page's class «300 and more» hides two classes** (three lines, 1 195 835 coin-ms; road = the feed + 0.6 ms):

| prints of the coin in 24 ms | bursts | feed, half / 75 / 90 % | road of 5 ms and more, of 100 | 8 and more | 16 and more |
|---|---|---|---|---|---|
| under 100 | - | 1.65 / 1.89 / 2.21 | 2 | 1 | 1 |
| 100 - 299 | 3 001 | 1.86 / 2.24 / 4.30 | 10 | 6 | 2 |
| 300 - 999 | 379 | 2.11 / 3.81 / 12.0 | 23 | 17 | 7 |
| **1 000 and more** | **31** | **4.97 / 22.2 / 58.5** | **52** | **45** | **37** |

31 bursts of one morning, late ones in 17 of them. The Google recorder heard none of our 34 sends of this class 8 ms late (`feed-lateness.md`, three autumn days and six of February - July). The two do not agree and nothing stored says which one the robot will meet.

**2. The as-in-life row on this feed** (model, a small script over `road-rows.tsv`: the share of sends that lands in each fixed cell by the page's own ladder x that cell's $; fall and risk / reward read from the $ along the page's drawn rows). Tested on the page's 12 drawn rows a range: $ off by at most 0.8 | 1.6 %, fall by 0.17 | 0.30 point, risk / reward by 0.01. «As our sends lie» = the classes above weighted 43 / 26 / 28 / 3 | 34 / 22 / 23 / 22 of 100 (`feed-lateness.md`):

| sends hear the feed | order | February - July | October - December | $ of the 4 ms row, % |
|---|---|---|---|---|
| **as our sends lie by crowd** | measured, 0.6 ms | **7.4 / 1.91 / 3 997** | **7.2 / 2.04 / 1 165** | **92 \| 85** |
| as our sends lie by crowd | 3 ms, the owner's | 7.6 / 1.89 / 3 811 | 7.1 / 2.01 / 1 117 | 87 \| 81 |
| every send as in 100 - 999 prints | measured | 7.4 / 1.91 / 4 000 | 7.3 / 2.08 / 1 260 | 92 \| 92 |
| every send as in 300 and more | measured | 7.8 / 1.85 / 3 576 | 7.2 / 2.02 / 1 139 | 82 \| 83 |

One draw moves by 107 | 66 $ and 0.4 | 1.1 points of fall (the page). Lateness is put on random seconds here too; count 3 says life is harder.

**3. Does the market wait when the feed is late?** 2 - 10 November (seen), 2 694 moments of our sticks and sends, the raw stream with its arrival in Tokyo (Google recorder). Move = to the side of our trade, so plus is a worse entry; +- one standard error by moment.

| prints in 24 ms | news of the send's ms heard | moments (seconds) | prints in the next 4 ms, middle | move from +4 to +12 ms, bps |
|---|---|---|---|---|
| all | under 5 ms | 2 346 (2 092) | 54 | +3.6 +- 1.4 |
| all | 5 ms and later | 348 (278) | 134 | **+25.7 +- 6.2** |
| 100 - 999 | under 5 ms | 1 207 (1 147) | 65 | +0.2 +- 1.5 |
| 100 - 999 | 5 ms and later | 184 (165) | 69 | **+12.8 +- 6.2** |
| 1 000 and more | under 5 ms | 498 (402) | 346 | +13.0 +- 5.1 |
| 1 000 and more | 5 ms and later | 137 (104) | 381 | **+44.0 +- 13.0** |
| all | 8 ms and later | 112 (80) | 62 | +21.3 +- 11.3 |

The coin trades on at the same pace and the price runs further. The middle move is about 0 in every row but the last class (+19.7): a few big runs carry it.

## The sentences

**1. «4 ms is the main road»: stands as the middle, not as the plan's tail.** Carried: 2.2 ms all day, 2.7 in the crowd. Blind to: the robot's own work between the print and the send (not in the sum; 1.3 ms are left for it in the crowd), the order in a rush and at the touch, more than one morning. News twice after a fill is on the hard side: at 7 ms it costs 160 | 68 $ and 0.5 | 0.2 point of fall, at 4 ms not counted. Middles under 4 ms earn nothing extra in any row, because no cell under 4 ms is stored under the repaired rule.
So the plan is the as-in-life row, not the 4 ms one, with the spread of count 2: 82 - 92 | 83 - 92 % of the $. `launch.md` stands on 6 ms (3 469 | 848 $), harder than this row: its sizes and its switch-off line need no change before the robot's own log at step (b).
> 4 ms is the middle of the road with something to spare: beside the exchange the news and the order take 2.2 ms, in the crowd 2.7 (the order timed in quiet minutes, the robot's own work not in it). The plan is the row with the measured tail: 7.4 / 1.91 / about 4 000 $ | 7.2 / 2.04 / about 1 170 $; if every send met a crowd of 300 prints, 7.8 / 1.85 / 3 580 | 7.2 / 2.02 / 1 140; with 3 ms for the order 7.6 / 1.89 / 3 810 | 7.1 / 2.01 / 1 120 (model, seen days).

**2. «The entry is the leg that loses»: by $ yes, by risk / reward it is the exit.** One leg at 7 ms, the others at 4: entry -993 | -293 $, risk / reward -0.06 | +0.02, fall +1.1 | -0.7; exits -299 | -73 $, risk / reward **-0.13 | -0.15**, fall +0.5 | +0.3. The news is in both legs, so the path is the same; the reason is wider. What is left of it is not at the middle: the move beside the exchange has already taken it.
> By $ the late entry costs the most (993 | 293 of 1 444 | 540 $ between 4 and 7 ms); by risk / reward the late stop does (1.98 -> 1.85 | 2.15 -> 2.01, the entry 1.92 | 2.18). Both wait for the same news, so the way from the news to the order comes first. At the middle it is already under 4 ms; what is left is the robot's own work, not measured, and the tail, of which a race of three lines takes about a fifth.

**3. «The late part comes from the exchange's side»: stands, the reason must change.** «Gate requests answered first» are time requests: they show that our machine and its line were free, not that an order would be matched first. What shows it better: the stamps are the kernel's; the three lines went to three different addresses; inside the late spans the reader took 3 prints a read at the middle with 0.4 - 0.5 ms between reads, while it takes 200 prints and more in one ms on time in 82 - 96 of 100 cases. So the feed does not stop, it runs behind and hands out in small pieces.
For the money: that the lines are late together does not say that the others wait. On the only stored days that can see it they do not (count 3). So a late order in life is **no better than the engine's late order, and probably worse**: the draw puts lateness on random seconds, life puts it on the seconds when the price runs. At 8 ms and later the days cannot tell (80 seconds). Limit: a recorder in Google's cloud, part of its lateness is its own line. What would tell: the same three lines running through days with sticks, each late second set against the tape of that second.
> The late part arises before our machine: three lines to three addresses are late together, and our reader stands idle between small pieces. It is not a discount: in the late moments of 2 - 10 November the coins traded on, and from the 4th to the 12th ms the price ran 13 bps (+- 6) on the mean against 0 (+- 1.5) in equally crowded moments heard on time; a few big runs carry it. So the as-in-life row is rather too kind than too hard.

**4. The far stop: the sentence mixes two roads and leaves out risk / reward.** 37.8 -> 10.5 | 16.0 -> 8.2 is the 7 ms table, 7 | 3 % the 4 ms one. By the page's own rule (at most 2 % of the $ in both ranges) no distance passes: guard yes, distance none.

| 4 ms, brake | fall, sound robot | risk / reward | $ | worst 60 s silence | one silence of 60 s in 100 lots, 95th | standing cost |
|---|---|---|---|---|---|---|
| no far stop | 7.1 \| 7.1 | 1.98 \| 2.15 | 4 366 \| 1 372 | 36.2 \| 14.4 | 12.9 \| 9.4 | 0 |
| far stop at 3 distances | 7.5 \| 7.1 | **1.79 \| 2.08** | 4 048 \| 1 333 | 10.6 \| 8.4 | 8.0 \| 8.2 | **318 \| 39 $** |
| a watcher that sells after 1 s (the 1 s silence row) | 7.1 \| 7.1 | 1.98 \| 2.15 | 4 366 \| 1 372 | **8.7 \| 9.8** | 7.7 \| 8.0 | **0** |

The watcher does as much for nothing, as long as it can still reach the exchange; the far stop is for the case when nothing of ours can. The far stop is dear because it fires on the last price, on the bottom of a wick that comes back: 2.1 | 0.8 of 100 lots of a sound robot. Blind to: how often a silence happens; how fast the exchange's trigger acts (`held-stop.md`, not measured); a market order is not filled further than 5 - 15 % from the mark price (`exchange-bound.md`), the page fills every one.
> Guard yes, but not by this stop alone. At 4 ms one 60 s silence at its worst moment takes the largest fall to 36.2 | 14.4 %; with a stop at the exchange at 3 stop distances to 10.6 | 8.4 %, for 7 | 3 % of the $ and risk / reward 1.98 -> 1.79 | 2.15 -> 2.08. A second process that sells after 1 s of silence holds it at 8.7 | 9.8 % and costs a sound robot nothing. How often a silence happens is not known.

**Take it or not:** not at step (b) (20 $ an order, 100 $ at most to lose); the watcher before step (b) ends; the far stop from step (c), where `launch.md:209` already asks for one, with this price written beside it.

**5. H-636's label, by the rule written before the numbers.**

| line of the rule | reads | holds |
|---|---|---|
| as in life | as written (Google's news, the order 1.5 ms at the middle) the fall is 7.8 \| 6.6, over 7.5: the plan is sized by the as-in-life row. On this feed 7.4 +- 0.2, too close to the line to turn it; with the owner's 3 ms 7.6 | as written |
| one leg late | the entry, 69 \| 54 % of the $: news to order first | as written; by risk / reward it is the stop |
| lateness in the rush | 1.12 \| 0.56 times: «a day's p99 is enough» | the label stands; found after the look: real late moments run 13 - 31 bps further, the draw inside the rush was random and could not see it |
| silent robot | guard yes, no distance passes 2 % in both | as written |

**Label: descriptive, true plus. The measured tail takes 8 | 15 % of the $ and 0.3 | 0.1 point of fall; the plan is the as-in-life row; the way from the news to the order comes first; guard yes, no far-stop distance passes the rule.** The thesis holds in part: the late ones do sit in the rush on this feed (2 / 10 / 23 / 52 of 100 by class), but the money goes with the middle of the road (4 to 7 ms: 33 | 39 %) more than with its tail.

## Fix list

- `delay-tail.md:7`, `:11`, `:13` -> text 1; the first row of count 2 beside the headline, named as the critic's model until the page's own reader draws it.
- `delay-tail.md:126` and `:204` («Which leg») -> text 2 (at 8 ms, line 204, with its own $).
- `delay-tail.md:29` -> text 3; under `:25` the class 1 000 and more in its own row with «31 bursts».
- `delay-tail.md:155` and `:225` (both far-stop tables) -> the risk / reward row (4 ms 1.72 / 1.78 / 1.79 | 1.88 / 1.99 / 2.08 at 1.5 / 2 / 3; 7 ms 1.53 / 1.56 / 1.57 | 1.75 / 1.84 / 1.91; none 1.98 | 2.15 and 1.76 | 1.93); text 4 in place of «The path to develop» (`:158`) and beside `:237`.
- `delay-tail.md:166` and `:236` (the rush) -> «found after the look: the late moments of 2 - 10 November run 13 bps further than on-time ones of the same crowd».

## Development

What works: the edge lives through the measured tail; the first thing late exits take is risk / reward, the first thing late entries take is $. Ranked by $ or fall per hour of work:

1. **The one-second watcher.** Worst 60 s silence 36.2 -> 8.7 | 14.4 -> 9.8 % of 500 $, that is 137 | 23 $ of the worst fall, for no standing $. A second small process with its own connection and a heartbeat; it is checked in the drill (a2), «the robot killed with a lot open». Beside it, one reading of the stored walks: the far stop fired by the **mark** price instead of the last one. A wick hardly moves the mark in its first second (`bound-order-draft.md`), a real run does, so the 7 | 3 % may fall towards 0.
2. **Cells of 2 and 3 ms under the repaired rule.** The road's middle is there and no row prices it. On the old rule 3 ms gave +554 | +240 $ and 2 ms +1 199 | +630 $ over 4 ms, with no larger fall (`launch.md:148`, no brake). Then the draw has real cells on both sides of the middle.
3. **The stop armed by the print that fills us.** Already in `launch.md:53`; at 7 ms +160 | +68 $ and -0.5 | -0.2 point of fall, at 4 ms not counted. Only a walk of stored lots, no engine. It works on the leg that carries risk / reward.

Kept alive, not ranked: 60 s later the stopped lots end 2.7 | 4.3 $ better on the mean, with a worst lot of 155 | 60 $ worse; with the far stop at 3 distances 0.3 | 0.9 $ is left of it. A race of three lines: a fifth off the 90 %.

## Not checked

The merged tree and the CI (the verifier's). The page's counts. The order in a rush. Whether Google's late moments and the late moments beside the exchange are the same ones: no moment is recorded by both.
