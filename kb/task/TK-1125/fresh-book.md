# TK-1125 / H-591: the whole book from inside the stick

**Result: neither mark passes. On the money outcome (A) `reach` is 1.05 [0.88 .. 1.22] and `pulled` 0.97 [0.81 .. 1.15] against a bar of 1.3, so no place in the stick is named.** `reach` tells how fast the price runs in the next second (B 2.67 [2.23 .. 3.21]) and how often our order is refused (19.3 of 100 in the low third against 6.7); after a fill it does not tell whether the stick goes on. The takers' $ alone, with no book, tell the second better (3.17). (The marks were frozen at dc1e05c54 and the blind counts pushed before the reading.)

Owner: «ключевая задача — это убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит» · «возможно это работает алгос и нужно что то поискать в стакане» · «проверь еще с ебаным шагом цены монеты» · «ты заюзал только 5 гб данных. возьми езе».

**Thesis.** A stick flies on while the book ahead of it is thin for the money that drives it, or while the makers take their orders away in front of it; it ends where the money ahead outweighs the push. Our books so far were from before the stick (100 ms); these are from inside it. False if the share that goes on is the same in the thirds of both marks.

**What was asked before, and how this differs.** H-540 (`behind.md`): the $ behind the extreme over depth, a 100 ms book stamped before the stick's first 3 % print: it parted the size of the result, it was not shown to know the flight. H-541 (`spent.md`): the size of the push alone. H-542 (`pulled.md`): money taken away **after** the send, while the order waits. H-586 (`tip-quotes.md`): the best bid and ask alone. Here: every level, in the last book that had arrived at the send, from inside the stick.

## Frozen

