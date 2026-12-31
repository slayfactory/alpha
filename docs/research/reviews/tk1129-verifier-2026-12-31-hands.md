# TK-1129, verifier: `bot/hands`, `bot/net`, and `bot/wire` again, @ c5dee0ac6 (branch `t3/tk1129-hands`)

**RETURN for orders.** It never wrote the same order twice in my tapes. It can lose sight of coins it holds, though: after a restart (fault 1), by an order that arrives late (2), by slow lists (4). Nothing was repaired. No key, no signed request, no order.

CI of the full SHA is green (GC 53022196446, Quality 53022196408). Tapes: `kb/task/TK-1129/hands-probe.rs.txt` (made time), `net-probe.rs.txt` (real sockets on loopback), output `hands-probe.log`. Not read: `bot/guard` beyond what it knows of a pulse, `bot/live`, the core's F1 - F7.

## Faults, money first

| # | what happens | where | tape |
|---|---|---|---|
| **1** | **After a restart the close is sent once.** Refused (429 -1003, 503 -1001) or unanswered: 1 close in 60 s, 5 coins stay, **no alarm**; the pulse goes on and names the coin, so the guard stays quiet. The same when the old entry fills while it is being cancelled: 3 coins, no close at all. | `hands/src/start.rs:157`, `lib.rs:532` | `the_restarts_close_is_refused` |
| **2** | **An order has no time limit.** `recvWindow` is never sent, so the exchange takes it up to 5 s late. An entry held in a stalled connection: given up at 2.07 s after two `-2013`, accepted at 4.9 s, filled, 3 coins nobody sells. A close is given up at 1.07 s and a second goes out while the first may still arrive. Dropping the connection does not take the order back (real socket: read whole after the drop). | `wire/src/send.rs:96` | `a_late_entry`, `a_close_given_up`, `an_order_outlives_its_connection` |
| **3** | **A failing list is asked again without a pause**: 561 in 5 s at 10 ms each, a weight of about 12 000 against 2 400 a minute. One 429 after a gap can so become a ban of the address for REST: no lists, and **the guard, which sells over REST, cannot sell**. The order road has a count of its own. | `start.rs:92-95` | `the_lists_fail` |
| **4** | **A list carries no time of asking.** Lists of 1.1 s: old positions (flat) are paired with newer orders (none). 22 of 1 320 starts opened entries with 3 coins held, after wiping a ledger that had heard the fill. At seven other speeds, 10 ms - 3.5 s: 0. | `lib.rs:526`, `real.rs:95` | `position_words` |
| **5** | **One thread makes the connections and asks the lists.** Behind one list that never answers, a new order connection took 42 s (alone 7 ms). | `real.rs:59` | `a_hanging_list_holds_the_connections` |
| **6** | **A question's reply read before the fill it holds**: the wire hides that fill, the core and the ledger take the larger of the two sums, so 2 of 3 coins are counted. The stop sells 2, the third 0.5 s later. | `wire/src/hear.rs:312` | `a_state_before_its_fill` |
| 7 | In mid-run the lists are asked but not compared: 6 coins and an order of nobody → no alarm, entries stay open. The guard sees only a coin the bot does not name. | `start.rs:140` | `strange_things_in_the_middle` |
| 8 | An order of the run before, found in mid-run, lifts the floor (1050 → 1051): the fill of this run's order 1051 never reaches the core. | `lib.rs:823`, `758` | `numbers` |
| 9 | The clock back by 5 s: no pulse for 5 s, the guard fires, the bot is not fenced and sent 10 entries beside it. By 0.9 s: nothing. | `lib.rs:867` | `the_clock_jumps` |
| 10 | Trades told again after a gap: 2, 60, 101 of the last 1 000 after 2 000, 8 000, 40 000 trades; the ledger then holds coins that do not exist. **My first record's «none told twice» was true only of trade ids without gaps.** | `hear.rs:228-243` | `trades_told_again` |

