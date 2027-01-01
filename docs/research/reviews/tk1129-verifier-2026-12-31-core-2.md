# TK-1129 verifier: the core of the live bot, second reading, 31.12.2026

**RETURN `t3/tk1129-loop` @ `4a7e664ee1ed7f0efb06558ed6ff650bbdd59c0f`.** The repair holds against everything of the first record: lost, doubled, late and refused answers no longer lose a coin. One hole is left, and it is new: **the word `Unknown` kills an order the exchange has already accepted or filled, and a fill heard after that is not counted.** It takes a lost or late message **and** two wrong «no such order» 50 ms apart, so it is rare; it ends in coins without a stop.

- **Scope vs owner words:** the brief's items 1 - 5 on `bot/src/{types,bars,blow,coin,size,exits,main_loop}.rs`; `sim.rs` was used, not verified. `bot/wire`, `bot/live`, `bot/replay` were not read, but for the wire's table of codes.
- **Speed first:** the lot's tests 0.2 s, the loop's walks 6 s, the walk of 100 000 lots under 2 s, the five days in seven parts at once, about 2 minutes. CI (GC, Quality) is green on the SHA; the crate's own 106 tests and its loop walk pass here too.
- Tests: `kb/task/TK-1129/core2-attack.rs.txt` (the lot), `core2-loop.rs.txt` (the loop), `core2-walk.rs.txt` (the counted walk), `core2-days.rs.txt` (the five days).

## 1. My 14 attacks, as first written

Beside the writer's copies: 12 of 14 are the same text. **All 14 hold but A6, and neither edit bent a test.**

- **A4:** the compiler asks for an arm for the new `Ask`. The writer's exchange stays silent to it, which is harder than an honest answer. Mine was run in three worlds: silence, the true answer, `-1003` for ever. All hold.
- **A6:** the writer lets «accepted» be heard before the print. In my original nothing has been heard, so the first print now sends nothing (this is the repair of A7: the stop is armed by the arrival). On the original tape the limit for the 300 coins goes **at the fill's message**, as 16A.11 asks (`h2`). Its price: if «accepted» **and** the fill are both lost, the close comes 1.08 s after the cross (section 3).

## 2. What still loses coins (`exits.rs`)

| # | what happens | where | tape |
|---|---|---|---|
| N1 | The entry is **accepted**, then filled, its fill is late. The cancel meets `-2011`, the question a wrong `-2013`, 50 ms later another: the lot is `done()` 58 ms after the first. The fill then finds no lot: an alarm, **no stop** | `870-888`: `accepted`, `heard`, `known` are not asked | `n1` |
| N3 | The market close is slow, two wrong `-2013`, a second close goes. The first one's fill **is heard and dropped**: no count, no question, no alarm. The position is zero, the bot sends 21 closes in 2 minutes and one every 10 s from then on, holds the room and never ends the lot | `553` (the fill is cut to `end`, set to 0 at `789`) | `n3` |
| N4 | The same for an entry's rest: 300 heard, two wrong `-2013`, 700 more fill and are heard: `open()` stays 300. **700 coins with no stop, no alarm** | `553`, `789` | `n4` |
| N2 | One wrong `-2013` told twice counts as two if the copy comes after the second question | `874-882` | `n2` |

Two questions 50 ms apart are one look at a lagging query, not two proofs. What would close all four: an order that was accepted or has a fill cannot die by `Unknown`; a fill heard always counts, whatever was thought of the order.