- **Days** 1 - 10 November 2026, sticks of `marks25.tsv` (status ok, LYNUSDT out). **Moments** as in `tip-quotes.md`: the first 2 % back with way 5 % and more («live's»), and the first return by a third of the way, way 2.5 % and more.
- **Data** Tardis `incremental_book_L2` (the day's snapshot of about 2 000 levels, then changes), rebuilt; kept from 5 s before `t0` to 10 s after the last moment, levels within 30 % of the reference price (`looks/src/tipquotes/book.rs`).
- **The send** is at the arrival in Tokyo of the print that called the moment; a book has arrived when its `local_timestamp` is at or before that.
- **Stop** as live's: a quarter of `|extreme / ref - 1|` from our price, held between 0.3 and 5 %. **The span** = prices from the extreme to that stop, both ends in; the side = the one the stick eats (bids of a fall, asks of a rise).
- **reach** = the $ standing in the span in the last book arrived before the send, over the takers' $ of the stick's direction in the 100 ms to the send (trade time `(ts - 100, ts]`). No takers in the window: without end.
- **pulled** = the same $ in that book over the $ between the same two prices in the last book arrived before `t0` - 1 s.
- **Low third = predicted to go on.** Third borders by kind of moment and step class (fine < 0.01 %, coarse), from the marks of all moments, blind.
- **A (money):** among the limits that fill within their life and are not refused, the share in flight (a quarter of the way beyond our price before a quarter back, 60 s). **B:** the price a quarter of the way beyond ours within 1 s of the send, all moments.
- **Bar per mark:** low third over the rest **at least 1.3 on A**, 95 % band by coin-days above 1.0, Holm over the two marks. **The set the bar is on: the third-of-way moments** (about three times live's; at live's moments 80 % power starts near 1.4). Live's moments are shown beside.
- **Prediction (guess):** `reach` low / rest on A about 1.1, `pulled` about 1.0: neither passes; on B both show more (1.2 - 1.5).

Code `looks/src/tipquotes/` (`alpha-look tip-quotes --stage book-cut | fresh-marks | fresh-read`), driver `tools/p42/tk1125/fresh_book.sh`.

## Blind (no outcome read)

- **Cut**: 419 of 419 coin-days, 488 MB (the takers' trades 1.3 GB beside); 333.5 m messages read, 1 446 983 kept. A first pass failed on 8 coin-days whose prices are written `2e-7`; the reader was fixed and they were cut again.
- **Gate** (rebuilt best against the last best quote of the message's ms, within 1 s; 1 439 565 compared): bid the same 91.62 %, ask 91.66 %, both 86.49 %; crossed books 0; breaks (a fresh snapshot mid-day) 492. None of the 13.5 % is a rebuild fault (the verifier, by the update id: equal after 1 446 977 of 1 446 980 messages): the book's stamp is the time the message was made, and the quotes move on meanwhile.
- **Moments**: third of the way 2 123 (fine 937, coarse 1 186), live's 733 (327, 406); 2 - 10 November match `tip-quotes.md` day by day and kind by kind (2 619).
- **Age of the last whole book at the send** (third of the way): half 15.3 ms, 90 of 100 31.1 ms by arrival in Tokyo; 14 / 29 ms by the exchange's clock.
- **A book from inside the stick**: 803 of 2 123 third-of-way moments (38 %), 573 of 733 live's (78 %). The other 62 % of the early moments still have the book from before the stick.
- **Marks against the way, step, day $, each other** (rank correlation, third of the way): reach 0.30 / 0.02 / 0.16 / -0.02; pulled -0.04 / -0.02 / -0.01.
- **Borders** (third of the way, fine | coarse): reach 0.308 / 1.104 | 0.333 / 1.191; pulled 0.988 / 1.047 | 0.979 / 1.031 (the middle third of `pulled` is a few % wide: most books barely change).
- **Power** (model): on A the third-of-way set shows 1.21 - 1.25 at 80 %, so the 1.3 bar is within reach of the data; live's moments need 1.34 - 1.42.

Files: `fresh-book/fresh-blind.md`, `fresh-book/gate.tsv`.

## Result (seen days, 1 - 10 November; 95 % bands by coin-days)

Share that goes on, of 100, in the low (predicted to go on) / middle / high third; then low over the rest.

| moments | mark | A: of 100 | A: low / rest | B: of 100 | B: low / rest |
|---|---|---|---|---|---|
| third of the way (the bar) | reach | 44.5 / 41.7 / 43.3 | 1.05 [0.88 .. 1.22] | 39.1 / 25.9 / 3.4 | 2.67 [2.23 .. 3.21] |
| third of the way (the bar) | pulled | 42.1 / 39.1 / 47.2 | 0.97 [0.81 .. 1.15] | 20.8 / 26.8 / 21.0 | 0.87 [0.72 .. 1.06] |
| live's moments | reach | 33.3 / 38.3 / 36.1 | 0.88 [0.62 .. 1.22] | 30.5 / 5.3 / 0.0 | 11.42 [6.98 .. 24.93] |
| live's moments | pulled | 41.1 / 35.3 / 31.4 | 1.23 [0.84 .. 1.82] | 5.3 / 15.0 / 15.8 | 0.34 [0.16 .. 0.56] |

- **The bar** (third of the way, A, Holm): `reach` p 0.527, `pulled` p 0.699. Not met.
- **Thesis**: not supported on the money. `pulled` says nothing or the opposite: at live's moments, where the makers took money away the price goes on less within 1 s (5.3 of 100 against 15).
- **Prediction** (guess): A came out as written (1.05 for 1.1, 0.97 for 1.0); B of `reach` is far above the 1.2 - 1.5 written, B of `pulled` shows nothing.

## Where the gap between A and B comes from (the verifier, `docs/research/reviews/tk1125-verifier-2026-12-26-fresh-book.md`)

`reach`, of 100, low third / rest, then the ratio.

| outcome | third of the way | live's moments |
|---|---|---|
| refused at the arrival (inside B, outside A) | 19.3 / 6.7, 2.88 | 21.2 / 1.6, 12.95 |
| fills, of those not refused | 44.8 / 44.0, 1.02 [0.89 .. 1.16] | 58.5 / 27.3, 2.15 [1.79 .. 2.66] |
| goes on given a fill, 60 s (A) | 44.5 / 42.3, 1.05 [0.89 .. 1.23] | 33.6 / 37.4, 0.90 [0.62 .. 1.27] |
| in flight within 1 s of the fill | 27.7 / 25.6, 1.08 [0.84 .. 1.36] | 17.7 / 14.5, 1.22 [0.67 .. 2.54] |
| back a quarter within 1 s of the fill | 54.3 / 41.5, 1.31 [1.14 .. 1.51] | 53.1 / 28.2, 1.88 [1.41 .. 2.64] |
| goes on, 60 s, all | 55.1 / 47.9, 1.15 [1.03 .. 1.31] | 53.1 / 33.2, 1.60 [1.37 .. 1.90] |

- **Speed and refusals, not direction.** At the third of the way the gap is the horizon and the refused orders: half of the low third's fills come within 10 ms of the send, of the rest within 325 ms. At live's moments the mark does tell whether the price comes back to our order (2.15).
- **The high third is not the end of the stick:** of 100, 3.4 go on within 1 s and 41.7 within 60 s (live's moments 0.0 and 27.3).
- **The takers' $ not yet arrived** (prints of the send's own ms that arrived after the calling print: 1 648 moments, 6.8 % of the $) sit in the named `reach`. With only what had arrived: A 1.11 [0.95 .. 1.30], B 2.45 [2.04 .. 2.99]. The reading does not turn.
- «From inside the stick» is by the message's stamp (803 and 573 moments); by the time of the last change 717 and 554, and the age at the third of the way is then 18 ms at the middle and 47 at 90 of 100.

## Attack (after the reading; not named marks, no bar)

- **A fresher book is not the point**: `reach` on the book from before the stick gives A 1.14 [0.96 .. 1.35] and B 2.41 [2.06 .. 2.84]; on the fresh one 1.05 and 2.67. A books inside the stick only (third of the way): 1.12 [0.75 .. 1.53], 285 moments.
- **The next second is told by the push**: the takers' $ of the 100 ms alone, no book, 3.17 [2.67 .. 3.79] (the verifier) against `reach` 2.67; the book's $ alone 1.22 [1.02 .. 1.44]. Dividing the takers' $ by the day's $ (1.55) is what made the push look weak. With no takers in the last 100 ms (97 moments) none went on within 1 s.
- **The book alone on A** (span $ over day $, third of the way): 47.5 / 42.2 / 37.0 of 100, 1.19 [1.04 .. 1.36]. **The day $ holds the hours after the send, so this form is not knowable.** The verifier's knowable ones: over the $ of the 24 h before the stick 1.08 [0.94 .. 1.22]; over nothing 1.13 [0.99 .. 1.29]; the half of the coin's own spans of the 24 h before 1.29 [1.12 .. 1.51] (685 fills), a pick after some 70 looks at the same days: a lead for new days, not a result.
- **Named marks on A by stratum**: days 1-5 / 6-10 reach 0.94 / 1.11, pulled 0.89 / 1.00; without the top coin 1.06 / 1.00; without the top hour 1.02 / 1.00; fine step 1.07 / 0.82. No stratum of the named set reaches 1.3 with a band above 1.0.
- **Live's own filled lots** (a grid; borders of live's moments; a description): `reach` low 89 lots, 25 of 100 stopped within 1 s, +50.9 R; middle 28.8 lots, 31, +4.0 R; high 3.5 lots, 43, -1.4 R. Skipping the low third would drop most of the R of these days.

Files: `fresh-book/fresh-read.md`, `fresh-book/fresh.tsv` (the marks of each moment). The cut (419 books, the takers' trades, `gate.tsv`) is on the Storage Box `tk1125-tardis-2026-11/cut/`.
