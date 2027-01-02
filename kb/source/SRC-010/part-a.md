# SRC-010, part A: the two developer chats C1 and C3, and one developer's 35 posts (C0)

A lead, never a result or a verdict (В-282). TK-1129. Read: the topic cuts of C1 (349 messages) and C3 (284), all of C0, and
neighbours / long posts in the whole chats where a hit looked useful (the whole chats were not read). No names (public repository).
Cite = chat `#id` date. «Measured» = the author gives numbers from their own logs; none was checked here. Gains and hours: guess.

## Worth trying, best first

| # | what | could take off | measured? | for us | hours |
|---|---|---|---|---|---|
| 1 | pick connections (address, source port, source IP) by measured speed, drop the slowest | ≈ 0.3 ms calm; storm unknown | yes (market data) | partly: we rotate, never rank | 6 - 8 |
| 2 | backtest delay that grows with the load of the moment | no ms; an honest year between 3 628 and 7 151 $ | his simulator only | new | 4 - 6 |
| 3 | is our private stream on time when the public one is late? | up to 100 - 640 ms on a held lot's exits | 2024, calm only | new | 1 - 2 |
| 4 | does a stick return less on fine-tick coins (our list takes only them) | fall | no (a summary of a post) | H-257 «не ясно» | 2 |
| 5 | did another exchange move first | fall | no | new | 8+ |
| 6 | host lottery: same probe on 2 - 3 hosts, keep the best | ≤ 1 ms feed | yes, other instance kinds | new, needs the owner's word | 3 + a day |
| 7 | in a burst, judge the newest prints first | ≤ 0.9 ms (our 500th print) | no | new | 4 |
| 8 | keep the coin's order path warm before our entry | nothing seen on a cold coin (our n 28); a taker's fill and a crowd: open | author unsure; ours 1 - 2.01.2027 | weakened by our count | 3 + a run |
| 9 | is «cancel all of the coin» quicker than cancel by number | ms on a cancel | no, another exchange | new | 1 |

## The rows

**1. Rank the connections.** C3 `#6044` 11.06.2026: several elastic IPs and a choice among
their connections easily save 300 us of market data (the load balancer chooses by source IP, the route by the 5-tuple). `#4472` 31.10.2025: 10+ lines per
feed, the slowest reconnected every minute. `#4734` 16.12.2025: 630+ addresses of `fstream`. `#9795` 04.12.2026: 10 order lines
ranked each second. `#8200` 13.10.2026: ping-pong does not show the speed (his answer: no); `#8226`: instead of pings he sends an IOC priced 10 %
under the market.
- For us: fits our own number: line A1 beat B1 17 : 1, cause not parted (`lines.md` § 3). The bot takes an address by rotation
  (`bot/net/src/addr.rs`), not by speed.
- Do: `lines-probe` with 8 lines, distinct addresses and a second source IP (a public IPv4 costs about 4 $ a month), ranked by
  minute; see whether a winner stays a winner. Order lines only by real orders, never by ping.
- Attack: his gain is on the median, another machine; `E - T` and the exchange's own writer are out of its reach.

**2. Delay by load.** C3 `#8972` 09.11.2026: every command takes time, about 3 us on Binance, in one queue per coin;
his simulator adds 3 - 4 µs per book and trade event and «very closely» matches live. `#8982` 10.11.2026: «latency отмены … сказочно
растет» exactly as the price jumps. `#8853` 03.11.2026: the cancel delay under a toxic flow cannot be recorded, only modelled.
- For us: our years hold one fixed delay (`exchange-queue.md`). 3 µs × our prints in 10 ms after a send = 0.35 ms at p50, 1.4 ms at
  p90, 3.7 ms at MAGMA's 1 228: prints alone do not make 8 - 11 ms; places and cancels (unseen in our tapes) would have to.
- Do: after the trial days, fit our own send → `updateTime` against events around the send; re-count the year with it.

