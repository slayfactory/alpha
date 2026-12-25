# TK-1127 / H-575: the short after a futures delisting notice, 2024 - 2025 opened once

25.12.2026, executor. **Label: no word** (8 posts with a trade, the page asks for 15). These are the numbers of the second pass, after the verifier's RETURN (see Deviations). Page `futures-delist-draft.md` @ f4de9adbe (PS-1572). Code `looks/src/notices/delist.rs`; tables `futures-delist/`. All **measured**.

## Result
- of 21 posts with a full hour, **12 jumped up** at h, 8 jumped down, 1 had no 1 % print.
- **The 8 posts it could trade (22 pairs): - 1.01 % a post** (- 0.61 a pair), 3 of 8 above zero (the coins' own hours: 0.45), target first on 1 pair, stop first on 6, neither on 15.
- **The side went with the period:** until January 2025 all 6 posts with a jump went down, from August to December 2025 12 of 14 went up, in October - December 2026 all three seen posts went down.
- The 12 posts that jumped up: + 2.06 % a post, 7 of 12 above zero, worst - 5.96; from h + 60 s - 1.61, so it is no hint.

## Gate (committed before anything else)
Post of 1 October, stop 5 / target 10: - 5.118, + 9.900, - 6.561, together - 0.593 (asked - 5.12, + 9.90, - 6.56, - 0.59): **PASS** (`gate.txt`).

## Blind counts (committed before any price after h + 30 s was read by the reader; `blind.tsv`)
23 posts, 51 pairs; full hour 21 posts. No 1 % print in 60 s: 1 (CVX, MBL, RAD, SNT, STPT, 6.05.2024). Short hour: 2 (PORT3, AIA; both jumped up). LYNUSDT: in no post. Ban at entry: none.

**What moved after the parser's repair** (`blind-2.tsv`; `blind.tsv` stays as committed): one post, REEF (15.01.2025): h 1 125 -> 1 126 ms, up -> down. So up 13 -> 12, down 7 -> 8, posts with a trade 7 -> 8, pairs 21 -> 22, none left out for a missing bid-side print by h + 90 s. Every other line is the same.

## The trade and the rows (`rows.tsv`; per post, its pairs share the money)
| row | posts / pairs | % a post | posts above 0 | best / worst post | deepest fall of the sum |
|---|---|---|---|---|---|
| **the page: stop 5, target 10, h + 30 s** | 8 / 22 | **- 1.01** | 3 | + 3.36 / - 4.78 | - 11.60 |
| exit 0.3 % worse | 8 / 22 | - 1.31 | 2 | + 3.06 / - 5.08 | - 12.80 |
| stop 5, target 5 | 8 / 22 | + 0.62 | 4 | + 4.90 / - 2.87 | - 5.04 |
| stop 5, target 7.5 | 8 / 22 | - 0.80 | 3 | + 5.84 / - 4.78 | - 12.43 |
| stop 10, target 10 | 8 / 22 | - 1.02 | 4 | + 3.36 / - 4.46 | - 11.74 |
| stop 5, no target | 8 / 22 | - 1.15 | 3 | + 3.36 / - 4.78 | - 12.72 |
| start h + 5 s | 8 / 22 | + 1.56 | 4 | + 9.90 / - 2.15 | - 2.43 |
| start h + 60 s | 8 / 22 | - 0.33 | 3 | + 5.20 / - 5.08 | - 7.72 |
| start h + 300 s | 8 / 22 | - 1.04 | 1 | + 4.74 / - 4.53 | - 8.33 |
| 2024 | 5 / 16 | + 0.02 | 3 | + 3.36 / - 3.44 | - 3.44 |
| 2024 and January 2025 (the clean part) | 6 / 17 | - 0.78 | 3 | + 3.36 / - 4.78 | - 8.22 |
| February 2025 on (in our store) | 2 / 5 | - 1.69 | 0 | - 0.51 / - 2.87 | - 3.38 |
| a spot delisting posted before | 5 / 13 | - 1.07 | 2 | + 3.36 / - 4.78 | - 8.73 |
| none posted before | 3 / 9 | - 0.91 | 1 | + 0.66 / - 2.87 | - 3.37 |
| without BLUEBIRD, FOOTBALL, DEFI | 7 / 19 | - 1.75 | 2 | + 3.36 / - 6.42 | - 15.14 |
| less BTCUSDT's hour | 8 / 22 | - 1.17 | 3 | + 2.99 / - 4.75 | - 12.45 |
| the same coins a week earlier | 8 / 22 | - 0.03 | 4 | + 1.64 / - 1.58 | - 2.92 |
| posts that jumped up (no trade) | 12 / 22 | + 2.06 | 7 | + 9.90 / - 5.96 | - 9.96 |
| posts that jumped up, start h + 5 s | 12 / 22 | - 1.49 | 5 | + 9.90 / - 9.58 | - 29.96 |
| posts that jumped up, start h + 60 s | 12 / 22 | - 1.61 | 3 | + 9.92 / - 5.54 | - 29.57 |
| short hour: PORT3, AIA (both jumped up) | 2 / 2 | + 2.70 | 1 | + 9.90 / - 4.50 | - 4.50 |

## Metrics of the page's row
- Won: 38 of 100 posts, 45 of 100 pairs. Plus over minus: 0.33. Sum of posts - 8.05.
- **Without the largest post** - 0.47 % a post; **without the largest coin** (XCN) - 1.66.
- Way of the short at 5 / 15 / 60 min, by post: - 2.38 / - 3.09 / - 1.15 % (minus = the price rose against us).
- Furthest within the hour, by post: for + 3.36, against - 8.41 % (by pair + 3.21 / - 7.21).
- Funding: 0.00 on average; received on MAVIA (+ 0.079) and DEFI (+ 0.010). BTCUSDT in the same hour: - 0.16 %.
- By pair (`trades.tsv`, with the coin's way in the hour before the post): the losses of 4.8 - 6.4 % are stops. MEMEFI rose 63 % within the hour after our sale, FLM 37 %.
- No $: no book was read, the size is not known.

## Attack
- **Three pairs by other code** (`hand.py`, h to the exit): XCN target + 9.900 at + 92 s, MEMEFI stop - 6.416 at + 5 ms, ORBS end of the hour + 3.683: all three equal the reader.
- **The verifier's own reader** (`verifier/fdv.rs`): the 21 trades of the first pass are equal, REEF's 22nd is - 4.782 % there and here.
- **h and its way:** the first prints of + 1.00 to + 1.21 % are the rule; a second later the coin stands at + 5.5 % at the middle, 5 s later at + 9.8 % (verifier).
- **The pairs my own check of h read** (17, not the 16 told before; 15 had a 1 % print): ANT, CTK, DGB (25.03.2024); BSW (10.09.2025); UXLINK (24.09.2025); 1000X, MYRO (10.11.2025); FLM, PERP, XCN (18.11.2025); PONKE, QUICK, SWELL (24.11.2025); MILK, OBOL, SXP, TOKEN (1.12.2025). No print: ANT, DGB.
- **One breach, small:** that check read PERP's print 35.7 s after its post's stamp, 3.75 s past h + 30 s, before the blind counts were committed. It changed no rule. **IDEX is not a second one:** GLMR's post (8.05.2024) was not among the pairs of that check. The reader's own search for h runs to 60 s after the stamp on every pair, in the blind stage too, and prints none of it.
- One row was changed after the word was printed: PORT3 and AIA's own row was empty because it asked for a down jump; it now takes them as they are. The page's row did not move by it.

## Deviations
- The first run read REEF's 9.99E-4 as 9.99 and put its post on the up side; found by the verifier after the word was opened. By the page's rule it is a trade. The label did not change. The reader now takes `upbitpast::fetch::e8` (reads the exponent; an unreadable price or time is an error).
- Two rows were added in the second pass, the posts that jumped up from h + 5 s and h + 60 s (first counted by the verifier).

## Not checked
- Depth, the size that could be sold, the exit's real slippage.
- Whether a post was edited after its stamp; whether the ticker is the same coin.
- Nothing is judged from 8 posts: by the page's model 15 are needed for a word at all.
- The size of the first second at h is in the verifier's record, § 1 (`docs/research/reviews/tk1127-verifier-2026-12-25-futures-delist.md`), not counted by this reader.

## What to try next
1. Why the side turned between January and August 2025: a description on the posts already seen, no word.
2. Selling after a jump up: + 2.06 % from h + 30 s but minus from h + 5 and h + 60 s; not worth a page.
3. **New days:** about four such posts a month in autumn 2025 and three in eleven weeks of the seen days; the same page can be asked of them. New posts first tell which side the period has.

Reproduce (srv `/dev/shm/tk1127-fd`, gone with a restart; 1 GB): `alpha-look notices-delist --stage want|gate|blind|word --past past-past.tsv --files files --out out`, `python3 -I delist_fetch.py out/files.txt files` (226 files of data.binance.vision, 23 s, none missing, no key).
