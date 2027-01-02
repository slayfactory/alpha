# SRC-010, second pass 3: the long messages of C3 outside the topics (August 2022 - December 2026)

A lead, never a result or a verdict (В-282). TK-1129. Read: all 632 messages of `rest3.txt`, cut near 1 000 characters, a few opened whole in
the chat. No names (public repository). Cite = C3 `#id` date. Nothing here was checked on the exchange. Mostly one author,
a market maker and arbitrageur, with the chat's answers. «A n», «B n», «C n», «R n» = rows of [part-a.md](part-a.md),
[part-b.md](part-b.md), [part-c.md](part-c.md), [rest-2.md](rest-2.md).

**Short:** no new way to earn near our contour and no exchange rule our pages lack. One new cheap check of our own machine;
the rest sharpens rows already listed or is counted.

## Worth trying

| # | what | could take off | measured? | for us | hours |
|---|---|---|---|---|---|
| 1 | does the robot's host update or restart anything by itself | a stall or a restart nobody ordered | his servers, latency 1.1 → 1.5 ms | not written in any page of ours (searched) | 0.2 |

**1.** `#8458` 23.10.2026: a package upgrade run by hand restarted a store that held his list of the best addresses, on every
order server; latency went from 1 100 to 1 500 us,, weeks to collect again. `#7922` 24.09.2026: a job once a minute stalls
the machine. A stock system has such timers of its own (package updates).
- Do: read the host's list of timers and its automatic-update setting; note them on the machine's page.

## Adds to rows of the parts

- **A 1** (lines by speed): the fastest of ten connections changes «каждую минуту-две» (`#8270` 15.10.2026); his build keeps
  10+ and replaces the worst each minute, 2 - 4 good ones after 10 - 15 minutes, private data 0.7 ms at the middle (`#4472`
  31.10.2025); he ranks order lines by a probe order's answer once a second (`#9795` 04.12.2026). A ping's round trip does
  not tell the data's delay: the two ways differ (`#8200` 13.10.2026, `#8954` 06.11.2026) - rank by arrival of the data.
- **A 2** (delay by load): delay depends on the coin, the moment and the level; ZECUSDT order over 2 ms against under 0.5 on
  ETH, 50 ms to place in a spill (`#8402` 21.10.2026). One match ≈ 3 µs, so the k-th order of a queue waits 3·k (`#9998`
  08.12.2026). The cancel queue grows with the size of the move (`#8982` 10.11.2026).
- **A 4** (tick size): the post behind the summary, `#5240` 17.03.2026: after a break a coin with a large tick comes back
  half way, with a small tick not at all. At tick scale, no count shown.
- **B 3** (deaf stream): on 29.04.2025 Binance stopped sending executions for seconds, on some sockets and not on others
  (`#3008`). So one live socket does not prove the account's stream.
- **C 1, B 2** (refusals): the exchange's text is here again, «Reduce-only/close-position orders are exempt» (`#8237`
  14.10.2026). At «busy» he sent thousands of cancels a second and the front door banned his addresses (`#2824` 27.02.2025).
- **C 3** (periodic stall): a cheap gauge is `/proc/pressure/cpu` read each second (`#8048` 04.10.2026). His cause was name
  lookups every 60 s: 2 - 3 ms for a couple of seconds (`#10217` 12.12.2026). Ours looks a name up again only when a line is
  made anew, on its own thread (`bot/net/src/addr.rs`): that cause is not ours.
- **C 2** (parts of a result): a market order slipped 2 bps on the base fee level and 0.2 on the top one; his reason: the
  base level sees the gap last and sells into the crowd (`#1541` 30.04.2024). Our exits at market are base level; the split
  of live against replay would show their slip.

## Already counted (theirs beside ours)

- A runaway: a rounding fault made his hedger buy every 500 ms until the money ended, through his own guards (`#8237`).
  Ours: 500 $ of open lots and resting orders judged at each send (spec § 16A.5); a sale on the long side cannot open a
  short (hedge mode).
- Exchange times are cut to whole ms, not rounded (`#10098` 10.12.2026). Ours: `delay-tail.md` already reads the true value
  as 0 - 1 ms more.
- Warm the order path (`#4666`, `#4662` 25.11.2025: spikes to 500 ms on a quiet socket): A 8, weakened by our count.
  Market-maker order road 0.4 ms against 0.7 (`#4435` 25.10.2025); ours 0.81 ms round trip, calm.
- A trigger order with an unfillable price as a canary (`#2327` 22.11.2024, own fill 2.5 - 6 ms before the public print):
  our trigger dummies, B 1.
- Last 3 minutes of the hour: without them his losses are 2.5 bps smaller (`#5320` 01.04.2026): B 6.
- Newest print first: 100 trades in one packet cost 200 µs to parse, ten lines 2 ms (`#9706` 02.12.2026): A 7; our 500th
  print of a burst 0.83 ms (`queues.md`).
- A zone is chosen by its id, not its name: he stood 0.8 ms away for two years (`#6612` 30.07.2026). Ours: apne1-az4, by id.
- Server clocks drifted 40 ms apart in an hour (`#2117` 10.10.2024): ours watches the offset. No kept-alive connection to
  the hedge venue for 6 years (`#1342` 06.02.2024): ours stays warm.
- His simulator closed 93 % of trades, real life 96 %, and the 4 % left were the worst, at the extremes (`#678`
  01.06.2023). Ours: a late order in a crowded minute misses winners (`queues.md`, model).

## Contradicts, or against strategies like ours

- After a break of 3 bps upward it paid better to sell as maker than to buy (BTC, ETH, SOL; `#2995` 27.04.2025): for the
  fade, at tick scale. Against: on the top venues a break does not come back, the other side of the book follows at once
  (`#4667` 26.11.2025). Neither speaks of a 5 % stick.
- «Стоиков» and fixed-grid market making do not hold on coins traded everywhere (`#8615` 28.10.2026): not our kind.
- Money near our contour: arbitrage across venues and market making with a hedge, both far faster than us. No sticks, no
  play for place in one venue's queue.

## Rubbish, by count

- Cited above: 31 of 632. The rest: PHP speed and event loops, connectors of other exchanges, simulator bugs, company, tax
  and law, scams and polls, other people's chatter.
