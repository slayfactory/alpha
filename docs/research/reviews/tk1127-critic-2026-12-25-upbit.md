# TK-1127 critic: Upbit's new-market notices, H-567 as counted and the page of H-569 before any run, 25.12.2026

**Verdict: FIX, 7 texts; with them taken PASS, no second reading needed. The lead is alive, but not where the page puts it. By the markets Upbit really gave, H-567's word is 9 of 15 = 60 of 100, under its own bar of 65. From h + 10 s it is 4 of 15: 8 of its 9 wins come within 1.8 s of the entry, on the next step of the exchange's price limit. What survives a slow reader is the wide distance: from h + 30 s, 10 % for and 5 % against, 11 of 16 won pairs are paid. That should be the word. Word 3 does not divide even the seen pairs; word 2 rests on a count nobody made.**

Read: `upbit-past-draft.md`, `upbit-notices-draft.md`, `upbit-notices.md` and its tables @ f03239946, `looks/src/upbit/`, `upbit-past/list.tsv`, `markets-seen.tsv`, `markets-past.tsv` @ d6d62a6a7, `В-348`, `В-358`, RULEBOOK § 2. Code and output: `kb/task/TK-1127/upbit-critic/`.

Scope vs owner words: «сначала мвп собирай» - three words become two, no new source; «если 5 стоп, тогда должна быть минимум 5 прибыль … 1к2» - the new distance is 10 against 5; «огромный винрейт типа 90%+» - 11 of 16 is not that; the one place near it is named in Development with what it costs.
Speed first: four passes over the tape of 31 pairs, each under a minute; Upbit was asked only through its official market and candle addresses, dates kept, no price; its list of posts was not touched.
Drop basis: 4 conditions (contract under 24 h, another coin's ticker, no h, LYNUSDT), 2 checked as detectors: BNB is the one pair without h of 31; HYPE's h is noise (0.10 % in its first second, all others 3.09 % and more) - text 4.
False positive: h + 30 s with 10 / 5 was picked by me after 192 cells of start x distance x fill x kind; around it (h + 5 s to h + 300 s) 9 - 13 of 16 are paid, so it is no single cell, but only the new days count. At a true 36 of 100 the word says yes in 2.2 cases of 100 (model).
False negative: 75 pairs show a true 55 of 100 in 86 cases of 100 as the first of two words, a true 50 in 59 (model). Word 2 as written would miss a true 55 in 43 to 64 cases of 100.

**Opened by me:** seen days only (1 October - 18 December 2026), prices of the 31 pairs. No lot, no $ of a lot, no price of 2024 - 2025 or of the closed months. One thing reached me from outside: a feed seller's line about the peaks of 107 listings «since April 2026», which touches closed months; not used.

## 1. H-567 as counted

**Reproduced with my own reader:** h, the first jump, its prints and the label from h + 5 s are equal on all 30 pairs that moved (8 / 4 / 1 won, 3 / 14 other).

**The kind from the title is wrong for 4 of 18 «other new».** ON, STABLE, NOT and BNB opened in won on the day of the post (Upbit's own market list and first candle; the coordinator found the same in the texts). Set right, first buyer's print, + 3 before - 1.5:

| start | won, 16 pairs: up / down / neither | other new, 14 pairs |
|---|---|---|
| h + 5 s | **9 / 6 / 1** (p against 1/3 = 0.031; bar 65, got 60) | 2 / 12 / 0 |
| h + 10 s | **4 / 11 / 1** | 1 / 12 / 1 |
| h + 30 s | 6 / 9 / 1 | 2 / 11 / 1 |
| h + 60 s | 7 / 8 / 1 | 6 / 7 / 1 |

- So «won goes on» at 3 / 1.5 is a statement about seconds. Times to + 3 % of the nine: 41, 916, 983, 995, 1 000, 1 007, 1 012, 1 776 and 10 350 ms.
- **Why.** On GTC, BMT, HAEDAL, IOTX and NOT the new highs print once a second, 30 - 150 ms past the full second, each step within some ms: the price limit is moved with the mark price, the bids wait at it, nobody sells below. The last print is then a price at which nothing can be bought. At h + 5 s four pairs stood exactly there (GTC, BMT, HAEDAL, IOTX); the first buyer's print came 370 - 785 ms later, at the same price, and all four count as up.
- **«14 down» is not «given back wins».** It says the price fell 1.5 % before rising 3 %. A seller needs - 3 % before + 1.5 %, and that was not counted: 8 of 14 by the right kinds (8 of 17 by the titles). At the worst price of the next second 6 of 14; from h + 60 s 1 of 14.
- The way after an hour does divide: from h + 30 s (`w60m_30s`) 12 of 16 won pairs are over 0, middle + 12.3 %; 8 of 14 others, middle + 0.7 %.

**«Few prints» is more than the pick, but it is not «few sellers».**
- All seven are won pairs once NOT is set right. The best of all cuts, labels shuffled 100 000 times: p = 0.001 over all pairs, 0.006 when shuffled inside each kind.
- The page's scale u does not carry it: below the middle of u 5 of 13 go on, above 6 of 14; best cut p = 0.68. Word 3 would test on new days what is already absent on the old ones. $ of the second: 6 of 13 against 5 of 14.
- What the prints stand for: **pinned**, the price at h + 1 s has given back at most 0.25 % from the high of that second. 11 of 12 pinned pairs go on, 0 of 15 others (gap between 0.24 and 0.41; none of 100 000 shuffles as good; one of 6 scales I tried, after the look).
- It holds only for the first seconds: from h + 10 s with 3 / 1.5 pinned won pairs give 2 of 10; from h + 30 s with 10 / 5 pinned 6 of 10, not pinned 3 / 1 / 1.

## 2. The days

- **Honest for the page.** `В-358` («пока не надо делать форвард на другие месяцы … мне надо провалидировать вообще то что у нас есать») answers a proposal to open February - July 2026 for the trades of TK-1125; `В-348` («оптимизируй будущее смотри прошлое») is this very plan. The page touches neither those months nor days after 18 December.
- **A coordinator's fork**, not the owner's word: public files, no $, no key, no order. One line to the owner after it, since these days are used up for this idea by one reading.
- Because of that the words must be right before, not after: this is the reason for the seven texts.
- Public studies of Upbit's listings in 2024 - 2025 exist (one is titled «The Dying Upbit Listing Pump»). I did not open them; whoever fixes the page should not either before the run.

## 3. Do the words decide

Pairs from `markets-past.tsv` and the first days of Binance's contracts (`markets.txt`; contracts taken off long ago are missing: an undercount):

| | won: coins / pairs / days | without won: coins / pairs / posts |
|---|---|---|
| 2020 b - 2022 (28 posts not read) | 21 / 10 / 8 | 18 / 11 / 8 |
| 2023 | 14 / 9 / 9 | 17 / 4 / 4 |
| **2024 - 11.12.2025** | **123 / 75 / 72** | **60 / 40 / 23** |

- **Word 1:** 75 pairs on 72 days are enough. A true 55 is seen in 91 of 100 as the only word, 86 as the first of two, 81 as the first of three (model).
- **Word 2:** 40 pairs, but 23 posts: between 23 and 40 independent bets. A true 55 is seen in 36 - 57 of 100 as the first of three. Reaching back to 2023 adds 4 pairs; to 2020 some 11 more, from a market with other limits and another crowd, and a yes could then come from years that say nothing about now. **It stands on the period as it is, as a row without a word.** It is also the one that needs the notice within 10 s and, for posts with several coins, a second request for the text.
- **Must all 120 texts of single-coin posts be read first? No, 14.** Upbit's own candles show in which month each won market opened: 104 of the 118 titles that say won are confirmed, 2 are refuted (ALT of 4070 and POKT of 4133, both from two-coin titles, won only in 2025), 12 coins have no won market today and cannot be checked so (STG, BLAST, GAL, UXLINK, DRIFT, BONK, OM, SOPH, RVN, OMNI of 5375, IP, CPOOL). The other way round no title without won hides one (MMT got won by its own post a day later). Fourteen texts are three minutes at one request in 12 s.
- **Word 3:** falls by section 1; and with 45 pairs a half a true difference of 15 points is seen in 21 of 100.
- **Break-even 36** is right for exact fills. With the way out at the first seller's print 100 ms after the bar was crossed the six lost won pairs cost 1.95 %, not 1.5: 41 of 100. For 10 / 5 the loss at the middle of five was 4.6 % after fees: 36 is on the safe side there.
- **The price rule** gives the same label as the last print on 30 of 30, but it is not enough at the wall: that print is the first of a step and belongs to whoever waited in the queue. At the worst buyer's price of the next second 3 / 1.5 from h + 5 s falls from 9 to 7 of 15; 10 / 5 from h + 30 s stays at 9 / 5 / 2 (+ 4.31 against + 4.41 % a trade).

**Is `w60m_30s` fit to be the word? The start yes, the measure no.** «Over 0 after an hour» has no stop, and its four losers lose 7.1, 9.1, 9.5 and 24.7 %. With a stop, bought in won pairs, after fees, mean % a trade / pairs paid of 16:

| start | 5 / 5 | **10 / 5** | an hour, stop 5 |
|---|---|---|---|
| h + 5 s | + 2.88 / 13 | + 6.35 / 13 | + 21.44 / 10 |
| h + 10 s | + 0.72 / 10 | + 3.22 / 10 | + 11.26 / 9 |
| **h + 30 s** | + 2.26 / 12 | **+ 4.41 / 11** | + 13.03 / 11 |
| h + 60 s | + 2.18 / 12 | + 3.43 / 10 | + 3.33 / 8 |
| h + 300 s | + 1.99 / 12 | + 1.93 / 9 | + 3.02 / 8 |

The same purchase in the 14 other pairs from h + 30 s, 10 / 5: + 0.41 %, 7 paid. The gap between the kinds at that start is 69 against 50 of 100, on few pairs.

## 4. The hearing

- **The market itself hears 0.8 - 1.9 s after the stamp** (h on 30 pairs, middle 1.3 s). So h + 5 s is 5.8 - 6.9 s after the stamp, h + 30 s is 31 - 32 s.
- **One request in 12 s:** for h + 30 s enough on every notice (12 s and the answer at worst). For h + 5 s it is in time on about half of them (model: 6.2 of 12 s).
- **What h + 5 s would need:** not a faster poll but a question at the right moment. The jump is on our own stream: 27 of 30 pairs, 15 of 16 won, made 5 % within the first second. Ask the list only then: 1 670 such rises in 79 days, 17 a day at the middle, 119 at most. Still open: whether the list as served already shows the post at that moment. Nobody has measured it; one reader at 12 s, writing its own clock beside `first_listed_at`, answers it in some weeks (a new-market post every 3 days).
- **Publicly known, all from sellers or hobby authors, nothing independent:** Telegram relays 150 - 500 ms ([comparison by a seller](https://dev.to/cryptolistingws/i-compared-5-ways-to-get-binanceupbit-listing-alerts-to-a-trading-bot-telegram-bot-vs-twitter-1p02)); a home-made watcher of the notice board 2 - 5 s ([guide](https://gist.github.com/francis-codex/6f5bd991faf046325c96b249955c0bbd)); paid streams «within milliseconds» ([one](https://newlistings.pro/upbit-websocket-listings)). I found no notice method in Upbit's official API and no published limit for its list.
- Error 1015 is a limit [set by the site's owner](https://developers.cloudflare.com/support/troubleshooting/http-status-codes/cloudflare-1xxx-errors/error-1015), temporary, of a length it chooses. Going around it with more addresses is not proposed.

## 5. The seven texts

1. **H-567, note and page:** «By the markets Upbit gave (four pairs of the title's "other new" were won): 9 up, 6 down, 1 neither of 16 = 60 of 100, p 0.031. The bar of 65 is not met. From h + 10 s 4 of 15. The bar was not moved.» The line «3 up, 14 down» gets: «this is not a seller's count; - 3 before + 1.5 came in 8 of 14.»
2. **Word 1, in place of the old one:** «After a won notice, bought from h + 30 s, + 10 % before - 5 % within 60 min; neither = the way at 60 min after 0.10 % of fees. At least 45 of 100 paid, the 95 % band (days drawn) over 36.» The old distances and starts are rows. Label: found after the look on 16 seen pairs, 11 paid.
3. **Word 2, in place of words 2 and 3 (Holm over the two):** «A won pair that is pinned (at h + 1 s at most 0.25 % given back from the high of the first second) and bought from h + 5 s is paid by the same + 10 / - 5 at least 60 times in 100, the band over 36.» Seen: 8 of 10 at the worst price of the next second. It answers one question only: what a feed would be worth. «Without won is given back» and u become rows, on 2024 - 11 December 2025 alone; the row is printed with the words «does not decide». About 50 pairs if two of three are pinned again; a true 70 of 100 is then seen in 95 of 100 (model).
4. **h:** «A pair whose first second from h goes under 3 % has no hearing: counted, out of the words (HYPE). A pair that moved 5 % and more in the 10 min before the stamp is a row apart.»
5. **Our price:** «the highest price a buyer paid within 1 s after the first buyer's print at or after the start; the first print itself is a row. A stop leaves at the first seller's print 100 ms after the bar was crossed, at its real price.»
6. **The hearing:** the trap's second sentence becomes «h + 30 s needs one request in 12 s. h + 5 s needs a request asked by the jump itself, and proof that the list already shows the post; not measured.»
7. **The market:** «Per coin, from the text for every post with several coins; for a post with one coin the title, checked against the first won candle of Upbit's own address; where the coin has no won market today, or the dates disagree (14 coins, named in the critic's record), the text is read first. ALT and POKT are without won.»

## Development

- **Best working variant first:** won, h + 30 s, 10 / 5, a poll of 12 s: no feed to buy, nothing to win by milliseconds. The one caveat: 16 pairs, and the way of 2026 may not be that of 2024.
- **Near the owner's 90:** pinned won pairs from h + 5 s with 10 / 5 are paid in 9 of 10 at the first print, 8 of 10 at the worst of the second (+ 8.6 / + 6.9 % a trade). That is what word 2 checks before anybody pays for speed.
- Start the 12 s reader of the list now, beside the page: it costs nothing and closes the only question old days cannot.
- After a yes: a page with a lot, the size by the book at h + 30 s, funding within the hour.

Not checked: size and book after the jump; Bithumb's posts beside Upbit's; the limits of 2024 - 2025; how fresh Upbit's list is as served; contracts taken off long ago in the count of pairs.
