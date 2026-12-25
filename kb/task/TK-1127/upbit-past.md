# TK-1127 / H-569: Upbit's won notices of 2024 - 2025 bought on Binance - both words are no (verifier: the count is equal; no critic yet)

Law: `upbit-past-draft.md` (PS-1571). Reader: `looks/src/upbitpast/` (`alpha-look upbit-past --stage gate|blind|words`). Tables: `upbit-past/`. Fees 0.10 % both ways. Numbers are **measured** on Binance's public aggTrades unless marked **model**.

## Result
| word | 2024 - 11.12.2025 (new days) | seen, Oct - Dec 2026 (gate, same code) |
|---|---|---|
| 1: won, from h + 30 s, + 10 / - 5 | **no**: paid 15 of 73 = 20.5 of 100, band 11.8 - 30.1; **- 2.30 %** a trade (- 3.37 to - 1.07) | 10 of 15, + 4.57 % (critic's 16 with HYPE: 11 of 16, + 4.31 %) |
| 2: won pinned, from h + 5 s | **no**: 12 of 39 = 30.8, band 17.1 - 46.2; **- 0.35 %** (- 2.39 to + 1.86) | 8 of 10, + 6.86 % |

- Seen and past are never pooled. 500 $ lot (**model**, no book read): word 1 - 11.5 $ a trade, word 2 - 1.7 $.
- Far / near / neither: word 1 8 / 51 / 14; word 2 11 / 27 / 1. Holm fails for both (p against 36: 0.998 and 0.77).
- The page's rule written before the run: a no on both takes the Korean notices off TK-1127's list, the seen pairs stay as a row for new days.

## Counted first (committed before the words: `counted.txt`, `blind-pairs.tsv`)
- Committed before the words: 116 pairs with a contract, 76 won (74 days), 40 without won (24 days), heard 72 and 32, pinned won 38. With RAY, added after the verifier: 117, 73 won heard, 39 pinned.
- By year, won heard: 2024 20, 2025 52. h middle 946 ms after the stamp; first second + 14.45 % (middle), 1 288 prints.
- Wait for our price: middle 12 ms from h + 5 s (longest 959 ms), 8 ms from h + 30 s. No pair without a print.
- Share seen at 80 of 100 (**model**, pairs of a day as independent): word 1 53, word 2 66.

## Gate (`gate.txt`)
Seen pairs from the archive: 3 / 1.5 from h + 5 s 9 up, 6 down, 1 neither of 16; 10 / 5 from h + 30 s 11 of 16, + 4.41 % first print, + 4.31 % worst; pinned 9 of 10 and 8 of 10. All as the critic's.

## Rows without a word (`rows.tsv`, `ways.tsv`, `measures.tsv`, `trades.tsv`, `every-pair.tsv`)
- Word 1 other starts, % a trade / paid of 100: h + 5 s + 0.19 / 36; + 10 s - 0.56 / 34; + 60 s - 1.44 / 25; + 300 s - 0.28 / 38. No start passes.
- Other distances from h + 30 s: 3/1.5 - 1.19; 5/5 - 2.08; 20/5 - 2.77; 10/10 - 1.84; an hour with a 5 % stop - 2.62. First print as our price: - 1.71.
- Word 1 way at 1 / 5 / 30 / 60 min, middle: - 1.41 / - 2.28 / - 1.95 / - 3.71 %. For + 3.16, against - 7.47 (worst 65.2 and - 37.0).
- Word 1 sum - 167.7 % of a lot: profit + 101.1, loss - 268.8, deepest fall 213.1, 22 losses in a row, best + 9.90, worst - 7.46.
- Word 2 sum - 13.6 %: + 111.9 / - 125.5, fall 36.6, 6 losses in a row; for + 7.89, against - 7.31 (middle), at 60 min - 0.37.
- New coin - 2.82 (40), added to a coin Upbit had - 1.66 (33). Pinned - 2.07, not - 2.56. Step under 1 bp - 2.92, else - 1.81.
- Half-years: 2024H1 + 2.85 (4 of 7), 2024H2 - 3.12 (13), 2025H1 - 3.85 (18), 2025H2 - 2.22 (35).
- **First second under 3 %** (not «no hearing»: heard and moved little), won, 3 pairs: h + 30 s 0 paid, - 4.36 %; h + 5 s 0, - 4.94 %. Without won, 4 pairs: 1 paid.
- **Price at our start at the exchange's limit** (first buyer waited over 250 ms and the second's worst price 2.5 % and more over the last print at the start): h + 30 s 0 of 73; h + 5 s 12 of 39.
- Word 2 at the limit: 8 of 12 paid, + 5.09 %; the other 27: 4 paid = 14.8, - 2.76 %. Its winners are the next step of the limit; our queue place there is not modelled.
- Without won, does not decide (32 pairs): sold from h + 30 s, - 10 before + 5: 62.5 paid, + 1.51 % (- 0.57 to + 3.62); bought as word 1: - 3.55 %.

