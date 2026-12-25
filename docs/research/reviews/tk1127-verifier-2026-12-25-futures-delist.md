# TK-1127 verifier: the short after a futures delisting notice (H-575), `t3/tk1127-futures-delist-run` @ 3e197ed43, 25.12.2026

**RETURN: the reader misreads a price written with an exponent, and one post stands on the wrong side. REEF (15.01.2025) fell at h: 0.001004 -> 0.000999, which the archive writes `9.99E-4` and the reader takes for 9.99. It is in the table as "up" and in no trade; it is a trade of the page and hits the stop, - 4.78 %. Right: 12 posts up, 8 down, 1 none; the page's row 8 posts / 22 pairs, - 1.01 % a post, 3 above zero (told: 7 / 21, - 0.47). The label "no word" stands: 8 is under 15. Everything else I rebuilt is equal.**

Scope vs owner words: «искать взлом рынка в другом месте, либо в этом со стопом» - a new place with a stop, 5 against 10; no yes comes out. «если сджелки реально охуевше приносят» - these do not.
Speed first: 51 pairs, their days, the week before and the funding files read twice in about 70 s each on srv with 3 threads; no engine.

Own code on Binance's public files (checksums right): `kb/task/TK-1127/futures-delist/verifier/` (`fdv.rs`; `pairs-out.tsv` = each pair's h, jump and trade; `rows.txt` = the rows as told and right).

## 1. h and its side, 21 posts
- **h equal on 19 of the 20 posts that have one, the side on 19 of 20.** REEF: h 1 126 ms, not 1 125, and down. CVX's post has no 1 % print in either.
- h is the first print 1 % away of the first coin that gets there, as the page says. "First prints of + 1.00 to + 1.48 %" is the rule itself, not the size of the jump.
- **The up jumps are no noise.** From the last price before the stamp, the coin that gave h:

| 12 posts up | 1 s after h | 5 s after h | 30 s after h |
|---|---|---|---|
| middle | + 5.5 % | + 9.8 % | + 8.9 % |
| smallest / largest | + 0.66 / + 14.7 | - 0.14 / + 27.0 | + 1.2 / + 57.6 |

- **Posts that turn down if the way is taken later (a look after the fact, no new word):** by the first whole second none; by 5 s after h one (1.12.2025, TOKEN - 0.14 %; the mean of its four coins is + 0.39 %, so none by the post). No post that jumped down turns up by either. Even with that one: 9 posts, no word.
- **The stamp's own second:** 14 of 20 posts have h 0.8 - 2.4 s after the stamp. Six are late: FOOTBALL 38.3 s, CTK 29.2, GLMR 7.5 (down), KDA 29.7, TOKEN 18.3, VOXEL 24.0 (up).
- **Thin indices:** only FOOTBALL gives a post its h: one sweep of 196 prints to - 1.75 %, back at - 0.69 % a second later, BLUEBIRD never moved 1 %. DEFI never did either; its post is MEMEFI's.
- **Chance:** in the hour before, a minute with a 1 % print came 0 - 5 times of 100 on 17 of the 20 coins that gave h. BSW 38, NEIROETH 28, UXLINK 25: wild coins, but they went + 8 to + 11 % in one second, 0.9 - 2.3 s after the stamp.
- **What REEF hid:** until January 2025 all 6 posts with a jump went down and stood lower at h + 30 s; from August to December 2025 12 of 14 went up, and all 14 stood higher at h + 30 s by the mean of their coins (MEMEFI + 14 % after a first - 2 %). In October - December 2026 all three seen posts went down again. The side goes with the period, not with the kind.

## 2. The trades
- **21 of 21 equal** (end, % within 0.002, way at 60 min), and the gate's three. Entry: first bid-side print 0.06 - 4.2 s after h + 30 s, the worst of its second. Funding: MAVIA + 0.079, DEFI + 0.010, else nothing.
- **REEF, left out:** sold 0.000833, stop after 269 s, - 4.782 %, no funding.

| row, % a post | told, 7 posts | right, 8 posts | above 0 | without the largest |
|---|---|---|---|---|
| **the page: 5 / 10, h + 30 s** | - 0.47 | **- 1.01** | 3 | - 0.47 |
| exit 0.3 % worse | - 0.77 | - 1.31 | 2 | - 0.77 |
| 5 / 5 | + 0.00 | + 0.62 | 4 | + 0.00 |
| 5 / 7.5 | - 0.23 | - 0.80 | 3 | - 1.75 |
| 10 / 10 | - 1.35 | - 1.02 | 4 | - 0.53 |
| stop 5, no target | - 0.63 | - 1.15 | 3 | - 0.63 |
| start h + 5 s | + 0.36 | + 1.56 | 4 | + 0.36 |
| start h + 60 s | + 0.35 | - 0.33 | 3 | - 1.12 |
| start h + 300 s | - 1.87 | - 1.04 | 1 | - 1.87 |
| a week earlier | + 0.19 | - 0.03 | 4 | - 0.27 |
| posts that jumped up | + 1.53 (13) | + 2.06 (12) | 7 | + 1.35 |

