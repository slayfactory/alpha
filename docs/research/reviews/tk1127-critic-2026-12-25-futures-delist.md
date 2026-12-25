# TK-1127 critic: the short after a futures delisting notice (H-575), the page before the past is opened, 25.12.2026

**Verdict: FIX, with the seven texts a PASS. The bet by post is right, the object can be bought for one fetch. But 0.35 is not the chance level: on the same coins, in the week before each post, the page's trade ends above zero in 45 of 100 hours. So 12 of 21 come by chance 18 - 20 times of 100, not 3. And the page is silent about its only seen post: under its own bars 5 / 10 it lost, - 0.59 %.**

Read: `futures-delist-draft.md` @ 61d85c378, `binance-past.md` with its tables, `looks/src/notices/trade.rs`, my record on H-540's page. Code and output: `kb/task/TK-1127/futures-delist-critic/` (`fetch.sh`, `fd.rs`, `pw.rs`; `fd.txt`, `pw.txt`).

Scope vs owner words: «искать взлом рынка в другом месте, либо в этом со стопом» - yes, a new place with a stop; «желатеьно соотношение 1к1.5 или 1к2» - 5 against 10 is that. The other bars are rows and stay rows.
Speed first: 357 public files in 23 s, tables in 26 s; no engine, no price of a post's own day.
Drop basis: 3 conditions (LYNUSDT, no entry, the two posts of a short hour), 1 checked as a detector: PORT3 and AIA are the only posts of the past that forbid new positions within 3 minutes, and on the seen days that was the kind that ran on (4 pairs, all above zero). What is dropped is where the thesis is strongest, and it cannot be traded.
False positive: the page's word with its second condition says yes to a walk without drift 8 - 20 times of 100 (model, the hour's spread 12 - 3 %).
False negative: with an honest bar of 14 a true share of 0.65 is seen 54 times of 100, not 84; 80 of 100 asks for about 0.73.

**Opened by me:** minute candles of the seven days before each post (days with another notice of the coin and the day after them left out), funding known at the stamp. Nothing from the day of a post on.

## 1. The bar

- **The page's sum is right, its 0.35 is not.** 0.35 holds when a bar is always reached. In an hour it mostly is not: the end after 60 min pays a small plus as often as a small minus.

| chance of an end above zero | 12 and more of 21 | 13 | 14 |
|---|---|---|---|
| 0.35 (the page) | 0.031 | 0.011 | 0.003 |
| the coins' own hours, any start: 0.449 | **0.181** | 0.088 | 0.037 |
| the same after a minute of 1 % and more: 0.459 | **0.204** | 0.102 | 0.043 |

- After a minute of 3 % and more (17 posts have one): 0.437. A walk gives 0.48 at an hour's spread of 3 %, 0.41 - 0.44 at 8, 0.35 only from 12 - 20 on one pair (model).
- **A mean is the better word than a count.** It costs nothing more and needs no chance level (model, 21 posts with the page's numbers of pairs, the hour's spread 8 %):

| true fall in the hour | the page (12) | 14 and more | mean over 1.72 of its own error |
|---|---|---|---|
| 0 | 12 | 2 | **4** |
| 4 % | 77 | 44 | **64** |
| 6 % | 95 | 78 | **92** |

- **Not every post will have a trade** (no 1 % print; seen days: 5 of 41 pairs). «12 of the 21» says nothing about 18.

## 2. The post as the bet

- Right. 21 posts on 21 days, no coin twice. A post has 1 - 5 pairs, eight have one.
- **The seen post** (1 October, three pairs): 5 / 10 gives - 5.12, + 9.90, - 6.56, together - 0.59 %. The way of + 11.5 % and «3 of 3» belong to a stop of 10 %. Against us the price went 3.4 - 8.2 % first.
- The other two seen posts ran on (PTB, MITO; GUA, PNUT) and forbade new positions at once.
- **«Every holder must close by a named hour»:** that hour is 2 - 10 days away in all 21 posts. Nobody is forced out in our 60 minutes; what is left of the thesis is haste.
- **Old news:** 17 of the 49 pairs, in 11 of the 21 posts, had their spot delisting posted 2 days - 6 months earlier; in 6 posts every pair. The contract's end is then expected. The two kinds may go two ways: a row, no cut.
- By their names BLUEBIRD, FOOTBALL and DEFI are indices, not coins (one whole post). One coin, UXLINK, was in a storm already: 1 % in 14 of 100 minutes, 147 M$ a day.
- The market is not on the page. An hour in which everything fell counts as ours.

## 3. Whatever way the jump went

