# TK-1129: the queues that widen the round trip (1.01.2027)

Texts corrected after the verifier's RETURN: `docs/research/reviews/tk1129-verifier-2027-01-01-queues.md` § 5 (recounts in
`queues-verify/`).

Owner: «Надо просчитать риски роста бекпрешура и других метрик расширяющих ртт и как их либо избежать либо частично нивелировать
хотяб» · «если от сетевой то у нас вроде бы если нет бекпрешура или чего то такого то не должно быть лагов в ртт» · «угу все
верно ничего дополнительного без согласования не берем» · on the larger machine (through the coordinator): «3 - да мощности пока
не наращиваем. Нужно ойенить рынок и поведение сервера и биржи в реале».

## Short answer

- The long lateness on our stored tape (one quiet morning, 29.12) arises **after the exchange's event stamp** and is not one
  coin's queue there. It is mostly **common to all three connections**: of the 4 573 coin-ms 50 ms+ late, 555 (12 %) were late
  on one line with the other two under 8 ms. The exchange before its connections and our machine's entrance are not parted. At
  live's sends the vendor heard mostly the coin late (7 of 12).
- 1 ms at the middle is 1 200 $ (version 4) | 2 200 $ (C) a year; the tail alone 619 | 1 254 $ (model; sends under 4 ms held at
  the 4 ms lot). The harsh case, an order that is itself late in a crowded minute and misses the winners: fall 11 - 13 %,
  -600 … -1 000 $.
- No lateness after which a lot loses was found (11 late lots, 6 of them in 10.5 s). The bot already refuses news over 16 ms
  late (16A.13, `bot/src/main_loop.rs:794`); nothing more is worth building as a price cure.
- Free now: the two price lines on two different addresses, a larger kernel receive buffer, the live log per line and second.
  Splitting coins over lines is the next candidate; the other executor's probe decides it.

## 1. The map: from a trade to our order resting

