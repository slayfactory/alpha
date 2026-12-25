# TK-1127 verifier: Upbit's new-market notices (H-567), `t3/tk1127-upbit-notices` @ 983c71cf2, 25.12.2026

**RETURN: the head does not merge with master (`looks/src/main.rs`), and three texts. The count is right on all 30 pairs that moved, and "the bar of 65 is not met" stands: 9 up, 6 down, 1 neither. The 60 of 100 is an upper reading. Four of the nine wins start on the exchange's price limit, where only 1.8 - 4.5 thousand $ were bought at that price in the next second; the next step of the limit is 3 % and wins the bar by itself. Without them 5 of 11; at the worst buyer's price of that second 8 of 15. What a slow reader keeps is the hour: from h + 30 s + 12.3 % at the middle, 12 of 16 over zero.**

Scope vs owner words: «поверхностные выводы ложно положителные ложноотрицательные не нужны» - both sides are counted in § 4; «не забывай проверять себя в спеке на хуйню» - one false fact found (HYPE's jump); «искать взлом рынка в другом месте» - another speaker, no lot, no $, as the note says.
Speed first: 31 coin-days of public prints fetched in 15 s, each pass over them under 10 s; no engine run, the tick store not used.

Own code on Binance's public daily aggTrades (31 files, checksums right): `kb/task/TK-1127/upbit-notices/verifier/` (`recount.rs`, `extra.rs`, `out.txt`). The days before 1 October 2026 were not opened.

## 1. The count
- **Equal on 30 of 30 pairs:** h, first jump, prints in its second, the label from h + 5 s and h + 30 s, the wait for a buyer's print, the ways at 1, 5, 30 and 60 min, the furthest for and against. BNB is the 31st: + 0.40 % in 3 s, 0.52 % at the most in 120 s, so no h.

| + 3 before - 1.5, up / down / neither | won by the text, 16 | won by the title, 13 | no won market, 14 |
|---|---|---|---|
| h + 2 s | 9 / 6 / 1 | 8 / 4 / 1 | 0 / 14 / 0 |
| **h + 5 s** (last print, and first buyer's print) | **9 / 6 / 1** | 8 / 4 / 1 | 2 / 12 / 0 |
| h + 10 s, last print; buyer's print | 5 / 10 / 1; 4 / 11 / 1 | 4 / 8 / 1; 3 / 9 / 1 | 1 / 12 / 1 |
| h + 30 s, last print; buyer's print | 7 / 8 / 1; 6 / 9 / 1 | 5 / 7 / 1; 4 / 8 / 1 | 2 / 11 / 1 |

- + 2 / - 1 and + 5 / - 2.5 from h + 5 s: 9 / 6 / 1 and 11 / 4 / 1, as told. The hour after h + 5 s: + 17.5 % at the middle, 13 of 16 over zero.
- **+ 10 before - 5 from h + 30 s:** 9 up, 5 down, 2 neither; 11 of 16 paid. Mean + 4.25 % from the buyer's print, + 4.39 % from the worst price of the next second (out at the first seller's print 100 ms after the bar, 0.1 % of fees). Any one pair out: + 4.0 to + 5.1 %. The 14 without won: 7 paid, + 0.39 %; from the worst price 5 paid, - 1.10 %.
- "No seller's count": of the 14, 8 fell 3 % before rising 1.5 %; of the 17 by the title 8. As told.

## 2. The names
- **All 17 won pairs are the same coin and were won on the day of the notice:** Upbit's won market has its first daily candle that day (ON, STABLE, NOT, BNB too), and its closes, by its own KRW-USDT, are 0.995 - 1.012 of the contract's at the middle. ON 0.995, MEME2 1.005, STABLE 1.005.
- **The 14 without won** had no won market on the day; STRK got one on 7 December, a pair of its own. By the BTC market 0.945 (TRB) - 1.011 of the contract's close at the middle; US 1.010.
- LIT 1.000. MANTRA cannot be tested so (Upbit has taken it off); it is in no row of the word.
- **None dropped that should be in:** for the 27 rows out (21 coins) Binance lists no contract under the name, nor with 1000 / 1000000 before it or in USDC. PUFFER, WAVES and REI are in SETTLING. The archive has no file of any of them on the day. 84 rows, none twice.

## 3. The stamp and the order
- All 84 rows carry `first_listed_at`; ms = the Korean time less 9 h in every row. The prints say the same: h is 0.8 - 1.9 s after it in all 30. Nine notices have a later `listed_at`; it is used nowhere.
- Page 11:32, `pairs.tsv` 11:36, first binary 11:45, first run 11:46 (+04). No column of `pairs.tsv` was changed later, `market_text` alone was added. The page has only its new head.

## 4. False yes, false no
- **The entry.** On GTC, BMT, HAEDAL and IOTX the price at h + 5 s is the highest so far, and no buyer's print comes for 370 - 785 ms. New highs come once a second, 30 - 75 ms past it, each 3.0 % above the last: the price limit moves with the mark, and **one step of it is the bar of + 3 %**. In the second after h + 5 s buyers paid 42.7, 133.5, 16.1 and 24.5 thousand $, of it within 0.1 % of the price at h + 5 s only 3.7, 1.9, 4.5 and 1.8; the rest a step higher. Whose orders got the few is not seen. All four count as up.

| won by the text, from h + 5 s | up / down / neither | share |
|---|---|---|
| as told | 9 / 6 / 1 | 60 |
| from the worst buyer's price of the next second (2.3 % above the last print at the middle, 6.1 at the most) | 8 / 7 / 1 | 53, p 0.09 |
| the four at the limit not bought | 5 / 6 / 1 | 45 |

- **From h + 30 s this is small:** the worst price is 0.55 % above; the hour gives + 10.9 instead of + 12.3 %, 12 of 16 over zero in both.
- **No one pair decides:** with any "down" out 9 of 14 = 64, still under 65. No coin and no day is in the won row twice. The middle of the hour is not three coins' work: without MEME2, IOTX and NOT it is + 12.5 %.
- **Months, by the text:** October 5 / 3, November 1 / 1 (1 neither), December 3 / 2. 10 before 5 paid: 5 of 8, 2 of 3, 4 of 5. The hour from h + 5 s at the middle: + 17.5, + 0.4, + 59 %. December is the richest, October alone carries the sign too, November is 3 pairs.
- **False no:** at a true 65 of 100, fifteen pairs give 9 or fewer in 44 cases of 100. "Not met" is a count, not a refutation.
- **HYPE was heard.** In the 2 min before the stamp the price stayed inside 0.15 %. 1.2 s after it 6.9 million $ went in 0.2 s, + 0.7 %, and + 1.0 % by 1.9 s. h is the 1 % print, so at the END of that way, and "0.10 %" is what was left. The own jumps of HYPE (bar 0.05 %, 50 of the 58) are therefore no comparison at all.
- The largest coins move little: HYPE + 0.4 %, BNB + 0.6 % an hour later.

## 5. Gates
- GC and Quality: success on c86cbbc53; the commit after it touches `kb/task/` alone. Five tests of the module. No key, address, name or mail in the diff, and no request in the code.
- **Conflict with master f9b61410f in `looks/src/main.rs`** (`spotmarket` came in). Both stay: 15 modules.
- Outside the study: `looks/src/notices/` only opens six items to the crate; `docs/COMMANDS.md` one sentence.

## 6. Texts
Stopping:
1. **Result, after the first paragraph:** «The 60 is an upper reading: on GTC, BMT, HAEDAL and IOTX the price at h + 5 s stood at the exchange's price limit, the first buyer's print came 370 - 785 ms later, 1.8 - 4.5 thousand $ were bought there in the next second and the rest 3 % higher: one step of the limit is the bar itself. Without the four 5 of 11; from the worst buyer's price of the next second 8 of 15 (verifier). From h + 30 s that price is 0.55 % worse at the middle and the hour still gives + 10.9 %, 12 of 16 over zero.»
2. **Count 5, «HYPE's jump was 0.10 %, so its bar is 0.05 % and it gives 50 of the 58 (2 up, 5 down)»** → «HYPE went + 1.0 % between 1.2 and 1.9 s after the stamp; h is the 1 % print at the end of it, so the "jump" of 0.10 % is only the rest, and its 50 own jumps (bar 0.05 %) compare nothing. Left: 8 own jumps of GTC and MEME2, 1 up, 5 down.»
3. **Merge with master**, both modules kept.

Not stopping:
4. **Head of the page, added:** «By the title, as written below, 8 of 12 = 67 of 100: met by one pair. The markets of the text were read after that table.»
5. **«From h + 10 s 4 of 15»** (note and page) → «From h + 10 s 4 of 15 by the buyer's print, 5 of 15 by the last print».
6. **«By month (won, decided)», added:** «By the text: October 5 / 3, November 1 / 1 (1 neither), December 3 / 2.» And «No coin appears twice» → «No coin is twice among the won (STRK stands in both kinds)».
7. **Result, added:** «At a true 65 fifteen pairs miss the bar in 44 cases of 100 (model).»

## 7. For the next page (H-569)
- The rule «a pair whose first second from h goes under 3 % has no hearing» is named after a wrong reading of HYPE. As a filter it is fair (it is known at h + 1 s), but it takes out big coins that were heard and moved little. Such pairs should be a row with their own result, not "no hearing".
- The start at h + 30 s stands well against the entry question; h + 5 s does not.

## Not checked
The other days (45 / 198) and own jumps (3 / 10); count 4 (blows and live lots); the rows of delisting, caution, urge; the texts of Upbit's posts themselves (only its markets and candles); the book at the price limit; whether anyone hears the notice in time.

## Re-check @ 4b4a85bbc, 25.12.2026: LAND
- Texts 1, 2 and 4 - 7 stand word for word in the note and at the head of the page; master bf34cd327 is inside, `looks/src/main.rs` has the 16 modules of both sides, no line and no file of either is lost.
- GC and Quality: success on 4b4a85bbc; `kb.py check` 0 errors. Nothing was counted again.
