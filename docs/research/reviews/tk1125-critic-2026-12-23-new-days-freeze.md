# TK-1125 critic: the freeze page of the new days (`new-days-freeze.md` @ 3a19e1b25), 23.12.2026

**Verdict: FIX, 9 texts. With them in word for word it is PASS, no second reading needed; any other changed line comes back. The order of the three words holds. Two things are wrong on the page: February - July is not untouched by this task, and the one change (P13) is not free - drop it.**

Scope vs owner words: «пока не надо делать форвард на другие месяцы … мне надо провалидировать вообще то что у нас есать» - the page opens nothing and says so. The choice of days stays his; what the months of the past are worth was not told to him on the page.
Speed first: stored lots and file names only, five scripts of at most a minute, no engine, no lock, no price of a closed day read.
Drop basis: contracts by price step (a border found on the seen days), LYNUSDT (`В-356`), a contract's first day. No crypto contract is lost by our store: see § 4.
False positive: a yes on February - July is partly expected, passes 4 / 5 read those months and came out plus before the family was chosen; each word alone fires in about 3 % of the draws when nothing is true (2.5 % on paper).
False negative: if the true rate is half of the fair one (3.2 $ a day), word 1 is missed in 52 % of the draws on 181 days and 69 % on 108; words 2 and 3 then stay closed though the deep book may pay.

All chances are models: the seen 3-day blocks drawn again, fine step, 6/52/21, own side's price, one 500 $ deposit.

## 1. Order and quantity
- **The order keeps the 95 %.** Chance of any false word: nothing true 3 % (181 days) and 2 % (108); word 1 true 3 %; words 1 and 2 true 3 %. It holds because objects, bands and order are fixed; a word whose door is shut stays a row even with its band above zero (the page does not say it, text 4).
- **$ on the deposit is the right first quantity.** The daily mean is the same test ($ over a fixed number of days). By mean over SE on the seen days: $ 4.8, sum of R 4.9, mean R a lot 6.7. Mean R sees more, but answers another question: it does not see missed lots or how many blows came. It goes beside, as a row.
- The $ must be told as fixed 5 $ at the stop, without reinvestment; the row «with reinvestment» is not the word.

## 2. P13, the order's life by 12/104/42: drop
| the day before's step | base $ | P13 $ | difference | mean/SD | lots only in P13 |
|---|---|---|---|---|---|
| fine | 1 000 | 990 | -10 [-118..143] | -0.03 [-0.08..0.02] | 40 a grid, -0.09 R |
| every contract | 1 360 | 1 089 | -270 [-613..15] | -0.07 [-0.15..0.01] | 186, -0.21 R |
| coarse | 359 | 127 | **-232 [-528..-14]** | **-0.10 [-0.20..-0.02]** | 145, -0.24 R |

- **Not a simplification: a tenth more lots, all late.** 99 % of the new ones fill more than 1 s after the order, median 7 s, and make nothing. The stored lots stay one for one.
- By the letter of PS-1508 it could go in («refused only if below the base»), and I put it into my own sentence for the look (`recheck-map` § 6). I take that back: «not below by its band» was a rule for a replacement nobody could tell apart, not a reason to change the book that was checked.
- The corrected base is no obstacle: on the fine step it moved by 0.04 $, its three new lots are coarse. But every mark behind words 2 and 3, the price walks and the trades the owner looks at are 6/52/21. No word of the owner asks for one MACD on the order (`В-351`, `В-353`, `В-354`, `В-360` read).
- P13 runs beside as a row, one more cell of the same pass.

## 3. What is expected
- **«385 $ of 49 days» is 48 days** (30 + 18), 8.0 $ a day; October 19.8. The 500 $ is the fit and the November - December rate together, not the fit alone.
- 98 / 80 % came from the older protocol. For this book:

| chance | 181 days | 108 days |
|---|---|---|
| word 1 at 6.3 $ a day, 3-day blocks (normal / drawn) | 96 / 99 % | 81 / 90 % |
| the same, blocks of 13 days (6 blocks only) | 89 % | 69 % |
| word 1 at 3.2 $ a day | 48 % | 31 % |
| word 2 at half its size, alone / with word 1 | 87 / 86 % | 65 / 61 % |
| word 3 at half its size, alone / with 1 and 2 | 47 / 42 % | 31 / 21 % |

- The sum itself: 181 days 1 146 $, 95 % of the draws 540 - 1 750; 108 days 684 $, 220 - 1 150. The word needs about 610 and 460 $.
- Blocks longer than 3 days widen the SD (312, 344, 362 $ at 3, 6, 13 days): October and the rest are two rates, and the draws of 3 days do not see a month without blows.

## 4. Holes and stops
- **February - July is seen by the family.** `retune/SPEC.md`: passes 4 / 5 opened every fast coin-day of 12.12.2025 - 13.11.2026, +0.87 and +1.36 %, and the direction was chosen after them; clean months by the loose count: 0. They are clean for the numbers of this rule only. The days after 18 December are clean for both.
- **«Master as of the look»** lets the engine change between the page and the look. A commit, a hash and three reference numbers close it.
- **«Else the days after»**: two stretches and no rule which, and a way to go to the second after a bad count on the first.
- **No rule for a defect found after the $.** This is the widest door: a lot, a coin or a day is always there to be «repaired».
- **Coins that did not exist, delisted ones: no hole, counted by names.** 575 contracts of the store have a file in February - July, 54 of them are gone by October. Binance's public archive has 149 more names in those months, by the names all stocks, funds, metals and oil, out by `В-175`.
- **The list's coins only:** the prepared contexts of the past months hold only the coins of «Список»; run on them the look would be another rule. Contexts for every contract and the step tables come first (cost not counted).
- **The vendor's books:** our probe of 07.12 says from 28.06.2025; none of February - July is stored, none compared. On the seen days 0.9 % of the fine lots have no book before the blow and 1.1 % no walked exit. The page charges such a lot the mean of the others: if the missing ones are the worst seconds, that is a gift.
- **«Under 200 lots»** is the wrong floor: at 200 lots word 2 sees half its size in 29 %, and 190 deep with 10 thin would pass. The floor goes on the smaller kind. Word 1 has no floor: few blows are an answer.
- **Fee, funding:** the fee is fixed on the page, right. Funding: no seen lot crosses a 4-hour mark, the longest hold is 53 s; no rule needed (contracts on hourly funding not counted apart).

