# TK-1127 / H-567: Upbit's notices beside Binance's futures (blind count, run)
25.12.2026, executor. Page: `upbit-notices-draft.md`. All numbers **measured**. No $, no lot, no exit; no verdict on money.
## Result
**By the markets Upbit gave** (four pairs of the title's "other new" were won): 9 up, 6 down, 1 neither of 16 = 60 of 100, p 0.031. **The bar of 65 is not met.** From h + 10 s 4 of 15 by the buyer's print, 5 of 15 by the last print. The bar was not moved (critic, `tk1127-critic-2026-12-25-upbit.md`).

The 60 is an upper reading: on GTC, BMT, HAEDAL and IOTX the price at h + 5 s stood at the exchange's price limit, the first buyer's print came 370 - 785 ms later, 1.8 - 4.5 thousand $ were bought there in the next second and the rest 3 % higher: one step of the limit is the bar itself. Without the four 5 of 11; from the worst buyer's price of the next second 8 of 15 (verifier). From h + 30 s that price is 0.55 % worse at the middle and the hour still gives + 10.9 %, 12 of 16 over zero. At a true 65 fifteen pairs miss the bar in 44 cases of 100 (model).

The same by the title alone, as the page was written:
**«After a won notice the way goes on»**: by the page's word, met by one pair. From h + 5 s, + 3 % came before - 1.5 % in **8 of 12 decided pairs** (67 of 100; the bar is 65), p against 1/3 = 0.019; by notice the same 8 of 12 (no notice has two won pairs); 13 pairs, 1 neither.
- **Fragile:** take any one «up» pair out and it is 7 of 11 = 64: under the bar. That includes the largest pair (HAEDAL), the one that had moved before the stamp (NIL) and the name the page had listed as suspect (MEME2).
- Depends on the start and the barrier: h + 2 s 8 of 12; **h + 30 s 5 of 12**; + 2 / - 1 from h + 5 s 7 of 12 (p 0.066); + 5 / - 2.5 9 of 12.
- The same minutes on other days: 45 up, 198 down, 751 neither (19 of 100). Own jumps of the same coins: 3 up, 10 down (23).
- **With the kind per coin from Upbit's text the word is not met:** 9 of 15 decided (60 of 100, p 0.031; 17 pairs, 16 moved, 1 neither). Section below.
## Counts 1 - 2 (`word.txt`, `per-pair.tsv`)
| kind | pairs | moved 1 % in 120 s | moved 2 % | median h, ms | jump with the news | median jump, % | moved in 120 s before |
|---|---|---|---|---|---|---|---|
| won | 13 | 13 | 12 | 1175 | 13 of 13 | + 14.3 | 1 (NIL) |
| other new | 18 | 17 | 17 | 1382 | 17 of 17 | + 14.7 | 0 |
| delisting | 5 | 5 | 5 | 271 | 5 of 5 | + 4.9 | 3 |
| caution | 13 | 12 | 9 | 1282 | 12 of 12 | + 2.2 | 4 |
| urge | 6 | 6 | 3 | 13171 | 4 of 6 | + 0.2 | 3 |
| caution off | 2 | 2 | 2 | 1547 | 2 of 2 | + 5.3 | 1 |

The first jump of the won pairs is many prints, not one: 91 - 6 978 prints in the second, at least 42 of them past half of the way.
## Count 3: from h + 5 s, + 3 / - 1.5 within 60 min, medians in the news' way, % (`rows.tsv`)
| row | pairs | up / down / neither | way 1 m | 5 m | 30 m | 60 m | furthest for | against |
|---|---|---|---|---|---|---|---|---|
| **won** | 13 | 8 / 4 / 1 | + 7.2 | + 8.8 | + 14.0 | + 13.0 | + 22.4 | - 1.7 |
| other new | 17 | **3 / 14** / 0 | - 4.2 | - 2.8 | - 2.3 | - 1.4 | + 2.3 | - 6.6 |
| delisting | 5 | 1 / 4 / 0 | - 0.8 | - 1.1 | - 4.3 | - 3.7 | + 5.8 | - 5.3 |
| caution | 12 | 2 / 8 / 2 | - 0.2 | - 0.6 | - 1.6 | - 0.1 | + 2.0 | - 3.4 |
| urge | 6 | 3 / 2 / 1 | - 0.1 | + 0.4 | + 1.0 | + 1.7 | + 3.2 | - 1.7 |
| caution off | 2 | 1 / 1 / 0 | + 10.1 | + 6.0 | + 11.7 | + 13.8 | + 23.7 | - 1.8 |
Won subsets (price step, jump size, largest out) are in the last column of the second table.
## Second table: kind per coin from the text (read after the first table; the texts were read without prices, but the split is after the fact)
The texts were read by the coordinator (not checked here: Upbit is not requested). Column `market_text` in `pairs.tsv`; `rows-text.tsv`, `word-text.txt`. Won gains ON, STABLE, NOT, BNB (RITUAL has no contract): ON down, STABLE down, NOT up, BNB moved no 1 %.

| won, from h + 5 s, + 3 / - 1.5 | pairs moved | up / down / neither | way 60 m, median | own page's table |
|---|---|---|---|---|
| all | 16 | **9 / 6 / 1** | + 17.5 | 8 / 4 / 1 |
| from h + 2 s; h + 30 s | 16 | 9 / 6 / 1; 7 / 8 / 1 | + 16.3; + 12.3 | 8 / 4; 5 / 7 |
| + 2 / - 1; + 5 / - 2.5 (h + 5 s) | 16 | 9 / 6 / 1; 11 / 4 / 1 | + 17.5 | 7 / 5; 9 / 3 |
| step < 0.01 %; >= 0.01 % | 5; 11 | 2 / 2 / 1; 7 / 4 / 0 | + 13.0; + 22.0 | 2 / 1; 6 / 3 |
| jump < 14.42 %; >= | 8; 8 | 3 / 4 / 1; 6 / 2 / 0 | + 17.5; + 18.7 | 3 / 2; 5 / 2 |
| largest jump out | 15 | 8 / 6 / 1 | + 22.0 | 7 / 4 |
| other days; own jumps (4 pairs) | 16 | 51 / 232 / 942; 3 / 12 / 45 | 0.0; 0.0 | 45 / 198; 3 / 10 |

Other new without them: 14 pairs.
## Our price: first taker print of our side at or after the moment (buyer's for up), way from it, no costs
| kinds by | kind | from h + | pairs | ms waited, median | way 1 / 5 / 30 / 60 m, median | over 0 at 60 m | least at 60 m | furthest against in 60 m |
|---|---|---|---|---|---|---|---|---|
| page | won | 5 s | 13 | 16 | + 6.4 / + 8.7 / + 13.5 / + 13.0 | 10 of 13 | - 15.6 | - 16.2 |
| page | won | 30 s | 13 | 14 | + 3.6 / + 2.0 / + 10.1 / + 6.9 | 9 of 13 | - 24.6 | - 25.6 |
| page | other new | 5 s | 17 | 49 | - 4.0 / - 2.9 / - 2.4 / - 1.5 | 8 of 17 | - 10.1 | - 13.0 |
| page | other new | 30 s | 17 | 59 | - 1.1 / - 1.4 / + 0.2 / + 0.8 | 12 of 17 | - 6.1 | - 7.9 |
| text | won | 5 s | 16 | 22 | + 8.5 / + 8.8 / + 14.6 / + 17.4 | 13 of 16 | - 15.6 | - 16.2 |
| text | won | 30 s | 16 | 15 | + 4.1 / + 3.6 / + 11.8 / + 12.3 | 12 of 16 | - 24.6 | - 25.6 |
| text | other new | 5 s | 14 | 52 | - 5.2 / - 4.2 / - 3.9 / - 2.3 | 5 of 14 | - 10.1 | - 13.0 |
| text | other new | 30 s | 14 | 85 | - 1.2 / - 2.1 / - 0.7 / + 0.7 | 9 of 14 | - 6.1 | - 7.9 |

Median adverse from our price, h + 5 s: won - 1.7 (page), - 1.9 (text); per pair in `per-pair.tsv` (`tk_*`).
## Count 4: behind the notices (`behind.tsv`)
| kind (pairs) | blows of 5 % in 5 s / 60 s / 10 min / 60 min (pairs with one) | live lots within 60 s (pairs) |
|---|---|---|
| won (13) | 12 / 13 / 22 / 33 (12) | 20 (4) |
| other new (18) | 18 / 20 / 24 / 29 (15) | 8 (2) |
| delisting (5) | 0 | 0 |
| caution, urge, off (21) | 1 / 1 / 2 / 4 (1 / 1 / 2 / 4) | 0 |

No lot entered later than 60 s. Beside the count: 24 of the 28 lots have `sd` = -1 (short, against the rise; `lots.tsv`, read off the column).
## Count 5: other days and own jumps
- Other days (same clock time, up to 78 per pair, no notice of either exchange that day): median way 0.0 at every horizon in every kind; up share of decided 8 - 19 of 100. The 1/3 of the walk is strict: within 60 min the nearer barrier is reached more often.
- Own jumps (1 s way of half the notice's jump or more, no notice within an hour, 60 min apart, up to 50): only 3 won pairs have any. HYPE went + 1.0 % between 1.2 and 1.9 s after the stamp; h is the 1 % print at the end of it, so the "jump" of 0.10 % is only the rest, and its 50 own jumps (bar 0.05 %) compare nothing. Left: 8 own jumps of GTC and MEME2, 1 up, 5 down. **Not the same as the notices**, on very few pairs.
## Names (`upbit-notices/pairs.tsv`, committed before any price)
- 66 notices: won 19, other new 9, delisting 11, caution 19, urge 6, caution off 2. 84 rows of notice x coin, **57 pairs read**.
- Out, 27 rows: contract settled (PUFFER, WAVES, REI) or none on Binance (POD BLAST DNT HBD MPLX AXIS CARDS SANC REQ USDS DBR FLR RITUAL OUSD FDUSD AHT VERONA AEON). Won notices lost: 6 of 19 (POD PUFFER MPLX AXIS CARDS SANC).
- Ruled «same coin» with a reason in the table: MEME2 (Memecoin), US (Talus), ON (Orochi), LIT (Lighter), MANTRA (renamed OM). No doubt left.
## Attacked
- **Three pairs by hand** from Binance's public aggTrades files (not the tick store): NMR, GTC, KAIA. h (1042, 1372, 1121 ms), jump (+ 14.28, + 9.44, + 14.99 %), first barrier (down, up, down), furthest for and against: all equal. Our taker price at h + 5 s: ms waited (1, 658, 3) and way at 60 m equal too.
- By month (won, decided): October 5 up 3 down, November 1 up (1 neither), December 2 up 1 down. By the text: October 5 / 3, November 1 / 1 (1 neither), December 3 / 2. No coin is twice among the won (STRK stands in both kinds).
- **After the fact, not on the page:** new KRW listings 2 up 2 down 1 neither, KRW added to a listed coin 6 up 2 down. At 60 min 10 of 13 are still past the h + 5 s price; 3 of the 4 «down» pairs later ran over + 3 %.
## Deviations from the page
1. The page's «caution (19)» is `caution_on` alone; the 6 `urge` and 2 `caution_off` notices are in none of its kinds: rows of their own, urge read down, caution off read up.
2. The way of «other new» is read as up (the page does not say).
3. «Largest pair» = the largest first jump. The jump is from the last print of an earlier millisecond than h.
4. Own jumps are 60 min apart and spread evenly when over 50; a notice's «day» is the UTC day of its stamp.
5. The second table is in its own files; `rows.tsv` has 4 more columns for the taker rows; a taker print is waited for 10 min at most.
## Not checked
Upbit's and Bithumb's own prices and lists (not requested); whether we can hear a notice within 5 s (no feed); spread, depth and slippage after a 14 % jump; delisted contracts' coins; any other period; size at our taker print (one print, not a fill).
## What to try next
1. The same count, unchanged, on other days (won notices before October), with the kind per coin fixed beforehand: 8 of 12 and 9 of 15 cannot carry more than «candidate».
2. «Other new» (BTC / USDT only) gives back: 3 up, 14 down (this is not a seller's count; - 3 before + 1.5 came in 8 of 14), median - 4.2 % in 1 min (kinds from the text: 2 up, 12 down). A lead found after the prices; needs its own page and other days.
3. The feed: how many seconds after the stamp can a reader have the notice.
4. The stick strategy enters against these jumps (count 4): a check of those lots with the notice as a label.
Wall: build 1 m 29 s; the count 36 s (4 threads, peak 7.4 G). Run: `alpha-look upbit --pairs pairs.tsv --out tables`, srv `/data/tk1127/upbit`.
