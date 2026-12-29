# TK-1125 / H-636: the tail of the delay

Owner words (`В-395`): «хорошая тема для тестов» · «типа отработка p99» · «ну да у нас очевидно считается не avg p99 а терминальный хвост» · «меня интересует всегда просадка и риск ревард» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии».

**Thesis.** In life most orders are fast and a few are very late, and the late ones sit in the rush. If the money dies in the tail of one leg (entry, stop or colour exit), that leg is what the robot must be built for and what a guard must cover.

Seen days only: February - July and 1 October - 18 December 2026; LYNUSDT out. Version 4 with a third off; every row with and without the launch brake (`sitecount::brake`): largest fall / risk-reward / $ / bad case, both ranges, long / short / all. No lever of version 4 is chosen here. The main row is as in life with the order at 3 ms (`В-396`, below).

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

**Thesis.** The whole road = the measured news + 3 ms for the order, 6.3 | 6.7 ms at the middle; one engine cell of 7 ms is that road in whole ms, a hair on the hard side. **Open: the feed beside the exchange is faster, the road is named after the two-hour record** (below). **Main row from here: as in life with the order at 3 ms flat** (entry, stop and colour exit alike); beside it the order at 4 ms flat, the older draws (middle 1.5, 3, zero) and the fixed cells; the old 4 ms row is «the whole road in 4 ms».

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

