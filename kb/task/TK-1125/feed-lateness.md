# TK-1125: how late a print of Binance futures reaches Tokyo (a measurement without a server, 26.12.2026)

Owner: «или улучшить что то что ты щас сказал бесплатно» · «и 4мс даже длинная задержка для колокации». Not verified yet, no word.

**In the millisecond of our sends a print reaches a recorder in Tokyo 2.7 ms after its exchange time at the middle, 3.6 at 75 of 100, 5.5 at 90. In 17 of 100 sends the news alone takes longer than the 4 ms the model gives to news and order together.** So 4 ms in all is the optimistic edge for such a place. The way of the order is not in these files; were it 1.5 - 3 ms (a guess), the whole would be about 4 - 6 ms, where the engine gives 191 / 163 / 130 % of the deposit at 4 / 5 / 6 ms (105 at 8; `life-flight.md`).

| what | n | 5 % | 25 % | half | 75 % | 90 % | 99 % |
|---|---|---|---|---|---|---|---|
| the whole day, every 20th print | 4 456 000 | 2.0 | 2.4 | 2.8 | 3.2 | 3.7 | 4.6 |
| first print of the send's own ms | 106 | 2.0 | 2.4 | 2.7 | 3.6 | 5.5 | 10.4 |
| last print of the 24 ms before the send | 106 | 2.4 | 3.0 | 3.3 | 4.0 | 7.2 | 11.0 |
| the latest print of those 24 ms | 106 | 2.9 | 3.4 | 4.2 | 5.6 | 8.1 | 12.0 |
| fine step, first print of the send's ms | 40 | 2.1 | 2.3 | 2.6 | 3.1 | 3.8 | 6.1 |
| orders that were filled, the same | 44 | 2.0 | 2.4 | 2.8 | 3.3 | 3.8 | 6.1 |

News within 2 / 3 / 4 / 6 / 8 / 12 ms: 7 / 60 / 83 / 90 / 95 / 100 of 100 sends.

- **The rush costs its tail, not its middle:** half 2.7 against 2.8 ms over the day, but 90 of 100 at 5.5 against 3.7. On the fine step the tail is short (3.8).
- What it says of the model: the engine lets the order arrive 4 ms after the bounce print, news included; the stop stands 8 ms after the fill (news 4, order 4). The news part of the stop is on the safe side in 83 of 100 sends.

**How.** Tardis free first-of-month files `binance-futures/trades` of 1 October, 1 November and 1 December 2026, 38 coin-days, no key: exchange time (whole ms) and the arrival time at their recorder in Tokyo (µs). Lateness = the difference. Sends = all orders of cell 1504 on these days, four grids, each moment once (`/data/tk1125/exit-ahead/out/orders.tsv`).

## Not checked
- Their machine is not ours: another cloud than the exchange's (Tardis: GCP Tokyo), a public JSON stream, their clock's own error; a place beside the exchange may hear sooner, by how much is not known.
- The exchange time of a print is a whole ms: up to 1 ms of rounding is inside each number.
- The way of the order and the exchange's own work on it: needs a machine there. Three days, 106 sends, 40 on the fine step.
- The engine's $ at a lateness that differs from send to send (here one number for all).

Next: the engine's entry with each send's own lateness on these three days is too few lots to read; the way of the order from a machine in Tokyo without an order (the time request), on the owner's word.

Source `feed-lateness/late.rs` (plain `rustc`), output `feed-lateness/out.txt`; srv `/data/tk1125/late/`, 1 min 10 s with the downloads.
