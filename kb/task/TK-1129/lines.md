# TK-1129: one line with every coin, or several lines with a share each

Owner: «Надо просчитать риски роста бекпрешура и других метрик расширяющих ртт и как их либо избежать либо частично нивелировать хотяб» ·
«Нужно ойенить рынок и поведение сервера и биржи в реале» · «А у нас такое случилось потому что мы слушаем биткоин тоже?» ·
«Или это даже если биткоина в пуле не было случилось».

The case (1 January 2027, 12:47:22 UTC, Tokyo, two lines of 833 coins): first copies late 2.5 / 65.6 / 87.4 ms at 50 / 90 / 99.

Public history, by contract (the coordinator's count, 1 January 2027). The bot's pool is 515 crypto perpetuals in USDT; 322 of 837
contracts are outside it.

| | all trades | outside the pool | the seven big coins | the other coins of the pool |
|---|---|---|---|---|
| a usual day | 139.5 M | 13.1 % | 9.8 % | 77.1 % |
| 12:47:22 - 12:47:25, 150 busiest contracts | 38 802 | 8 489 (22 %) | 16 478 (42 %) | 13 835 (36 %) |

So a line with the traded coins only (WT) loses about a fifth of the burst; with the seven on their own line (WB) 36 % stays on the
line of the coins that give orders.

## 1. The probe

`bot/live/src/bin/lines-probe.rs`, no key, no order; `bot/live/probe.sh build | run` on srv. Every line subscribes to raw trades
with kernel arrival stamps; the addresses of `fstream.binance.com` (8 to 16 seen) are dealt in turn.

The pool changed during the work (В-409, «надо очевидно отсеить биткоин эфир и все то что не двигается никогда и в топе объема
висит»): 33 large coins out, the bot listens to 482 (`alpha_bot::types::LEFT_OUT`). So there are two runs:

| run | set | lines | coins |
|---|---|---|---|
| 1 (13:02 UTC) | W1, W2; S4, S8 | 1, 1; 4, 8 | all 833, dealt busiest first to the lightest line |
| | WT; WB | 1; 2 | the 515 then traded; those without BTC ETH SOL XRP DOGE BNB HYPE, and those seven |
| 2 (after it) | W1, W2; S4, S8 | 1, 1; 4, 8 | the 482 the bot listens to |
| | ALL | 1 | every contract, as the bot was before |

A row a second (the exchange's second of `T`) for each line, each split set joined, and the pairs `W1+W2`, `S4+S8` (each print by the
copy that came first): prints, bytes, lateness 50 / 90 / 99 / max of all, BTC, quiet coins (no print for 100 ms on that line) and
«ours» (traded; in run 1 without the seven: the same prints in every set), `E - T` (inside the exchange, before any line), and from
`TCP_INFO` the out-of-order segments, segments and receive window. Lateness = kernel stamp + clock offset - `T`.

`lines-probe read FILE` says: the burst seconds' p50 / p99 on the full list beside the line without the never-traded contracts, and
of the same prints on both; for the busiest seconds (1 of 100 by the full list's prints) each set's p50, p99 and worst print; and
the seconds in which W1 (mirrored, W2) is 10 ms or more over its usual (the median of its p50), with what every set had in the same
seconds, each against its own usual (a longer road of one address is not lateness).

**What it does not see:** the sender's retransmits as such (the receiver has only out-of-order segments); the bot's own threads;
a line of the probe may stand on a door of the exchange the bot's line does not.

**Load it adds:** about 4 copies of the full feed at most beside whatever else listens (ALL is one; W1, W2, S4, S8 a copy of the
482 each). CPU: item 2.

## 2. The run

Binary `srv:/data/tk1129-lines/bin/lines-probe` (md5 `233bdfb72eaf6833741aa14d82b6810a`, the sets of run 2, built on srv; the same glibc as Tokyo).
srv run: unit `tk1129-lines`, cores 3-4, 60 min from 13:02 UTC, 1 January 2027, `/data/tk1129-lines/20270101-1302.csv`.

Measured on srv in the first minutes: 11.0 % of a core, 24 MB of memory, 16 addresses; 515 traded contracts of 833. The long road (REST round trip 270 ms) already cuts lines: «TLS closed by the other end» on W1 once and WT twice in the
first half minute after the start, WT 3 - 9 s late before that in the two-minute try. Read in item 3, not here.

Beside the live bot in Tokyo:

```
systemd-run --collect --unit=lines-probe -p AllowedCPUs=0 -p CPUWeight=20 -p MemoryMax=200M \
    /root/lines-probe run --out /root/lines.csv --minutes 60
```

Stop: `systemctl stop lines-probe`. The CSV: about 12 MB an hour (estimate). It adds at most about 4 copies of the feed: under 1 MB/s in a
usual minute and at most 70 Mbit/s in a burst like 12:47 (estimate from one copy's payload); the machine is a `t3a.micro`, its processor and
network credits are shared with the bot.

## 4 (a). The bot no longer listens to what its rules never trade

Owner: «Ну то есть дохуя лишнего слушает и из за этого в тч бекпреша был». Commit `edb13d63d`: the connections ask only for crypto
perpetuals in USDT (515 of 837; `slow::heard`). The coin table and every index still hold all contracts, so nothing else moves; a new
listing replaces the connections only when a traded coin was added. Takes effect when the bot is started on a new binary.

What else used those prints:

| | before → now |
|---|---|
| sends, fills, exits of our coins | the same rows to the byte on a tape with and without another contract's prints (`the_contracts_we_never_trade_change_nothing_of_ours`) |
| dry run only: time a clock act is written | when no traded coin prints, later: 154 ms on the one-coin tape (same ms, price, quantity). With 515 coins one prints every millisecond or so (not measured). The live bot's clock does not run by prints |
| steps, past minutes | from REST and the archive: nothing |
| «silent» / «deaf», 1 s silence (16A.13) | count any print: 515 coins are as unlikely to be all silent |
| clock's quickest print | the minimum of a minute over about 87 % of the prints (a usual day): the same or later; by how much is not measured |
| minute row (`minutes-*.tsv`) | `prints` lower by 13 % on a usual day, 22 % in a burst like 12:47; delay percentiles and the other figures are of traded coins only |
| census row | counts the 515 only (else some 320 would stand for ever as «no print») |
| the day's record | no longer holds those contracts' prints; the public archive has them |

## 3. Results (1 January 2027; measured)

Late = kernel stamp + clock offset − `T`, ms.

**Run 1, Tokyo, 3 562 s, the busiest 1 % of seconds (36 s, ALL ≥ 8 119 prints), p50 / p99** (`lines-probe read`; the lines stand on
different addresses):

| set | p50 / p99 |
|---|---|
| ALL, 833 coins on one line | 2.31 / 11.31 |
| W1, the 482 ours | 2.73 / 25.12 |
| W2, the same | 3.98 / 43.47 |
| S4 / S8, ours split | 2.60 / 35.05 · 2.53 / 34.35 |
| W1+W2 | 2.53 / 25.12 |
| S4+S8 | 2.31 / 24.66 |

**Run 2, srv** (the coordinator's reading): splitting is no better; a second line helps.

**Run 3, Tokyo, the same three addresses pairwise, 2 363 s** (`/root/lines3.csv`; A = all 833, B = the 482; seconds over 16 ms for the
prints of our coins):

| | A1 A2 A3 | B1 B2 B3 | A1+A2 | B1+B2 | A1+B2 |
|---|---|---|---|---|---|
| p90 of the second over 16 ms | 3 5 6 | 8 9 7 | 3 | 7 | 3 |
| p99 of the second over 16 ms | 8 12 13 | 18 15 11 | 8 | 11 | 8 |

| | A1 : B1 | A2 : B2 | A3 : B3 | pairs |
|---|---|---|---|---|
| seconds over 16 ms (p99) in which each was the quicker | 17 : 1 | 11 : 4 | 3 : 11 | 9 : 2 |

| the largest burst (19 015 prints a second), p99 | A1+A2 71 | B1+B2 95 | B2 130 |
|---|---|---|---|

Calm (p50 under 3 ms): ours (B) quicker by about 0.12 ms on A1, A2 and the pairs (medians of the differences 0.13, 0.23, −0.01,
0.13). Of the 22 seconds in which any of the six lines was over 16 ms at p99, A1 was at or under the six's median in all 22 and
the quickest of six in 13; the coordinator's «quickest in 21 of 22» is not reproduced by this rule.

**Reading:** hearing fewer coins gives no gain and may cost in a burst. A1's lead may be its connection or the order of
connecting; not parted.

## 4. The line log (`lines-DATE.tsv`) and `lines full+ours`

A row a line and second (the exchange's second in which it was heard), nothing for an idle second: `prints` heard, `first` (of ours,
this line's copy came first) and its share, `bytes` read, lateness 50 / 90 / 99 / max, kernel stamp → our read 50 / 99 / max (µs),
the address, `reconnects`, `ooo` (out-of-order segments since the last row) and `rcv_space` from `TCP_INFO`. The percentiles are
within 6 % (16 buckets to a doubling). A second ends with the first thread's turn, so a print read in that turn may stand in the
second before. The longest silence of § 6 of `queues.md` and the 10 ms tick are not built (the tick would cost the first thread).
Size, two lines: about 16 MB a day (model: 172 800 rows of about 95 bytes).

Settings: `lines ours` (absent: the same) or `lines full+ours` — the first connection asks for every contract of the table, the others
for ours; prints of the rest (and of a coin left out once it holds nothing) are counted in the line's row and dropped before the core.

**A late second of a trade, how to read it:**
1. Take the send's second from `sends-DATE.tsv`; find the same and the two seconds before it in `lines-DATE.tsv`.
2. One line late, the other not: that connection or its address (compare `address`, `reconnects`, `ooo`); the first copy covers it.
3. Both late, `sock_p99_us` small: the prints were old when they reached the machine — the exchange or the road, not us.
4. `sock_p99_us` near the lateness: they waited in our socket — our own thread or core (`minutes-DATE.tsv`, `own`).
5. `ooo` above 0 or `rcv_space` fallen: a lost segment or a full window held what came after; `prints` far over usual: a burst.

## 5. `lines split 2 | 4 [+ours]`: our coins parted by load, each group on two connections

Owner: «Глянь сколько всего мы лишнего слушаем и сколько сделок поверх целевых мы собрали в момент супер бекпрешура на 66мс» ·
«Ну то есть дохуя лишнего слушае и из за этого в тч бекпреша был» · «Надо просчитать риски роста бекпрешура и других метрик
расширяющих ртт и как их либо избежать либо частично нивелировать хотяб».

**Why** (measured on the live machine, night of 1 - 2 January 2027, build `fab8f4f72`, `lines full+ours`, `lines-2027-01-01.tsv`;
the coordinator's reading): seconds in which the worse line is over 16 ms at the middle:

| prints a second on `full` | seconds | late on `full`, ms | late on `ours`, ms |
|---|---|---|---|
| under 15 000 | | 37 | 27 (no gain) |
| 15 000 - 30 000 | 38 | 216 | 117 |
| over 30 000 | 15 | 185 | 132 |

`ours` was the quicker in 44 of 53. Sockets were read in time (`sock` p99 under 0.3 ms), no segment out of order in the log,
Amazon's allowance counters did not move in the storm of 22:42:56 UTC. So lateness grows with a connection's own bytes; the probe
of § 3 (bursts up to 19 thousand) did not meet such seconds.

**The setting** (`lines ours` or absent and `lines full+ours` are as before): `lines split N`, N = 2 or 4, makes 2 N connections
(`--conns` is not read) and no `full` line. Lines `2 g` and `2 g + 1` carry group `g`, on two different addresses of the name.

- **The groups:** our coins by their trades in the exchange's last 24 h (`/fapi/v1/ticker/24hr`, `count`, one request at the
  start; a failed request stops the start), the busiest first, each to the group with the least so far (then the fewest coins,
  the lowest number). The dealing is printed and written to `DIR/groups.tsv` anew at each start. A new listing goes to the
  lightest group. A coin left out now has its group for when it wakes.
- **Prints:** the first copy wins; ids and holes per coin as before. A lost line is renewed alone while its twin goes on. A change
  of the list renews only the two lines of the group that changed.
- **Both lines of a group gone:** its coins may not send (the same mark as a missing id), `alarm  group g: both lines gone` in the events
  log, on stderr and on the owner's page. The other groups go on. When one line stands again they are open, and a coin whose ids jumped is shut by its gap and, not
  filled in 2 s, blind for a warm-up, as after any lost print.
- **Entries «news over 16 ms late»:** judged per print by the first copy's age, as before; no line's state enters it.
- **Silence:** 15 s per line (that line alone is replaced); 5 s on all lines = deaf. The core's 1 s rule (16A.13: sell all) needs
  silence of every coin, so one dead group does not set it off: its open lots keep their stops at the exchange and hear no print
  until a line stands. **Often the lot is sold all the same:** the 0.25 s bars repeat the last close, the histogram turns by itself and
  the colour exit sells (the verifier's model of 5 770 held lots: 42 %, half of them within 11 s; 58 % are held until a line stands).
- **A split only with `own_stop limit` or `market`:** with `own_stop off` a price past the stop is sold after 17.8 s instead of 104 ms
  (made exchange), worse than today, where two dead lines sell all after 1 s.
- **How long a group is shut:** 0.95 - 1.03 s when both sockets are killed (four times, the public feed from srv). When two lines
  stand and say nothing, 14.8 s pass **before** it is shut: nothing tells of it, its coins are open and hear no print. The longest
  time shut, by reading the code, is some 40 s a round, when two addresses do not answer. After it each coin that lost a print is
  blind for 1 040 s (65 coins after one cut of a half).
- **With `own_stop`:** a dead group's lots keep their stops resting on the exchange, which needs no line of ours; nothing is
  sold by the silence rule; after a line returns the lot is led on and its stops come off with the trade
  (`a_dead_group_keeps_its_stops_on_the_exchange_and_its_lot_is_led_on_after`, `tests/join.rs`).
- **A group opens when a line is handed over, before its first print.** A coin that lost prints is not yet marked then, and
  nothing can be sent on it in between: an entry comes from a print of the coin, and what was judged by the clock before the cut
  is over 16 ms old (refused `late`). Its first print shows the jump of ids and shuts it before that print is judged.

**What the `full` line gave beside its log rows.** Its prints outside our coins were dropped on the first thread before anything
else, so nothing but `lines-DATE.tsv` ever saw them:

| what | where it comes from under a split |
|---|---|
| the day's own count of price steps | the disk thread, from the first copy of each of our prints, whichever line brought it |
| the clock's gate (the quickest print of the minute, the guard of entries) | the same first copies; the safety program reads no prints |
| the living list of left-out coins | its file and the REST prices of the sleeping coins every 10 s; no line |
| lost: `prints` and `bytes` of the contracts outside our coins | nowhere; for the market's whole flow use the public archive |

**The log:** `listen` reads `g0` … `g3` and, under `+ours`, `ours`; `first_share` of a group's line is within the group.

**`lines split 2+ours | 4+ours`** (a third copy beside the split): the `2 N` group connections as above, and one more that carries
all our coins, named `ours` in `lines-DATE.tsv`. The first copy of a print wins over all of them. It changes two things above:

- **A group is not shut while `ours` stands.** With both its own lines gone its coins stay open and their prints come by `ours`:
  no alarm, a plain line `group g  both its own lines are gone: its coins are open on the line ours`. It is shut, with the alarm
  and the times above, only when `ours` is gone too; a pair that stands and says nothing leaves nobody deaf.
- **`first_share`:** for a group's line it is among the three copies, the two lines of the group and what `ours` brought first for
  its coins; the `ours` row's is of all lines' first copies.

Bytes in a storm, by the verifier's `ours` = 0.48 of `full`: 3 x 0.48 = 1.44 of `full`, against today's 1.48 (`full+ours`).
Without `+ours` nothing is changed.

**Reading rule for the first storms (set before them; rewritten after the verifier's reading, no split second seen yet).** The first
text held the middle second of a split against 117 and 132 ms, which are means, and would have called tonight's unsplit lines a gain
(104 ms). `first` summed over the lines is 0.46 of what `full` counted (0.36 - 0.60 for eight seconds of ten).

- A second counts by `first` summed over all lines. Tonight without a split (`ours`), the middle second's `late_p50_ms`:
  7 000 - 15 000 a second: 52 seconds, middle 27, mean 74 ms; over 15 000: 19 seconds, middle 104, mean 137 ms.
- **The unit is a storm** (seconds less than 60 s apart), not a second: tonight's 10 storms have middles of 2 - 102 ms, so two or three
  storms decide nothing against tonight's numbers.
- **No word on the gain from split storms alone.** srv is no control: with no split on either side Tokyo's excess was the smaller
  in 11 of 11 storms, by 56 ms in the middle (the verifier's count). The ground for the split is the pair of one machine and one
  second, tonight's `full` and `ours`: half the bytes were quicker in 11 of 14 storms, 18 ms in the middle.
- **The control (`+ours`):** an `ours` line beside the split in the same process. Each storm gives one pair: the late middle of that
  line against the groups' lines, each less its own usual, **one line against one line, not the quicker of two**. The split pays
  if it is the quicker in at least 8 of the first 10 storms and the middle difference is 10 ms or more. Fewer than 10 storms: no
  word.
- **Which line is the one** (fixed by the verifier before the first storm): lines 0 and 2 against line 4, the two weighed by their
  `prints` of that second; then the same with lines 1 and 3. **Both must pass.** A storm second has `first` summed over the five
  lines of 7 000 or more. A line's usual is its middle `late_p50_ms` in that day's seconds with `first` under 1 500.
- **The blank inside the same file:** line 0 against line 1, and line 2 against line 3, by the same count. They ask for the same
  names, so if they too part by 8 of 10 and 10 ms, it is the address and not the bytes, and there is no word.
- The reading names the heavier group (`bytes` of `g0` against `g1`): dealing by 24 h trades need not be even inside a storm.
- No gain = the bytes of one connection are not what is late; the next look is the exchange's side (`E - T`), `ooo` and `rcv_space`.

**Cost (srv in Germany, 2 January 2027; measured, on a busy shared machine).**

The road bench (`bot/live/tests/road.rs`, [road.md](road.md); two connections carry the print, the rest are the other groups'
idle lines: 4 sockets = split 2, 8 = split 4), round 1, p50 µs from the kernel's stamp to the order written, the load average at
the block's start in brackets:

| sockets | lone print | 1st of a burst of 500 | last of it |
|---|---|---|---|
| 2 (as now) | 192 (20) | 319 (11) | 997 (12) |
| 4 | 177 (15) | 228 (27) | 949 (28) |
| 8 | 208 (28) | 209 (27) | 1 132 (27) |

No cost shows over the noise; load 11 - 28 on 8 cores, so it does not show that there is none.

The built program on the exchange's public feed (dry, `--feed-only`, 5 minutes each, one after another):

| | `ours` | `split 2` | `split 4` |
|---|---|---|---|
| news late p50 / 90 / 99, ms (the long road from Germany) | 118 / 125 / 380 | 117 / 121 / 191 | 119 / 126 / 320 |
| first thread, share of a core | 0.075 | 0.108 | 0.141 |
| resident memory at 4 min, MB | 77 | 79 | 85 |
| prints, missing ids | 549 218, 0 | 508 293, 0 | 523 232, 0 |

Nothing is allocated on the first thread after the start (`tests/no_alloc.rs`, a split's turn); a lost connection's error
allocates its words, with a split or without.

**`split 2+ours` beside `full+ours`** (the same srv, 2 January 2027; measured). Road bench, three rounds, the two shapes in turn
(`full+ours`: two feeds say the print; `split 2+ours`: three, and two idle lines), the middle of the three p50 in µs, load
average 12 - 29:

| | lone print | 1st of a burst of 500 | last of it |
|---|---|---|---|
| `full+ours` | 172 | 199 | 962 |
| `split 2+ours` | 164 | 229 | 888 |

The built program, dry, the two settings side by side for the same five minutes (load 10 - 18):

| | `full+ours` | `split 2+ours` |
|---|---|---|
| news late p50 / 90 / 99, ms | 117 / 119 / 134 | 116 / 119 / 154 |
| first thread, share of a core | 0.076 | 0.108 |
| resident memory at 4 min, MB | 75 | 80 |
| prints, missing ids | 388 982, 0 | 387 982, 0 |
| longest inside the first thread, ms (one print) | 13 | 233 |

**The 233 ms is the road, not the program** (the verifier): over the five runs 96 line-seconds have a print over 100 ms in the
socket and all 96 have segments out of order (`ooo` above 0); a segment lost between Japan and Germany holds all behind it for one
more round trip. Tokyo's longest in 914 minutes is 52 ms. What the third copy does cost: `inside_p50_us` 1.05 - 1.15 and
`inside_p99_us` 1.15 - 1.93 (middle 1.7) of `full+ours`, microseconds against the 16 ms of a refused entry.
Of the prints that were first, the `ours` line brought 11 % (it is read last
in each turn); its late time is stamped by the kernel and does not depend on that order.

**The cost inside on the Tokyo machine is NOT measured.** It is read there from `minutes-DATE.tsv` (`inside_p50_us`,
`inside_p99_us`) in the first 10 minutes after switching on, beside the minutes before. The way back: `lines full+ours` and one
restart.

## 6. `lines_pick N`: a place is given to the quickest of N connections

Owner: «раз мы делаем супер бота то давай выжимать максимум» · «Больше всего беспокоит очередь на вход и выход конечно» · «3 - да мощности пока не наращиваем». Measured ground: [addresses.md](addresses.md). Setting `lines_pick 0` - 24; absent = 0 = as before.

- Lines are made as before, with every coin, so the warm-up is the same. Then `N` candidates with the ten busy coins (those in the pool) are timed 2 min beside the standing lines (kernel stamps); a place moves only to a candidate that lowers the mean lag of its coins' first copy by over 0.05 ms.
- A move: the new line is subscribed, read beside the old one 3 s, then the old one is dropped. No print can fall between; a new line that dies on the way changes nothing.
- Any line made anew (loss, another list of names, age) comes back at once as before; a choice among 4 follows, 5 min or more after the last. Two lines of the same coins are never given one address. Off the first thread except writing down the ten coins' copies during the 2 min (no allocation). With `N` = 0 the old address rule stands, its flaw too.
- Record (`events-DATE.tsv`, kind `pick`): each line's and candidate's address, mean lag, first share; which line moves.
- **Not measured:** a standing line carries hundreds of coins, a candidate ten, so the comparison leans to the candidate; the load's own share of the lag is unknown.
- **See in the first hour:** `pick` lines with «moves to candidate», mean of the taken one at least 0.05 ms under the middle candidate; no `Hole` or lost line around a move; `inside_p99_us`, first thread ≤ 18 %, memory ≤ 250 MB.
- **Stays or goes (pair, same machine, same second):** in `lines-DATE.tsv` take each moved line and its unmoved twin of the group (same coins), seconds under 3 000 prints; after 24 h it stays if the moved line's middle `late_p50_ms` is not above its twin's in 8 of 10 moved lines (fewer than 10: pooled, 0.05 ms or more below) and missing ids are not more than before. Way back: remove the key, one restart.
