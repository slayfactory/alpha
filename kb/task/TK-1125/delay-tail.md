# TK-1125 / H-636: the tail of the delay

Owner words (`В-395`): «хорошая тема для тестов» · «типа отработка p99» · «ну да у нас очевидно считается не avg p99 а терминальный хвост» · «меня интересует всегда просадка и риск ревард» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии».

**Thesis.** In life most orders are fast and a few are very late, and the late ones sit in the rush. If the money dies in the tail of one leg (entry, stop or colour exit), that leg is what the robot must be built for and what a guard must cover.

Seen days only: February - July and 1 October - 18 December 2026; LYNUSDT out. Version 4 with a third off; every row with and without the launch brake (`sitecount::brake`): largest fall / risk-reward / $ / bad case, both ranges, long / short / all. No lever of version 4 is chosen here. The headline is the whole road of 4 ms, the plan the row with the measured tail (above).

## The road (29.12, beside the exchange): the headline is the whole road of 4 ms

**Headline rows: the whole road in 4 ms** (with the brake, fall / risk-reward / $: F-J 7.1 / 1.98 / 4 366, O-D 7.1 / 2.15 / 1 372). **The 7 ms rows and «as in life, order 3 ms» stay as the hard side**; no row is dropped.

| with the brake, fall / risk-reward / $ | F-J | O-D |
|---|---|---|
| headline: the whole road in 4 ms | 7.1 / 1.98 / 4 366 | 7.1 / 2.15 / 1 372 |
| the plan: as in life with the measured tail (**the critic's model** until the page's own reader draws it) | 7.4 / 1.91 / 3 997 | 7.2 / 2.04 / 1 165 |

