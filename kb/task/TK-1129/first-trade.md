# TK-1129: the first trade with money, ms by ms, and two pauses in hearing (1.01.2027)

Owner: «и я думаю что уже в целом на основе одной сделки можно анализировать rtt и поведение кода» · «Тут нет ошибки?» · «Или лага».

MAGMAUSDT, long, 5 coins at 3.33576, Tokyo, build c5b132d00. Signal print 1798812480790 ms.

## The trade (measured)

ms from the signal print's stamp. "Exchange" = its own stamps; "ours" = our clock brought to its scale.

| ms | clock | what |
|---:|---|---|
| 0 | exchange | the signal print |
| +2.74 | ours | signal heard, the entry decided and sent |
| +2 | exchange | entry received (`time`) |
| +2 … +10 | exchange | not in the book: 935 taker sells below our price at stamps 2 … 10 |
| +13 | exchange | entry filled (`updateTime`) |
| +22 | exchange | the stop's print: 3.29395, the only print at or through 3.29404 by then |
| +25.14 | ours | that print heard |
| +24 | exchange | sale received |
| +30 | exchange | sale matched at 3.34131 (limit 3.29404) |
| +32.78 | ours | the news of the sale heard |

## Where each ms went

| stretch | ms | whose |
|---|---:|---|
| signal print → entry at the exchange | 2 | the road: the exchange's publishing, the news to us, our program, the order's way |
| entry received → in the book | 8 … 11 | held at the exchange |
| filled → stop print | 9 | the market |
| stop print → sale at the exchange | 2 | the road, the same parts |
| sale received → matched | 6 | held at the exchange |

Of the 30 ms: the road 4 (our program some tens of µs a send, bench below), held at the exchange 14 … 17, the market 9 … 12.

**That the exchange held the two orders is measured; that it was a queue is our reading.** 935 taker sells went below our price
while the entry was already received. In calm nothing is held: 9 of 9 XRPUSDT market orders of 20 $ the same day have `time` equal
to the match. The likeliest cause is the coin's own line of orders: 1 228 trades of it were matched at stamps 2 … 10. Not excluded: a
check of the account, the position or `reduceOnly` that is slow under load; the order's kind (market orders in calm, limits here);
this coin in calm, never measured. "Queue" below and in the reader's column is short for this wait.

**It is one trade.** It shows that such a wait exists and how long it was for two orders at 14:08:00. It says nothing of its length or
frequency on other sticks, nor whether it grows with the crowd: that needs this row for every order of the trial days.

The command: `alpha-bot-replay road --live <live folder> --day 2027-01-01 --orders <orders file>`
(`bot/replay/src/road.rs`); the orders file comes from [first-trade-orders.py](first-trade-orders.py), run on the bot's machine
(`sudo python3 -I - <day's first ms> MAGMAUSDT < first-trade-orders.py`), which never prints the key.

Its rows over the whole day's record (srv `/root/tk1129-first-trade/`, head 46384c731; the test holds the same on a cut of it):

```
coin	order	what	status	signal_ms	print	heard	received	book_from	matched	answer	road	queue
MAGMAUSDT	1	entry	FILLED	1798812480790	0	2.74	2	10	13	-	2	8-11
MAGMAUSDT	2	exit	FILLED	1798812480790	22	25.14	24	29	30	32.78	2	6
```

An order that crossed has one number for the queue: its match is its arrival. The entry's answer is not in the record (`-`).
An entry that was never filled gets bounds only: `lo-` (not in the book for at least `lo` ms); no upper end is known.

## Our clock reads about 1 ms late beside the exchange's order stamps

The stop's print (stamp +22) was heard at +25.14 on our scale, and the sale it caused was received at +24 (a whole ms, so
before +25). A cause cannot follow its effect: our "heard" times are at least 0.14 ms + the order's wire later than the
exchange's clock. The run measured its offset at -0.1 … 1.0 ms (127 readings) from round trips of 1.4 … 2.3 ms, so ±1 ms is its own limit.
Differences between two of our times are unaffected; "ours minus exchange" is good to about 1 ms. The road columns use
exchange stamps only.

## The two pauses

| pause (ms from the signal) | prints before it | the lump after it | what we were doing |
|---|---|---|---|
| +3.71 → +7.17 (3.46 ms) | 75 heard | 484 prints, stamps 2 … 4, one lump | the entry had left at +2.74; one read (75 prints, +3.71) came normally after it |
| +23.29 → +25.14 (1.85 ms) | 28 heard | 51 prints, stamps 21 … 23 | nothing to send: the stop was not yet hit |

**Neither can be laid on the program or on the network from this record.** What the record does say:

