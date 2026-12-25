# TK-1127 critic: with the exchange's notice (H-562), the page before any $, 25.12.2026

**Verdict: STOP before any $. The stamp is not the moment the market hears. For 0.9 - 3.2 s after it the tape is as quiet as before; then all coins of a post jump within 2 ms of each other, and half of the way is done in 1 ms. An order at stamp + 100 or + 500 ms stands before the news exists for anyone, so the word would be yes for sure and worth nothing. Counted from the hearing, 5 ms late leaves + 0.3 % at the middle.**

Read: `notice-trade-draft.md`, `notices.md` and its tables @ c404fbd31, `looks/src/notices/`, the stored bodies, `В-358`, `retune/SPEC.md` § 7 of the check months, `data-sources.md`.

Scope vs owner words: «сначала мвп собирай» - the page is stopped by a reader of 2 s, no books are fetched; «искать взлом рынка в другом месте» - what is left of the idea is named, with the one count that opens it again; «таймер мне совсем не нравится» - nothing here leaves by a clock.
Speed first: the tape of 24 pairs in 2 s, the ban and the band model in seconds, seven public pages asked once each. No key, nothing subscribed.
Drop basis: 3 conditions (contract not trading at the stamp, LYNUSDT, no 1 % in 60 s), 3 counted: MITO of 20.11 and two finished merges have no contract, AERO of 16.10 is the only named coin of the word that did not jump.
False positive: at stamp + 100 and + 500 ms the $ are plus on 24 of 25 pairs by what is known already; 4 pairs of them could not be entered at all, new positions were forbidden.
False negative: a feed that reaches us before the first mover would turn the answer; the only number found is an outsider's + 596 ms after the stamp, in a sample line and not in a measurement. With 11 posts a mean under 0.93 of its own spread is not seen (model).

**Opened by me:** the tape from the stamp to 1 s after the first print 1 % away, on every pair of the word. No lot, no $ of a lot, no book, nothing later than that second.

## 1. The stamp against the hearing

24 pairs of 14 posts (first print 1 % away from the price at the stamp):

| | |
|---|---|
| prints a second, the minute before the stamp / from the stamp to 20 ms before the jump | 1.1 / 1.0 |
| price 20 ms before the jump, % from the stamp | within 0.1 on all 24 |
| the jump, ms after the stamp | futures and margin delisting 892 - 1 127; swap and merge 968 - 1 031; spot delisting 1 772 - 3 243; tag 2 249 - 2 475; listing 2 320 - 2 440 |
| coins of one post apart | 0 - 2 ms, on all six posts where 2 - 5 coins jumped |
| half of the furthest point of that second | **1 ms** at the middle, within 5 ms on 21 of 24 |
| 80 of 100 of it | 3 ms at the middle, within 10 ms on 17 |
| $ the way, first ms / 5 ms / 1 s, at the middle | 72 000 / 198 000 / 323 000 |
| given back from the furthest by + 1 s | a quarter of it |

- Five coins that have nothing else in common jump in the same 2 ms: one message reached many machines at one moment. If anyone could have heard at the stamp, somebody would have sold in the second after it. The price did not move by 0.1 %, on 14 posts of 14.
- So h, **the first jump of any coin of the post**, is the publication for the market. The page's «a machine reads a title at once» and «about 1 s is left» (`notices.md`) are the exchange's own delay between its stamp and its sending.
- **From h on, what is left** (the way, price at + 1 s less the price at h + x):

| x, ms after h | share of the way done | left to + 1 s, middle / mean, % | further on |
|---|---|---|---|
| 0 | 0.19 | 4.8 / 5.3 | 24 of 24 |
| 1 | 0.50 | 1.9 / 2.4 | 18 |
| 2 | 0.56 | 2.4 / 1.5 | 15 |
| 5 | 0.67 | 0.3 / 0.7 | 13 |
| 20 | 0.56 | 0.4 / 1.0 | 15 |
| 100 | 0.68 | 0.0 / 0.4 | 12 |

  Two fees are 0.07, the book is swept. The flight alone is 4 ms. This is a race of single ms against those who stand in it already.
