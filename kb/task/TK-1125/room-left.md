# TK-1125 H-646: version 4's order at the room left while a small stick holds its coin

Owner: «выясни как удвоить прибыль без просадки или с малой просадкой» · «или приблизиться к удвоению» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии».

**Thesis (written before this page's numbers).** A stick that runs on into version 4's blow blocks a good order. Version 4's order cut to the room left while the stick holds the coin adds at least 5 % to C's $ on each range, at a largest fall no more than half a percent of the deposit higher.

**Seen before writing.** The critic counted both rows below on February - July and 1 October - 18 December, about ten forms in all (`docs/research/reviews/tk1125-critic-2026-12-31-lost-sticks.md` §2). Its replay held no unfilled orders and let a stick's later fill speak for it at version 4's send, so its figures are not these rows'.

## The rule, in the robot's words

C today: a stick holds its coin and side from its send; a version 4 signal on the same coin and side gets no order.

The new rule changes that one refusal. At the send of a version 4 order the robot knows its own orders: whether a stick of this coin and side is out (resting or filled), that stick's order in $ and its stop, and the room (500 $ less every $ held or resting).

- **A stick of this coin and side is out → version 4 is sent beside it**, at the smaller of its own order and the room left. All other orders: as today, whole or nothing.
- **The smallest order is 5 $.** Under it, no order.
- **The stick still rests unfilled:** the same. The stick is not cancelled; its $ are already in the room, so both filling keeps the deposit inside 500 $. The robot needs no fill report to decide.
- **The stick has filled:** the same. The room counts what is still held (a part sold frees its $).
- **The stick has the other side:** it does not hold version 4's side; as today.
- **Two lots of one coin and side**, each with its own take, stop and colour exit, each counted apart. A further stick on that coin and side is refused while either is out, as today.
- **Every** version 4 order sent while the stick is out is cut this way, not only the first.

## The two rows

C = `d4 life=40 caps=300 room=500 resting=on` (every sent order holds its room and coin, `robot-room.md`). 4 ms, launch brake, fixed 500 $ deposit, four grids / 4.

| row | key | version 4's order beside a stick |
|---|---|---|
| **A** «at the room left» | `beside=room` | min(own order, room left) |
| **B** «the pair risks no more than version 4 alone would» | `beside=pair` | min(own order, room left, (own order × own stop − stick's order × stick's stop) / own stop) |

`own order` is after the brake's share and the 500 $ a lot. `stick's order` is as sent, also after a part of it is sold (the larger risk). A stop is a quarter of the blow measured at the order's send, at most 5 % (checked on one grid's 12 188 filled orders of February - July: 12 174 are a quarter, the other 14 are blows of 20 % and more stopped at 5 %), so B knows both at the send. B reads the blows from the engine's order lists.

## The reading, written before the numbers

A and B each **pass** if, on each of February - July, 1 October - 18 December and the 72 days (August, September, 19 - 29 December, one deposit): $ ≥ C + 5 % and largest fall ≤ C's + 0.5 % of the deposit.

**What the critic has seen already stands:** A fails by its fall on February - July, B by its $ there. So neither row can pass the rule as a whole, and nothing below re-words it. The page's own questions are **the 72 days**, **the stresses**, and **which of the two is read as an extra row beside C** on 2025 (after C's own reading) and on days from 30.12.

**Which of the two, written now:** among the rows whose $ are above C's on all three ranges with the fills of the first ms after the arrival missed: (1) the one that passes on the 72 days; (2) if both or neither do, the one whose largest fall rises less over C's (the largest rise of the three ranges). If neither row is above C so, none is read.

Also shown, not judged: 1 February - 29 December on one deposit, months, long and short.

## Stresses, C beside A and B

Fills of the first 1 ms after the arrival missed · as in life · 3 and 6 ms roads · stops at the market at once · the bad case · the ten best added lots out. A stress that drops fills cannot hold the unfilled orders (`resting=on` takes none of them), so those rows go with `resting` off, C's too; each table says which.
