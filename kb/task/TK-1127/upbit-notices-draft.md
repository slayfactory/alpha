# TK-1127 / H-567: Upbit's notices beside Binance's futures (blind count)

**Read 25.12.** **By the markets Upbit gave** (four pairs of the title's "other new" were won): 9 up, 6 down, 1 neither of 16 = 60 of 100, p 0.031. **The bar of 65 is not met.** From h + 10 s 4 of 15 by the buyer's print, 5 of 15 by the last print. The bar was not moved (critic, `tk1127-critic-2026-12-25-upbit.md`). By the title, as written below, 8 of 12 = 67 of 100: met by one pair. The markets of the text were read after that table. Note: `upbit-notices.md`. The page below stands as it was written.

Written and committed before any price is read. No $, no lot, no exit.

Owner: «а ты пробовал ивент дривен приколы?» · «в общем мой адвайс такой - искать взлом рынка в другом месте» · «либо где огромный винрейт типа 90%+» · «только если пробуешь не упарывайся жестко. сначала мвп собирай».

**Row.** Vessel «wins», an event of its own, not the stick strategy. **Thesis.** See: Upbit says that a coin gets a market in won. Do (later, not now): stand with the news on Binance's futures some seconds after it. Why: the buyers it brings are people in Korea who can buy only when the market opens, minutes or hours later; so the news is not used up in its first millisecond, as Binance's own notices are (H-562: half of the way in 1 ms, 5 ms later 0.3 - 0.7 % left). **If it is false,** the price some seconds after the first jump goes on no more often than it comes back.

**Tried before, not repeated:** Binance's own notices (H-559 blind count, H-562 stopped: the first jump cannot be had without a feed). New here: another speaker, and the question is what is left **after** the jump, at a time a slow reader has it.

## Object
- `upbit-notices/notices.tsv`: every trade notice of Upbit's public list from 1 October to 18 December 2026 (66; times are Korean, UTC + 9). The list is complete for the period (pages 1 - 8 reach back to 7 May). The list closed the door after page 8 (rate limit); it is not asked again in this count.
- Kinds, read from the title: **won** = `new_krw` + `add_krw` (19 notices); other new markets (BTC / USDT only, or no market named; 9); delisting (11); caution (19). A title that names several coins gives a pair for each.
- **Pair** = notice x coin whose Binance futures contract has traded for 24 h at the stamp. The ticker is the one in brackets; a ticker that is another coin at Binance (`US`, `ON`, `AXIS`, `MEME2`, `GEN` and the like) is checked by the Korean name, and by the price level if Upbit's coin has one; a doubt = out, counted, named. Coins without a contract are counted and named.
- Stamp = `first_listed_at`. `listed_at` is a later edit. Many stamps are whole minutes: a planned time, not the hearing.

## Counted
1. **The hearing h:** the first print 1 % away from the last print before the stamp, within 120 s after it, and the same for 2 %; ms from the stamp. Whether anything moved 1 % in the 120 s before it (known beforehand).
2. **The first jump:** from the last print before h to the furthest print within 1 s of h; its way against the kind (won up, delisting and caution down).
3. **What is left (the question):** the price at h + 2 s, h + 5 s, h + 30 s (the last print there), and from each on, in the news' way: the way at + 1, + 5, + 30, + 60 min; the furthest for and the furthest against us within 60 min; which comes first, + 3 % or - 1.5 % (within 60 min; neither = its own column).
4. The blows of 5 % of `marks25.tsv` and the live lots behind a notice, in the windows of `notices.md` (5 s, 60 s, 10 min, 60 min), by kind.
5. **Other days:** the same coin at the same minutes on its other days of the period (up to 78), the same counts 3 from the same clock time; a day with another notice of either exchange on the coin is out. For count 3 also **its own jumps:** seconds of the coin with a 1 s way of at least half of the notice's jump, same direction, no notice of either exchange within an hour, up to 50 a pair: is it the news or only a jump?

## The word (one)
**«After a won notice the way goes on»**: over the pairs of kind won that moved 1 % within 120 s, from h + 5 s the + 3 % comes before the - 1.5 % in at least 65 of 100 decided pairs, and p by the exact count against 1/3 (what a walk without a drift gives at 3 against 1.5) is under 0.05. Fewer than 10 decided pairs: not read, the count is the answer. The two pairs of one notice are one bet: p is also given by notice.

Rows without a word: the same from h + 2 s and h + 30 s; the other kinds; + 2 / - 1, + 5 / - 2.5; coins with a price step under 0.01 % of the price; by size of the first jump; with the largest pair out.

## Traps named beforehand
- About 15 pairs: a yes is a candidate for other days, never more. No cut may be moved after the prices are seen.
- Upbit is another exchange: nothing here is a claim that we hear it in time. h + 5 s is a guess of what a reader of the page once a second has.
- The coins listed are those that were already rising: the row «its own jumps» is there for it.
- Bithumb often lists the same coin near the same time; its list refuses us (403) and is not read. A move before Upbit's stamp may be its work: said beside each such pair.

## What for
Yes: a page with a lot, a stop and the book for days not seen, and the question of the feed. No: the Korean notices leave the list of TK-1127.

Drop basis: contracts not trading 24 h before the stamp; tickers that are another coin; each named. LYNUSDT is out. Tries: 1 word, about 12 rows.
