# TK-1125: the send decided print by print, not after the whole ms of the bounce

Owner: «нужна максимальная правдоподобность движка» · «слушай а нет тут нигде никакого заглядывания в будущее?» · «я сколько раз просил считать по вчера».

**Written, committed and pushed before any number of P.**

## What was found

The engine's send at ms t has read every print of ms t (`br=w`, `whole_ms`, `src/wickentry/blow.rs`): a robot does not know at a print whether the ms is over (`docs/research/reviews/tk1125-verifier-2026-12-30-spec-c.md`, section 2).

## The rule P

P = the cell with `br=w` removed, everything else byte-equal: the order is sent at the first print that stands 2 % back from the running extreme, at that extreme. A new extreme printed later in the same ms meets an order already on its way: it arrives 4 ms after the send, at the old price.

Two cells: version 4's entry cell (3504 at 4 ms) and the sticks' cell (3704: the same with `be=3`). Both keep `bx=4` (post-only, refused by the quote alone).

## What else depends on `br` or `bx` (read in the code)

- `br=w` is read at one place, `flight_fill`: it decides whether a print counts as «bounced». That flag drives the first send and the re-send after a refused order. Nothing else in the engine or the readers reads it.
- The price, the arrival 4 ms later, the quote's refusal (`bx=4`), the life of the order and `max_1s` (read up to the send's print in both) are the same code in both.
- `bm` (held send by a low mark) is allowed only with `br=w`; neither cell carries `bm`, `bn`, `hd`, `ma` or `wx`.
- P needs its own refusals judged: a send at an earlier print or a lower extreme is a moment the stored crossed list may not hold. The list starts from the present run's final list, P's new sends are judged, and the pass is run again.

## Is P exactly a robot that decides on each print

At the first send, yes. **Not at a re-send after a refusal**: the engine sends it at the ms the news of the refusal arrives, after reading every print of that ms. This is the same reading of a finished ms, left in place; the lots it can touch are counted below. The order of prints inside a ms is the tape's.

## Thesis

The money does not come from knowing the end of the bounce's millisecond: a robot that decides on each print as it is read keeps at least 95 % of the $ of version 4 and of C on each range, with a largest fall no more than half a percent of the deposit higher.

## Reading (fixed now)

- The thesis holds if on each range, for version 4 and for C: P's $ >= 95 % of the present rule's and P's largest fall <= the present one + 0.5 % of the deposit.
- **Under 95 % on February - July or on 1 October - 18 December = the present figures lean on the last prints of the ms, and every table we show has to name it.**
- Nothing is chosen on these numbers; nothing of 2025 is read. The spec is not changed here.

## Rows

4 ms, four grids / 4, `alpha-rows` `judge=send`, launch brake, fixed 500 $. Version 4 and C (`d4 life=40 caps=300 room=500`), P beside the present rule: largest fall %, risk-reward, $, lots a grid. By range (February - July, August - September, 1 October - 18 December, 19 - 29 December), the 72 days, all of 1 February - 29 December on one deposit, and by month.
