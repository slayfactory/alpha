# TK-1125 / H-594: a thin book against the coin's own usual one

Owner: «ключевая задача — это убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит» · «возможно это работает алгос и нужно что то поискать в стакане» · «Есть у нас что то, что могло бы помогать тречить индивидуальность монеты/маркетмейкера?» · «проверь еще с ебаным шагом цены монеты» · «только если пробуешь не упарывайся жестко. сначала мвп собирай».

**Thesis.** The same money stands behind the extreme of this coin nearly every time; when the maker has taken his part away (the span is thin against the coin's own last sticks) the stick runs through our price and goes on, when it is as thick as usual it holds. False if on days this was not found on the share in flight after a fill is the same on both sides of the border.

**Origin.** The verifier of H-591 (`docs/research/reviews/tk1125-verifier-2026-12-26-fresh-book.md`, Development 1): 1.29 [1.12 .. 1.51] on 1 - 10 November after about 70 looks. **That 1.29 is the split at the median (mark under 1.0 against the rest), not the low third**; on the low third the same days give 1.10 by Tardis (table below).

## Frozen (before any outcome of the other days)

- **Days** 1 October - 18 December 2026 without 1 - 10 November; sticks `/data/tk1125/who-blow/cut2/marks25.tsv` (status ok, LYNUSDT out); sticks from 24 September feed the history only.
- **Moments, outcomes, refusals, span, stop** as `fresh-book.md`: A = in flight after a fill (a limit that fills and is not refused), B = a quarter on within 1 s.
- **Book** = the vendor's `orderbook` hour, read into memory, only the span's $ kept. **Clock (named): the vendor's own received time** (the file has `received_time`): a message is known when its received time is at or before the send = the print's ms + 3.3 ms (`feed-lateness.md`). The vendor's recorder stands about 135 ms from the exchange, so **the named book is about 140 ms old, not the 18 ms a server in Tokyo sees**. Beside it, the exchange's clock (event time + 3.3 ms at or before the send). A book over 2 s old is no book.
- **Mark** = the span's $ over the median of the coin's own spans at its moments of the same kind in the 24 h before (3 and more).
- **Borders** (1 - 10 November by the vendor's book, history from 31 October; lower third border, no outcome): third of the way fine **0.727**, coarse **0.747**; live's fine **0.853**, coarse **0.718**. Neighbour: under 1.0.
- **Bar** (third of the way, A): low third over the rest **at least 1.2**, the 95 % band by coin-days above 1.0. One named mark, one border.
- **Power** (model, about 43 of 100 fills and in-flight 0.43): 80 % power from about 1.10 (1.15 with clustering x 1.5): the bar is within reach.
- **Guess:** low third over the rest about 1.05, under 1.0 about 1.1: neither reaches 1.2.
- **Rows:** fine / coarse, long / short, months, live's moments, B, history of 2 and 5 and of 7 days, the exchange's clock, without the top coin, without the 23.10 evening, day $, way, hour, number of earlier moments; controls: the span's $ alone, the coin's usual alone, the span's $ over the coin's 24 h $.
- **Money beside, no bar:** live's filled lots (cell 1504) by the borders of live's moments; one 500 $ deposit: skip the thin side, half size on the thin side.
- **Drops: none.** Nothing is removed from a result; a moment without a mark is counted apart.

## Same-thing check (1 - 10 November, seen; `thin-book/thin-same.md`)

| book, clock | rank corr. of the mark with Tardis | same side of 1.0 | under 1.0 / rest on A | low third / rest on A |
|---|---|---|---|---|
| vendor, received (named) | 0.963 | 95.1 of 100 | 1.31 [1.11 .. 1.57] | 1.11 [0.97 .. 1.31] |
| vendor, exchange | 1.000 | 100.0 of 100 | 1.32 [1.14 .. 1.56] | 1.09 [0.94 .. 1.29] |
| Tardis | | | 1.31 [1.13 .. 1.53] | 1.10 [0.94 .. 1.28] |

Third of the way, 1 587 marks. On the split it was found on, the vendor's book keeps 1.31 (over the 1.15 of the brief): the mark does not need the fresh book. The low third, which the bar is on, was 1.10 - 1.11 on these days by either book.

## Blind (no outcome read; `thin-book/thin-borders.md`)

- 26 542 moments of 24 September - 18 December; 9 418 coin-hours (1 862 are in the book store, which keeps no received time, so all were fetched), 103.0 GB, 1 absent, 1 459 s on 10 threads.
- Days to be read: third of the way 17 545 moments, 17 258 with a book, 11 799 with a mark, 3 780 in the low third, 5 635 under 1.0; live's 6 141 / 6 015 / 3 499 / 1 236 / 1 747.

Code: `looks/src/tipquotes/thin.rs` (`alpha-look tip-quotes --stage thin-marks | thin-same | thin-borders | thin-read`).