All seven seen pairs jumped down, 10.5 - 14.5 %. The thesis is selling that does not end; a jump up is another event, never seen here. It is known at h, 30 s before the entry: no trade, counted. The 1 % print itself is clean: by the week before, about half a post of 21 would show one by accident (measured on minutes).

## 4. Funding, settlement, thinness

- **Funding is not the danger.** Last rate before the stamp on 49 pairs: - 0.022 to + 0.34 %. By its step a moment falls inside the hour on 7 pairs of 5 posts (BOND, MAVIA, DEFI, MEMEFI, NEIROETH, HIFI, SLERF). Since 2 May 2025 a contract goes over to every hour, but only after a settlement at the limit ([Binance's notice](https://www.binance.com/en/support/announcement/3243c81a35bd4f0c86a37315c3dc96cc), read through a search): at most one more moment.
- **Settlement** comes 2 - 10 days later: no effect on the hour. CVX, RAD, AUDIO, MDT stand a day early in the table, harmless here.
- **Thin:** in three posts (24 November, 1 and 5 December 2025) the thinnest pair traded 0.8 - 1.0 M$ a day, 560 - 690 $ a minute, 9 - 12 prints a minute. The code takes the first bid-side print **at any time within the hour**, not «of the next second».

## 5. Is the past unopened

- **Not wholly.** 14 of the 21 posts (27 of 49 pairs, all from August 2025 on) lie in our own store of 2025 (`/data/tk901/tick-store`), read by the passes of П-42. 26 files of the repository have a line with one of these coins and one of these days, tables of trades among them (`TK-928/data/trades-K0-2025.csv`). I took the names of the files only.
- Never read against a notice, so the word may stand. The seven posts of 2024 and January 2025 are the clean part.

## 6. What could sink it without a price

The two cheapest things are done: its own bars on the seen post (- 0.59 %) and the chance level (0.45). Neither kills, both take the glow off. Next cheapest: the number of posts that jumped down at h, the first thing the reader prints.

## The texts

1. **«What is known», first point ->** «Seen days: one post that could be entered (3 pairs, 1 October). With 5 / 10 it lost: - 5.12, + 9.90, - 6.56, together - 0.59 %. With a stop of 10 % all three won, way at 60 min + 11.5 %. The two other seen posts ran on, but forbade new positions at once. One post is one bet: it says nothing.»
2. **The thesis, «Why» ->** «holders and market makers leave in haste, so the selling does not end with the first second. The named hour is 2 - 10 days away: nobody is forced out in our hour.»
3. **The trade ->** «Only when the first print 1 % away is below the last price before the stamp; above it: no trade, counted, its hour is a row.» And: «Sold at the worst bid-side print of the second that begins with the first bid-side print after h + 30 s; a pair with none by h + 90 s is left out, counted.»
4. **The word ->** «**«Goes on»:** the mean % of a post stands over zero by more than t of its own error (t one-sided 5 %: 1.72 for 21 posts, 1.74 for 18, 1.76 for 15), and the sum is above zero without the best post. Under 15 posts with a trade: no word. (Model, spread 8 %: by chance 4 of 100; a fall of 4 % in the hour is seen 64 times of 100, of 6 % 92.) Else «not shown»; the notices then leave the list by our choice, not by proof.» The number of posts above zero is a row, beside 0.45 of the same coins' own hours.
5. **Rows added:** «posts whose spot delisting was posted before (11) and the rest (10); without the indices BLUEBIRD, FOOTBALL, DEFI; BTCUSDT's way in the same hour, and the trade less it.»
6. **The past:** «14 of the 21 posts lie in our store of 2025 and were read by the passes of П-42, never against a notice. 2024 and January 2025 (7 posts) are printed apart as the clean part.»
7. **Funding:** «A moment inside the hour is expected on 7 pairs of 5 posts; the last rate before the post is within - 0.03 and + 0.34 %.»

## Development

- **What works:** the kind. All seven seen pairs jumped down and stood lower still an hour after h + 30 s; three of them could be sold.
- **Wait for the price to come back first.** Two of the three seen pairs went 6 - 8 % against us and then fell 15 - 17 %. A limit sold 5 % above h + 30 s with the same stop is a page of its own, on seen or new days first, never chosen on these 21.
- **The ban as the sign:** the four pairs that could not be sold were all above zero. Where the exchange closes a contract at once, its spot market or another exchange may stay open (a guess). Next cheapest look: was there a second place to sell those four on the seen days.
- **New days:** three such posts in eleven weeks of the seen days, about four a month in autumn 2025; the same word can be asked again of them.

Not checked: h of the past and how many posts jumped down; the depth; whether a post was edited after its stamp.
