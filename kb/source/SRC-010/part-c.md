# SRC-010, part C: the second half of the long-post channel C2 (June 2025 - December 2026)

A lead, never a result or a verdict (В-282). TK-1129. Read: all 278 posts of the cut (#1142 - #1994), long ones cut at 1 500
characters. No names (public repository). Cite = C2 `#id` date. «Measured» = the author gives numbers; none was checked here.
Gains and hours: guess. One author, a market maker and arbitrageur, not a catcher of sticks. «A n», «B n» = rows of
[part-a.md](part-a.md), [part-b.md](part-b.md).

## Worth trying, best first (only what parts A, B and our pages do not hold)

| # | what | could take off | measured? | for us | hours |
|---|---|---|---|---|---|
| 1 | does the exchange's overload refusal spare our closes (hedge mode cannot send `reduceOnly`) | money: an exit refused in a storm | the exchange's error text, quoted | not checked | 0.5 - 1 |
| 2 | split each live lot's result against its replayed lot into named parts | money: finds what the honest year misses | his system, every trade | replay compares decisions, no split by cause | 2 |
| 3 | does our own machine stall on a period | 2 - 3 ms, some seconds a minute | yes, his host | delays measured, not by second of the minute | 1 |
| 4 | hidden retail orders (RPI): are their prints in the feed and years we count on | a better exit price we cannot get; ≈ 0.4 bps on Bybit (ours, model) | Bybit: ours | Binance: not checked | 1 - 2 |

## The rows

**1. Overload refusal and closes.** `#1798` 14.10.2026 quotes the exchange: «503 Request throttled by system-level protection.
Reduce-only/close-position orders are exempt. Please try again.» (with it 408 «execution status unknown»).
- For us: hedge mode, so `reduceOnly` cannot be sent (`TK-1129/wire.md`); the guard's stop is `closePosition=true`; the hands'
  sales and stops name `positionSide` only. Whether the exchange counts them as exempt: not checked.
- Do: read the exchange's error page; count -1008 answers on closes in the live record. Goes with B 2 (pace of the retry).

**2. Where a lot's money went.** `#1644` 17.07.2026: every trade's result is a sum of named parts (price offset, news age at the
fill, my delay, slippage, fees), «в симуляторе и в real-time». `#1543`, `#1847`: live and simulator share the code, the raw
feed and even the timer grid. `#1821`: one -76 bps trade the simulator did not see led to a week of found faults. `#1929`: the
pessimistic simulator said coins do not work that live trades at a profit.
- For us: same code in replay and live (have). `TK-1129/replay.md` compares sends, fills, exits and $; the difference of money per
  lot is not split into: not filled in the queue, delay of the send, exit slip, fee.
- Do: on the trial days' record, four columns per lot, live beside replay.

**3. A periodic stall.** `#1764` 24.09.2026, `#1958` 12.12.2026: a DNS lookup every 60 s took the core for 2 - 3 ms on the trading
hosts, not seen by the cloud's own monitor. `#1782` 04.10.2026: watch the change of `total` in `/proc/pressure/cpu` once a second.
- For us: a `t3a.micro` with other things beside the bot; stamp → read 0.35 ms at p99, 3.5 worst (`TK-1129/queues.md`).
- Do: socket wait in `lines-DATE.tsv` by second of the minute; if a spike stands out, the pressure file for an hour.

**4. RPI orders.** `#1395`, `#1562` 26.05.2026, `#1919`: maker orders that only a web or app user can take; an order by API
never meets them; venues that let makers use them saw the ordinary book empty out (`#1937`: his own such order at the best price
filled not once in a week, every taker there being an API). For us: on Bybit we counted them (`docs/research/reviews/tk1125-critic-2026-12-23-bybit-vendor.md`: 25 - 44 % of
size on 3 of 7 days, about 0.4 bps at the exit, model). On Binance, where we trade: whether `@trade` and the archive hold their
prints, and whether they stand ahead of or behind our order at a price, not checked.

## Adds to rows of parts A and B

- **A 1 (rank the connections)**: the winner does not last: `#1801` 15.10.2026 the leader changes every minute or two; `#1929`:
  10 order connections, an IOC on each every second, sort, kill the worst; taker to matching 250 - 450 µs. `#1585` 11.06.2026: the
  balancer picks the node by source IP, so ports alone stop there; several IPs 300 us are easily saved (the A 1 lead).
  `#1852`, `#1936`: round trip / 2 is not the one-way time, even on leased fibre. `#1935`: ports differ by 400 - 500 µs.
- **A 2 (delay by load)**: `#1858` 09.11.2026 one queue per coin, ≈ 3 µs a command; `#1860`: median delay is too hopeful for the
  tail, p90 - p999 too harsh for ordinary trades, so the delay must be a function of the events around; `#1811`: ZEC place > 2 ms
  against < 0.5 on ETH, 50 ms in dumps. A cheap point: our own send → `updateTime` against prints of the coin just before.
- **A 4 (tick size)**: `#1476` 17.03.2026: big step against price → a break returns half of the move; small step (BTC, ETH, SOL)
  → «цена назад НЕ откатится»; 6.5 months of his market data, tick scale, not 5 % sticks. Against our list, which takes only the
  fine-step coins. Our H-257 «не ясно».
- **A 5 / B 5 (another venue first)**: the world moved. OKX went to AWS Tokyo on 4.08.2026 (`#1655`, `#1675`), Bybit in November
  (`#1714`, `#1868`): the leaders now stand in one building (`#1715`), so a second feed is cheap and its lead short (`#1740`:
  under 1 ms). `#1769`: the exchange's index page shows which venues feed a coin. `#1965`: a burst of events with a still price
  announces a move (a paper on shares); for our sticks H-532 (marks of a dying push) «не работает».
- **B 4 (cancel down both lines)**: `#1720` 03.09.2026: one of three lines stalled a few ms, one answered 429, the third was
  warming up: over 1 000 $. So: never warm all lines at once, and count a 429.
- **B 6 (minute of the hour)**: `#1496` 01.04.2026: a fault dropped the last 3 minutes of each hour from his count and the result
  was «лучше на 2.5 bps»; he kept the rule. Ours: H-200 «не работает» (pumps), H-477 (first 3 minutes of a quarter) «не ясно».
  His fault is also a check for us: a count that silently drops events with no future window (day and file edges).

## Already have (theirs beside ours)

- Location `apne1-az4`, the exchanges' own building (`#1142`, `#1715`). Zone names differ by account, ids do not (`#1666`).
- Backlog of our own thread in a burst (`#1583`, `#1747`, `#1922`: 1 - 2 µs a message): measured, 500th print of a burst 0.83 ms.
- Integer ticks, no `f64` for price and size (`#1948`, `#1963`: a price rounded a whole tick by `floor`/`ceil`).
- A stop resting at the exchange for a dead host or zone (`#1411` Tokyo outage 20.01.2026, `#1688`): our spare `closePosition` stop.
- A cap on what may be bought at all, outside the signal's logic (`#1798`: a float remainder bought all the money): room ≤ 500 $.
- One-way delay by stamps, not pings (`#1793`, `#1852`). Several feed lines. Canary orders (`#1325`). Warm path before an entry
  (`#1351`, A 8, weakened by our count). No names from outside RPI and tradfi: our pool is crypto perpetuals only (`#1468`).

## Contradicts, or against strategies like ours

- `#1353` 26.11.2025: on the largest coins a break of several levels does not come back; the pullback is about the taker fee
  (1.2 bps). `#1476` above: no return on fine-step coins. Both tick scale, not our 5 % in a second.
- `#1876` 17.11.2026: a limit order left standing is filled exactly when the price goes through it, and on the largest coins does
  not come back. `#1257`, `#1386`: a simulator cannot see the flow that appears once you stand there.
- `#1760`, `#1846`, `#1919`: venues add taker delays (Deribit 10 ms) and hidden orders; none reported for Binance futures.
- `#1807`: fills on deeper levels of one sweep come later (1, 1.1, 1.3 ms) - the order of matching.
- Making money near our contour: maker quoting against another venue and taker lead-lag only (`#1882`, `#1900`, `#1957` - `#1994`),
  with edges of about 3 - 10 bps on volume that die past a delay of 2 - 70 ms by venue (`#1712`, `#1779`). No bounce, no sticks.

## Rubbish, by count

- Cited above: 58 of 278. The rest: polls and jokes, glossary, PHP speed and parsing, other exchanges' API faults, hidden
  faults of his own maker (cross-hedging, clamp, bias, grid), server and mail upkeep, news.