- By post, the page's row: + 0.66, + 0.03, - 0.51, + 3.36, - 3.44, **- 4.78 (REEF)**, - 2.87, - 0.51; sum - 8.05, deepest fall - 11.60. Clean part (2024 and January 2025): 6 posts, - 0.78, 3 above zero; after: 2 posts, - 1.69, none.
- Up posts: + 2.06 is 1.2 of its own error; from h + 5 s - 1.49, from h + 60 s - 1.61. It turns with the start: nothing to lean on.

## 3. The order
- Reader 14:35:11, gate 14:38:35, blind counts 14:39:20, the row of the short hour 14:40:28, word 14:43:37; the files on srv were written in the same order. The page was not touched after f4de9adbe.
- The breach is told rightly: PERP's first 1 % print is 35.7 s after the stamp, 3.75 s past h + 30 s. The note does not name its 16 pairs: if GLMR's post was among them, IDEX is a second one (46.6 s, 9.1 s past). The reader itself looks for a 1 % print up to 60 s after the stamp, so past h + 30 s, in the blind stage too; it prints none of it.

## 4. Gates
- GC and Quality: success on 3e197ed43. No conflict with master 31d57e047. No key, address or name in the diff. The change in `trade.rs` keeps `trade` as it was.
- The same trap was solved next door: `upbitpast::fetch::e8` reads the exponent. H-569 and H-570 are not touched by this (all their rows were equal by my own reader).

## 5. Texts and fixes
Stopping:
1. **`delist.rs`, `e8`:** take `upbitpast::fetch::e8` (or read the exponent) and add a test `9.99E-4` = 99 900. Then blind, word, rows and path again; the first blind table stays named as it was committed.
2. **Result, first two points ->** «of 21 posts with a full hour, **12 jumped up** at h, 8 jumped down, 1 had no 1 % print.» «**The 8 posts it could trade (22 pairs): - 1.01 % a post** (- 0.61 a pair), 3 of 8 above zero (the coins' own hours: 0.45), target first on 1 pair, stop first on 6, neither on 15.» The label's line: 8 posts.
3. **Result, third point ->** «**The side went with the period:** until January 2025 all 6 posts with a jump went down, from August to December 2025 12 of 14 went up, in October - December 2026 all three seen posts went down.»
4. **Result, fourth point ->** «The 12 posts that jumped up: + 2.06 % a post, 7 of 12 above zero, worst - 5.96; from h + 60 s - 1.61, so it is no hint.»
5. **Deviations, a line:** «The first run read REEF's 9.99E-4 as 9.99 and put its post on the up side; found by the verifier after the word was opened. By the page's rule it is a trade. The label did not change.»
6. **Attack, «the up moves are first prints of + 1.00 to + 1.48 %, the reader reads them right» ->** «the first prints of + 1.00 to + 1.21 % are the rule; a second later the coin stands at + 5.5 % at the middle, 5 s later at + 9.8 % (verifier).» And name the 16 pairs.
7. **Not checked, first point:** strike it (it says many posts only crossed 1 %; 10 of the 12 up posts were at + 2 % and more a second later) and point to § 1 here.
8. **What to try next, 1 and 2 ->** «1. Why the side turned between January and August 2025: a description on the posts already seen, no word. 2. Selling after a jump up: + 2.06 % from h + 30 s but minus from h + 5 and h + 60 s; not worth a page.» Point 3 stays; new posts first tell which side the period has.

## Not checked
The rows by spot delisting (REEF belongs to "posted before", 12.08.2024), without the indices and less BTCUSDT for 8 posts; the ways at 5 and 15 min and the furthest for and against; the depth; whether a post was edited after its stamp.

## Re-check @ 6664f71537090edfe0555f09e64f155e1cd2b9af: LAND
- **The reader:** `delist.rs` takes `upbitpast::fetch::e8`; `9.99E-4` = 99 900, and `price`, `1.2.3`, `9.99E-4x` are errors that stop the run with the file's name. The old function, run on the new test's inputs, gives 999 004 000 for `9.99E-4` and takes the last two as prices: the test fails on it. No other price in `looks/src/notices/` is read by hand; the four left use Rust's own parse, which knows the exponent.
- **The tables:** all 13 rows I had rebuilt are equal in posts, pairs, %, sum, posts above zero, best, worst, deepest fall and the mean without the largest, the two added rows among them (up posts from h + 5 s - 1.49, from h + 60 s - 1.61). 12 up, 8 down, 1 none; the page's row - 1.01 % on 8 posts, 22 pairs. `trades.tsv` gained REEF alone (- 4.782), `blind-2.tsv` differs from `blind.tsv` in REEF's line and the count above it.
- The ways, the furthest and BTC (- 2.38 / - 3.09 / - 1.15, + 3.36 / - 8.41, - 0.16) are the old seven posts plus REEF, by arithmetic.
- **The texts:** 2 - 8 are in. The check of h read 17 pairs, now named; GLMR's post was not among them, so PERP is the only breach. "No word" follows from the page: 8 posts, 15 asked. No sentence asks more of 8 posts.
- **Gates:** GC and Quality success on this head; no conflict with master 5ccea63d1; cards: 0 errors.
- For the next touch, not stopping: `e8` takes an empty field for 0 (none in these files).

Scope vs owner words: «искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» - this place with this stop does not bring it.
Speed first: tables against tables, no price fetched, no run.