## Attack
- By hand, other code (`hand.py`, `hand.txt`): ZETA, COMP, ORDER from h + 30 s give the reader's h, entry time, price, end and % exactly.
- Without the largest coin, day or pair: word 1 - 2.47 %, word 2 - 0.62 %. Each year alone is a no: 2024 - 1.03, 2025 - 2.77 (word 1); + 1.09, - 0.66 (word 2).
- Placebo by the rise, one week earlier: **0 of 73** pairs had a 3 % one-second rise (largest 1.07 %, middle 0.21 %; 6 pairs had no tape). It controls nothing.
- Placebo by the clock (**added after the words**): h + 30 s 47.1 paid, - 0.04 % (68 trades); h + 5 s pinned 45.7, - 0.04 % (35).
- So «paid over 36» is not break-even here: a random buy is paid 47 of 100 because «neither» above zero counts. Read % a trade beside it.
- Word 1 after a notice is worse than the random buy by 2.3 points a trade.

## Drop basis (В-350)
| condition | whose | removed | with / without |
|---|---|---|---|
| no contract of the name (archive and exchangeInfo) | page | 6 won, 13 other rows of 183 | no tape to trade |
| listed after the post, or under 24 h, or no file of the day before (incl. RAD taken off) | page | 38 won, 9 other | not tradable / page |
| no h within 120 s | page | 1 won (USDC), 4 other | no start by the rule |
| first second under 3 % | critic's text 4 | 3 won, 4 other | word 1 with: 15 of 76, - 2.38 %; without: - 2.30 % |
| not pinned (word 2) | page | 34 won | word 1 rows above: both sides |

One pair was missed by its name: RAY is RAYSOLUSDT on Binance (verifier): h 1 506 ms, + 14.60 %, pinned, - 5.08 % in word 1 and - 5.95 % in word 2. It is in the tables now by the reader's own name rule (`pairs.py`, an alias).

Moved 1 % in 120 s before (10 won) and 5 % in 10 min (3) stay in the words; without them word 1 is - 1.84 and - 2.16 %. Tickers that are another coin: SONIC is SONICUSDT (not SUSDT), BEAM is BEAMXUSDT, MET2 is METUSDT; judged by names, not by price.

## Deviations
1. **Added before the run** (coordinator, 25.12, no word or bar moved): the rows «first second under 3 %» and «at the limit».
2. **Added after the words were read:** the placebo by the clock; the week's largest rise per pair.
3. «Pinned» is the page's text, without the critic's floor of a 5 % first second (the same 10 seen pairs both ways).
4. The page does not say whether the 5 % movers leave the words; they stay, with the row without them. «New coin» is ours: the title says new, or KRW and BTC with no earlier post of the coin.
5. No Chronicle entry of numbers or a verdict: left for after the critic.
6. RAY (contract RAYSOLUSDT) came in after the words, on the verifier's find, by the name rule of `pairs.py`; `counted.txt` and `blind-pairs.tsv` stay as committed before the words.

## Not checked
Book, size and queue after the jump; funding; whether a stamp was reset by a later edit; posts deleted from Upbit's list; the same-coin table against contract addresses; Upbit's limits of 2024 - 2025 by year. Public studies of these listings were not opened.

## What to try next
- What works: the first second is huge (+ 14 % middle) and 2024H1 alone was positive (7 pairs, a look). Why it stops: after h + 30 s the middle pair falls (- 3.7 % at 60 min).
- The mirror, sold from h + 30 s with + 10 / - 5: 30 of 73 paid, - 0.70 % a trade (verifier, a look after the words). No reason for a page by itself.
- Without won, sold from h + 30 s (+ 1.51 %, band over zero not met, does not decide): a row for new days.
- The seen 2026 pairs (+ 4.57 %) against 2024 - 2025 (- 2.30 %): whether the market changed is answered only by new pairs, a post every 3 days.
