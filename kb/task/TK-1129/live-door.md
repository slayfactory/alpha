# TK-1129: the exchange's door as the bot's live records show it (2.01.2027)

Repeat items 1 - 2 on a later day (srv; public market data only, no key):
`bash /root/tk1129-door/src/tools/p42/tk1129/live-door.sh` -> `/root/tk1129-door/out/{orders,door}.tsv, units.txt`
(build once from a newer tree: `live-door-build.sh`). Year shares: `xlive year`, `xlive shares` (`looks/src/bin/xlive.rs`).

## Answer

**Partly, and the money does not move: the door fitted on the live dummies is the door the year is already counted with.**
Coin prints up to 294 in the 10 ms before: middle **4 ms** (n = 25). Above: middle **11 ms** (n = 4: 6, 6, 11, 46).
So the middle door is (4, 11, 294) and the year stays 5 517 $ (version 4) | 9 955 $ (C), `money-by-ms.md`. The thesis
(«the live wait is shorter than the door») is **not confirmed** on this sample; in the usual crowd it equals the door.
The long waits are in the market's storm seconds, and there the time is mostly **our hearing of the print**, not the queue.

**E** = the exchange's stamp of our order - the stamp of the print that made us send (news + inside + road + queue), the span
of the engine's entry delay. Both stamps are whole ms. **Measured** = 29 dummies (1 - 2.01), not one entry: the bot's files hold
no order stamp for a real entry. **Model** = every money number.

## The door, ms (E of the dummies): n / middle / 90 of 100 / worst / hard

Hard = the middle of the worst third. Coin = aggregate prints in the 10 ms before the signal; market = raw prints of the full
line in the signal's second. Every cell: `live-door/door.tsv`.

| coin \ market | all | under 10k | 10k - 30k | 30k and more (storm) |
|---|---|---|---|---|
| all | 29 / 4 / 235 / 446 / 58 | 12 / 4 / 6 / 11 / 6 | 7 / 12 / 56 / 58 / 56 | 6 / 323 / 446 / 446 / 446 |
| 0 - 10 | 5 / 235 / 446 / 446 / 446 | none | 1 / 3 | 3 / 323 / 446 / 446 / 446 |
| 11 - 83 | 12 / 4 / 56 / 58 / 56 | 6 / 2 / 4 / 4 / 4 | 3 / 56 / 58 / 58 / 58 | 1 / 4 |
| 84 - 294 | 8 / 5 / 22 / 421 / 22 | 4 / 5 / 5 / 5 / 5 | 3 / 12 / 22 / 22 / 22 | 1 / 421 |
| over 294 | 4 / 11 / 46 / 46 / 46 | 2 / 11 / 11 / 11 / 11 | none | 1 / 46 |

- Four orders are older than the line record (market unknown): E 2, 6, 3, 4.
- **Empty or nearly:** over 294 has four orders, none over 655 prints; 0 - 10 in a quiet market has none.
- **Exits** (conditional order on the exchange, touch -> the order's stamp): 0 - 1 ms, n = 4, none in a storm second.
- **Storm orders:** E 235 = news 91 + send -> stamp 143 (ACU); 323 = 101 + 220 (LIT); 421 and 446 = news 420 and 446 with
  send -> stamp under 0; 46 = news 28 + 18 (RIVER); 4 (BROCCOLI714). The queue itself was long in 3 of 6.
- Usual seconds, send -> stamp over 2 ms: 3.5 (BAN), 3.6 (BICO), 8.3 (MAGMA).
- **Placing a conditional order** (another road, not in the door): 7 - 30 ms, and 123 / 435 / 445 in storms.
- **Hand sends** (drills and probe, no signal): send -> stamp 72 of 74 `order.place` of the probe within 2 ms, two at 19 and 23.

## Against the hand count of the 28 cold dummies

Send -> stamp at most 1.6 ms: **21 of the first 28** (22 of 29) - the same. Storm 143 and 220 ms - the same. The three crowded
ones are BAN / MAGMA / BICO: 3.5 / 8.3 / 3.6 ms here against 3.0 / 7.8 / 3.1 (0.5 ms apart each); prints before the signal:
1 141 / 916 / 1 111 raw, 535 / 655 / 355 aggregate, against 939 / 917 / 1 246 (another window, not traced).

## How often the year stands in each group (version 4, 1.02 - 31.12.2026)

6 381 distinct (coin, ms) of the stored 4 ms sends (round 3 counted 6 776 sends; the difference is not traced). Coin groups and
the market's count are exact on the tick store (all pool coins, the signal's calendar second; it includes prints after it).
The live market bounds are raw prints of the full line, turned into store prints by **k = 0.36** = aggregate / raw of the live
windows (0.41, p10 - p90 0.25 - 0.66) x the pool's share 0.87 (`lines.md`). **k is the weak number**: it was not checked on a
whole second (the 1.01 archive was not out), so the storm share is 3 - 13 %.

| share of signals, % | under 10k | 10k - 30k | storm | all |
|---|---|---|---|---|
| 0 - 10 | 5.5 | 1.6 | 4.1 | 11.3 |
| 11 - 83 | 16.6 | 3.7 | 1.4 | 21.8 |
| 84 - 294 | 22.8 | 4.6 | 1.1 | 28.6 |
| over 294 | 22.6 | 14.4 | 1.1 | 38.2 |
| **all, k = 0.36** | **67.5** | **24.4** | **7.9** | 100 |
| all, k = 0.22 | 43.1 | 42.9 | 14.0 | 100 |
| all, k = 0.575 | 82.9 | 14.0 | 2.9 | 100 |

Full tables: `live-door/shares-*.tsv`.

## The year by the live door (item 4)

MONEY

## Not checked

- No entry or exit order of the bot has a stamp in its files: the door is the dummies' (an ordinary order by WebSocket, 3 % off).
- 29 dummies in two days, one of them the first; the groups' bounds for the market (10k, 30k) were set after seeing them.
- The year's money takes no market storm: `xdoor money` knows a door by the coin's crowd only.

## State and Next (2.01, executor; removed when done)

- Done: items 1 - 3 (`2c5dc761e`, CI Quality green).
- Running on srv: `tk1129-door-money2` (doors 22,22,294 and 58,58,294, log `/root/tk1129-door/money.log`), `tk1129-door-cut` (4a,
  `live-door-year.sh`, out `/root/tk1129-door/cut-rows.tsv`, `cut-360.tsv`, `anchor.log`, log `cut.log`).
- Next: fill item 4 (`MONEY`) and 4a / 4b here from `money/<door>/rows.tsv` and `cut-rows.tsv`; commit; CI on the head.
