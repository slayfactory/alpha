# TK-1129: the hands under load (refused orders, a silent stream, no order connection)

Owner words: «Надо просчитать риски роста бекпрешура и других метрик расширяющих ртт и как их либо избежать либо частично нивелировать хотяб».
Leads: SRC-010 rows 2 and 9. Branch `t3/tk1129-hands-under-load`. **Not live**: for the restart after the next, before a larger size.
Numbers = tapes in made time (`bot/hands/tests/tapes.rs`, last section), an answer 1 ms after the act; on a live road add a round trip.
## Act × refusal (`-1008`, HTTP 503) × today × after

| act | refused | today: same act again | after | road |
|---|---|---|---|---|
| entry | 1, 5 | never (1 send) | never | WS |
| our market sale | 1 / 5 / 8 in a row | 50, 100, 200, 400, 800, then 1 000 ms (5 refusals: 1.55 s unsold); the 4th on goes by the other connection | at once × 5, then every 100 ms | WS, the same connection |
| cancel (the take holds a third) | 1 / 5 | 50, 100, 200, 400, 800 ms | at once × 5, then 100 ms; past 20 refused a minute, 1 s | WS, the same connection |
| lot's own conditional stop | 1 | never; the core is not even told (a 503), our own sale at the level stays | unchanged | REST |
| spare stop | 1 / 5 | 1.0 s each time, until it stands | unchanged | REST |
| 503 «Service Unavailable», no code | 1 | a question 1 s after the send (999 ms) | at once (read as `-1008`) | WS |
| 503 «Unknown error» | 1 | a question 1 s after the send (it may have been carried out) | unchanged | WS |

- No budget over all messages. A lot paces its own refused cancels (20 a minute freely, then one a second); cancels and questions are counted and
  never held. Orders alone are capped: entries stop at 240 in 10 s and 960 a minute, closes at 290 and 1 150. A cancel the hands cannot send is told to the core.
- Ten lots, everything refused: at most 290 orders in 10 s and 1 560 messages a minute of the 2 400; 1 812 when the questions are refused too.
- `-1008`, by the documentation: not carried out; closing orders and cancels are exempt. That hedge-mode closes (`positionSide`, no `reduceOnly`)
  and cancels are exempt was read in the exchange's documentation **by a search only**, not seen live. «Service Unavailable» = failed, «Unknown error» = not known.
## Both order connections gone, a lot open
Today the sale and the take's cancel wait for a connection (553 ms after the connections came back from 2 s). After: both go by REST in the same turn,
ahead of the stops; a refusal from REST (`-2022`, 429, 418, `-1008`) or a surely not sent one (no connection, waited 500 ms) is told to the core at once.
Gone 3 s, REST silent: one sale by REST, the next 97 ms after the line is back (today ~570 ms); surely not sent: 582 ms.
- The REST sale is tried **once** (a filled order's id can be reused). No word = unknown, never «not gone»: it is asked about the moment a connection
  logs on, no «unknown» is believed before 1.6 s from the send (the request's latest moment + 0.5 s), and REST gets no new close for 5 s.
- 429 / 418 still hold REST; the 1 s pause after a 503 does not hold this road. A REST connection cold at that moment adds its handshake (not measured).
## Made worlds of faults, master | this branch (`tests/faulted.rs`; two lots out, 40 seeds; ms to position zero, middle / worst)

| world | master | branch |
|---|---|---|
| all refused 300 ms (`-1008`; bare 503) | 386 / 386; 2 012 / 2 012 | 376 / 376 |
| half refused 2 s; part fills too | 136 / 2 784; 224 / 4 725 | 28 / 468; 60 / 4 140 |
| all refused 5 s, on both connections or one | 5 634 / 5 634 | **6 556 / 6 556** |
| a stop, 1 s of `-1008`, late stream | 260 / 1 602 | 52 / 468 |
| cut 100 - 600 ms, REST silent or 2.5 s late | 1 070 / 2 012 | **2 020 / 2 020** |
| cut 1 s, REST silent or 1.5 s late | 2 012 / 2 070 | 2 020 / 2 070 |
| cut 3 s; 10 s, REST silent | 3 568 / 4 070; 10 575 / 11 070 | 3 113 / **5 012**; 10 153 / 11 070 |
| cut 3 s; 10 s, REST well (3 s silent but done: 3 156) | 3 568 / 4 070; 10 575 / 11 070 | 3 016 / 4 070; 3 016 / 11 070 |
| cut 3 s; 10 s, REST surely not sent | 3 568 / 4 070; 10 575 / 11 070 | 3 584 / 4 070; 10 591 / 11 070 |
| ten lots, all refused 300 ms; 2 s; 15 s (12 seeds, middle) | 386; 2 610; 16 706 | 376; **3 556**; 16 556 |
| storm of 22.08 (34 entries in 10 s): entry rests; lot leaves (worst) | 1 004; 12 | 1 004; 12 |

The other worlds of the 33 are within 60 ms of master; nothing is sold twice; 800 calm runs send the same bytes. Where the exchange carries out a
refused request, or REST answers after its window, it refuses more closes as over the position (`-2022`: 27 → 99 and 0 → 42).
## The account's stream says nothing (entry filled, the order's reply came)
Today the fill is learnt when the entry's 1 s life ends, **982 ms** after the print (the take, the spare stop and the colour exit wait). After: a print
strictly through the entry's price and no word 100 ms later asks `order.status`: **101 ms**. One price compare a print of a held coin, one question an entry at most.
## The entry's own road: `orders-DATE.tsv`
One line a real order: coin, side, id, kind, signal ms, send ns, clock offset ns, order's stamp, reply heard ns, refusal code, first fill's stamp and
heard ns, connection (0, 1; 2 = REST), the coin's raw prints in the 10 ms before the signal. Prints are counted on the disk thread.
## Open
- A take filled with the stream silent is not asked about (`-2022`, then the position is asked). A fill at our price, not through it, waits for the 1 s.
- Own stop refused `-1008`: never placed again; any REST 503 holds own stops and their cancels for 1 s.
- Live: exemption of our closes, how often `-1008` comes, REST handshake at a cold moment.
## Next
CI green on the head, a verifier, the landing; goes into the restart after the next one. First minutes live: no order with «our order limit», no
entry resting over 1.1 s against its cancel in `orders-DATE.tsv`.
