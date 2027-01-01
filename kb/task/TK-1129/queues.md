# TK-1129: the queues that widen the round trip (1.01.2027) - not started

Owner: «Надо просчитать риски роста бекпрешура и других метрик расширяющих ртт и как их либо избежать либо частично нивелировать
хотяб» · «если от сетевой то у нас вроде бы если нет бекпрешура или чего то такого то не должно быть лагов в ртт» · «угу все
верно ничего дополнительного без согласования не берем».

Handed back unread and uncounted: the executor it was sent to stood at 330k context. A fresh executor takes it from this page.

## The brief, as sent (branch `t3/tk1129-queues`, this page)

- `Type: run`. `Split: none — 1 part, one chain: where the lateness sits → what it costs → what takes it away`.
- `Speed: base 1.44 h of three lines read in the earlier pass, under 15 min wall a pass (measured); lever: the stored tapes and
  lots only, each tape read once for all items, no engine pass`.
- Thesis: the road is steady when it is empty (20 questions there and back: 5.1 ms, worst 5.5); what widens it is a queue, and a
  queue has an owner - the exchange's sender, the line, our machine's limits, our threads. A queue of ours can be removed, a
  queue of theirs only gone round or priced.
- The live bot (20 $ orders, build c5b132d00) runs in Tokyo on a t3a.micro since 12:20 UTC: do not touch it, no load on that
  machine, read only through the coordinator. No code of the bot.
- Known, do not redo: [road.md](road.md) (our program 52 - 57 µs at the middle; the network), `TK-1125/delay-tail.md` (crowd:
  news 2.1 / 4.6 / 15 ms at 50 / 75 / 90, the first of three lines takes little off, 83 % of the late coin-ms late on all three),
  `TK-1125/feed-lateness.md` (our sends 3.3 / 4.0 / 7.2 ms; in 9 of 18 late sends BTC came on time), H-636 «as in life», the
  year's rows at 3 / 4 / 6 / 8 ms (`tk1125-critic-2027-01-01-new-variant.md` § 4).

## Seen on the live machine (the coordinator, 1.01)

- Both price lines and one order line stand on one address of the exchange (52.69.148.64) of eight offered.
- Amazon's limiter has held packets since boot: `pps_allowance_exceeded` 2 202, `bw_in_allowance_exceeded` 955. **Correction:**
  they are known still only for 12:42 - 12:46 UTC, not for an hour; when they came (boot, copying of builds, the feed) is not
  known. The recorder writes the hour of each new one: `/var/log/net-log-2027-01-01.tsv` in Tokyo (ask the coordinator).
- Steal 74 s in 2.5 h; zero-window told 3 times; 804 segments out of order, 66 sent again; `tcp_rmem` starts at 128 KB.
- The crowd's 15 ms were measured on a t3.micro with three lines: the same limiter stood there and nobody looked at it.

## Items

1. The map: every queue between a trade and our order resting (exchange's sender, line / head of the line, Amazon's limiter,
   kernel buffer, our first thread, the hands, the order's line, the exchange's gate and its limits 300 in 10 s, clock): what
   makes it grow, how it shows in a counter we have or could have, how many ms, source. One table.
2. Whose queue: on the stored tapes with arrival stamps (ours of 29 December, the vendor's for the sends), every late send and
   late crowd ms: were the other coins of the same line late in the same ms (line / machine) or this coin alone (the exchange's
   sender)? Counts with the days, both recorders apart. What the small machine's limiter could explain and what it cannot
   (packets and bytes a 10 ms in those crowds beside what the limiter lets through).
3. The price: version 4 and C, the year, in the order fall / risk-reward / $: all orders at 4 ms; the measured tail; every order
   at 8 ms; the worst case found in item 2 (all coins late together, in the busiest minutes). Stored lots only; mark a mixture.
4. What an order that leaves with late news is worth: lots by the lateness the bot knows at the send (its clock minus the
   print's stamp), from stored rows: is there a lateness after which the lot loses? If yes, two free cures priced beside each
   other: not sending, and the exchange refusing it (`timestamp` = the print's stamp, `recvWindow` = the limit). No threshold
   chosen on August - September or after 18 December; a lever is one named cell, registered before its count (tell the
   coordinator, who writes the registration).
5. The cures in one table, free first: two lines on two different addresses, coins split over more lines, a larger kernel buffer
   and prefetch, interrupts and threads on different cores, idle policy, pings, refusal by the gate; then those that need the
   owner's money (a larger machine, prices in road.md). For each: which queue, ms at 50 / 90 / 99 it can take off, $ a year by
   item 3, risk, effort. What is not measurable without a live trial - the smallest trial.
6. Order of work: what to build now, and what the live log must write for the trial day to settle it (per line: stamp, arrival,
   backlog).

Anything that computes is Rust beside `delay-tail` / `bot/replay`; a test for each reader. CI green on the head, the card's «Next»
one line. Final report: one line an item, branch + SHA.

## Starting pointers (from the road's work, not checked against these items)

- The stored tick store read a day at a time, all coins, beside a table of sends: `bot/replay/examples/before.rs` on
  `t3/tk1129-road-2` (`TK-1129/road-before.sh`, srv, warm target `/root/tk1129-full/work`). It has exchange stamps only, no
  arrival.
- The readers of the earlier passes are named in `TK-1125/delay-tail.md`; the tail of the brake: `looks/src/assembly/rows/brake/tail.rs`.
- Our first thread's queue in a burst is measured in road.md, second pass: a burst of 500 with two feeds, order on the 1st / 100th /
  500th print 138 / 219 / 830 µs at the middle (srv).
