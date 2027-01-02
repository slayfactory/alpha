# SRC-010, part B: the first half of the long-post channel C2 (2022 - June 2025)

A lead, never a result or a verdict (В-282). TK-1129. Read: all 277 posts of the cut (#7 - #1140), long ones cut at 1 500
characters; the useful ones opened whole in the channel file. No names (public repository). Cite = C2 `#id` date. «Measured» =
the author gives numbers; none was checked here. Gains and hours: guess. One author, a market maker and arbitrageur (PHP, many
exchanges), not a catcher of sticks. Row numbers «A n» point to [part-a.md](part-a.md).

## Worth trying, best first (only what part A and our pages do not hold)

| # | what | could take off | measured? | for us | hours |
|---|---|---|---|---|---|
| 1 | count from our trigger dummies how far ahead of the public print the private stream tells that a level was crossed | up to the feed's 100 - 640 ms in a storm | author: calm, some ms | columns already written; sharpens A 3 | 1 |
| 2 | at «Server busy»: how fast is a refused sale or stop sent again, can it get our address banned | money | yes: a ban; a loss of 11 000 $ | partly: -1008 read, pace not checked | 1 |
| 3 | an account stream that answers pings but stops telling executions: what notices it, and when | money | seen once, seconds | partly: pings yes, this case not checked | 1 - 2 |
| 4 | send a cancel down both order lines at once | 0.5 - 1 ms of a cancel and its tail | author, 2024, REST | new | 2 |
| 5 | in «another venue first» look at OKX too, not Bybit alone | fall | yes, one coin | new detail of A 5 | + 1 |
| 6 | split our lots by the minute of the hour | fall | his market maker, «85%» | not looked at for sticks (a search of our pages) | 1 |
| 7 | one time source on every host we compare | 4 ms of false difference | yes | condition for A 6 | 0.2 |

## The rows

**1. The private stream as a canary, counted for free.** `#942` 22.11.2024: the own fill is told «через 0.5-1 ms после его
исполнения», the public trade «только через 2.5-6 ms после»; a conditional order that cannot fill answers `EXPIRED` the same way.
`#1026` 20.02.2025: an own resting order shows the book being eaten «за 10-50 ms раньше bookticker event» (LTC). Part A holds
the first post from another chat; what is new is that we need no new run.
- `trigger-dummies-DATE.tsv` (`TK-1129/dummies.md`) holds `touch_heard_ns`, `triggered_ns`, `expired_ns`, all on our clock,
  and the crowd reading. Do: `expired_ns - touch_heard_ns` by reading, calm to crowd. Negative = the private word came first.
- Only if the `trigger_dummies` line is on in the live settings (not checked here).
- Attack: 2024, calm, and before our conditionals went through `algoOrder` / `ALGO_UPDATE`: that extra service may eat the
  lead. The trigger's own wait is inside the number. The bookTicker case is not ours: we read `@trade`.

**2. Server busy.** `#1082` 28.04.2025: at the moment the price shot up, Binance began to answer Server busy:, -11 000 $.
`#1031` 27.02.2025: he fired thousands of cancels of his limit orders a second at busy and was banned by the exchange's front.
- For us: -1008 is read as «not carried out» (`bot/wire/src/codes.rs`). How fast the core asks again for an exit: not checked.
- Do: a tape test: every sale and stop answered -1008 for 10 s; count sends a second and see the sale land after.

**3. Deaf account stream.** `#1083` 29.04.2025: for a couple of seconds Binance stopped sending fill messages, on
some sockets and not others. `#1099` 10.05.2025 and `#1031`: a socket stalls with no error (theirs: PHP, UDP, TLS).
- For us: the account stream is pinged every 1 s and dropped after 4 s of silence (`bot/hands/src/lib.rs`), so a dead socket is
  covered. A live socket without events is covered only by what asks over REST: its delay in this case not checked.
- Do: drill with the order events dropped and the rest delivered: when does the stop get placed.

**4. Race the cancel.** `#955` 12.12.2024: three requests for one order, the first success counts: a cancel gets 0.5 - 1 ms quicker, spread almost 0.
- For us: two order connections exist; a cancel cannot double anything (an order that fills at once can, `mechanics.md`).
  Our quiet cancel: p50 0.11, p99 4.1 ms (`delay-tail.md`). It costs request weight, no order count.
- Attack: REST and `curl`, 2024; our cancels are few and not what hurts the entry.

**5. OKX leads too.** `#1134` 03.06.2025 (MASK, Binance perpetual): OKX spot and perpetual move it after 22 ms (49 and 63 % of
cases), Bybit's apparent 5 ms lead is, he says, OKX seen through Bybit. Do it inside A 5: Bybit and OKX public trades before our sticks.

**6. Minute of the hour.** `#585` 29.09.2023: his market maker works, but only in the first 10 minutes of each hour, hit rate 85 %.
- Do: result and depth of the fall of the stored lots by minute of the hour, by year.
- Attack: 2023, exchange and coins not named, his own market maker; six bins of our lots will be noisy. The weakest row.

**7. One clock source.** `#996` 21.01.2025: two identical hosts differ by 4 ms (chrony picks one NTP server on the first host and, at random, another on the second). `#905` 10.10.2024: 40 ms drift in an hour on a badly set AWS host. Pin one server
on every probe host of A 6.

## Already have (part A or our pages)

- The private-stream lead and the unfillable trigger (`#942`): A 3.
- Keep the best of several hosts, addresses, connections (`#894`, `#925`, `#927`: a metal host heard the feed at 0.5 - 1 ms against 2): A 1, A 6.
  `#997` is a fair A/B for a day: all kernel and network tunings against none, the same numbers; only another host or another
  Binance address helps. So: no hours into tuning (`queues.md` says the same of interrupts).
- Warm connection, keep-alive (`#711`, `#722`; own socket 1.65 against `curl` 2.12 ms, `#1095`): A 8 and our own hands.
- `@trade`, every print, not `bookTicker` (`#1026`, `#1119`, `#1073`). A late print is still used (`#1119`: dropping it blinded
  him for 4 months in dumps).
- Another venue moves first (`#935`, `#946`, `#1013`, `#1050`): A 5.
- AZ letters differ between AWS accounts (`#934`) · Tokyo, not Europe (`#519`, `#520`, `#709`) · lateness jumps exactly when the
  price moves (`#535`) · storm traffic beats a small link (`#731`, `#756`; `queues.md` on our 64 Mbit/s base).
- History differs from what is heard live (`#407`, 2023): `replay.md` replays the archive day against the live record (it
  compares decisions, not every print).
- Own order changes the market and a simulator cannot see it (`#762`, `#920`).

## Contradicts our measurement

| claim | ours | who is likelier right |
|---|---|---|
| `#931` 03.11.2024: placing orders on Binance has no rate limit for him | `ORDERS` 300 / 10 s, 1 200 / min (`mechanics.md`) | ours for our account; his may be a maker programme (guess) |
| `#722` 24.02.2024: unfillable orders as a free ping, «сколько хочешь отправляй ордеров» | a refused double counts in `ORDERS` (`mechanics.md`) | ours: weight 0 is not order count 0; other refusals not probed |
| `#480` 23.04.2023: without VIP even `trade` comes 100 ms late | feed 1.6 ms median, no VIP (`delay-tail.md`) | ours |
| `#514` 18.06.2023: order 900 ms (50 for makers); `#520`, `#709`: 50 ms from Tokyo | round trip 0.81 ms calm | ours: his is older and on cold REST |
| `#279` 09.11.2022: the book always arrives 10 - 100 ms before the trades | we take trades; `#1119` (2025): trades 0 - 3 ms first | the later one |

## Sticks: who makes them and how others stand in them

- Orders on many venues hang on one Binance order; take it and the pile «развалится за 1-2 секунды», then a market buy prints
  + 2 % (`#108` 2022). Arbitrage chains drag coin after coin down (`#36`, `#37`).
- Market makers stand against the move and average in; their sizes grow as the price rises (`#743` 2024).
- Who is before us: a priority maker pours «несколько тысяч post-only maker order» into every price the market may jump to, one of
  them becomes first, and leaves when that level is being eaten (`#931`).
- Futures moved 3 % in 80 ms, exits slipped 300 points (`#953` 2024). Some send to every venue at one moment so nobody can pull
  (`#1044` 2025).

## Strategies like ours: what is said

- Against: `#37` 12.05.2022 on buying a sharp fall: «это делать нельзя», the makers are already pushing lower.
- Against: `#809` 17.06.2024 (across exchanges, not sticks): a resting order that fills goes against you «80% случаев»; a gap
  opening on many venues at once is a push that goes on (70 - 80 %).
- Against: `#935`, `#946`: a resting order is hit by whoever saw the other venue first (18 ms earlier in `#935`'s example).
- For, other scale: `#1080` 27.04.2025: after a sudden break of 3 bps or more (BTC, ETH, SOL) it is better to fade it, by maker;
  found through a bug in a simulator, no sizes.
- The opposite trade: following breakouts, claimed to double capital, then «развалы» as the pattern dies (`#374`, `#385` 2023).
- Nothing in this half is about a limit at the end of a stick of several percent, beyond the lines above.

## Rubbish and not for us, with counts

Of 277 posts this page cites 49; the other 228 are not used (counted by the ids cited here): diaries of arbitrage and market making
on other exchanges, bugs of PHP / MySQL / memcached, companies and taxes, investors, IPC between processes, Tokyo - Europe and
Hong Kong links, maker programmes and VIP fees, the author's predictors (not disclosed), jokes. Also not for us: top-of-book
size imbalance on BTC ticks (`#888`), expensive metal hosts.