| queue | what makes it grow | counter (have / could have) | ms | source (measured unless said) |
|---|---|---|---|---|
| exchange: trade → event stamp (`E - T`) | matching / publishing load | `E - T` per print | 0 at 50, 1 at 90 and 99; at the vendor's late sends 1 at 50, 19 at 90 (16 ms+, n 7) | tapes 29.12; vendor raw minutes |
| exchange: connection writer and its TCP window | bytes a connection in a burst; a loss cuts the window | per line per second: lateness, bytes; our `rcv_ooopack`; **its window we cannot read** | late 8+ ms: 18 after `E` at 50, 93 at 90 | § 2 |
| exchange: one coin's own queue | that coin's blow | later trades of other coins heard first | not found on 29.12: 15 of 22 123 late coin-ms; at the vendor's late sends 7 of 12 | § 2 |
| line (path), head of line | loss or reorder; one lost segment holds the connection until resent | `TCPOFOQueue`, out of order (live: +36 segments at 12:47:18 - 22) | ≈ 1 round trip a loss; ≥ 200 if the last segment is lost (Linux's least timeout, not measured) | live (coordinator); guess |
| Amazon's limiter | bytes over 0.064 Gbit/s once burst credits are out (burst 5); packets (limit unpublished) | `ethtool -S`: `bw_in_allowance_exceeded`, `pps_allowance_exceeded` (recorder) | queues or drops: not measured; 0 new at 12:47 | [AWS](https://docs.aws.amazon.com/ec2/latest/instancetypes/gp.html); § 2 |
| kernel receive buffer | our thread not reading; window starts at 128 KB | zero window told, `Recv-Q`, stamp → read | 0 unless full; told 3 times since boot | live (coordinator) |
| interrupts, shared host | other guests (steal 74 s in 2.5 h), few cores | steal, softnet drops | tail only: 4 - 8 spikes seen on srv under load | `road.md` |
| our first thread (parse, core) | prints a turn | stamp → read | live 12:47: 0.35 at 99, 3.5 worst; 500-print burst 0.14 / 0.22 / 0.83 (1st / 100th / 500th) | live; `road.md` |
| our hands → order write | checks, sealing, the write | the bot's stage stamps | ≈ 0.05 at 50 | `road.md` |
| order line (TCP) | loss; a busy core | resends (live: 66 segments), answer time | one way 0.37 in bursts, 0.6 quiet; round trip 0.81 vs 0.72 inside the feed's late spans (n 166) | 29.12 probe |
| exchange's gate and engine | load; limits 300 orders / 10 s, 1 200 / min per account | send → `updateTime`, `-1008`, `rateLimits` | 0.12 at 50, 0.56 at 90, 5 at 99 (n 60, quiet) | `delay-tail.md` |
| clock | our clock off | chrony offset, `-1021` | 0.1; a wrong clock refuses orders, it does not delay them | `delay-tail.md` |

## 2. Whose queue

**Our tapes, 29.12** (`alpha-look queues tapes`, output `queues/tapes.txt`): 3 connections to 3 different addresses of the
exchange, one t3.micro, each with all 174 coins, 1.44 h, 4.71 - 4.73 M prints a line. One TCP stream keeps the order of the
writes, so a late print that another coin's later trade (3 ms+) beat to us was still unsent then: that coin's own queue.

| late coin-ms, the lines pooled | n | other coin beat it | stream stood, later trades behind | nothing to compare | same-ms trades of other coins late too |
|---|---|---|---|---|---|
| 8 ms+ | 52 822 | 0 % | 97 % | 3 % | 97 % |
| 8 ms+, 300+ prints of the coin in 24 ms | 3 011 | 0 % | 97 % | 3 % | 97 % |
| 50 ms+ | 12 823 | 0 % | 100 % | 0 % | 99 % |

- **The stream drains slowly, it does not stop.** While a 50 ms+ print was out, the longest silence of its line was 4 % of that
  time at the middle (never over half); the line delivered 11.5 prints a ms (≈ 2.5 MB/s). The three lines together took up to
  5 766 prints in 10 ms at other moments.
- **Across the three lines** (a coin's ms heard on all three):

| late by | late on some line | on 1 line only | on 2 | on all 3 |
|---|---|---|---|---|
| 8 ms+ | 22 123 | 37 % | 15 % | 48 % |
| 8 ms+, 300+ prints | 1 143 | 19 % | 12 % | 70 % |
| 16 ms+ | 11 522 | 39 % | 13 % | 48 % |
| 50 ms+ | 4 573 | 58 % | 14 % | 28 % |

  Late on one line only is a matter of the threshold: of the 2 644 at 50 ms+ another line was 8 ms+ late in 2 089, and 2 489
  are one line, mostly 20 s at 08:07. The three lines fall silent together (85 silences of 15 ms+). A connection's own queue is
  seen at 08:07:07 (4 / 95 / 4 ms) and at 07:32:02, where the exchange reset line b at 531 ms.
- **Load:** the share of 8 ms+ by the prints (all lines) of the trade's own 10 ms: 0.2 % (under 15), 0.3 % (to 81), 2.6 %
  (to 282), 13.3 % (to 835), 28 % (more).
- **Minutes** (the first of three copies): 99 % of a minute's prints under 5.2 ms at the middle minute, under 16 in 9 minutes of
  10, worst 83 (07:42 UTC: 1.8 / 8.8 / 83 at 50 / 90 / 99, 69 403 prints).

**The vendor's recorder at live's sends, 2 - 10 November** (`queues sends`, `queues/sends.txt`, `sends.tsv`; their machine, their
connections unknown): 297 sends, all found. Late 5 ms+ 54, 8 ms+ 12, 16 ms+ 7. Of the 12 at 8 ms+, 7 had other coins trading
in the same ms, and in 1 of the 7 those were late too; in 7 of the 12 another coin's later trade was heard first. So at a send
the lateness was mostly that coin (or its connection), not everybody. `E - T` at these sends: 2 ms at the middle of all, 1 at
the middle of 8 ms+ (90 %: 3.9; 16 ms+: 19): most of the lateness is after the stamp, not all. The first-of-month files of
October - December and February - July are not stored (Tardis's free limit until about 5.01): their late sends are not re-read.

**The small machine's limiter.** At ≈ 216 B a print (the raw message is 167 B) the 29.12 machine took 4.7 Mbit/s on the
average, at most 58 Mbit/s over 1 s, 272 over 100 ms, ≈ 1 Gbit/s over 10 ms (1.25 MB), and at most 119 kernel stamps in 10 ms.
Baseline 64 Mbit/s, burst 5 Gbit/s. So:
- it **can** explain: a dropped or held packet on one connection when a microburst passes an unpublished packet limit, or
  shaping once credits are out (nobody read the counters on 29.12);
- it **cannot** explain: the single-line lates by shaping of the whole instance; and the live 12:47 burst, where its counters did
  not move.

**The live minute 12:47 UTC, 1.01** (the coordinator's figures; both lines on one address): first copy 2.5 / 65.6 / 87.4 ms at
50 / 90 / 99; 140 199 prints; 11.9 MB in the 4 s to 12:47:22; 36 segments out of order at 12:47:18 - 22; limiter, softnet,
resends, zero window: nothing; our first thread 0.35 ms at 99. The dry run in Germany heard 121.6 / 2 093 / 4 308 against its
usual 118 / 122 / 350; BTC 5 602 trades in the first second, ≈ 14 000 prints of the minute 65 ms+ late.

| reading | what speaks for it | what speaks against |
|---|---|---|
| the exchange's sender, before both lines | both copies late; on 29.12 28 - 70 % of late coin-ms were late on all three addresses | Germany's extra lateness is 30 times Tokyo's: a common source adds the same ms to both, so it can be at most Tokyo's part. This bounds the source, it does not name it |
| one connection too narrow (window × round trip) | Germany shows a connection queue exists on a long road; on 29.12 one of three equal lines stood 95 ms late while the others were at 4 (08:07:07), and one was reset in the largest burst; losses that cut a window were seen (36 out of order) | two equal lines fill alike, so one address cannot show it; at a healthy window it is far from full |

How long 1 MB takes (arithmetic, not a measurement; round trip 1.5 ms assumed, the feed's was not read): window 64 KB 23 ms,
14.6 KB (10 segments, as after a loss) 103 ms, 4 KB 380 ms. The live lines averaged ≈ 1.5 MB/s each over the 4 s: only a window
cut to a few segments, or a burst far sharper than its average, holds a print 65 ms.

**What parts them:**
1. per print and line, the live record: `E - T` large → before the stamp: no line cures it;
2. one line late while the other is on time → that connection (needs two addresses or, better, unequal lines);
3. a line with few coins on time while the full lines are late → the queue grows with the connection's own bytes → splitting
   cures. Few coins late alike → common source. This is the split probe (another executor's).
Stored tapes cannot do 3: every stored line carried all its coins.

## 3. The price (`alpha-rows`, `tools/p42/tk1129/queues.rows`, `queues/rows.tsv`)

1 February - 29 December 2026, one 500 $ deposit a grid, mean of four, launch brake, filled orders only. Fall % / risk-reward /
$. The 3, 4, 6 and 8 ms rows repeat the critic's (`tk1125-critic-2027-01-01-new-variant.md` § 4) to the dollar at 3, 6, 8.

| row | version 4 | C |
|---|---|---|
| all orders at 3 ms | 6.06 / 2.05 / 8 345 | 7.16 / 1.92 / 14 085 |
| **all at 4 ms** | 7.17 / 1.99 / 7 151 | 7.25 / 1.84 / 11 862 |
| **the measured tail** (model: news as measured + order's way 0.6 ms at the middle; 60 draws) | 7.50 / 1.98 / 7 025 | 7.53 / 1.84 / 11 575 |
| a net: sends under 4 ms take the 3 ms lots; **the tail alone** (those held at the 4 ms lot) | 7.69 / 1.95 / 6 532 | 7.84 / 1.81 / 10 608 |
| all at 6 ms | 8.34 / 1.89 / 5 228 | 13.52 / 1.78 / 8 301 |
| **all at 8 ms** | 10.88 / 1.77 / 3 628 | 12.45 / 1.66 / 5 341 |
| busy minutes (5+ coins send) at 8 ms (mixture) | 7.22 / 2.00 / 7 158 | 7.41 / 1.84 / 11 881 |
| **worst: busy minutes (5+), winners missed, losers filled** (a bound) | 12.74 / 2.06 / 6 535 | 11.23 / 1.90 / 11 218 |
| same, 3+ coins | 11.14 / 2.08 / 6 278 | 11.29 / 1.91 / 10 827 |

- C with every sent order holding its room, 4 ms: 7.27 / 1.84 / 11 731.
- A minute of news 16 ms+ late sends nothing: version 4 without the orders of the 5+ minutes 7.17 / 2.00 / 6 943, of the 3+
  minutes 6 791. The exits of lots open then are not priced.
- A busy minute is counted by coins that send, not by the market's prints. The 5+ minutes are 19 a year (17 by the waits version 4's row uses) with ≈ 7 % of all lots;
  taken all at 8 ms they cost nothing (+7 | +19 $): what hurts is losing the winners and keeping the losers.

## 4. An order that leaves with late news (`queues lots`, `queues/lots.txt`)

4 ms lots of 1 - 10 November by the lateness of the send's last print at the vendor's recorder; lots = a
quarter of the four grids; bps of each $ sent.

| news late | version 4: lots, $, bps | sticks: lots, $, bps |
|---|---|---|
| under 4 ms | 22, +126, +181 | 41, +19, +10 |
| 4 - 5 | 14, +53, +126 | 19, +18, +23 |
| 5 - 8 | 5, +35, +236 | 10, -7, -16 |
| 8 - 16 | 1, -5, -182 | 3, +10, +85 |
| 16+ | 1, +17, +1 065 | 6, +36, +139 |

- No class after which a lot clearly loses: 11 lots at 8 ms+ made +57 $. The numbers are too few to name any threshold, so no
  lever is registered. Stored delay rows agree: every order at 8 (above), 12 and 16 ms (`delay-tail.md`) still earns.
- **Not sending** is built: news over 16 ms late sends nothing. It would have refused 7 of these 11 lots, +52 $ (version 4:
  1 lot, +17 $). Whether 16 is the right limit these lots cannot say. The gate's refusal (`recvWindow`) is not built: it drops
  the same orders, and our hands take a -1021 as a doubt of the clock.

## 5. The cures

Gains at 50 / 90 / 99 % of prints. $ a year: by § 3; «≤ tail» = at most the tail alone, 619 | 1 254 $, plus whatever the busy
minutes lose (up to 600 … 1 000 $).

| free | queue | ms off, 50 / 90 / 99 | $ a year | risk | effort |
|---|---|---|---|---|---|
| **two price lines on two addresses** (the bot today takes the name's first for both) | connection, exchange's front, path | 29.12, first of two on 3 addresses vs one line, all prints: 0.04 / 0.07 / 2.8; 300+: 0.06 / 2.6 / 16. Against two lines on one address: **not measured** | ≤ 619 \| 1 254 $ | covers a reset line; does not cure the common silences | pick the address per slot in `bot/net` |
| coins split over more lines (or each half on two lines) | the connection's writer and window | **not measurable on stored tapes.** For: on 29.12 one of three equal lines stood 95 ms late while the others were at 4 (08:07:07), and one was reset in the largest burst. Against: 70 % of 300+ lates on all three (equal lines fill alike, so it does not deny the cure) | ≤ 619 \| 1 254 $ | more connections, more to lose and renew | the other executor's probe first |
| larger kernel receive buffer (`tcp_rmem` default) | our receive buffer | 0 / 0 / 0 outside full-buffer moments (3 since boot) | not priced, ≈ 0 | memory on a 943 MB machine: 4 MB a line is nothing | one `sysctl` line, before the connections open |
| interrupts and the spinning thread on different cores | interrupts, scheduling | tens of µs at most at 99 (our p99 is 0.35 ms) | ≈ 0 | t3a: a held core spends credits, no `--spin` (`kb/machine/tokyo.md`) | not worth it on 2 shared cores |
| pings, keep-warm of the order line | order line's reconnect | 0 while it stays open | ≈ 0 | counts against limits | none needed beyond what the hands do |
| not sending late-news orders / refusal at the gate | none (drops the order) | 0 | built at 16 ms (16A.13); a tighter limit or the gate: not built | misses winners | — |

| owner's money (listed, **not planned**: «мощности пока не наращиваем») | buys | ms off | $ a month |
|---|---|---|---|
| c7i.large / c6in.large | dedicated cores' share, higher baseline bandwidth, no credits | our own 50 µs → 20 - 35 µs, tail spikes (estimate); nothing at the exchange | 82 / 104 |
| c7i.xlarge | two cores to spare for isolation | as above, steadier tail (estimate) | 164 |

## 6. Order of work

1. **Now** (the bot's executor, no owner's word needed): the two price lines on two addresses; `tcp_rmem`; the log below.
2. **Before the trial day:** the split probe (another executor's) through at least one burst.
3. **After it:** split coins if the few-coin line stays on time while the full ones are late.
4. **Not built:** a tighter limit than 16 ms, the gate's refusal; anything that needs money.

**What the live log must write** (the trial day settles § 2 by it):
- per line per second: UTC second, line, remote address, prints, bytes read, prints this line brought first, lateness (kernel
  stamp − `T`) at 50 / 90 / 99 / most, `E - T` at 99, prints late 8+ and 50+ ms, prints older than the newest `T` already heard
  by 3 ms+ (overtaking), longest silence ms, stamp → read at 99 ms, `Recv-Q` most;
- per line per second, from `TCP_INFO`: `rcv_space`, `rcv_rtt`, `rcv_ooopack`, `data_segs_in`, and the reconnects;
- per second for the machine: `bw_in_allowance_exceeded`, `pps_allowance_exceeded`, softnet drops, steal (the recorder has
  them);
- per print and line, kept for the seconds whose lateness at 99 % passed 20 ms: coin, `T`, `E`, kernel stamp, line. Without the
  second copy's stamp the parting of § 2 cannot be done;
- each line's silences of 15 ms+ (start, end); a tick of our own every 10 ms and its longest gap a second (a stolen processor:
  steal and softnet by the second cannot see 15 - 60 ms);
- an order-line request in flight during a silence (the network card works, the feed does not);
- each reset with the lateness before it;
- per order: `T` of the print that called it, our send stamp, the answer's `updateTime` and arrival.

## Not checked

- One quiet morning of our own tape (29.12); no 5 % blow was looked for in it. The vendor is another machine.
- The exchange's side of any connection (its window, its writer) is never seen; «writer or window» is not parted.
- `E` is taken as the exchange's stamp at event creation; where in its chain it is set is not documented.
- After a loss the kernel keeps each segment's own arrival stamp, so a hole's later data may look on time: head-of-line
  blocking can be longer than the stamps say.
- § 3 rows count filled orders; § 4 is 9 days.

## How

`tools/p42/tk1129/queues.sh` (srv): `build fetch tapes sends raw lots rows`; readers `looks/src/queues/` (9 tests + 1), the
`busy=` key of `alpha-rows` (`looks/lots/src/roads.rs`, 1 test). Each tape read once a pass: tapes 34 s, sends 3 min, lots 3 min,
rows 4 min. Outputs in `queues/`.

## State and Next (1.01, the executor stopped at its context limit)

Done: the count above; the verifier's 12 texts (b599b7a7f). Not started: the two items of the brief that followed the RETURN.

- **Next A, an open lot on late news** (the brief: exits alone 16 / 65 / 250 / 1 000 ms late in the 5+ and 3+ minutes and
  always; version 4 and C, 1.02 - 31.12; fall, risk / reward, $, worst lot; cures: nothing, a resting stop at the lot's own
  stop when the line's news is over N ms late for M ms, sell at once). Seen while counting above, not checked further: the
  `alpha-rows` tables hold one exit time and price a lot (limit and market), no later price, so a later exit needs the walk
  of the stored lots (`tools/p42/tk1125/delay-tail/`, walks with sales at 0 / 4 / 8 / 16 ms and the silent robot's
  1 / 10 / 60 s; lots and books: `delay-tail.md` «Where the real 7 ms lots lie»). The `busy=` key (`looks/lots/src/roads.rs`)
  picks the crowded minutes. Tables of 29 - 31.12: `/tmp/tk1125-rl/tables` (to 29.12), `/dev/shm/tk1125-day31/rows/tables`
  (4 ms, to 31.12).
- **Next B, the line log of the bot** on its own branch `t3/tk1129-line-log` from `t3/tk1129-quiet` (do not push to that
  one): the list of § 6, a 10 ms tick, written by the slow thread, nothing new on the hot path; the bench before and after as
  in `road.md`. Places: `bot/live/src/engine.rs` (links, `heard_ns`), `slow.rs` (the slow thread), `disk.rs` (writes),
  `bot/net/src/conn.rs` (`poll`, kernel stamps). Not for tonight's restart.