Smaller: a listen key renewed as another one is ignored (the old stream may be deaf); a renewal that fails is tried again only at 60 min, when the key dies; a reply whose `id` is not its first field is read, yet its connection is dropped as silent.

## The questions asked

- **1. `bot/wire`.** My first attacks again: the 8 faults are repaired (3 through `adopt`; 5 if the caller uses `Coins::listed`; 7 by a new tape, `two_trades_of_one_ms`). **503 with -1001 / -1008 as final is right**: the general-info page lists both texts as failures (-1008: «100% failure»); only «Unknown error» is unknown. The core ends the lot, or sends the close again after 50 ms. If the page were wrong, a later `NEW` and a «it rests» are both kept from the core; only the fill is told.
- **2. `-2013` for a living order.** The core counts only questions asked 1 s or more after the send, but the two it counted were 59 ms apart: one lag covers both. The hands' own ledger has no such rule: two within 114 ms and the order is gone from the state on disk and from the pulse, and `NEW` does not bring it back (`ledger.rs:198`).
- **Held:** a cut in mid-frame tells nothing; a failed write was never whole at the far end (4 sizes, 5 ms each); both connections cut for 0.1 - 12 s: no number sent twice; with a gap repaired by the lists, 200 000 orders of news, 0 wrong; the listen key expired: the gap's fill 32 ms later.
- **Which news first (addendum).** In one turn: lists, then replies, then the stream. So `State` or `Cancelled{left}` comes **before** the fills. After a `State` the fills it holds are not passed on; after `Cancelled` they all are. A place's `FILLED` gives only `Accepted`.
- **Position words (addendum).** The stream's carries the event's `T`, a list's the row's `updateTime` = the last change, not the asking. So **a stamp equal to the last fill's is the normal case**. The hands drop the stamp and pass no position to the core. A list asked before a fill can be handed over after it (fault 4).
- **3. The state: «whole or refused» is true.** 21 717 one-byte changes: only the letter case of the sum itself passes, the state equal. Two joined files, another version, a full disk: refused, or the old file stays whole. Not covered: (a) one failed write stops all later ones, even with room again, so a restart reads the old brake; (b) an old flat file beside a flat account opens entries without a word, there is no time or account in it; (c) a held coin that left the exchange's list makes the file «not whole», which is the wrong reason.
- **4. Secrets.** 142 broken key files: no error text holds a piece of one; no log or state line can. Two traps, unused today: `Debug` of `Account` prints the API key's bytes, `Debug` of `Want::Stream` the listen key. One live road: a refused upgrade prints the server's header, which may repeat the listen key (`conn.rs:242`). **Limits:** after -1003 0 of 1 entries, 300 of 300 closes.
- **5. Speed.** Again 70 / 164 µs (n 1 500, load 1.5 at the start). The stamps are the bench's (the books after the write are in it too, a little against the bot). **The reason given for the 28 µs is not a difference:** the bench's reader also sleeps and is woken. The bench pins its far end: pinned here 65 / 118 and 66 / 128, unpinned 102 / 208 and 74 / 179 (n 350 each, load 5 - 8). The rest: not split.
- **Cheap time:** the order's text costs 8.5 µs cold, 0.8 warm. Writing one to a side buffer each turn took 8 - 17 µs off the median in three runs (69 → 61, 94 → 77, 185 → 168; n 220 - 440, load 2.5 - 5.7).

**Not checked:** anything on an account; how long `order.status` really lags; what the exchange does with a close larger than the position.

Scope vs owner words: «надо доебаться» - items 1 - 5 and the addendum, nothing beyond; the hands build only what «Если готов писать бота то начинай» needs.
Speed first: 25 tapes, nearly all in made time, about 15 s in parallel; real sockets under 60 s; builds 40 s on srv in a directory of my own, because `vps-check.sh` hides the printed lines.
