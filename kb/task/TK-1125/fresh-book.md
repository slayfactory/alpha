# TK-1125 / H-591: the whole book from inside the stick

**Result: not read yet. This commit freezes the two marks, the bar and the prediction before any outcome.**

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
