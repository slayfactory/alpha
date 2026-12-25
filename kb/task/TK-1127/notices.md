# TK-1127 / H-559: the exchange's announcements beside the sticks (blind count)

25.12.2026, executor, **measured**. Owner: «а ты пробовал ивент дривен приколы?»; «сначала мвп собирай»; «а че мы ниче не придумали на резкий проброс или взрывной рост? на примере power 7 декабря». No money, no split of lots by result. Binance's public CMS list and bodies, 1.10 - 18.12; no key, no login. Tables: `notices/`.

## Result
- **Notices make sticks** (the word fixed before the run): **31 blows of 5 %+ within 60 s behind 13 notices**, other days of the same coin give **0.038**; ratio 806, band over notices [234; inf]. Coin in the title only: 23 behind 11, other days 0.000.
- LYNUSDT is out (В-356). For reference: the futures post of 15.12 names it too, it fell 19.3 % in the same minute.
- **Rare:** 376 notices, 147 touch a contract trading that day; 31 of 3 970 blows (0.8 %), **4 of 1 625 live lots** (0.25 %, one moment: ONE, 20.11, 2.5 s after the stamp).
- **All 31 come within 5 s** (0.9 - 3.5 s). First blow of a notice-coin pair: down 19, up 4. In 8 of 23 an opposite 5 % blow follows 1 - 2 s later.
- **Kinds with them:** delisting (futures, spot, margin), Monitoring Tag, token contract swap / merge, one Seed Tag listing. None in campaigns, Alpha, margin tiers, collateral, tick rules, pair removal, new futures. Slower than a blow, 5 % from the price at the stamp within 60 s: BULLA 28.10 - 5.7 % and 10.11 + 7.3 % (its last-price protection begins / ends), PREDICT 10.12 + 7.9 % (listing resumed).
- **POWER, 7 December: no notice.** No Binance announcement of the 79 days names POWER; 16 blows that day, none behind anything we see. Its larger day was the 6th, + 226 % (00:28 - 18:25): no notice of any kind that day.
- **The thesis is half read:** sticks are far more frequent after a notice (not falsified). «It does not come back» was **not tested**: no price after the blow was read.

## Behind the blows within 60 s (all 13 notices; `behind-60s.tsv`)
| stamp, UTC | notice | coin: blow % | ms to the first |
|---|---|---|---|
| 10-01 02:45:13 | futures delist | BOB -14.4, PROMPT -14.5 / +6.7, PUMPBTC -10.8 | 895 |
| 10-09 07:00:14 | Monitoring Tag | BICO -13.1 / +6.0, CVC -10.8 / +5.6 | 2 250 |
| 10-14 06:00:08 | delist spot | EPIC -15.1 | 3 244 |
| 10-16 07:00:07 | token merge | VELODROME +16.3 | 969 |
| 10-21 09:30:01 | futures delist | MITO -10.8 / +6.4, PTB -12.0 | 1 128 |
| 11-20 06:00:12 | Monitoring Tag | THE -6.6, INIT -15.0 / +9.7, ZIL -7.2, BANK -7.9, ONE -10.0 / +5.8 | 2 473 |
| 11-27 04:00:02 | contract swap | 0G +14.1 | 1 031 |
| 12-02 06:52:55 | listing, Seed Tag | MON +14.6 | 2 321 |
| 12-08 03:00:11 | delist spot | MOVR -11.6, HEI -14.7 | 1 772 |
| 12-08 07:00:02 | contract swap | ACE +8.6 | 1 014 |
| 12-15 11:14:51 | futures delist | GUA -9.6 / +6.4, PNUT -11.0 / +6.5 | 893 |
| 12-15 11:45:15 | margin delist | PNUT -7.7 | 905 |
| 12-15 17:13:02 | delist spot | PNUT -5.4 | 2 248 |

## The ten largest rises (a coin's day, low to a later high; 41 311 coin-days; `rises.tsv`)
| # | coin | day | rise | notice |
|---|---|---|---|---|
| 1 | IRYS | 10-23 | +2 384 % | none |
| 2 | JCT | 11-08 | +750 % | none |
| 3 | EVAA | 11-29 | +527 % | none |
| 4 | PUMPBTC | 10-05 | +437 % | futures delist stamped 3.9 days before; the rise ends 08:42, that morning's delisting deadlines |
| 5 | AKE | 11-13 | +426 % | none |
| 6 | FIGHT | 11-29 | +413 % | none |
| 7 - 9 | AT, Q, PORTAL | 12-11, 10-26, 11-27 | +327 / +312 / +261 % | only older rule tables (8, 6, 52 days before) |
| 10 | 龙虾 | 10-01 | +254 % | none |
| 242 | POWER | 12-07 | +59 % | none |

No rise of the ten had a notice naming its coin during the rise. By **single blows** (`top10.tsv`) the ten largest up are 6 coin-days; 7 blows are on coins already under a futures delisting (MITO 5, 10 - 16 min before settlement; GUA 19 min; BOB 4 h); none within 60 s of a stamp.