**In the loop** (200 coins, orders of 120 $, 12 % of answers lost, 12 % doubled, 12 % late by 1 - 2.5 s, questions about one order of 20 answered «unknown» for its first 3 s; my made-up rates, not the exchange's): 102 wrong words → **4 second orders of a coin and side, 662 $ held at the exchange, coins left in 4 places, 5 lots that never end.** With the same lag and no lost message: none.

**Held:** a refused question (`-1003`, any number of times), answers late, doubled, out of order; the total before its two fills at other prices, in three orders: coins once, dollars exact; an old `State { open: true }` after the death; an open question when the stop, the colour or the silence comes: the close goes at once; a refused take leaves the stop working.

Small: a copy of a fill older than 16 other fills is counted twice (`55`, `659`; `n5`), the wire is there to stop it. Coins taken back as `Mismatch` (`574-587`) stay in the brake's sum (by reading).

## 3. How long can coins stand with the price through the stop?

Road 4 + 4 ms, the price goes through the stop and stays. From the cross until the exchange holds nothing (measured, `t_how_long`):

| case | ms | first alarm, ms |
|---|---|---|
| nothing wrong (the limit's 100 ms inside) | 116 | - |
| one message lost (the limit's cancel or its answer, the market order, the take's cancel) | 1 070 - 1 232 | - |
| the limit at the stop refused, heard 110 ms late | 1 120 | - |
| «accepted» and the fill of the entry both lost | 1 082 | - |
| closes refused for 1, 3, 6 s | 1 544, 3 560, 6 584 | 124 |
| **closes refused for 7 s, 17 s** | **16 592, 26 600** | 124 |
| the exchange away for 5, 10, 17, 60 s | 8 220, 16 220, 24 220, 64 220 | 8 000 |
| the market order lost, questions refused for 10 s | 15 256 | 7 032 |
| **the market order lost, questions always refused** | **never** | 7 032 |

- **After the exchange is well again: up to 10 s** when closes were refused over about 6.6 s in a row (`36-37`, `806-807`), **up to 8 s** when it was away (`204`). A stick is where refusals come in a row; 1 s at most costs one order a second.
- **Without an end:** a close that got lost while only questions are refused. The bot waits for a word and does not try a second close, though in hedge mode a close over the position is refused by the exchange and cannot oversell (by the exchange's text, not tried on an account).
- What a second costs: my 34 stops of the five days, 1.1 | 5 | 10 s after the exit: the price was on average 0.74 | 0.78 | 1.25 % better, the worst single lot -7.65 | -18.98 | -11.13 $. 34 lots; no rule can be made of it.

## 4. The loop, first reading (`main_loop.rs`)

- **500 $ and one order a coin and side hold** by the exchange's own books in every world without a wrong «unknown»: at most **499.98 $** (2 659 sends of 120 $), 499.97 with faults, 0 second orders in 20 $, 120 $ and full size; all flat at the end. Resting entries and lots in doubt count (`exits.rs:345-348`).
- The order of the checks is the contract's; the size and the brake's share are read at the send; the room is summed anew for each send, so two bounces or two coins at one `at` cannot both take it.
- Silence: every lot and entry is flattened, one coin a clock event; blind until 1 040 s of new bars. Lost prints: blind 1 040 s, the lot's stop goes on.
- **A stranger's coins stay as they are:** `388-406` tells and asks, it does not close, does not block the coin and does not count them in the room. With faults the alarm rang for 1 178 answers in 2 521 sends, 404 of them fills, **all harmless copies**: a man cannot tell them from the one real orphan. The wire tells each fact once, so live there should be fewer: not counted.
- Small: after a hole a still coin trades again in 17 minutes, though its 240 minutes hold the hole (`333-337`).
- The bars of a coin with a lot close by the clock (11.4), so prints still on the road are not in them. On 356 fills of the five days 49 exit bars move at 4 ms of road; my 34 colour lots: 8 move, -4.51 $ | +0.33 $ at 8 ms | +10.32 $ at 16 ms: no direction. The replay has no such road and cannot show it.

## 5. The five days, and the walk of 100 000

- **Bounces:** 690 asked, 685 equal in every integer; the five others are the known ones, my engine's rule (ARIAUSDT 2, DOSUSDT 3). A new blow over a waiting one: still 0 of 721. `b1` holds: the older blow sends.
- **Lots:** the whole bot on the tape exchange beside my 68 lots of version 4: **61 filled in the same ms**; six still coins filled later than 1 s and are not lots by 16A.9; one had no room (I gave the bot no book, so its orders were full size). The way out is the same in 61 of 61. The last coin leaves in the same ms or within 58 ms of mine, 103 ms earlier once: 16A.11 and .12 (the close before the news, the take's third by market after its cancel). No alarm, nothing left open.
- **Is the walk's exchange unfair? Yes in what its text says.** Counted: 528 393 answers under faults, 8.4 % lost, 7.6 % doubled, 7.6 % late by 1 - 2.5 s; 12.5 % of cancels refused; 66 081 lots held, 46 750 stopped, at most 11 orders. **What it does not do:** answer a question wrongly; refuse a send whose order lives (`-1006`, `-1007`: that arm is not walked); refuse whole a close over the position (it trims it); ask how long coins stood. I turned on the first and the third: the third breaks nothing; **with 1 wrong «unknown» in 50: 2 lots end with coins at the exchange, 1 in 10: 12, and 3 sell twice.**

## 6. Speed laws

No breach: no map, clock, `async`, no `f64` outside the MACD and its bars. Allocation only in `new` (`Blow` two boxes, `Bot` five lists of fixed room; each `push` is under that room by its flag); the crate's counting allocator shows 0 after the warm-up, two silences inside. The loop's time was not measured again.

RETURN t3/tk1129-loop 4a7e664ee1ed7f0efb06558ed6ff650bbdd59c0f
