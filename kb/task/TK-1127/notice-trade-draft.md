# TK-1127 / H-562: with the exchange's notice (the page before any $)

Owner: «а ты пробовал ивент дривен приколы?» · «в общем мой адвайс такой - искать взлом рынка в другом месте» · «только если пробуешь не упарывайся жестко. сначала мвп собирай» · «таймер мне совсем не нравится» · «высокий стоп это попытка взлома системы».

**Row.** Vessel «wins», an event of its own, not the stick strategy. **Thesis.** See: a new notice of Binance whose title says that a coin we trade is delisted, gets the Monitoring Tag, is swapped or merged, or is listed on the spot. Do: one market order the notice's way, L after its stamp. Why: those who hold the coin or lend against it are told to leave (or can enter) by a date, and those who read by eye or by a slow poll come 1 - 3.5 s after the stamp; a machine reads a title at once. **If it is false,** the price at stamp + L already holds the move, or it comes back before we are out.

**Where it comes from.** `notices.md` (H-559, blind): 31 blows of 5 % and more behind 13 notices of 1 October - 18 December, all 0.9 - 3.5 s after the stamp, other days 0.04; on 15 pairs that moved 3 % none moved before the stamp, the median 2.3 s after it. An outsider's note says the same of his own study: the market answers 2.3 - 2.9 s after the stamp, and his way in was paid only within 0.1 s (`github.com/sshworld/trade-bot`, pull 6, a claim, not checked).

**Seen, so not a blind check:** which kinds move, which way, the size of the first blow. **Not seen:** any price at stamp + L, any book, where the price goes after the blow, any $.

## Object
Every notice of 1 October - 18 December of the kinds below, **each coin of ours it names** in the clause of that kind, moved or not. Kind and way are read from the title (the body only for the coins of «Multiple … Contracts»), by words fixed here:

| words of the title | way |
|---|---|
| «Will Delist» (futures, spot, margin, loans) | short |
| «Extend the Monitoring Tag to Include» (the coins of this clause) | short |
| «Contract Swap», «Token Swap», «Merger», «Rebranding» with a new contract | long |
| «Will List … » on the spot, the futures traded already | long |
| «Remove the Monitoring Tag / Seed Tag» (the coins of this clause) | long, a row of its own: not in the word, no such blow was seen |

A second notice on the same coin within 24 h is told apart (PNUT, 15 December: three posts). A coin whose contract is not trading at the stamp is out and counted. Nothing else is traded.

## The lot
Send at stamp + L, 4 ms flight, market, by **the first book after the arrival**, walked by levels (PS-1567's rule), taker 0.035 %. Size: 5 $ of risk, at most 500 $, at most a tenth of the coin's $ traded in the hour before. Stop 1 % from the entry, market by the first book after its own arrival. Way out: the colour of MACD 12/104/42 on closed 0.25-s bars turning against the lot, as the live strategy leaves (no clock). Books of the coin-hours are fetched by the vendor's key.

## The word
$ a notice (the sum over its coins), **L = 100 ms and L = 500 ms**, Holm over the two; the band over notices (resampled), since coins of one post are one event. «The notice pays at L» = above 0 with its band, and without the best notice, and without the best coin. Seen at 80 of 100 is counted beforehand from the spread of $ of the same order sent at random minutes of other days, scaled by the notice's own move (the critic: say a better way).
Also counted first, no $: notices, coins, lots that found a book within 1 s, the spread and the $ within 0.5 % at stamp + L.

## Rows without a word
- **The whole curve of L:** 4, 50, 100, 200, 300, 500, 750, 1 000, 1 500, 2 000, 3 000 ms: where the $ reach zero is **how late we may hear it**, the number everything hangs on.
- By kind; long and short; stop 0.5 and 2 %; out by a limit at 5 and 10 %; a limit order in place of the market one at the price of the stamp + 0.3 %.
- The other side: against the blow at its end (8 of 23 pairs turned by 5 % within 1 - 2 s), as the live strategy would stand, in lots only.
- $ of the deposit, fall, won, months, as the owner's set.

## Traps named beforehand
- **The stamp is not the hearing.** The list shows a stamp; nobody has measured when the page, the feed `com_announcement_en` or the app shows it. If all see it 1 s later, L = 100 ms is not to be had by anyone. No $ of this page is a claim that it can be earned.
- Thirteen notices moved; kinds and ways were learned on them. A yes is a candidate for days not seen, nothing more.
- A book thinned out by those who know: the walk by levels takes it as it stood 100 ms before.
- The exchange may halt or cap: a futures delisting cuts the price bounds and the leverage; the lot must be able to leave before the settlement (it leaves within seconds here).
- One post with many coins is one bet: the cap of 500 $ is per coin, the deposit is one; lots of one post share it in the order of the title.

## What for
Yes: one question to the owner, a key that only reads, and a logger of the feed's arrival for some weeks; and days not seen (his word, В-358). No, or a zero before 300 ms: the notices are left to those who stand nearer, and only the filter stays («do not stand against a coin in the first minutes after such a notice»: 4 live lots in 79 days).

Drop basis: none; every notice of the kinds stays in the table with its cause. Tries: 2 words, about 20 rows. Critic: to come.