## Windows against other days (all kinds, `join.tsv`; observed / expected)
| window | blows | notices with one | lots |
|---|---|---|---|
| 10 min before the stamp | 1 / 0.21 | 1 | 0 / 0.05 |
| 60 s before | 0 / 0.05 | 0 | 0 / 0.00 |
| 5 s after | 31 / 0.00 | 13 | 4 / 0.00 |
| 60 s after | 31 / 0.04 | 13 | 4 / 0.00 |
| 10 min after | 37 / 0.52 | 14 | 4 / 0.05 |
| 60 min after | 43 / 2.8 | 15 | 4 / 0.36 |
| ±10 min around the effect T | 38 / 0.63 | 8 (29 blows: futures-delist settlement) | 12 / 0.52 (2 notices) |

In the last 30 min before a settlement new positions are forbidden: these blows cannot be traded. T of 15.12 and of EPIC is not the settlement.

Other days = the same minutes on every other day of the coin's tape without a notice window; 1 000 draws (p < 0.001 for the blows after); band = notices resampled.

## Which notices touch our coins (`kinds.tsv`, `list.tsv`)
147 of 376 notices, 238 coins, 55 days (by title: 87). Most are campaigns (49), «other» (22), rule tables (17), Alpha (15), maintenance (14). 227 name no contract of ours (bStocks, TradFi, earn, security incident of 30.10; its updates do name coins), 2 only coins not trading that day. Every notice is in `list.tsv` with its cause.

## Speed: first print 1 % from the price at the stamp (`speed.tsv`, fastest coin of a notice)
| cut | notices | reached in 60 s | median | fastest tenth | still ahead of an order at 4 ms / 100 ms / 1 s |
|---|---|---|---|---|---|
| all named | 147 | 38 (other days: 17 of 284) | 2.32 s | 0.92 s | 38 / 38 / 32 |
| coin in title | 87 | 27 (other days: 5 of 166) | 2.11 s | 0.92 s | 27 / 27 / 23 |

Title, by kind, median: futures delist 1.13 s (1 notice), contract swap / merge 1.01 s (3), tag 2.25 s (2), spot delist 2.25 s (3), listing 2.32 s (2). The second after the stamp is not ours to use: no one has heard yet, the price stands. The stamp is the exchange's, the publication comes 0.9 - 1.1 s later for futures, margin and swaps, 1.8 - 3.2 s for spot, tags and listings; «still ahead of an order at 4 / 100 ms / 1 s» counts orders nobody could have sent. How soon we would receive a notice is not measured; the list route refused us (HTTP 429) after about 100 requests at 3 a second.

## Attack
- **The stamp is not the publication: the market hears 0.9 - 3.2 s later (critic).** `publishDate` differs on 3 of 376; 13 stamps on a whole second, the rest in ms. On 15 delisting / listing / tag pairs that moved 3 %, none moved before the stamp (median 2.3 s after; at 1 % one did, PREDICT, 7.7 s before).
- **Written after the move:** no; 0 blows in the 60 s before, 1 in 10 min.
- **One post, many coins:** 31 blows are 13 posts, 21 coins, 23 pairs; per post 7, 4, 4, 4, 3, 2 and seven of 1. Without the largest post: 24 behind 12, still over the floor of 10. The floor is cleared thinly.
- **The ratio is a count over almost zero:** read «31 against 0.04», not «806».
- **Listing day:** new futures gave nothing within 60 s; 4 blows and 8 lots stand around one launch time T (the new contract's first minutes against its later days).
- **By kind is hindsight:** the word is over all kinds; which kinds move was learned here.
- **Code changed after the first numbers** (table cells in bodies, the ticker THE, Monad's kind, an infinite ratio printed as none). The named word read the same before and after; the title cut read «not met» before only through the last bug.
- **Coins by text:** a body names reward coins (BNB) and pairs too; the title cut is the sharper one. A ticker written as a word can be missed. One of the 147 is false (30.11, letters A - D of a table). Eight that name coins in running text are missed (1.10, 30.10, 31.10, 10.11, 14.11 with 87 networks, 16.11, 9.12, 14.12). No blow behind any.
- **Not seen:** other exchanges (Upbit, Coinbase and others), X and project posts, notices stamped before 1.10, unlocks. A rise with «none» means no Binance CMS notice, not no news.

## What a later page could ask, and what it could not see
- **Against the blow after a notice:** 4 live lots of one moment (ONE, 20.11, 9 ms after the jump). No filter from it. A ban on coins whose notice forbids new positions is the exchange's own and belongs in the live rules; `spec-v8-draft.md` has no such row yet: 0 lots of the book are touched. 176 of the 3 970 blows of 5 % stand under such a ban: a new count on blows drops them first.
- **The other side** (asked and stopped blind, `notice-trade-draft.md`): an order along the move within 0.1 - 1 s of the stamp: about 13 posts in 11 weeks had a 5 % blow, 38 a 1 % move. Too few for a test on these days alone; more posts would not make us hear earlier.
- **Cannot see:** when the notice reaches us, the book at that second (fill), and where the price goes afterwards (not read).

## Reproduce
`python3 -I tools/p42/tk1127/notices_fetch.py notices.jsonl` (376 items; the first run got 429 after 103 bodies, the second waited 5 min and asked once in 3 s; no body refused). `alpha-look notices --notices notices.jsonl --out tables` (`looks/src/notices/`; 2 min, 3 threads). srv `/data/tk1127/notices/` (18 MB; the bodies stay there, not in git). Days after 18.12 unread.
