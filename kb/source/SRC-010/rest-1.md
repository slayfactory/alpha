# SRC-010, second pass 4: the long messages of C1 outside the topics (January 2025 - December 2026)

A lead, never a result or a verdict (В-282). TK-1129. Read: all 511 messages, long ones cut near 1 000 characters.
Cite = C1 `#id` and date. Numbers are the speakers', none checked.

**Short:** no new way to earn near our contour and no rule of our exchange. One brake not in our spec (a run of
bad fills). The rest sharpens listed rows or is counted.

## Worth trying

| # | what | could take off | measured? | for us | hours |
|---|---|---|---|---|---|
| 1 | brake on a run of bad fills: N toxic fills within T ms, then stand back for T1 ms, read as «our data or network is broken» (#9020, 06.05.2026) | not counted; protects a day of late data | no | not in spec § 14 as we read it (money and send limits only) | 1 - 2 on the year's lots: do bad lots come in runs |

## Adds to rows of the parts

- Private stream / venue rows: a rival 30 ms faster on the other venue hedges into a resting order before the owner
  of the order sees the move (#415, #429, #432, 05.09.2025).
- Socket stalls: streams drop at random, minutes to hours, well before 24 h, on two servers at once (#460,
  08.09.2025); order book updates stop after 5 - 6 h from Europe (#15669, 19.08.2026). Ours reconnects; R 2 stands.
- A 1: the speaker's own path should read 0.6 - 1.1 ms; advice: same zone as the venue, pick connections, try
  instance families (#12051, 21.06.2026).
- Own latency: spikes traced to the author's own code, likely the memory collector (#1482, 26.11.2025); sending
  orders slows the public data, the order writes into the same buffer (#4203, 09.02.2026).
- Crash day: «close at market» found no liquidity and price limits; one account of several saved (#600, #624,
  07.10.2025). Ours: exit failure paths, R 1.
- Book after a stick: on BTC the emptied levels refill at once, on a thin coin they may not (#3568).

## Already counted

- One developer's biggest design mistake: waiting for the answer to an order replace blocked the market data; fix:
  answers handled as events (#275, #276, 21.08.2025). Ours does not wait: REST calls run on their own threads and
  their answers are taken without blocking (`bot/hands/src/real.rs`).
- Catching sticks on one venue is a strategy people name: «this bot just collects sticks, no arbitrage» (#3478,
  25.01.2026). Ours is the same kind; no number given.
- Bybit's tiered position cut on liquidation (#16060, 24.08.2026): not our venue.
- «Median» result of hand scalpers' published screenshots: 9 bps on turnover, small sample, winners only (#22142,
  11.11.2026). Not comparable to ours.

## Contradicts

- Nothing here contradicts a number of ours.

## Rubbish, by count

Most of the file: careers, AI tools and their bans, server accounts, taxes and politics, arbitrage between spot and
futures or chains, funding games, book-density and model talk. Strategy deaths are told without mechanism: nothing
on crypto lived more than a year for one trader (#12856), alpha decays in months (#15348); one lost 28 % in one
liquidation and the investors left (#9741, 21.05.2026); a backtest added 50 $ to every trade, written by an AI
assistant (#14357, 05.08.2026).

Cited above: 21 of 511.