4 ms is the middle of the road with something to spare: beside the exchange the news and the order take 2.2 ms, in the crowd 2.7 (the order timed in quiet minutes, the robot's own work not in it). The plan is the row with the measured tail: 7.4 / 1.91 / about 4 000 $ | 7.2 / 2.04 / about 1 170 $; if every send met a crowd of 300 prints, 7.8 / 1.85 / 3 580 | 7.2 / 2.02 / 1 140; with 3 ms for the order 7.6 / 1.89 / 3 810 | 7.1 / 2.01 / 1 120 (model, seen days).

Measured by the coordinator's probe beside the exchange (AWS Tokyo apne1-az4, 13 minutes, 571 596 prints, no orders): feed 1.60 ms at the middle, 2.14 at 90 %, 13.8 at 99 %; the last print of its ms with 300 prints and more in 24 ms (n 445): 1.76 at the middle, 2.14 at 75 %, 16.3 at 90 %; request to the gate one way 0.37 in the bursts (n 620). With the order's 0.6 the road is **about 2.2 ms at the middle**. The long record is below. The Google recorder's 3.3 | 3.7 ms is an upper edge at the middle, not our place; at 90 % in the crowd this place is no faster (8.3 - 15.1 against 8.2 | 9.1).

**The long record** (same machine, 29.12, 07:08 - 08:50 UTC, 174 coins, three connections of `alpha collect probe`, 1.44 h in common, 1 195 502 coin-ms heard on all three; read by `feed-lateness/long.rs`, its print `feed-lateness/long.txt`; inputs `data/tk1125/tokyo-aws-1229/{b,c,d}` on the PC, not in git; line b's recording is cut off at its end and read to there). Ms from the trade's whole ms to heard (so 0 - 1 too long); a coin's last print of its ms:

| prints of the coin in 24 ms | lines | n | half | 75 % | 90 % | 95 % | 99 % |
|---|---|---|---|---|---|---|---|
| all | one | 3 586 503 | 1.65 | 1.91 | 2.22 | 2.42 | 10.6 |
| all | first of three | 1 195 501 | 1.60 | 1.78 | 2.12 | 2.24 | 7.1 |
| 100 - 299 | one | 69 216 | 1.86 | 2.24 | 4.30 | 8.35 | 28.6 |
| 100 - 299 | first of three | 23 072 | 1.73 | 2.12 | 3.28 | 6.12 | 20.3 |
| 300 and more | one | 15 861 | 2.13 | 4.57 | 15.1 | 23.2 | 75.8 |
| 300 and more | first of two | 15 861 | 2.07 | 3.74 | 12.5 | 19.1 | 60.2 |
| 300 and more | first of three | 5 287 | 2.04 | 3.34 | 12.0 | 18.1 | 57.7 |
| of them 1 000 and more: **31 bursts** (critic's count) | one | - | 4.97 | 22.2 | 58.5 | - | - |

The class of 1 000 prints and more is 31 bursts of one morning, late ones in 17 of them; the road of 8 ms and more is 45 of 100 there against 17 at 300 - 999. The Google recorder heard none of our 34 sends of this class 8 ms late (`feed-lateness.md`). The two do not agree, and nothing stored says which one the robot will meet.

With the order's 0.6 ms one way the whole road in the crowd is about 2.7 ms at the middle, about 5 at 75 % and about 16 at 90 % (11 - 21: the row is 379 bursts of 25 coins, and one line's ms are counted three times in its n). **Racing three connections takes about a fifth (17 - 26 %) off the 90 % in the crowd and nothing off the middle. Most of the lateness is common: of the crowd's coin-ms over 8 ms late on one line 83 % are late on all three (over 16 ms 70 %).** The late part arises before our machine: three lines to three addresses are late together, and our reader stands idle between small pieces. It is not a discount: in the late moments of 2 - 10 November the coins traded on, and from the 4th to the 12th ms the price ran 13 bps (+- 6) on the mean against 0 (+- 1.5) in equally crowded moments heard on time; a few big runs carry it. So the as-in-life row is rather too kind than too hard. Not shown: the feed's servers or the way to them, and the order's own way in a crowd. One quiet morning, no blow of 5 % was looked for in it.

## H-636: the label (critic of the meaning, `reviews/tk1125-critic-2026-12-29-delay-tail.md`)

**Label: descriptive, true plus. The measured tail takes 8 | 15 % of the $ and 0.3 | 0.1 point of fall; the plan is the as-in-life row; the way from the news to the order comes first; guard yes, no far-stop distance passes the rule.**

Development paths:
1. **The one-second watcher** (a second process with its own connection and a heartbeat): the worst 60 s silence 36.2 -> 8.7 | 14.4 -> 9.8 % of the deposit for no standing $; beside it one reading of the stored walks with the far stop fired by the mark price.
2. **Cells of 2 and 3 ms under the repaired rule:** the road's middle is there and no row prices it (old rule: 3 ms +554 | +240 $, 2 ms +1 199 | +630 $ over 4 ms, no brake).
3. **The stop armed by the print that fills us** (`launch.md`): at 7 ms +160 | +68 $ and -0.5 | -0.2 point of fall; a walk of stored lots, no engine.

## The rule, written before any number

| what is read | what it would change in the robot | «nothing changes» means |
|---|---|---|
| As in life (item 1), with the brake | largest fall over 7.5 % (the switch-off line) or $ under 80 % of the engine's 4 ms in either range: the launch plan is sized by the as-in-life row, not by the 4 ms row | fall at most 7.5 % and $ at least 80 % in both ranges: the 4 ms row stays the plan |
| One leg late alone (item 2): entry, stop, colour exit | the leg that loses the most $, if it loses at least half of what all legs late lose, is the path to speed up first: entry = news to order; stop = the stop's own loop; colour = the second's colour and its sale | every leg alone at 8 ms loses under 5 % of the $ and adds under 1 point of fall in both ranges: no leg is a build target |
| Lateness in the rush (item 3) | lates on the 100 - 999-print sends lose 1.2 times the random ones or more: the robot is load-tested at that print rate before launch, and the tail is measured in the rush, not over the day | under 1.2 times: a day's p99 is enough |
| Silent robot (item 5) | guard **yes** if one silence of 60 s or less at its worst moment takes the deposit's largest fall over 7.5 %; its distance = the nearest of 1.5 / 2 / 3 stop distances that costs at most 2 % of the $ with a sound robot in both ranges | the worst silence of 60 s stays at most 7.5 %: no guard for this |
| New engine cell (item 4) | one cell (12, 20 or 50 ms, both ranges, named here and pushed before the run) only if lots later than 8 ms carry over 10 % of the $ between the engine and as in life | 10 % or less: no engine |

## How each is counted

- **Lots.** 4 and 8 ms: the repaired rule (`new4`, `new8c`), the repaired stop charge. 16 ms: the only stored cell is the assembly's `7116` under the **old post-only rule**; rows that use it say so.
- **One leg late.** Each stored lot's walk holds the sale at 0, 4, 8, 16 ms and after the limit's wait, so a lot entered at one delay can be sold at another, no engine: entry late = the 8 ms cell's lots with exits read at 4; exits late = the 4 ms cell's lots with exits read at 8 (and 16); stop or colour alone the same way. Gate: on lots entered identically in both cells, the re-read exit must give the other cell's $ (count of differing lots printed).
- **As in life.** The critic's draw (`reviews/tk1125-critic-2026-12-27-true-to-life.md`, A.3, section 2) has no stored script; it is written again: once a second of send, the news' lateness from the measured quantiles (both samples: autumn and February - July, `feed-lateness.md`) plus **the order's own way, an assumption, NOT measured**: half 1.5 ms, one in ten over 3; two rows beside it: twice as long, and zero. Under 5 ms the 4 ms lot; between 4 and 8, and 8 and 16, one of the two by chance in proportion; 16 and more the 16 ms lot. 4 or more coins sending in one second: 16 ms. 24 draws.
- **The rush.** 18 of 100 lots late, 14 at 8 ms and 4 at 16: (a) at random; (b) only on sends with 100 - 999 prints in 24 ms; (c) on the lots that lose most by it: a bound, chosen with hindsight.
- **Silent robot.** Stop and colour exits of the 4 ms lots sold 1, 10, 60 s later at the print of that moment, less the lot's own book cost; the resting third stays as filled. Loss by lot: middle, one in ten, one in a hundred, worst. Deposit: once at the worst moment (every exit inside that window late); once in every 100 lots at random.
- **Far stop at the exchange** at 1.5, 2, 3 times our stop's distance: fires on the last price, sold at that print less the lot's book cost. Cost with a sound robot; saving with a silent one.

## The one engine cell, named before its run (29.12)

Item 4's condition is met on February - July with that range's own news: lots later than 8 ms carry 15 % of the $ between the engine and as in life (2 - 6 % with the autumn's news; October - 18 December with its own news: under 2 %). So one cell runs: **12 ms**, the limit 0.05 % short, the repaired post-only rule, both ranges (engine cell 6112 -> lots `7112`, its live twin `3412`). Why 12: most lots later than 8 are between 8 and 16, today priced by chance from the 8 ms cell and the **old rule's** 16 ms cell. With it the draw reads 8 / 12 and 12 / 16; rows: entry late, exits late and all at 12 ms, and as in life with the 12 ms cell. «Nothing changes»: as in life moves by under 3 % of the $ and under 0.5 point of fall in both ranges.

## The owner's words of 29.12 change the main row (`В-396`): the order's way is 3 ms, the news on top

**Thesis.** The whole road = the measured news + 3 ms for the order, 6.3 | 6.7 ms at the middle; one engine cell of 7 ms is that road in whole ms, a hair on the hard side. **Main row of this section, the hard side since the measure above: as in life with the order at 3 ms flat** (entry, stop and colour exit alike); beside it the order at 4 ms flat, the older draws (middle 1.5, 3, zero) and the fixed cells; the old 4 ms row is «the whole road in 4 ms».

**Engine cells, named before the run** (one pass with the 12 ms cell, both ranges, repaired post-only rule, entry and exits at the same delay): `3407` version 1's order, `7107` version 4's order, `3707` the 3 % blow (twin of `3704`, for the sticks page), `3412` / `7112` the 12 ms twins. The first pass carries cell 1504 as the gate. A 6 ms cell of version 4 is not stored (6 ms exists only for the 3 % blow), so the gate of the 7 ms cell reads it against 4 and 8 ms.

**The draw on the road** (written before its numbers): cells 4 / 7 / 8 / 12 ms of the repaired rule and 16 ms of the old one; a drawn lateness under 5 ms takes the 4 ms lot, 7 to 8 the 7 ms lot, 8 to 9 the 8 ms lot; between two cells (5 to 7, 9 to 12, 13 to 15) one of the two by chance in proportion; 16 ms and more, and a second with 4 or more coins sending, the 16 ms lot. 24 draws; the $ by month of the order's 3 and 4 ms rows. The silent robot is read again on the 7 ms lots.

**The rule's lines on the main row** are the same lines, named as read after his words of 29.12; each ms of the road is priced by the draws with the order at 4, 3, 2, 1, 0 ms flat.

## The order's way, measured (29.12, 03:35 - 03:40 GMT+4)

The coordinator measured it with the owner's own test key (`В-397`): a t3.micro in AWS Tokyo (zone apne1-az4, clock on Amazon's time server, offset under 0.1 ms), Python, `order.place` / `order.cancel` over ws-fapi, 60 post-only limits of about 6 $ on six coins 3 % under the price, taken off after 1 s, none filled; quiet minutes. Ms:

| what | n | 10 % | half | 90 % | 99 % |
|---|---|---|---|---|---|
| place: send to the answer's `updateTime` (whole ms, the true value 0 - 1 ms more) | 60 | -0.35 | 0.12 | 0.56 | 5.00 |
| place: send to answer heard | 60 | 1.24 | 1.32 | 1.51 | 6.04 |
| cancel: send to `updateTime` | 60 | -0.17 | 0.11 | 0.64 | 4.10 |
| cancel: send to answer heard | 60 | 1.30 | 1.39 | 1.52 | 5.68 |
| news of `@trade` on six coins in the same minute, exchange time to heard (45 s, 7 980 prints) | | 1.6 | 2.4 | 6.9 | 13.1 |

A first minute of the news beside the exchange and then 13 minutes of it are at the top of this page.

So one way is about **0.6 ms at the middle**, never over the round trip of 1.3; the whole road in quiet minutes is about 3 ms, with the news at our sends (3.3 | 3.7 ms, heard in Google Tokyo) about 4 - 4.5. **Not shown:** a rush, an order at the touch, the engine's queue in a burst. The owner's 3 ms stays his chosen number until he says otherwise; measured, it is the hard side of the middle and covers part of the tail. In the as-in-life table the row «order's way as measured» draws half 0.6, one in ten 1.1, one in a hundred 5.5 (straight between them, flat below the middle and above 99).

## The critic of the road (29.12)

`docs/research/reviews/tk1125-critic-2026-12-29-road-of-the-order.md` @ `c6a32e031` (branch `t3/tk1125-road-critic`).

**The news counted twice after a fill: yes.** `src/wickentry/book/stopnews.rs:324` takes `known` = the position's last fill + `news`, `:105` sends the new exit from `known + lat`; the engine passes use `news = lat = road` (`post-only/srv.sh:21-22` at 4 and 8 ms, `delay-tail/srv7.sh` COPIES at 7). So a stop crossed right after the fill leaves at fill + two roads; in life the print that fills us is itself the news, so one road is enough. It is on the hard side and the same in every row and stored cell; nothing of the frozen version is changed. The row «news counted once after the fill» is cell `7117` (the same engine lots of `9107`, `news` 0, `lat` 7), walked beside `7107`; the early third is not moved in it.

**The stream the robot hears:** raw `@trade` on `/public`, never `@aggTrade` on `/market` (130 - 150 ms late there; outside measure, `launch.md`).

## The road of 7 ms: the hard side (measured on the 7 / 12 ms cells)

Every row: largest fall % / risk-reward / $ (bad case %), F-J | O-D as above. All rows, sides and no-brake: `delay-tail/road-rows.tsv`; months `road-months.tsv`; gates `road-said.txt`; silent robot and far stop `road-robot.txt`.

**Main row of this section: as in life, autumn news, order 3 ms flat (`В-396`), 24 draws.** One draw moves by 107 | 66 $ and 0.4 | 1.1 points of fall (verifier).

| version 4 with a third | F-J | O-D |
|---|---|---|
| **main row, brake** | **8.2 / 1.80 / 3 135 (9.1)** | **6.8 / 1.93 / 941 (8.9)** |
| main row, no brake | 13.2 / 1.75 / 3 495 (15.5) | 8.2 / 1.93 / 1 062 (11.5) |
| same, February - July news, brake | 8.2 / 1.78 / 3 065 (9.2) | 6.6 / 1.94 / 944 (8.7) |
| order 4 ms flat, brake | 9.1 / 1.73 / 2 708 (9.8) | 6.5 / 1.87 / 778 (8.7) |
| order's way as measured, brake | 7.6 / 1.89 / 3 878 (8.3) | 7.3 / 2.06 / 1 202 (9.3) |

| the whole road fixed, brake | F-J | O-D |
|---|---|---|
| 4 ms | 7.1 / 1.98 / 4 366 (7.3) | 7.1 / 2.15 / 1 372 (7.5) |
| 7 ms | 9.0 / 1.76 / 2 922 (9.4) | 6.4 / 1.93 / 832 (7.5) |
| 8 ms | 10.1 / 1.75 / 2 348 (11.4) | 6.4 / 1.85 / 694 (7.8) |
| 12 ms | 11.5 / 1.53 / 1 092 (12.9) | 9.2 / 1.46 / 245 (11.1) |
| 16 ms (old rule) | 9.2 / 1.44 / 781 (13.0) | 7.0 / 1.60 / 461 (9.3) |

**Gate:** the 7 ms cell lies between the stored 4 and 8 ms rows in $ and fall, both ranges (no 6 ms cell of version 4 is stored). O-D's fall drops with delay up to 8 ms; the cause is not counted (at 12 ms there are fewer trades still and the fall is 9.2).

**By $** (straight line between the 4 and 7 ms cells, brake): the measured-way row is about a 5 ms road (3 878 | 1 202), the main row about 6.5 (3 135 | 941); the fixed 7 ms cell is the hard side (2 922 | 832). The critic's mix for 7 ms (2 924 | 774) against the real lots: 2 922 | 832.

**Each ms of the road** (brake, autumn news; the road at the middle is news about 3.5 ms + the order):

| order ms (road about) | F-J fall / RR / $ | O-D fall / RR / $ | $ gained by this ms, F-J \| O-D |
|---|---|---|---|
| 4 (7.5) | 9.1 / 1.73 / 2 708 | 6.5 / 1.87 / 778 | |
| 3 (6.5) | 8.2 / 1.80 / 3 135 | 6.8 / 1.93 / 941 | +427 \| +163 |
| 2 (5.5) | 7.8 / 1.87 / 3 613 | 7.4 / 2.01 / 1 112 | +478 \| +171 |
| 1 (4.5) | 7.4 / 1.91 / 3 967 | 7.3 / 2.06 / 1 238 | +354 \| +126 |
| 0 (3.5) | 7.4 / 1.92 / 4 081 | 7.3 / 2.08 / 1 275 | +114 \| +37 |

O-D's falls in this table (6.5 - 7.4) lie mostly inside the noise of one draw; the $ steps do not.

**Which leg** (one leg at 7 ms, the others at 4, brake; $ lost against all 4): entry 993 | 293 of 1 444 | 540 (69 | 54 %); stop 303 | 73; colour 11 | -8. At 12 ms the entry is 2 634 | 803 of 3 274 | 1 127. **By $ the late entry costs the most (993 | 293 of 1 444 | 540 $ between 4 and 7 ms); by risk / reward the late stop does (1.98 -> 1.85 | 2.15 -> 2.01, the entry 1.92 | 2.18).** Both wait for the same news, so the way from the news to the order comes first. At the middle it is already under 4 ms; what is left is the robot's own work, not measured, and the tail, of which a race of three lines takes about a fifth.

**Version 1 on the same road** (brake):

| | F-J | O-D |
|---|---|---|
| main row (order 3 ms) | 9.5 / 1.45 / 931 (13.0) | 7.8 / 1.33 / 325 (10.2) |
| whole road 4 / 7 ms, $ | 1 484 / 813 | 595 / 226 |

**The early third at 7 ms** (critic, section 7; brake, without → with the third): F-J 9.3 / 1.76 / 2 919 → 9.0 / 1.76 / 2 922; O-D 6.7 / 1.98 / 868 → 6.4 / 1.93 / 832. It no longer pays in $ (+3 | -36), it still takes 0.3 off the fall. No new version is chosen here.

**News counted once after the fill** (critic, section 8; 7 ms, brake): F-J 8.5 / 1.79 / 3 082 (9.1), O-D 6.2 / 1.92 / 900 (7.3): +160 | +68 $ and -0.5 | -0.2 point of fall against the 7 ms cell. In cell 7117 neither the early third nor **the limit at the stop** is moved (`read.rs:509` holds its trigger to fill + 7); with the limit moved too: 8.2 / 1.79 / 3 124 | 5.9 / 1.94 / 918 (verifier's count), so the row is slightly under.

### Silent robot on the 7 ms lots

| | F-J 1 / 10 / 60 s | O-D 1 / 10 / 60 s |
|---|---|---|
| loss by lot, one in a hundred, stopped, $ | 20 / 45 / 61 | 18 / 29 / 55 |
| same, colour exit | 5 / 14 / 29 | 5 / 18 / 39 |
| deposit fall, one silence at its worst moment, brake, % | 11.4 / 21.0 / 37.8 | 7.2 / 10.7 / 16.0 |
| fall, once in every 100 lots at random, brake, mean (95th) % | 9.0 (9.4) / 9.3 (10.8) / 9.7 (12.9) | 6.4 (6.7) / 6.6 (7.8) / 6.9 (9.3) |

Loss by lot is at full size, without the brake. The worst 60 s moment is one stick: 37.8 is HUSDT long, 8 June 21:08 UTC; 16.0 is IRYSUSDT long, 23 October 19:59 UTC; of 100 moments 99 stay at most at 9.6 | 8.9 (verifier). **On average a silent robot gains on stopped lots**, 3.3 | 4.5 $ a lot at 60 s, with a worst lot of 157 $: seen days, a path to look at, not a lever.

| far stop at the exchange, 1.5 / 2 / 3 stop distances, brake | F-J | O-D |
|---|---|---|
| fires, of 100 lots, sound robot | 11.3 / 6.5 / 2.9 | 11.0 / 6.2 / 1.8 |
| $ it costs a sound robot, no brake, % | 13 / 9 / 7 | 9 / 6 / 2.0 |
| $ it costs a sound robot, brake, % | **18 / 14 / 15** | **14 / 4 / 1.7** |
| risk / reward, sound robot, brake (no stop 1.76 \| 1.93) | 1.53 / 1.56 / 1.57 | 1.75 / 1.84 / 1.91 |
| largest fall, sound robot, % (no stop 9.0 \| 6.4) | 9.5 / 9.5 / 9.1 | 7.8 / 6.9 / 6.8 |
| largest fall, worst 60 s silence, % (no stop 37.8 \| 16.0) | 10.5 / 10.6 / 10.5 | 10.2 / 11.6 / 8.2 |

The stop stands from the fill and two roads, as the early third does (verifier R1: the first reading let it fire from the first print after the fill and priced it 1.8 - 10 times too dear). **Guard yes, but not by this stop alone. At 4 ms one 60 s silence at its worst moment takes the largest fall to 36.2 | 14.4 %; with a stop at the exchange at 3 stop distances to 10.6 | 8.4 %, for 7 | 3 % of the $ and risk / reward 1.98 -> 1.79 | 2.15 -> 2.08. A second process that sells after 1 s of silence holds it at 8.7 | 9.8 % and costs a sound robot nothing. How often a silence happens is not known.**

### The rule's lines on the main row (read after his words of 29.12)

| line | gives |
|---|---|
| as in life | F-J fall 8.2 over 7.5 %, $ 72 \| 69 % of the 4 ms row (under 80 % in both): the launch plan is sized by the as-in-life row |
| one leg late | the entry, over half: news to order is the first path to speed up |
| lateness in the rush | not re-read at 7 ms; on the old rows under 1.2 times: the day's p99 is enough; found after the look: the late moments of 2 - 10 November run 13 bps further than on-time ones of the same crowd |
| silent robot | **guard yes** (60 s at the worst moment takes the fall to 37.8 \| 16.0); no distance of 1.5 / 2 / 3 costs under 2 % in **both** ranges (O-D at 3 distances does: 1.7 %; F-J 15 %): the rule's line stands, the far stop at 3 distances is the path to develop |
| 12 ms cell | the 7 and 12 ms cells together move the old «order 3 ms drawn» row by -3 \| -8 % of $ and +0.1 \| +0.5 point of fall; the 12 ms cell's own share is not separated |

**One caution.** An exit of a late lot re-read at a shorter delay takes the print before the stored one: on lots entered alike the re-read colour exits of 7 ms lots at 4 give up to +108 | +33 $ against the 4 ms cell's own (`road-said.txt`).

## Where the real 7 ms lots lie (for the 2025 plan)

On srv, `/tmp` is a tmpfs: **gone at a reboot**. **Kept (29.12):** `box:offload-srv-2026-12-28/tk1125-delay-tail-lots-full.tar.zst` (Storage Box; 1 768 120 159 B, md5 `d2f0da5da3785d1dde6a51c5eb7361f4`, checked there): `tk1125-dt7/{fj,oct}` and `tk1125-po/{fj,oct}/{new4,new8,new8c}` with their books, paths from `/tmp`; 2 979 of the books are links to `/data/tk1125/newdays/*/warm-store`, which is not in the pack: do not delete it, or pack it too; lots and walks without books also in `/data/tk1125/delay-tail-lots/lots.tar.zst` (97 580 574 B). `tools/p42/tk1125/delay-tail/box.sh`, `keep.sh`.

| range | lots `sn/p{0,250,500,750}/`, walk `walk.tsv`, books `store/` | lots 7107 (version 4) | 3407 (version 1) | 3707 (3 % blow) | 7117 (news once) | 7112 / 3412 (12 ms) | walk rows |
|---|---|---|---|---|---|---|---|
| February - July | `/tmp/tk1125-dt7/fj/new7` | 13 161 | 12 285 | 32 152 | 13 161 | 11 402 / 10 887 | 105 995 |
| 1 October - 18 December | `/tmp/tk1125-dt7/oct/new7` | 5 599 | 5 356 | 11 823 | 5 599 | 5 230 / 5 008 | 44 277 |

Walk rows include the appended rows of base cell 1504. The 4 ms lots walked at 7 ms: `fj/four7/walk.tsv` (39 925 rows); the O-D one was overwritten empty after its rows were read (a rerun stopped half way) and has been walked again (`oct/four7/walk.tsv`); `chain7.sh` and `srv7.sh` no longer write over a finished walk. On the new walk October's road of version 4 repeats: 198 of 198 rows and every silent-robot line, «entry 4, exits 7», «stop 7», «colour 7», «entry 4, exits 12» and the main row among them.

## Old rows: the engine's 4 ms is the whole road (measured on stored lots)

Every row: largest fall % / risk-reward / $ (bad case %). F-J = February - July, O-D = 1 October - 18 December 2026. All sides and no-brake rows: `delay-tail/tail-rows.tsv`. These rows were written before `В-396`; «4 ms» here is the whole road in 4 ms.

| row, with the brake | F-J | O-D |
|---|---|---|
| all 4 ms (engine) | 7.1 / 1.98 / 4 366 (7.3) | 7.1 / 2.15 / 1 372 (7.5) |
| all 8 ms | 10.1 / 1.75 / 2 348 (11.4) | 6.4 / 1.85 / 694 (7.8) |
| entry 8, exits 4 | 7.9 / 1.91 / 2 922 (9.6) | 6.4 / 2.13 / 956 (7.4) |
| entry 4, stop 8, colour 4 | 7.7 / 1.86 / 3 967 (8.2) | 8.1 / 2.04 / 1 241 (8.5) |
| entry 4, stop 4, colour 8 | 7.3 / 1.99 / 4 358 (7.5) | 7.1 / 2.16 / 1 380 (7.5) |
| entry 4, exits 16 (old rule's 16) | 9.7 / 1.68 / 3 475 (9.7) | 9.0 / 1.78 / 913 (10.0) |
| as in life, autumn news, order 1.5 ms (drawn) | 7.8 / 1.88 / 3 697 (8.9) | 6.6 / 2.04 / 1 186 (7.8) |
| same, Feb-Jul news | 7.8 / 1.86 / 3 577 (8.8) | 6.8 / 2.01 / 1 136 (7.8) |
| as in life, autumn news, order 3 ms (drawn) | 8.2 / 1.81 / 3 028 (9.6) | 6.5 / 1.95 / 983 (7.9) |
| same, Feb-Jul news | 8.3 / 1.79 / 2 919 (9.6) | 6.5 / 1.93 / 941 (7.9) |
| as in life, autumn news, order 0 | 7.5 / 1.93 / 4 098 (8.2) | 7.2 / 2.08 / 1 289 (7.9) |
| late 18 of 100, at random | 7.6 / 1.92 / 3 948 (8.6) | 7.0 / 2.13 / 1 265 (7.8) |
| late 18 of 100, on the rush (100 - 999 prints in 24 ms) | 7.5 / 1.93 / 3 897 (8.6) | 6.5 / 2.10 / 1 312 (7.5) |
| late 18 of 100, the lots that lose most (a bound, hindsight) | 9.5 / 1.77 / 2 166 (10.8) | 9.1 / 1.94 / 619 (9.2) |

**Which leg** (brake): the entry late alone loses 1 444 | 416 $ of the 2 018 | 678 $ that all legs late lose (72 | 61 %); the stop 399 | 131; the colour exit about 0. One caution: the colour exits of an 8 ms lot re-read at 4 ms give +94 | +31 $ more than the 4 ms cell's own on the lots entered alike (the sale is the print 4 ms before the stored one), so «entry late» is rather under than over its loss. The other re-reads match within 10 $. Gates: `delay-tail/tail-said.txt`. By $ the late entry costs the most (1 444 | 416 of 2 018 | 678 $ between 4 and 8 ms); by risk / reward the late stop does (1.98 -> 1.86 | 2.15 -> 2.04, the entry 1.91 | 2.13). Both wait for the same news, so the way from the news to the order comes first. At the middle it is already under 4 ms; what is left is the robot's own work, not measured, and the tail, of which a race of three lines takes about a fifth.

**The rush.** Lates on the rush lose 1.12 (F-J) and 0.56 (O-D) of the random ones; share of lots in 100 - 999 prints in 24 ms: 74 | 49 of 100.

### Silent robot (4 ms lots, stops and colour exits sold 1, 10, 60 s later; no resting stop)

| | F-J 1 / 10 / 60 s | O-D 1 / 10 / 60 s |
|---|---|---|
| loss by lot, one in a hundred, stopped, $ | 23 / 47 / 61 | 21 / 30 / 44 |
| same, colour exit | 5 / 13 / 29 | 6 / 17 / 39 |
| worst lot, stopped | 37 / 97 / 155 | 30 / 43 / 60 |
| deposit fall, one silence at its worst moment, brake, % | 8.7 / 20.1 / 36.2 | 9.8 / 13.5 / 14.4 |
| fall, once in every 100 lots at random, brake, mean (95th) % | 7.2 (7.7) / 7.8 (12.8) / 8.2 (12.9) | 7.2 (8.0) / 7.3 (8.1) / 7.3 (9.4) |

### Far stop at the exchange (brake; 1.5 / 2 / 3 stop distances)

| | F-J | O-D |
|---|---|---|
| fires, of 100 lots, sound robot | 9.3 / 4.9 / 2.1 | 8.7 / 3.8 / 0.8 |
| $ it costs a sound robot, no brake, % | 9 / 5 / 5 | 7 / 4 / 1.5 |
| same, brake, % | 14 / 7 / 7 | 10 / 3 / 3 |
| risk / reward, sound robot, brake (no stop 1.98 \| 2.15) | 1.72 / 1.78 / 1.79 | 1.88 / 1.99 / 2.08 |
| largest fall, sound robot, brake, % (no stop 7.1 both) | 7.5 / 7.5 / 7.5 | 7.6 / 6.1 / 7.1 |
| largest fall, worst 60 s silence, brake, % (no stop 36.2 / 14.4) | 8.4 / 8.7 / 10.6 | 9.9 / 11.0 / 8.4 |

The stop stands from the fill and two roads, as the early third does (verifier R1: the first reading let it fire from the first print after the fill and priced it 2.3 - 10 times too dear).

### The rule's lines on these rows

| line | gives |
|---|---|
| as in life | fall over 7.5 % in F-J (7.8), $ 82 - 86 % of the engine: by the rule the launch plan is sized by the as-in-life row |
| one leg late | the entry loses most, over half: the news-to-order path is the first to speed up |
| lateness in the rush | under 1.2 times: the day's p99 is enough; found after the look: the late moments of 2 - 10 November run 13 bps further than on-time ones of the same crowd |
| silent robot | **guard yes** (the worst 1 s silence already takes F-J's fall to 8.7 %); no distance of 1.5 / 2 / 3 costs under 2 % in both ranges (the cheapest 7 \| 3 % at 2 - 3 distances): not by this stop alone (below) |

Guard yes, but not by this stop alone. At 4 ms one 60 s silence at its worst moment takes the largest fall to 36.2 | 14.4 %; with a stop at the exchange at 3 stop distances to 10.6 | 8.4 %, for 7 | 3 % of the $ and risk / reward 1.98 -> 1.79 | 2.15 -> 2.08. A second process that sells after 1 s of silence holds it at 8.7 | 9.8 % and costs a sound robot nothing. How often a silence happens is not known.