**3. The private stream in a storm.** C3 `#2327` 22.11.2024: the own fill is told 0.5 - 1 ms later, the public `trade` only 2.5 - 6 ms
after that. `#2150` 17.10.2024: the account stream takes under 1 ms, `bookTicker` 2 - 3 ms. `#4472`: private 0.7 ms,
public 1.01 ms at the middle.
- Do: from our live records, the same trade id heard on `ORDER_TRADE_UPDATE` and on `@trade`: lateness of each, calm and crowd.
- If private stays on time: own fill news (and a small resting «sentinel» near a held lot's level) could drive exits sooner than
  public prints. His further trick, a conditional order with an unfillable price that answers with `EXPIRED` (`#2327`), is the
  same idea without a fill; it costs order counts and he calls such canaries forbidden on regulated markets.
- Attack: 2024, calm, one author. The exchange's own stop (`mechanics.md`) already covers the first exit.

**4. Tick size.** C3 `#5247` 17.03.2026 (a summary of a channel post): coins with a large tick / price give «откат примерно на 50%»;
with a small one «не возникает экономически привлекательной вилки», no return.
- For us: our list takes coins with step / price under 0.0001 (`spec.md` 1.3): the side the claim calls worse. Split the stored lots
  by tick in bps. Attack: written about LTC / BTC and taker arbitrage, not 5 % sticks.

**5. Another venue first.** C1 `#3492` 25.01.2026: collecting sticks on one exchange and one pair only is suicide. C3 `#5374`
12.04.2026: the source of a synchronous drop not a large seller but an
arbitrageur. C1 `#410` 05.09.2025: takers from Binance hit
Bybit 29 ms after the signal. C1 `#19491` 08.10.2026: Bybit moves to AWS Tokyo on 12.11.2026, so a lead could now be a few ms.
- Do: public Bybit trades for our lot days: was the coin falling there first, and do such sticks return less. Said only.

**6. Host lottery.** C3 `#2235` 30.10.2024: one may take 10 AWS machines and keep the best; one host heard `bookTicker` at
0.5 ms. `#2698` 22.01.2025: restarts the weakest instance each hour. `#3659` 20.07.2025: UDP loopback 8 µs on c8g, 22 on
c7a.
- Attack: old, metal / c7g, his own tools; the owner said no more power for now: this is the same size, still ask.

**7. Newest first in a burst.** C3 `#9706` 02.12.2026: read the socket with one large read, but parse only
the last frame in it.
Ours: the order on the 500th print of a burst leaves 0.87 ms after its stamp (`road.md`). Only if a late print can decide the send;
the core needs every print for its counts.

**8. Warm the coin.** C3 `#4666` 25.11.2025: for fills in 0.5 ms over the WebSocket API, keep a stream of
fake orders on that very pair going; the connection goes stale after about 20 seconds, after which the next fill comes 3 - 200 ms late. His picture: one front, a matching server per coin, and the road between them goes cold.
- For us: `hands.md` warms our own code and memory, and a second order line is pinged; nothing goes to the coin's engine. Our
  entry is the first order on that coin.
- **Our count** (измерено; live `dummies-2027-01-01.tsv` / `-02.tsv`, `TK-1129/dummies.md`; counted by the coordinator;
  each the first order on its coin for over 20 s, so «cold»): send → the exchange's stamp, n 28: 21 within 1.6 ms, then 2.5,
  3.5, 3.6, 8.3, 17.9, 143, 220 ms (the last ones stood in a crowd or in the storm). A cold coin alone holds nothing we can
  see; the wait follows the crowd. Open: a taker's fill (a dummy never fills), warm against cold in the same crowd.
- Do, only for what is open: probe line: `order.place` on a coin after 0 / 5 / 30 / 120 s without our orders, send → `updateTime`; if it holds, send one
  unfillable order when a coin has fallen 3 %.
- Attack: 2025, on `ws-fapi-mm` (market makers only), taker orders, «Я на 100% не уверен». Against it in our own trade: the sale
  waited 6 ms about 20 ms after the entry had used the same coin (`exchange-queue.md`), so a cold road cannot be all of the hold.
- Cost: a refused order counts in `ORDERS` 300 / 10 s (`mechanics.md`); warm only falling coins. The exchange's rules against
  orders that never fill: not checked.

**9. Cancel all.** C3 `#6578` 28.07.2026 (from KuCoin's handbook): a cancel passes the risk engine, cancel-all goes straight to
matching. Same post: Binance once put stop-losses at the queue's end; above VIP 7 the risk check is skipped (not ours).

## Faults worth a look (no ms, money)

- C0 `#43` 14.12.2026: private stream drops between two orders: resubscribe first, then ask history, dedupe by execution id; else
  a fill falls between them. Our order of the two: not checked here.
- C0 `#44` 26.12.2026: a cancel's ack does not mean the order left the book. Ours: one `-2013` is never «dead» (`wire.md`): same care.

## Already have

Raw `@trade`, not `aggTrade` or `bookTicker` (C3 `#5381` 15.04.2026, `#2792` 20.02.2025: `bookTicker` skips and freezes in a
spill) · AWS zone apne1-az4 for USDT-M (C3 `#5018`, `#5498`) · several feed lines, the first copy wins (C3 `#2073`, C1 `#20422`) ·
warm order text, connections kept open · Ed25519 logon written, HMAC live (signing 2 µs; no gain to chase) · `-4131` (market
close outside the price band) read as «unknown, ask» (`wire.md`; what the exchange really does there is its open question 10) ·
clock offset watched (C3 `#2689`) · TCP holds the line after one lost packet (C3 `#6257`; `queues.md` § 1).

## Contradicts our measurement

| claim | ours | who is likelier right |
|---|---|---|
| C1 `#20013` 14.10.2026: order sent → in the book «10мс средняя» | quiet p50 0.12, p99 5 ms (`delay-tail.md`, n 60) | ours for calm; theirs is said, and fits our crowded trade (8 - 11 ms) |
| C3 `#5501` 27.04.2026, `#4435`: place and cancel 0.85 / 0.4 ms (market-maker road) | round trip 0.81 ms on the order line, calm | both; theirs has no storm in it |
| C1 `#2214` 21.12.2025: 100 ms spikes are the beginners' own code | news 100 - 640 ms late in storms | ours: stamps at the kernel's receipt |
| C3 `#3781` 08.08.2025: TCP pauses pile up delay over long roads | we stand beside the exchange | not our case |

## Strategies like ours: what is said (a limit at the end of a stick)

Against
- C1 `#1717` 05.12.2025: tried it on OKX SOL trades: no stick height where the price is above the entry 1 s later; after such
  trades it more often goes on the same way; better only with distance from an EMA.
- C1 `#1685` 05.12.2025: a stick collector on illiquid Gate / MEXC coins (Go, 15 - 20 ms) made 1 - 2 thousand a month, then died:
  no coins with sticks left, the market went quiet.
- C1 `#3492`, `#3500` 25.01.2026: on one exchange without others' data it is «суицид», «ты уже в убытке».
- C1 `#20096` 15.10.2026 (listing sticks of 15 - 20 %, Binance futures): to get in is «почти нереально».
- C1 `#251` 15.08.2025: «а что если улетело на 10%»; `#229`: every waiting order freezes deposit.
- C1 `#20489` 27.10.2026 (about bounces off walls): bounces on Binance are not what they were.
- C3 `#594` 03.04.2023 (old): breakout goes with the spill, a market maker stands against it «(и проигрывает)».
- C1 `#7490` 14.04.2026: a neutral strategy risks 25 % of capital on a squeeze.
For, or how it is done
- C1 `#228`, `#232`, `#249` 15.08.2025 (ideas, nothing shown): an order X % away, re-placed with a 1 s lag so only a jump fills it;
  pick coins that moved 2 - 5 % in 3 min; `#253` stop inside the order; `#255` a ladder. `#1726` 05.12.2025: limit at the usual
  stick length. C1 `#3788` 27.01.2026: limits in a ladder where it may still fall.
- C1 `#6043` 26.03.2026: takes small sticks with a threshold at 70 % of the usual distance from the SMA.
- C1 `#15683`, `#15684` 20.08.2026: many coins, little capital, a little profit each; sticks found and switched on by hand.
- C3 `#9564` 25.11.2026: two limits as mean reversion on squeezes in a thin book; the stop slips badly on small exchanges, easier
  at Binance.
- C3 `#2170` 18.10.2024: a resting limit 2 bps away that fills tells you first that the price moved (a canary, not our depth).

## Rubbish, one line

About 590 of the 633 cut messages carry nothing for us (rough count): profit posts, AWS payment cards, MEXC / Bybit / OKX / DEX /
Polymarket, Tokyo - Europe lines, options, ads for screeners and terminals, jokes; C0 is mostly a diary (its code tips, packing
structs and replacing a division, are nothing our 10 µs road would feel). Also not for us: market-maker endpoints and white IPs
(C3 `#770`, `#2158`, `#5196`; need the programme), SBE (spot only), FIX (other venues), bare metal at 3 600 $ a month (`#2200`).
