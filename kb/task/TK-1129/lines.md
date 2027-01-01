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

## Next (state at 13:42 UTC, 1 January 2027)

- Runs on srv: run 1 (old sets) `/data/tk1129-lines/20270101-1302.csv`, ends about 14:02; run 2 (the 482 sets) starts by itself
  (unit `tk1129-lines-next`), file `/data/tk1129-lines/<start>.csv`, ends about 15:05.
- After both: `ssh srv /data/tk1129-lines/bin/lines-probe read <file>` for each; item 3 of the brief = its first lines and the table of
  the busiest seconds, into this page. Then item 4 (b, the form of split lines) from those figures; item 5 only if splitting pays.
- Tokyo: not started by this task; the command is in section 2, the binary is the one of run 2.
