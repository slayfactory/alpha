# TK-1125 / H-591: the whole book from inside the stick

**Result: not read yet. The marks, the bar and the prediction are frozen (dc1e05c54); the blind counts are below, no outcome read.**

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
- **Gate** (rebuilt best against the last best quote of the message's ms, within 1 s; 1 439 565 compared): bid the same 91.62 %, ask 91.66 %, both 86.49 %; crossed books 0; breaks (a fresh snapshot mid-day) 492. By coin-day with over 500 compared (260): both 81.2 % at the 10th, 92.5 % median, 97.1 % at the 90th, worst 61.7 %. The quotes are a separate, faster stream, so some difference is expected; it was not split from a rebuild fault.
- **Moments**: third of the way 2 123 (fine 937, coarse 1 186), live's 733 (327, 406); 2 - 10 November match `tip-quotes.md` day by day and kind by kind (2 619).
- **Age of the last whole book at the send** (third of the way): half 15.3 ms, 90 of 100 31.1 ms by arrival in Tokyo; 14 / 29 ms by the exchange's clock.
- **A book from inside the stick**: 803 of 2 123 third-of-way moments (38 %), 573 of 733 live's (78 %). The other 62 % of the early moments still have the book from before the stick.
- **Marks against the way, step, day $, each other** (rank correlation, third of the way): reach 0.30 / 0.02 / 0.16 / -0.02; pulled -0.04 / -0.02 / -0.01.
- **Borders** (third of the way, fine | coarse): reach 0.308 / 1.104 | 0.333 / 1.191; pulled 0.988 / 1.047 | 0.979 / 1.031 (the middle third of `pulled` is a few % wide: most books barely change).
- **Power** (model): on A the third-of-way set shows 1.21 - 1.25 at 80 %, so the 1.3 bar is within reach of the data; live's moments need 1.34 - 1.42.

Files: `fresh-book/fresh-blind.md`, `fresh-book/gate.tsv`.