## 5. What reads like a promise
- «A fair reader expects about 1 150 $»: a point without its spread. → the range, and that fills are a model.
- «Word 1 yes: the smallest live orders»: a yes says nothing of the queue, the reject or the 4 ms; no such order was ever sent. → a question to him, not a consequence.
- «The other way: the blow lives in some months only»: an excuse written in advance. A band under zero means the rule lost where it was not fitted.
- «A yes makes a line of the size rule»: → a candidate.
- His sentence is quoted with «есть»; the card has «есать».

## Texts
1. **§ 1, whole:** «The owner names one of two stretches before anything is opened; it is written here with the date and does not change after the counts of § 5. (a) February - July 2026, 181 days: clean for the numbers of this rule, not for the idea - passes 4 / 5 of this task read those months and came out plus before the family was chosen; a yes says "the numbers hold", not "never seen". (b) 19 December 2026 - 5 April 2027, 108 days: clean for both. The other stretch is a second look with its own page. Until the look no site, table or log shows a day after 18 December. The counts of § 5 are pushed before $ is joined.»
2. **§ 2, in place of «One change» and of the engine line:** «No change against cell 1504: the order's life stays MACD 6/52/21. Engine and readers: commit d88777c3e; the hash of the binary and the full key string are copied here before registration. A later commit only if every lot of the seen days is byte-equal. Gate on the seen days, fine step: 1 000.67 $, 406 trades, drawdown 52.4 $.»
3. **§ 2, contracts and price:** «Every USDT contract of the tick store, crypto only (`В-175`), those that died later included; LYNUSDT out. Contexts are built for every contract, not for the coins of the list. The step of the day before over the price as in `thin-window.md`. A lot without a walked exit takes the model's price less the mean gap of the worst quarter (model less walk) of the walked lots, and is counted.»
4. **§ 3, first lines:** «$ = the sum over the days on one 500 $ deposit, 5 $ at the stop throughout, no reinvestment. Blocks of 3 days from the first day, the last one short, 4 000 draws, percentile band, seed 1. A word whose door is shut is printed as a row and is no word, whatever its band.»
5. **§ 4, add:** «P13 (the order's life by 12/104/42); mean R a lot; the worst of the three prices; the band of word 1 with blocks of 13 days; months above zero of all; «Список», if its tables exist for the stretch.»
6. **§ 5, whole:** «Read before $ is joined, each may stop the look; a stop leaves the days unread and the page as it is. (1) The gate of § 2 fails. (2) Under 99 % of the contract-days of Binance's archive (crypto) are in the store; the missing are named. (3) The blows of 5 % counted from the raw prints by `blowlist` and those of the engine differ by more than 1 %. (4) Over 5 % of the lots without a walked exit: the books are fetched first; still over 15 %: the look is not read. (5) Prints outside the vendor's best bid and ask: the share on the new days is over twice that of the seen days. Over 15 % of the lots without a book before the blow: word 2 is read on the $ taken by the blow (413 000 $), decided on this count alone. Under 100 lots a grid of either kind: that word is not read. Word 1 is read at any number of lots. The bounds are ours.»
7. **§ 5, last line:** «After $ is joined nothing goes: no lot, coin, hour or day. A defect found then is described and its lots are counted without their $; it is repaired only if the same repair is run on the seen days; both numbers are printed, the first one carries the word unless a verifier who has not seen the $ calls the first run invalid.»
8. **§ 6, whole:** «Model, not a forecast: at 6.3 $ a day (the seen days less the fit, at the rate of November - December, 385 $ of 48 days) 181 days make 1 146 $, 95 % of the draws 540 - 1 750; 108 days 684 $, 220 - 1 150. A word needs about 610 / 460 $. Word 1 is seen in 89 - 99 / 69 - 90 %; if the true rate is half of that, in 48 / 31 %. Word 2 at half its size, with word 1: 86 / 61 %. Word 3 at half, with both: 42 / 21 %. A month without blows is in none of these.»
9. **§ 7, whole:** «Word 1 yes: the rule earned, on the model's fills, on days its numbers were not chosen on. The queue, the reject and the 4 ms are not tested by it; the smallest live orders would test them, and that is a question to the owner. «Not told apart»: no money; months beside the number of blows. The other way: the rule lost where it was not fitted; it is not traded, and any reason found afterwards is a guess for other days. Words 2 and 3, yes: a candidate for size or entry, tested on days after. No rule changes on the days of the look.» And the quote in the head: «то что у нас есать».

Development: the cheapest gain is the choice of (b) recorded from now on, with the vendor's books fetched day by day and nothing read: it costs disk, not a look; (a) can be read first as «the numbers hold». Both, each with its page, tell more than one.
Not checked: the vendor's books of February - July (existence by our own probe note only), the disk and hours for contexts of every contract, the 149 names one by one, that `blowlist` runs on months before October.
Reproduce (srv): `/data/tk1125/critic-recheck/` `n0.py` - `n5.py`, `n1.txt`, `n2a.txt`, `n2b.txt`, `n5.txt`, `names-missing.json`.
