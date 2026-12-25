# TK-1127 verifier: Upbit's won notices of 2024 - 2025 (H-569), `t3/tk1127-upbit-past` @ b997965172, 25.12.2026

**RETURN: the head does not merge with master (`looks/src/main.rs`), and two texts. The count is right: my own reader gives every one of the 116 pairs and all 110 trades of both words. Word 1 paid 15 of 72 = 20.8 of 100, - 2.26 % a trade; word 2 12 of 38 = 31.6, - 0.20 %. One pair was left out by mistake (RAY, whose contract is RAYSOLUSDT): with it 15 of 73 = 20.5, - 2.30 %, and 12 of 39 = 30.8, - 0.35 %. Both words stay no.**

Scope vs owner words: «искать взлом рынка в другом месте, либо в этом со стопом» - another speaker, with a stop, as asked; the answer is no for the bought side only.
Speed first: 117 coin-days and the days before them read by my own program in about 3 min on srv with 3 threads; no engine run, the tick store not used.

Own code on Binance's public daily aggTrades: `kb/task/TK-1127/upbit-past/verifier/` (`own.rs`; `pairs.tsv` = all pairs, `gate.tsv` = seen pairs, `week.tsv` = the clock placebo, `raysol.tsv`, `names.txt`).

## 1. The count
- **116 of 116 pairs:** 111 with h, equal in h, jump, prints of the first second, moved flag, wait and price limit; 5 without h in both (SOL, USDC, EGLD, NEAR, XLM). Pinned equal on 104; the other 7 are the pairs under 3 %, which the note shows as "-".
- **110 of 110 trades** (72 + 38) equal in the end, the % and the way at 60 min.

| | theirs | mine |
|---|---|---|
| word 1, h + 30 s: paid, mean; first print as price | 15 of 72, - 2.26; - 1.73 | the same; 19 paid at the first print |
| word 2, h + 5 s: paid, mean | 12 of 38, - 0.20 | the same |
| all won from h + 5 s | + 0.27, 36 of 100 | + 0.27, 26 of 72 |
| **seen gate**, 16 won: from h + 30 s | 11 paid, + 4.31, first print + 4.41 | the same |
| **seen gate**, 10 pinned: from h + 5 s | 8 paid, + 6.86; 9 at the first print | the same |
| clock placebo, a week earlier: h + 30 s (67 trades); pinned h + 5 s (34) | - 0.05, 46.3; - 0.05, 44.1 | the same: 30 and 15 paid |

## 2. The stamps
- All 183 rows use `first_listed_at`, ms = the Korean time less 9 h. 50 posts were edited later; `listed_at` is used nowhere.
- No look ahead: h is 0.9 s after the stamp at the middle, our price comes after h + 30 s (h + 5 s), "pinned" uses the first second only.

## 3. The pairs that had a contract
- **69 of the 76 won pairs** have the first won candle of Upbit on the day of the notice and a close within about 1 % of the contract's (PLUME 1.05 - 1.14; 1000PEPE at a thousandth). The other 7 (STG, GAL, BONK, OM, RVN, OMNI, IP) have no won market today, so this test cannot see them.
- GAS, NEO, SOL, ASTR, EGLD, NEAR, XLM stand as "without won": right, Upbit had their won market before and added USDT.
- **67 rows out:** 62 truly have no file of the day before; SIGN, WCT, PROVE, MMT were under 24 h old: right. **The last is RAY** (post 5248, 2025-06-19 09:35 KST): RAYSOLUSDT trades since 10.12.2024, its files of 17 - 19 June 2025 exist. Mine: h 1 506 ms, + 14.60 %, pinned; word 1 near, - 5.08 %; word 2 near, - 5.95 %.

## 4. The order
- Page 12:18 = PS-1571, not changed since. `pairs.tsv` 12:30, not changed since. The two rows added 12:41, the gate 12:49, the blind counts 12:52, the words after that.
- The clock placebo came after the words (12:57), and the note says so.

## 5. False yes, false no
- **False no by the price:** at the first print instead of the second's worst the word is - 1.73 %, 19 of 72: still no. At the limit from h + 30 s 0 of 72.
- **Word 2 leans on the limit:** the 12 pairs whose start stood at the limit paid 8 times, + 5.09 % a trade; there the fill is least sure. The other 26 paid 4 times, - 2.64 %. So the no is not too hard.
- **The other side is not empty and not a yes:** the same 72 pairs sold from h + 30 s, + 10 / - 5, paid 30, - 0.65 % a trade. A look after the fact on days now seen.

## 6. Gates
- GC and Quality: success on b997965172. The fetcher checks every `.CHECKSUM`. No key, address or name in the diff.
- **Conflict with master 5c97fceb2 in `looks/src/main.rs`.** H-570 conflicts too, in `looks/src/upbit/mod.rs`; both branches together conflict in both files. One merge after the other.

## 7. Texts
Stopping:
1. **Merge with master**, all modules kept.
2. **Drop basis, «(incl. RAD, RAY taken off)»** → «(incl. RAD taken off)», and after the table: «One pair was missed by its name: RAY is RAYSOLUSDT on Binance (verifier): h 1 506 ms, + 14.60 %, pinned, - 5.08 % in word 1 and - 5.95 % in word 2. With it word 1 15 of 73 = 20.5 of 100, - 2.30 %; word 2 12 of 39 = 30.8, - 0.35 %. Both stay no.» Or put the row in and make the tables again.
3. **What to try next, «The mirror ... was not counted; these days are now seen, so it needs new days (after 18.12.2026) as a registered word.»** → «The mirror, sold from h + 30 s with + 10 / - 5: 30 of 72 paid, - 0.65 % a trade (verifier, a look after the words). No reason for a page by itself.»

Useful, not stopping:
4. Result, word 2: «At the exchange's limit 12 of the 38: 8 paid, + 5.09 %; the other 26: 4 paid, - 2.64 %.»

## Not checked
The band and the Holm numbers, the other starts besides h + 5 s and h + 30 s, the other distances, the week's largest rise per pair, the book, funding.

## Re-check @ 2598919a470b8195e9c93782285f07f5d30b5c2c (H-569 and H-570 in one branch): LAND
- **RAY is in by the alias rule** (`pairs.py`, asked after the plain name, with a test): only its row of `pairs.tsv` changed. Its two trades equal mine: - 5.08 and - 5.95 %. My sums of the new `trades.tsv`: 15 of 73, - 2.30 %; 12 of 39, - 0.35 %; the years - 1.03, - 2.77, + 1.09, - 0.66. Both words stay no.
- The rows made again agree with the old value plus RAY in the ones I recomputed: first print - 1.71, h + 5 s + 0.19, pinned - 2.07, 2025H1 - 3.85, the 27 off the limit - 2.76. The clock placebo from h + 5 s: RAY + 0.37 %, 16 of 35, - 0.04 %, by my own reader.
- `counted.txt`, `blind-pairs.tsv`, the page and the gate are untouched; that RAY came in after the words is told (deviation 6).
- **Merge:** master 5c97fceb2 and both records are inside, no conflict left; `upbitpast`, `notices/seen`, `notices/past` and master's modules all stand. Outside the fix no line of code moved but one type name in `looks/src/upbit/mod.rs`. GC and Quality: success on this head. The python test passes, cards: 0 errors.
- Text for the next touch, not stopping: the mirror line says 30 of 72; with RAY 30 of 73, - 0.70 % a trade.

Scope vs owner words: «искать взлом рынка в другом месте, либо в этом со стопом» - unchanged: the bought side is a no.
Speed first: only the difference was read; one coin-day fetched.
