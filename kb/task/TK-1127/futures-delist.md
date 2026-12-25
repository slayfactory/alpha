# TK-1127 / H-575: the short after a futures delisting notice, 2024 - 2025 opened once

25.12.2026, executor. **Label: no word** (7 posts with a trade, the page asks for 15). Page `futures-delist-draft.md` @ f4de9adbe (PS-1572). Code `looks/src/notices/delist.rs`; tables `futures-delist/`. All **measured**.

## Result
- **The word cannot be asked:** of 21 posts with a full hour, **13 jumped up** at h, 7 jumped down, 1 had no 1 % print. A jump up is no trade of the page.
- **The 7 posts it could trade (21 pairs):** **- 0.47 % a post** (- 0.41 a pair), 3 of 7 above zero (the coins' own hours: 0.45), target first on 1 pair, stop first on 5, neither on 15.
- **The seen-days picture did not repeat in the direction of h:** October 2026 had all 7 pairs down 10 - 15 %; in 2024 - 2025 most posts first moved up.
- **The 13 posts that jumped up** (row beside, not the page's trade): the same short from h + 30 s gives + 1.53 % a post, 7 of 13 above zero, worst - 5.96.

## Gate (committed before anything else)
Post of 1 October, stop 5 / target 10: - 5.118, + 9.900, - 6.561, together - 0.593 (asked - 5.12, + 9.90, - 6.56, - 0.59): **PASS** (`gate.txt`).

## Blind counts (committed before any price after h + 30 s was read by the reader; `blind.tsv`)
23 posts, 51 pairs; full hour 21 posts. No 1 % print in 60 s: 1 (CVX, MBL, RAD, SNT, STPT, 6.05.2024). First jump up: 13. Down: 7, all with a trade: 21 pairs, none left out for a missing bid-side print by h + 90 s. Short hour: 2 (PORT3, AIA; both jumped up). LYNUSDT: in no post. Ban at entry: none.

## The trade and the rows (`rows.tsv`; per post, its pairs share the money)
| row | posts / pairs | % a post | posts above 0 | best / worst post | deepest fall of the sum |
|---|---|---|---|---|---|
| **the page: stop 5, target 10, h + 30 s** | 7 / 21 | **- 0.47** | 3 | + 3.36 / - 3.44 | - 6.81 |
| exit 0.3 % worse | 7 / 21 | - 0.77 | 2 | + 3.06 / - 3.74 | - 7.71 |
| stop 5, target 5 | 7 / 21 | + 0.00 | 3 | + 4.90 / - 2.87 | - 5.05 |
| stop 5, target 7.5 | 7 / 21 | - 0.23 | 3 | + 5.84 / - 3.44 | - 7.65 |
| stop 10, target 10 | 7 / 21 | - 1.35 | 3 | + 3.36 / - 4.46 | - 12.96 |
| stop 5, no target | 7 / 21 | - 0.63 | 3 | + 3.36 / - 3.44 | - 7.94 |
| start h + 5 s | 7 / 21 | + 0.36 | 3 | + 5.64 / - 2.15 | - 3.36 |
| start h + 60 s | 7 / 21 | + 0.35 | 3 | + 5.20 / - 2.64 | - 2.64 |
| start h + 300 s | 7 / 21 | - 1.87 | 0 | - 0.14 / - 4.53 | - 13.07 |
| 2024 (and January 2025: the clean part) | 5 / 16 | + 0.02 | 3 | + 3.36 / - 3.44 | - 3.44 |
| February 2025 on (in our store) | 2 / 5 | - 1.69 | 0 | - 0.51 / - 2.87 | - 3.38 |
| a spot delisting posted before | 4 / 12 | - 0.14 | 2 | | - 3.95 |
| none posted before | 3 / 9 | - 0.91 | 1 | | - 3.37 |
| without BLUEBIRD, FOOTBALL, DEFI | 6 / 18 | - 1.25 | 2 | + 3.36 / - 6.42 | - 10.36 |
| less BTCUSDT's hour | 7 / 21 | - 0.66 | 3 | + 2.99 / - 3.15 | - 7.70 |
| the same coins a week earlier | 7 / 21 | + 0.19 | 4 | + 1.64 / - 0.82 | - 1.34 |
| posts that jumped up (no trade) | 13 / 23 | + 1.53 | 7 | + 9.90 / - 5.96 | - 9.96 |
| short hour: PORT3, AIA (both jumped up) | 2 / 2 | + 2.70 | 1 | + 9.90 / - 4.50 | - 4.50 |

## Metrics of the page's row
- Won: 43 of 100 posts, 48 of 100 pairs. Plus over minus: 0.55. Sum of posts - 3.27.
- **Without the largest post** + 0.03 % a post; **without the largest coin** (XCN) - 1.21.
- Way of the short at 5 / 15 / 60 min, by post: - 2.29 / - 3.03 / - 1.51 % (minus = the price rose against us).
- Furthest within the hour, by post: for + 3.03, against - 8.63 % (by pair + 3.09 / - 7.23).
- Funding: 0.00 on average; received on MAVIA (+ 0.079) and DEFI (+ 0.010). BTCUSDT in the same hour: - 0.19 %.
- By pair (`trades.tsv`, with the coin's way in the hour before the post): the losses of 5.4 - 6.4 % are stops that filled past 5 %. MEMEFI rose 63 % within the hour after our sale, FLM 37 %.
- No $: no book was read, the size is not known.

## Attack
- **Three pairs by other code** (`hand.py`, h to the exit): XCN target + 9.900 at + 92 s, MEMEFI stop - 6.416 at + 5 ms, ORBS end of the hour + 3.683: all three equal the reader.
- **h and its way** checked by other code on 16 pairs of the up and down posts: the up moves are first prints of + 1.00 to + 1.48 %, the reader reads them right.
- **One breach, small:** that check read PERP's print 35.7 s after its post's stamp, 3.7 s past h + 30 s, before the blind counts were committed. It changed no rule.
- One row was changed after the word was printed: PORT3 and AIA's own row was empty because it asked for a down jump; it now takes them as they are. The page's row did not move.

## Not checked
- The size of the first second at h on 2024 - 2025 (the seen days had - 10 to - 15 %; here many posts only crossed 1 %).
- Depth, the size that could be sold, the exit's real slippage.
- Whether a post was edited after its stamp; whether the ticker is the same coin.
- Nothing is judged from 7 posts: by the page's model 15 are needed for a word at all.

## What to try next
1. **Why the past differs from the seen days:** the first second at h (size, way) on the 21 posts, read once as a description; on seen days it was - 10 % and more.
2. **The side of the jump:** posts that moved up gave + 1.5 % to the same short (13 posts, worst - 6). That was found here, so it is no word; it can only be asked on new posts.
3. **New days:** about four such posts a month in autumn 2025 and three in eleven weeks of the seen days; the same page can be asked of them.

Reproduce (srv `/dev/shm/tk1127-fd`, gone with a restart; 1 GB): `alpha-look notices-delist --stage want|gate|blind|word --past past-past.tsv --files files --out out`, `python3 -I delist_fetch.py out/files.txt files` (226 files of data.binance.vision, 23 s, none missing, no key).
