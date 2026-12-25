# TK-1127 / H-569: Upbit's notices on days nobody here has looked at (page, nothing of it has been run)

The critic's seven texts of 25.12 are in (`docs/research/reviews/tk1127-critic-2026-12-25-upbit.md`: FIX, with them PASS). Reader and code of his: `upbit-critic/`.

Owner: «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «либо где огромный винрейт типа 90%+» · «если 5 стоп, тогда должна быть минимум 5 прибыль, а желатеьно соотношение 1к1.5 или 1к2 или даже 1к3» · «только если пробуешь не упарывайся жестко. сначала мвп собирай».

**Row.** Vessel «wins», an event of its own, not the stick strategy. **Thesis.** See: Upbit says that a coin gets a market in won. Do: buy it on Binance half a minute after the first jump, out at + 10 % or - 5 %. Why: the buyers in won cannot buy before the market opens, an hour or more later; those who know hold on until then. **If it is false,** + 10 % comes before - 5 % no more often than the two distances alone give.

## Where it comes from (seen: 1 October - 18 December 2026, H-567, `upbit-notices.md`, executor's, not verified)
- By the markets Upbit gave (four pairs of the title's «other new» were won: ON, STABLE, NOT, BNB): 16 won pairs, 14 without. From h + 5 s, + 3 % before - 1.5 %: 9 up, 6 down, 1 neither = 60 of 100, p 0.031; the bar of 65 is not met and was not moved. From h + 10 s 4 of 15: the nine wins are mostly the next step of the exchange's price limit, within 1.8 s.
- **What a slow reader keeps:** won, bought from h + 30 s, + 10 % before - 5 %: 11 of 16 paid, + 4.4 % a trade after fees; picked by the critic after 192 cells (around it, h + 5 s to h + 300 s, 9 - 13 of 16). The 14 without won: 7 paid, + 0.4 %.
- **Pinned** (at h + 1 s at most 0.25 % given back from the high of the first second): from h + 5 s with 3 / 1.5 11 of 12 pinned pairs go on, 0 of 15 others. The price limit is moved with the mark price, the bids wait at it, nobody sells below. «Few prints» was its shadow; u ($ of the second over $ of the day) does not divide the seen pairs (5 of 13 against 6 of 14).
- «14 down» of the pairs without won is not a seller's count; - 3 before + 1.5 came in 8 of 14.

## The days
**1 January 2024 - 11 December 2025.** No study of this task has opened them; the reserve and check months of 2026 (`В-358`, `В-348`) stay shut, also for this page, and so do the days after 18 December. Older rules of the project did read parts of 2024 - 2025 for breakouts; no notice was ever beside them. Tape: Binance's public daily files (`data.binance.vision`, futures aggTrades, with their checksums), only the day of the stamp and the next one when the hour runs past midnight, into memory, each file dropped after its pairs are cut out (from 24 h before the stamp to 2 h after it).

## Object
- Every notice of Upbit's own list whose title says a new market («신규 거래지원», «디지털 자산 추가», «마켓 추가» and the older forms, listed in the note).
- **The market:** per coin, from the text for every post with several coins; for a post with one coin the title, checked against the first won candle of Upbit's own address; where the coin has no won market today, or the dates disagree (14 coins, named in the critic's record), the text is read first. ALT and POKT are without won. Table: `upbit-past/markets-past.tsv`, column `from`.
- Pair = notice x coin whose USDT contract on Binance has traded 24 h before the stamp. Names proved as in H-567 (`pairs.tsv`): a table with a reason, committed before any price of these days is read.
- h = the first print 1 % away from the last print before the stamp, within 120 s after it. No such print: counted, out of the words. Moved 1 % in the 120 s before: stays in, a row apart. **A pair whose first second from h goes under 3 % has no hearing: counted, out of the words** (HYPE). A pair that moved 5 % and more in the 10 min before the stamp is a row apart.
- **Our price** = the highest price a buyer paid within 1 s after the first buyer's print at or after the start; the first print itself is a row. **A stop leaves at the first seller's print 100 ms after the bar was crossed, at its real price**; + 10 % leaves at + 10 % once a print stands beyond it. How long after the start the first buyer's print came is printed.
- Fees 0.10 % for both ways.

## Counted first, before any price after h + 5 s
Pairs by kind and year; pairs without h; the first jump and the prints in it; the wait for our price; the share seen at 80 of 100 for each word. A word with under 30 pairs is not read.

## The words (two, Holm)
+ 10 % for us before 5 % against, from our price, within 60 min; neither in 60 min = the way at 60 min after 0.10 % of fees, paid when over 0.
1. **«After a won notice the way goes on»**: bought from **h + 30 s**, at least 45 of 100 paid, the 95 % band (days drawn, 4 000 draws, seed 1) over 36. Seen pairs: 11 of 16, picked after the look.
2. **«What a feed would be worth»**: a won pair that is **pinned**, bought from **h + 5 s**, is paid by the same + 10 / - 5 at least 60 times in 100, the band over 36. Seen: 8 of 10. It answers only whether speed is worth paying for.

Beside each word: % a trade after fees with its band, by year; $ of a 500 $ lot is that times five and is called a model until a book is read.

## Rows without a word
Word 1 from h + 5, 10, 60, 300 s; 3 / 1.5 (the old word, from h + 5 s), 5 / 5, 20 / 5, 10 / 10 %, an hour with a stop of 5 %; the way at 1, 5, 30, 60 min, the furthest for and against (МПП, МПУ); a new coin against a won market added to a coin Upbit had; by year and half-year; pinned or not; coins with a price step under 0.01 % of the price; the largest coin, day and pair out; pairs that had moved before; the first print as our price.
**Without won** (40 pairs, 23 posts; does not decide): sold from h + 5 s and h + 30 s, - 3 before + 1.5 and - 10 before + 5; bought as word 1. u: a row.

## Traps named beforehand
- **The hearing.** h + 30 s needs one request in 12 s. h + 5 s needs a request asked by the jump itself, and proof that the list already shows the post; not measured.
- **The wall.** Behind a jump of 15 % the exchange lets nobody buy higher; a price seen there may not be had. Hence our price by the worst buyer's print of a second; the size it could bear is not asked here (the vendor's books of 2025 may tell, a later page).
- A post's stamp may have been set anew by a later edit: a pair without h goes into the count, not under the table.
- The list shows posts that still stand; deleted ones are missing.
- Pairs of one post and of one day are one bet.
- 2024 - 2025 is another market: what holds there and in 2026 is more than either alone; what fails there leaves 16 pairs, a row for new days and no more.
- Public studies of Upbit's listings in 2024 - 2025 exist; nobody opens them before the run.
- These days are used up for this idea by one reading.

## What for
A yes on word 1: a page with a lot, the size by the book at h + 30 s, funding within the hour. A yes on word 2: the question of the feed to the owner. A no on both: the Korean notices leave TK-1127's list, the seen pairs stay as a row for new days.

Drop basis: contracts not trading 24 h before the stamp; tickers that are another coin; days without a public file; each named and counted. LYNUSDT is out. Tries: 2 words, about 25 rows; the words come from about 60 numbers of H-567 and the critic's 192 cells, all on the seen days.
