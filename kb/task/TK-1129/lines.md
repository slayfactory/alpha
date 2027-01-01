# TK-1129: one line with every coin, or several lines with a share each

Owner: «Надо просчитать риски роста бекпрешура и других метрик расширяющих ртт и как их либо избежать либо частично нивелировать хотяб» ·
«Нужно ойенить рынок и поведение сервера и биржи в реале» · «А у нас такое случилось потому что мы слушаем биткоин тоже?» ·
«Или это даже если биткоина в пуле не было случилось».

The case (1 January 2027, 12:47:22 UTC, Tokyo, two lines of 833 coins): first copies late 2.5 / 65.6 / 87.4 ms at 50 / 90 / 99.

## 1. The probe

`bot/live/src/bin/lines-probe.rs`, no key, no order; `bot/live/probe.sh build | run` on srv. 17 lines at once, each subscribed to
raw trades, kernel arrival stamps, 8 addresses of `fstream.binance.com` dealt in turn:

| set | lines | coins |
|---|---|---|
| W1, W2 | 1 each | all, on two addresses |
| S4, S8 | 4, 8 | all, dealt busiest first to the lightest line: BTC, ETH, SOL .. apart |
| WT | 1 | only the contracts our rules trade |
| WB | 2 | the traded ones without BTC ETH SOL XRP DOGE BNB HYPE on one, those seven on the other |

A row a second (the exchange's second of `T`) for each line, each split set joined, and the pairs `W1+W2`, `S4+S8` (each print by the
copy that came first): prints, bytes, lateness 50 / 90 / 99 / max of all, BTC, quiet coins (no print for 100 ms on that line) and
«ours» (traded without the seven: the same prints in every set), `E - T` (inside the exchange, before any line), and from
`TCP_INFO` the out-of-order segments, segments and receive window. Lateness = kernel stamp + clock offset - `T`.

`lines-probe read FILE`: the seconds in which W1 (and, mirrored, W2) is 10 ms or more over its usual (the median of its p50), and what
every set had in the same seconds, each against its own usual (a longer road of one address is not lateness).

**What it does not see:** the sender's retransmits as such (the receiver has only out-of-order segments); the bot's own threads;
a line of the probe may stand on a door of the exchange the bot's line does not.

**Load it adds:** about 5.7 copies of the feed beside whatever else listens (W1, W2, S4, S8 are a whole copy each; WT and WB the
traded share). CPU and Mbit/s: item 2.
