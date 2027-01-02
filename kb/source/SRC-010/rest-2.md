# SRC-010, second pass 2: the long posts of C2 outside the topics (April 2022 - December 2026)

A lead, never a result or a verdict (В-282). TK-1129. Read: all 481 posts of `rest2.txt`, long ones cut at 1 500 characters. No
names (public repository). Cite = C2 `#id` date. Nothing here was checked. One author, a market maker and arbitrageur. «A n»,
«B n», «C n» = rows of [part-a.md](part-a.md), [part-b.md](part-b.md), [part-c.md](part-c.md).

**Short:** the pass found no new way to earn near our contour and no exchange rule of Binance futures that our pages lack. Two
cheap checks of our own robot, the rest is counted already or stands against us.

## Worth trying

| # | what | could take off | measured? | for us | hours |
|---|---|---|---|---|---|
| 1 | which exit and failure paths have not run live yet | money on an open lot at the first storm | his losses from such paths | tested on a made exchange; live coverage not counted | 0.5 |
| 2 | does reopening a connection stall the thread that reads | ≈ 0.1 ms a connection, 1 ms for five | his host | not looked at | 0.5 - 1 |

**1. Calm days do not run the storm's code.** `#257` 27.10.2022: 3.5 months without sharp moves, then one move showed a fault
that took two days' profit. `#865` 30.08.2024: a fill landed in the 100 ms between «cancel all» and the check's restart,
37 000 USDT. `#419` 11.03.2023: half of his workers died every 2 minutes, unseen. `#190` 19.08.2022: no take-profit was placed
for two months. `#73`, `#298`: the same kind.
- Do: from the trial's record count the lots by exit flag (`TK-1129/live.md`: take, limit, market stop, colour, silence, restart)
  and the lots without a third's order; name the flags that never fired. Those are untested live.

**2. Reconnects.** `#1743` 16.09.2026: opening an encrypted socket and closing one cost about 100 µs each, on the thread that
reads; five restarts = 1 ms of silence. Matters the moment we rank and drop lines (A 1).
- Do: in `lines-DATE.tsv` compare the socket wait in the seconds with a reconnect and without.

## Adds to rows of the parts

- **A 1**: three lines to one stream, each drops itself when it is the slowest of 30 s: two fast ones in 3 - 5 minutes (`#898`
  28.09.2024). A share-of-wins average needs 3 - 4 times its window before it is fair (`#1581` 08.06.2026).
- **B 3 (deaf stream)**: `#1338` 18.11.2025: a network firm failed quietly, his sockets stayed open and answered pings with no
  data, and he bought 500 000 of coins. Ours: «silent / deaf», 1 s without any print (spec § 16, item 13).
- **C 2 (parts of a result)**: `#316` 03.12.2022: a tag on each trade names the change that made it; money is then read by tag.

## Already counted (theirs beside ours)

- A strategy needs a written rule that says it has died, before money (`#382` 19.01.2023, `#376`). Ours: the brake (half from
  a fall of 4 %, quarter from 7 %) and the launch rule (20 $ orders over 8.6 %), spec §§ 14 - 15.
- `#1239` 25.09.2025: of patterns stable on one year half break the next; found on three years, 17 % break in the following year
  and half within three. `#1673`: one with a physical cause lives while the cause does. Ours: forced orders as the cause, later
  windows held back from the search.
- `#534` 13.07.2023: 99.6 % of limit orders fill, the 0.4 % missed are the ones at the turn and cost more than the rest earn.
  Ours: an order late in a crowded minute misses winners, 11 - 13 % of the fall, −600 … −1 000 $ (`TK-1129/queues.md`, model).
- `#1063` 28.03.2025: a run of price has no memory (BTC: 2.5 bps more wherever you cut it). Ours at 5 % sticks: H-532, «не
  работает» - no mark tells the last extreme; the stick goes on half as far as a walk of its own steps.
- `#538` 17.07.2023: a break through a gap in the book does not come back at once. Ours H-541 «не ясно».
- `#10`, `#1263`: drawn volume on many venues; Binance's tape he calls honest (2022). `#1855`: OKX and Bybit counted MEXC's
  drawn price in their indexes - relevant to our index rows (H-554).
- Tick sizes change under a running strategy (`#1242`); ours: the `oldstep` flag. «Send status unknown» since 08.2025
  (`#1211`): ours asks the exchange. Keep-alive cut to 20 - 30 s (`#885`): we ping each second. A restart must not leave a fill
  unseen (`#865`, `#1038`): the guard. Rare strategies may be luck (`#493`, `#579`). First touch of ±0.2 % is near 50/50
  (`#18`, `#406`: 53/47 for BTC), so a result is read against that.

## Contradicts, or against strategies like ours

- No stop: `#188`, `#664`, `#765`: left alone, 98 - 99.5 % of losing positions come back within 10 days; `#202` would lock the
  loss instead. His own hedged shorts were liquidated more than once (`#603`, `#1318`, `#1403`): the tail he names as 0.03 %.
- `#1647` 21.07.2026: never stand best in the book, that halves the toxic fills. Our entry stands where the forced taker hits.
- `#213`, `#267`, `#661`: some coins run 10 - 50 % with no pullback and no cause on the rest of the market.
- Money near our contour: arbitrage across venues, maker with a hedge, trend breakouts by full search (`#327` - `#333`, `#401`:
  «точность 86 %» for return to a 30-day mean, no size of the misses). No sticks, no bounce, no queue play on one venue.

## Rubbish, by count

- Cited above: 43 of 481. The rest: exchange failures and scams, company, tax and law in the EU, PHP speed, polls and jokes,
  his arbitrage of chains, channel news.
