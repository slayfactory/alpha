# TK-1125 / H-593: going in at once where the stick has stopped with money ahead

**Result: not read yet. The rows, the bar and the guess are frozen; the blind counts and power are below, no money read.**

Owner: «ищем взлом для вот этой стратегии где купить в конце палки так чтобы ебало себе не сломать если что» · «хотяб верхнюю/нижнюю треть четверть пятую» · «либо где огромный винрейт типа 90%+» · «если 5 стоп, тогда должна быть минимум 5 прибыль, а желатеьно соотношение 1к1.5 или 1к2 или даже 1к3» · «запрещено пользоваться пересидкой как взломом системы» · «проверь еще с ебаным шагом цены монеты».

**Thesis.** Much money ahead and nobody pushing for 100 ms means the hand has stopped; the hole is still open, so the first who buys gets the return without waiting for a second hit. False if the high third of `reach` earns no more a lot than the other thirds, or not above zero after the book and the fees.

**Known before.** H-479 (market at a stall of 20 - 500 ms, old ladder, no mark: -213 .. +424 $, best price +640 .. +884, worse than the limit at the extreme); L-1164 (deeper, later, earlier limits). H-591 (`fresh-book.md`): `reach` tells whether the price goes on within 1 s (39.1 / 25.9 / 3.4 of 100), not how the filled limit ends (1.05).

## Frozen (stage 1, 1 - 10 November, a finding stage: the mark was found here)

- **Moments** of `fresh-book.md` with their `reach` and its third borders by kind and step class (high third = nobody pushing, much ahead). Three sets: **one a stick** (the first of either kind, the named one), live's moments, third of the way.
- **The send** = arrival in Tokyo of the calling print. An order reaches the venue 4 ms after it.
- **Price at arrival** = the first book record at or after the arrival, if within 100 ms; else the best quotes then; else the first print from it. Levels kept within 30 % of the price; a lot past the last level takes its price.
- **Entries.** (a) market, the whole lot walked through the book, taker 0.035 %; (b) post-only at our side's best price in the book known at the send, refused if it would cross at arrival, filled only by a print strictly beyond it within 1 s, maker 0.014 %.
- **The lot** = 5 $ at the stop with fees, at most 500 $, planned on the best price known at the send.
- **Stops.** The extreme, a hair beyond (0.1 % or one price step, the larger); beside it a quarter of the way beyond the extreme. A print at or past the level triggers; the taker exit arrives 8 ms later (news 4, flight 4), walked through the book.
- **Way out.** 10 s after the fill (live's stand-in); beside it a limit half / the whole way back from the extreme to the reference price (maker, placed 8 ms after the fill, filled by a print strictly beyond), 60 s at most, then the market.
- **Live's limit beside** = a maker at the extreme on the same moment: sent at the send, refused if it would cross, life 5 s, filled by a taker print strictly beyond, live's stop (a quarter of the blow, 0.3 - 5 %), out after 10 s.
- **One 500 $ deposit beside:** lots in the order of their fills; one is taken when the open lots' $ plus it stay within 500 $ (no leverage).
- **The bar:** one a stick, market, stop at the extreme, 10 s, the high third of `reach`: R a lot above zero with its 95 % band by coin-days, and above the other two thirds together (the difference's band above zero).
- **Guess:** not met. R a lot of the high third between -0.10 and +0.05: the entry is already well off the extreme (a third of the way, or 2 %), so the stop is far and the fees and the spread eat the small return. Post-only fills mostly when the price goes back to the extreme, so it reads like live's limit, not better.

## Added 26.12, before any money was read (the verifier of H-591)

The high third of `reach` goes on in 3.4 of 100 within 1 s but in 41.7 within 60 s (live's moments 0.0 and 27.3): the mark says nobody is pushing this second, not that the stick is over. The frozen rows and bar stand. Beside them:

1. **Way out 1 s and 3 s** after the fill, as well as 10 s.
2. **The takers' $ counted by their arrival** (prints of the 100 ms that had arrived at the send): `reach` with it, and **the push alone** (those $, no book; its B is 3.17 against 2.67) in place of `reach`, the high third = the least push. Third borders by kind and step class over all moments, blind.

Code `looks/src/tipquotes/enter.rs` (`alpha-look tip-quotes --stage enter-blind | enter-read`); the books recut with 65 s past the last moment (`fresh_book.sh`, `AFTER=65000`). Speed base: H-591's marks 19 s and reading 16 s on 8 threads; lever: the cut, no engine run.

## Blind (no money read)

- The books recut with 65 s past the last moment: 419 of 419 coin-days, 1.2 GB, crossed 0. All 2 856 moments have a market order, the price at arrival from the book in every one (no best quotes, no prints).
- **Named set** (one a stick): 762 / 694 / 683 lots by the thirds of `reach`; the high third's lot is 455 $ at the middle (37 of 100 at the 500 $ cap: the stop is near the entry), the low third's 176 $.
- **Power** (model, clustering x 1.5): a mean R above zero shows at 80 % from 0.13 a lot (R sd 1) or 0.26 (sd 2) in the named high third; live's moments 0.22 / 0.44.

Files: `enter-at-once/enter-blind.md`.
