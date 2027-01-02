# TK-1129: the hands under load (refused orders, a silent stream, no order connection)

Owner words: «Надо просчитать риски роста бекпрешура и других метрик расширяющих ртт и как их либо избежать либо частично нивелировать хотяб».
Leads: SRC-010 rows 2 and 9. Branch `t3/tk1129-hands-under-load`. **Not live**: for the restart after the next, before a larger size.
Numbers = tapes in made time (`bot/hands/tests/tapes.rs`, last section), an answer 1 ms after the act; on a live road add a round trip.

## Act × refusal (`-1008`, HTTP 503) × today × after

| act | refused | today: same act again | after | road |
|---|---|---|---|---|
| entry | 1, 5 | never (1 send) | never | WS |
| our market sale | 1 / 5 / 8 in a row | 50, 100, 200, 400, 800, then 1 000 ms (5 refusals: 1.55 s unsold); the 4th on goes by the other connection | at once × 5, then every 100 ms | WS, the same connection |
| cancel (the take holds a third) | 1 / 5 | 50, 100, 200, 400, 800 ms | at once × 5, then every 100 ms | WS, the same connection |
| lot's own conditional stop | 1 | never; the core is not even told (a 503), our own sale at the level stays | unchanged | REST |
| spare stop | 1 / 5 | 1.0 s each time, until it stands | unchanged | REST |
| 503 «Service Unavailable», no code | 1 | a question 1 s after the send (999 ms) | at once (read as `-1008`) | WS |
| 503 «Unknown error» | 1 | a question 1 s after the send (it may have been carried out) | unchanged | WS |

- Pace: a lot makes at most 20 closes in 1.5 s and about 30 in 10 s (then the old 1 a second), so ten lots at once stay under 300 orders / 10 s.
- By the documentation, not measured: `-1008` = not carried out; reduce-only and close-position orders are exempt. **Ours carry neither flag** (hedge mode:
  `positionSide` only), so whether our closes are exempt is not known. «Service Unavailable» = failed for certain, «Unknown error» = not known.

## Both order connections gone, a lot open

| | today | after |
|---|---|---|
| our sale | left 553 ms after the connections came back (2 s gone): refused to the core each try, 50 … 1 000 ms pauses | by REST in the same turn, ahead of the stops |
| take's cancel | the same | by REST in the same turn |
| refusal from REST (`-2022`) | - | told to the core, paced as usual |

- The REST sale is tried **once**: one carried out with a lost reply must not go again (a filled order's id can be reused). With no word the core asks.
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

CI green on the head, then the verifier and the landing; goes into the restart after the next one.
