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

- One budget for every order message of both connections and REST (an order, a cancel, a question): under 290 in 10 s and 1 150 a minute; cancels and
  questions only while under 140 and 600, so the rest is the closes'. A held cancel is refused and paced, a held question asked again later. At the
  ceiling a close is held too (the 11th lot's): more would be the exchange's own `-1015`.
- Counted, ten lots with every order, cancel and question refused for 90 s: at most **280 in 10 s, 880 in 60 s**, 1 000 of 1 171 are closes
  (before this repair the verifier counted 1 263 in 10 s and 6 393 in a minute). Weight of cancels and questions: at most 600 a minute of 2 400.
- `-1008`, by the documentation: not carried out; closing orders and cancels are exempt. That hedge-mode closes (`positionSide`, no `reduceOnly`)
  and cancels are exempt was read in the exchange's documentation **by a search only**, not seen live. «Service Unavailable» = failed, «Unknown error» = not known.

## Both order connections gone, a lot open

| | today | after |
|---|---|---|
| our sale | left 553 ms after the connections came back (2 s gone): refused to the core each try, 50 … 1 000 ms pauses | by REST in the same turn, ahead of the stops |
| take's cancel | the same | by REST in the same turn |
| refusal from REST (`-2022`), or surely not sent (no connection, waited 500 ms) | - | told to the core at once, paced as usual |
| both gone 3 s and REST silent | first sale ~570 ms after the line is back | one by REST; 97 ms after the line is back, the 2 coins once; REST surely not sent: 582 ms |

- The REST sale is tried **once** (a filled order's id can be reused). No word = unknown, never «not gone»: it is asked about the moment a connection
  logs on, no «unknown» is believed before 1.1 s from the send, and REST gets no new close for 5 s.
- 429 / 418 still hold REST; the 1 s pause after a 503 does not hold this road. A REST connection cold at that moment adds its handshake (not measured).

## The account's stream says nothing (entry filled, the order's reply came)

- Today: the fill is learnt when the entry's 1 s life ends (its cancel answers `-2011`, then a question): **982 ms** after the print. The level is known at once
  (a print through it sells the whole order, 16A.11); the take, the spare stop and the colour exit wait. The guard does not act: the coin is named
  in the pulse and within the room (read in the code, not taped).
- After: a print strictly through the entry's price and no word 100 ms later: `order.status`. The fill known **101 ms** after the print.
- Cost on the hot path: one price compare a print of a held coin; one question (no order count) an entry at most.

## The entry's own road: `orders-DATE.tsv`
One line a real order (entry, take, own sale): coin, side, id, kind, signal ms, our send ns, clock offset ns, the order's stamp, reply heard ns,
refusal code, first fill's stamp and heard ns, connection (0, 1; 2 = REST), the coin's raw prints in the 10 ms up to the signal.
The deciding thread copies the row; the prints are counted on the disk thread. Own stops keep their own file.

## Open
- A take filled with the stream silent is not asked about (the coins are refused over the position, `-2022`, then the position is asked).
- A fill with no print through our price (the level traded at, not through) still waits for the 1 s.
- Own stop refused `-1008`: never placed again; any REST 503 holds own stops and their cancels for 1 s.
- Live: exemption of our closes, how often `-1008` comes, REST handshake at a cold moment.

## Next
CI green on the head, then the second verifier and the landing; goes into the restart after the next one.