- One sweep or many orders cannot be told: our tape joins the prints of one price and side within 100 ms.
- **The feed's real delay:** no public measurement found. The feed carries `publishDate` and the whole body. The outsider (`sshworld/trade-bot`, pulls 6 and 13) had **no tradable notice received** when he wrote; his «+ 596 ms after releaseDate» is a line that shows a format. He also saw three notices where the first jump came 1 s after the later of two stamps. A blog says the contract's `deliveryDate` changes together with a futures delisting (a claim); that would be a second feed without a key, for futures delistings only.

## 2. The object

- **New positions are forbidden by the notice itself**, and the page does not know it:

| post | from when | what it does to the page |
|---|---|---|
| 21.10 PTB, MITO | 09:30:00, **1.9 s before the stamp** | no short was possible |
| 15.12 GUA, PNUT | 11:15:00, 8.8 s after the stamp | possible for 8.8 s, then only out |
| 15.12 PNUT, margin and spot | the ban of 11:15 is in force | no short was possible |
| the rest | the last 30 min before the settlement | possible |

  14 posts become **11**, 25 pairs become 21. Some market makers are let through; we are not.
- **Kinds and ways are learned.** The way of a swap has no reason in the thesis («told to leave») and rests on three posts, all of this sample.
- **«Moved or not» is kept, and says nothing:** 24 of 25 moved, for the kinds were picked by it.
- **Words with holes:** «Merger» does not catch «Token Merge»; «Contract Swap» catches «Has Completed … Contract Swap» (19.11, no move). Outside the words: Predict postponed (30.10), resumed (10.12); 1 % came 1.3 and 7.9 s later. Coins of a «Multiple …» title (2 of 3 futures posts) stand in the body: in the feed's message, but a second request from the list.
- **One moment:** the three posts of 15.12 on PNUT are one story.
- **T is mixed** in `list.tsv`: for 15.12 it holds the makers' ban (16.12 11:00) and not the settlements (16.12 11:30, 17.12 09:00); for EPIC the spot date, while its futures ended on 20.10.

## 3. Power, and the lot

- 11 events: a resampled band of 95 misses 10 - 12 of 100, not 5; Student's 6 - 10 (model). Seen in 80 of 100: 0.93 of the spread between posts. By kind (1 - 3 posts) nothing.
- **The word cannot say no.** Both L stand before the earliest jump (892 ms) and the way is known. That is no test but the blow list read again. A zero of random minutes is beaten by any order that knows the future; scaled by the notice's own move it knows it twice.
- The curve of L from the stamp has its answer too: full until 0.9 s, then a step by kind. The only curve with news in it is the one from h, above.
- Stop 1 %: before h nothing touches it, after h a swing of a quarter of the way touches it at once. The colour of MACD on 0.25-s bars stands on 0 - 1 prints a second before h: it can turn before the news and throw the lot out.
- The size rule cuts most: 20 of 24 pairs traded under 200 $ a second in the minute before.

## 4. Days not seen

- The outsider counts 246 coin-events in 2 701 notices; by our own rate about 60 tradable posts lie between 28.06.2025 and 30.09.2026.
- Closed for us: Feb - Jul 2026 and the reserve (12.12.2025 - 31.01, August, 1 - 13.09.2026). `В-358` is about the stick strategy; whether it covers this is his to say.
- **They would not change the answer:** more posts make h surer, not our hearing earlier. No reason to ask now. If he wants it: «Можно прочитать только секунды вокруг объявлений Binance с 28.06.2025 по 30.09.2026, без стратегии на палках?»

## 5. The two neighbours

- **Other exchanges' notices.** Bybit has a public list with stamps to the second (532 delistings). Of its perpetual delistings since 8 October nine coins had a contract trading here: **0 blows of 5 % in 10 min** after either of its two stamps; 1 % within 2 min after 4 of 18 stamps, 0 a day before. OKX has a list in ms, but what it shows us ends in July for delistings. Upbit refused the first request, Bithumb's list did not open, for Coinbase none was found. Korean listings are the one place left worth a count, and the same race.
- **The settlement moment: closed by the rule.** 176 of the 3 970 blows of 5 % lie where new positions are forbidden, 76 of them in the last 30 minutes (MITO 23, PTB 16, PUMPBTC 11). **No live lot stands there** (0 of 1 625), so no table of ours is wrong by it. A blow list for a new idea must drop these hours.