**The news beside the exchange, first minute, preliminary** (the coordinator's probe: `alpha collect probe`, AWS Tokyo apne1-az4, kernel stamps, 174 coins, no orders; first 75 s from 29.12 11:07 GMT+4, 45 857 prints of `@trade`; heard less trade time, 0 - 1 ms too long): half 1.65, 90 % 2.20, 99 % 5.18 ms; the last print of its ms with 100 - 299 prints in 24 ms 1.81 (n 134), with 300 and more 3.60 (n 14, 90 % 4.92); request to the gate one way about 0.35, in the one burst 0.36. So the Google recorder's 3.3 | 3.7 is an upper edge, not our place. A two-hour record is running; its table follows from the coordinator.

So one way is about **0.6 ms at the middle**, never over the round trip of 1.3; the whole road in quiet minutes is about 3 ms, with the news at our sends (3.3 | 3.7 ms, heard in Google Tokyo) about 4 - 4.5. **Not shown:** a rush, an order at the touch, the engine's queue in a burst. The owner's 3 ms stays his chosen number until he says otherwise; measured, it is the hard side of the middle and covers part of the tail. In the as-in-life table the row «order's way as measured» draws half 0.6, one in ten 1.1, one in a hundred 5.5 (straight between them, flat below the middle and above 99).

## The critic of the road (29.12)

`docs/research/reviews/tk1125-critic-2026-12-29-road-of-the-order.md` @ `c6a32e031` (branch `t3/tk1125-road-critic`).

**The news counted twice after a fill: yes.** `src/wickentry/book/stopnews.rs:324` takes `known` = the position's last fill + `news`, `:105` sends the new exit from `known + lat`; the engine passes use `news = lat = road` (`post-only/srv.sh:21-22` at 4 and 8 ms, `delay-tail/srv7.sh` COPIES at 7). So a stop crossed right after the fill leaves at fill + two roads; in life the print that fills us is itself the news, so one road is enough. It is on the hard side and the same in every row and stored cell; nothing of the frozen version is changed. The row «news counted once after the fill» is cell `7117` (the same engine lots of `9107`, `news` 0, `lat` 7), walked beside `7107`; the early third is not moved in it.

**The stream the robot hears:** raw `@trade` on `/public`, never `@aggTrade` on `/market` (130 - 150 ms late there; outside measure, `launch.md`).

## The road of 7 ms: the main rows (measured on the 7 / 12 ms cells)

Every row: largest fall % / risk-reward / $ (bad case %), F-J | O-D as above. All rows, sides and no-brake: `delay-tail/road-rows.tsv`; months `road-months.tsv`; gates `road-said.txt`; silent robot and far stop `road-robot.txt`.

**Main row: as in life, autumn news, order 3 ms flat (`В-396`), 24 draws.**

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

**Gate:** the 7 ms cell lies between the stored 4 and 8 ms rows in $ and fall, both ranges (no 6 ms cell of version 4 is stored). O-D's fall drops with delay up to 8 ms: fewer trades.

**By $** (straight line between the 4 and 7 ms cells, brake): the measured-way row is about a 5 ms road (3 878 | 1 202), the main row about 6.5 (3 135 | 941); the fixed 7 ms cell is the hard side (2 922 | 832). The critic's mix for 7 ms (2 924 | 774) against the real lots: 2 922 | 832.

**Each ms of the road** (brake, autumn news; the road at the middle is news about 3.5 ms + the order):

| order ms (road about) | F-J fall / RR / $ | O-D fall / RR / $ | $ gained by this ms, F-J \| O-D |
|---|---|---|---|
| 4 (7.5) | 9.1 / 1.73 / 2 708 | 6.5 / 1.87 / 778 | |
| 3 (6.5) | 8.2 / 1.80 / 3 135 | 6.8 / 1.93 / 941 | +427 \| +163 |
| 2 (5.5) | 7.8 / 1.87 / 3 613 | 7.4 / 2.01 / 1 112 | +478 \| +171 |
| 1 (4.5) | 7.4 / 1.91 / 3 967 | 7.3 / 2.06 / 1 238 | +354 \| +126 |
| 0 (3.5) | 7.4 / 1.92 / 4 081 | 7.3 / 2.08 / 1 275 | +114 \| +37 |

**Which leg** (one leg at 7 ms, the others at 4, brake; $ lost against all 4): entry 993 | 293 of 1 444 | 540 (69 | 54 %); stop 303 | 73; colour 11 | -8. At 12 ms the entry is 2 634 | 803 of 3 274 | 1 127. **The entry (news to order) costs the most.**

**Version 1 on the same road** (brake):

| | F-J | O-D |
|---|---|---|
| main row (order 3 ms) | 9.5 / 1.45 / 931 (13.0) | 7.8 / 1.33 / 325 (10.2) |
| whole road 4 / 7 ms, $ | 1 484 / 813 | 595 / 226 |

**The early third at 7 ms** (critic, section 7; brake, without → with the third): F-J 9.3 / 1.76 / 2 919 → 9.0 / 1.76 / 2 922; O-D 6.7 / 1.98 / 868 → 6.4 / 1.93 / 832. It no longer pays in $ (+3 | -36), it still takes 0.3 off the fall. No new version is chosen here.

**News counted once after the fill** (critic, section 8; 7 ms, brake): F-J 8.5 / 1.79 / 3 082 (9.1), O-D 6.2 / 1.92 / 900 (7.3): +160 | +68 $ and -0.5 | -0.2 point of fall against the 7 ms cell.

### Silent robot on the 7 ms lots

| | F-J 1 / 10 / 60 s | O-D 1 / 10 / 60 s |
|---|---|---|
| loss by lot, one in a hundred, stopped, $ | 20 / 45 / 61 | 18 / 29 / 55 |
| same, colour exit | 5 / 14 / 29 | 5 / 18 / 39 |
| deposit fall, one silence at its worst moment, brake, % | 11.4 / 21.0 / 37.8 | 7.2 / 10.7 / 16.0 |

| far stop at the exchange, 1.5 / 2 / 3 stop distances, brake | F-J | O-D |
|---|---|---|
| fires, of 100 lots, sound robot | 17.9 / 9.9 / 4.1 | 22.2 / 12.8 / 3.9 |
| $ it costs a sound robot, % | 47 / 39 / 27 | 59 / 43 / 15 |
| largest fall, sound robot, % (no stop 9.0 \| 6.4) | 11.2 / 10.8 / 10.4 | 8.8 / 8.4 / 6.9 |
| largest fall, worst 60 s silence, % (no stop 37.8 \| 16.0) | 11.8 / 11.7 / 11.8 | 10.4 / 11.6 / 8.4 |

### The rule's lines on the main row (read after his words of 29.12)

| line | gives |
|---|---|
| as in life | F-J fall 8.2 over 7.5 %, $ 72 \| 69 % of the 4 ms row (under 80 % in both): the launch plan is sized by the as-in-life row |
| one leg late | the entry, over half: news to order is the first path to speed up |
| lateness in the rush | not re-read at 7 ms; on the old rows under 1.2 times: the day's p99 is enough |
| silent robot | **guard yes** (60 s at the worst moment takes the fall to 37.8 \| 16.0); no distance of 1.5 / 2 / 3 costs under 2 %: the far stop as tried is not that guard |
| 12 ms cell | the 7 and 12 ms cells together move the old «order 3 ms drawn» row by -3 \| -8 % of $ and +0.1 \| +0.5 point of fall; the 12 ms cell's own share is not separated |

**One caution.** An exit of a late lot re-read at a shorter delay takes the print before the stored one: on lots entered alike the re-read colour exits of 7 ms lots at 4 give up to +108 | +33 $ against the 4 ms cell's own (`road-said.txt`).

## Where the real 7 ms lots lie (for the 2025 plan)

On srv, `/tmp` is a tmpfs: **gone at a reboot** (`/` and `/data` are full). Rebuild: `tools/p42/tk1125/delay-tail/srv7.sh`, then `base1504.sh`.

| range | lots `sn/p{0,250,500,750}/`, walk `walk.tsv`, books `store/` | lots 7107 (version 4) | 3407 (version 1) | 3707 (3 % blow) | 7117 (news once) | 7112 / 3412 (12 ms) | walk rows |
|---|---|---|---|---|---|---|---|
| February - July | `/tmp/tk1125-dt7/fj/new7` | 13 161 | 12 285 | 32 152 | 13 161 | 11 402 / 10 887 | 105 995 |
| 1 October - 18 December | `/tmp/tk1125-dt7/oct/new7` | 5 599 | 5 356 | 11 823 | 5 599 | 5 230 / 5 008 | 44 277 |

Walk rows include the appended rows of base cell 1504. The 4 ms lots walked at 7 ms: `fj/four7/walk.tsv` (39 925 rows); the O-D one was overwritten empty after its rows were read (a later rerun I stopped), so O-D's one-leg rows need that walk again.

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

**Which leg** (brake): the entry late alone loses 1 444 | 416 $ of the 2 018 | 678 $ that all legs late lose (72 | 61 %); the stop 399 | 131; the colour exit about 0. One caution: the colour exits of an 8 ms lot re-read at 4 ms give +94 | +31 $ more than the 4 ms cell's own on the lots entered alike (the sale is the print 4 ms before the stored one), so «entry late» is rather under than over its loss. The other re-reads match within 10 $. Gates: `delay-tail/tail-said.txt`.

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
| fires, of 100 lots, sound robot | 14.8 / 7.7 / 2.9 | 17.9 / 8.7 / 1.8 |
| $ it costs a sound robot, no brake, % | 23 / 15 / 9 | 30 / 20 / 6 |
| same, brake, % | 39 / 26 / 17 | 48 / 30 / 14 |
| largest fall, sound robot, brake, % (no stop 7.1 both) | 13.7 / 14.8 / 11.0 | 8.1 / 7.4 / 7.4 |
| largest fall, worst 60 s silence, brake, % (no stop 36.2 / 14.4) | 14.4 / 15.1 / 17.0 | 10.0 / 11.0 / 9.3 |

### The rule's lines on these rows

| line | gives |
|---|---|
| as in life | fall over 7.5 % in F-J (7.8), $ 82 - 86 % of the engine: by the rule the launch plan is sized by the as-in-life row |
| one leg late | the entry loses most, over half: the news-to-order path is the first to speed up |
| lateness in the rush | under 1.2 times: the day's p99 is enough |
| silent robot | **guard yes** (the worst 1 s silence already takes F-J's fall to 8.7 %); no distance of 1.5 / 2 / 3 costs under 2 %, so the far stop as tried is not that guard |