- It is not the send. The entry's own road is some tens of µs (table below) and was over before the pause began.
- It is not one read's work. In the whole minute 14:08 UTC no print took over 1.24 ms from our read's return to judged
  (`minutes-2027-01-01.tsv`, `own_max_us`), and none over 3.01 ms from the kernel's receive stamp (`inside_max_us`).
  The 3.01 ms is nearly the whole first pause, so a wait inside our machine is not excluded by it; it is ordinary for the run
  (the middle minute's worst is 3.5).
- The 484-print read costs about 1 ms of our thread (bench below): probably the 1.24 ms above. That is the time to get
  through the lump, after it was read, not the wait before it.
- The lump of +7.17 was 3 … 5 ms old when read; that minute's prints of all coins were 2.3 ms old at the middle, 3.6 at 99 of
  100 (the run's middle minute: 2.0 and 3.4). The second pause's prints were 2 … 4 ms old.
- The record holds this coin only. The two feed connections carry 833 coins; what else was read in the pause is not kept.
- The machine: CPU time stolen by the host 0.5 % since boot; 853 TCP segments out of order in 12.3 M received (4.3 h).
  Both are totals and say nothing of these 3 ms.

### What the hot thread does between two reads

One turn (`bot/live/src/engine.rs`, `step`): commands → for each feed connection one read (`recvmsg`), the TLS records one by
one, for each print: parse, count its id, the core; an order the core asks for is checked, written, sealed and sent before the
next print (`bot/hands`, `Hands::act`) → the clock's events → `turn` (the order connections and the account's stream are read,
the pulse to the guard) → every 100 ms housekeeping. The state goes to disk on another thread. With nothing to read the thread
sleeps in `poll` (up to 1 ms; the live run has `spin false`), so a print that arrives then also waits for the kernel to wake it.
A stop goes the same way as an entry.

Per step, the existing bench ([road.md](road.md); **srv, loopback, a 2016 Broadwell, not Tokyo**), µs at the middle / 99 of 100:

| step | µs |
|---|---:|
| kernel's stamp → read returns | 17.9 / 57 |
| one TLS record opened | 1.2 / 3.5 |
| WebSocket + JSON | 1.0 / 2.9 |
| core | 1.5 / 4.4 |
| hands' checks + order text (at a send or a stop) | 5.6 / 18 |
| frame + seal (same) | 0.92 / 2.6 |
| write (same; loopback's receiving side ≈ 23 inside) | 28 / 65 |
| one empty turn | 5.0 |

### This trade's reads through the bench

The 48 reads of +2 … +26 ms, each written as one lump to the joined program (real core and hands, made exchange, spinning
thread, srv), 59 passes, two rounds, srv loaded (load 7 … 15: the 99th percentiles are the neighbours').
[first-trade-burst.log](first-trade-burst.log), the bench as a patch: [first-trade-burst.diff.txt](first-trade-burst.diff.txt).

| read, prints | no order, µs at the middle (2 rounds) | an order sent just before (2 rounds) |
|---|---|---|
| 75 | 170, 148 | 164, 152 |
| 484 | 1 005, 906 | 1 001, 900 |
| 183 | 382, 332 | 377, 337 |

About 2 µs a print; an order in flight changes nothing. Limits: one coin of 833 and one feed connection of two; the core is not
warmed and holds no lot (an order is in flight, the position's own checks are not run).

## The one field that would tell it

`socket_ns` on each `p` row of `sends-DATE.tsv`: from the kernel's receive stamp to the read's return (`wait_ns - own_ns`,
both already in the print's record; the second thread would write it, the hot path stays as it is).

- Large (ms): the bytes were in the machine and we had not read them: ours (busy, asleep or off the CPU).
- Small (≈ 20 µs) on an old print: they reached the machine late: the network or the exchange.
- Its limit: the kernel gives one stamp for a read, that of its last bytes. A large value is sure; a small one on a lump of
  several segments does not clear us of the first segments' wait. A lost segment that holds what came after it shows as late
  arrival.

## The second fill, 2.01.2027 04:33:46 UTC (MAGMAUSDT long, 6 coins, build 0ce6b0f88; measured, one lot)

Signal print 1798864426797, heard and sent 2.4 ms later (`sends-2027-01-02.tsv`, `rows-`, `own-stops-`).

| ms from the signal print | what |
|---:|---|
| -9 … 0 | 1 146 raw prints of the coin: a crowd |
| +3 … +9 | 43 600 coins sold below our price 3.26692: our order was not in the book |
| +8, +11 | the two own stops accepted (`new_ms`) |
| +17 | the next prints at and below our price; filled |
| +441 | a third sold at 3.3486 (+2.5 %), its stop taken off |
| +17 080 | the rest sold at 3.33756 by the colour, its stop taken off |

So the entry stood in the book between 9 and 17 ms after the signal: the crowd's door of the count is 11. The price was the same as
without a wait. +0.4376 $ at the fees of the count. The same hour BTWUSDT long (04:35:35 UTC) was not filled in its second of life.