## 6. Texts

1. **`notice-trade-draft.md`, on top:** "**Stopped blind, 25.12 (critic): no $ is opened.** The market hears a notice 0.9 - 3.2 s after its stamp: until then the tape is as quiet as before, then all coins of a post jump within 2 ms and half of the way is done in 1 ms (24 pairs, 14 posts). L from the stamp says nothing; 5 ms after the hearing + 0.3 % is left to the end of the second at the middle. Two of the three futures posts forbade new positions at the stamp or 9 s after it."
2. **«The word»**, replace: "None on $. The page opens again only if a feed is shown to reach us **before the first jump**: arrival less h at or under - 10 ms on more than half of at least five posts."
3. **What shows it**, add: "Every notice, tradable or not, gives arrival less stamp, about five a day. Read by kind against the jumps known: if two weeks have a middle of 0.9 s and more for futures, margin and swap posts and of 1.8 s and more for spot, tag and listing posts, the idea rests. It needs a key that only reads: his word."
4. **«Object»**, add: "Out and counted: a coin on which new positions are forbidden at the send, by the notice itself or an earlier one (PTB, MITO of 21.10; PNUT of 15.12, margin and spot). «Will Support … Contract Swap | Token Merge» only, never «Has Completed». A swap has no way by reason: a row, not in a word."
5. **`notices.md`, «Speed»**, replace the last sentence: "The second after the stamp is not ours to use: no one has heard yet, the price stands. The stamp is the exchange's, the publication comes 0.9 - 1.1 s later for futures, margin and swaps, 1.8 - 3.2 s for spot, tags and listings; «still ahead of an order at 4 / 100 ms / 1 s» counts orders nobody could have sent."
6. **`notices.md`, the row «±10 min around the effect T»**, add: "In the last 30 min before a settlement new positions are forbidden: these blows cannot be traded. T of 15.12 and of EPIC is not the settlement."
7. **Filter**, replace: "Against the blow after a notice: 4 live lots of one moment (ONE, 20.11, 9 ms after the jump). No filter from it. A ban on coins whose notice forbids new positions is the exchange's own and goes into the live rules: 0 lots of the book are touched."

## Development

- **What works in it:** a notice is the one event where the ms, the way and the size (11 % at the middle) are all certain. It belongs to who hears first; the cheap question is only whether we can be among them (text 3).
- **The swept book after h:** a quarter of the way comes back within the same second. That is the live strategy's own ground: it was there once in 79 days. A resting order laid out before the news would need to know the coin.
- **For the stick strategy:** 4.4 % of all blows stand on contracts under a ban. Any new count on blows should drop them first.

## Not checked

- Whether the ban of 15.12 took hold at 11:15:00 exactly; the rule is read, not tried.
- The spot tape of the same second: it may jump some ms before the futures.
- The order of coins inside a post beyond 2 ms; the 100-ms joining of prints can hide later prints of one price, not the first.
- Older notices; futures delisted in October by a notice stamped in September are not in the list of bans.
- The outsider's study itself.

## Reproduce

`kb/task/TK-1127/notice-trade-critic/`: `ntc.rs` (`events.tsv`, `settle.tsv` by hand from the titles and bodies; Bybit's list as shown on 25.12), `ban.rs`, with `ntc.txt`, `ban.txt`; the last block of `ntc.txt` uses the T of `list.tsv`, `ban.txt` the right hours. `rustc --edition 2021 -O` on srv, `/dev/shm/tk1127-crit` (goes with a restart). Pages: api.github.com/repos/sshworld/trade-bot/pulls/6 and /13; developers.binance.com/docs/cms/announcement; fmz.com/bbs-topic/10952; api.bybit.com/v5/announcements/index; okx.com/api/v5/support/announcements.
