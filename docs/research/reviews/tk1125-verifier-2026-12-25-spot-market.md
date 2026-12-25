# TK-1125 verifier: the sticks of Binance's own spot market (H-563)

Object: `t3/tk1125-spot-market` @ 939fdd854e02186b986ee87185daced3a1ecf53c, 19 files, against master 6540472ee. 25.12.2026.
**Verdict: RETURN, texts only. The count is right to the fall. The «no» holds for the fine step and for nothing wider: at a cut of 0.03 % the same gate is met (168 falls, 58 coins, the largest 23 %), and the note does not say so.**
Scope vs owner words: «а спот? давай развивать тему в сторону спотов» - counted, no $ opened; the answer as written closes more than was counted. «проверь еще с ебаным шагом цены монеты» - done, and it is the whole answer. «поверхностные выводы ложно положителные ложноотрицательные не нужны» - texts 1 and 2 are against a false no.
Speed first: own code over all 12 700 stored pair-days (284 M prints) in about 4 minutes on 2 threads; the rest in seconds; about 2 500 small archive files more for two quotes left out, no refusal.

## 1. The count
- **All pair-days, not ten:** whole numbers, own reader, own reference and quiet time. Mine 5 213 blows, theirs 5 210, the same 5 205 with the same reference. Every difference begins with a move of exactly 5.0000 %, which their fractions miss; none is in the gate.
- By whole microseconds in place of ms: 5 213 again.
- Five days drawn: INITUSDC 9.11 and 10.11, EDENUSDC 15.12, GTCUSDT 12.10, SPKUSDC 27.11: 12, 11, 5, 3, 2 falls in both.
- Five under the sieve, 4.797 - 4.799 %: SPELL 6.10, LUNC 25.10, BMT 27.10 (USDT), HEI 31.10, APE 7.10 (USDC): the furthest second 1.6, 1.2, 2.5, 4.2, 1.5 %, no blow. The furthest of all 282 days at 4.65 - 4.8 % is 4.795 % (RESOLV 14.11). The sieve loses nothing.

## 2. The step
| own falls, step under | falls | coins | largest | gate | 500 $ at the extreme |
|---|---|---|---|---|---|
| **0.01 %** | 64 | 12 | INIT 59 % | below | 15 |
| 0.015 % | 85 | 24 | 45 % | below | 22 |
| 0.02 % | 105 | 37 | 37 % | by the share only | 27 |
| **0.03 %** | 168 | 58 | 23 % | **met** | 42 |
| 0.05 % | 269 | 91 | 14 % | met | 64 |
| 0.1 % | 507 | 155 | 7 % | met | 145, on 72 coins |

- The shares 64 / 104 / 339 / 746 / 12 are right (mine 747 in the fourth, the exact 5 %).
- **Under 0.01 % the no is firm:** nothing left out (listing, stale, with the contract) 83 falls on 14 coins; by the prints of the fall's own day 61 on 13; by today's tick 70 on 15. For INIT to be a quarter there must be 114 falls of other coins, there are 26.
- **The cut is borrowed.** It was found on the futures' seen days (H-501), «a candidate». Is its reason the same here? The tick is not the reason: 0.03 % is 2.4 % of a stop of 1.25 %. **The fee is a reason:** 0.2 against 0.049 % is 0.12 R more a lot. Lots of the futures at a step of 0.01 - 0.02 % made 0.12 R, at 0.02 - 0.05 % 0.17 R (`all-coins.md`, 0.59 and 0.84 $ at 5 $ of risk, both ways, before the one clock): 0.00 and 0.05 R would be left (model). Under 0.01 %: 0.5 less 0.12.
- So a page on the wider step has the falls and no visible margin. That is a reason to wait, not a proof that nothing is there: nobody has seen a price after a spot fall.

## 3. «Own»
- No contract blow of 5 % beside any of the 64: true by my reading of the contracts' prints. 6 have no contract (four stock tokens); 5 have one of 3 %: 59 without, as written.
- **«Silent» is too much.** Of the 58 contracts 33 fell 1 % and more within a second in the same two minutes, 14 stood 3 % under their price of a minute before.
- INIT is one coin's three days: 34 of its 38 on INITUSDC (60 000 $ to 1.4 M$ a day).
- Coins without a contract are in: 143 falls, 122 of them usual, on 38 coins (GNS 19, PORTO 11, OSMO 10, WIN 9), 6 under 0.01 %, 24 under 0.03 %.
- **Left out, and named only by turnover: U and USD1**, dollar quotes with 42.5 B$ against 4 B$ of FDUSD, which is in. I counted them (79 traded pairs, candles and prints of 678 pair-days, every zip passes its checksum): 5 own fine falls on 3 coins. Together 69 on 14 coins, INIT 55 %; under 0.03 % 197 on 66. No change. Lira pairs (311, 19 B$) stay uncounted.

## 4. Rises
Not needed: spot is sold only from stock or borrowed on margin. 210 rises of a fine step stand in the table, outside the gate.

## 5. Fees
Said as third-party, with the official page «not checked»: right. The 376 stored notices of the exchange name no base fee either.

## 6. Gates
- GC and Quality success at the head; merge with master clean; `kb.py check` 0 errors. The gate was committed (9aee3daa1) before the count.
- Every number of «Result» stands in `report.md`; 966 falls on fallen pairs, 315 stale, 178 in two hours: mine 967, 315, 178.
- Tests cover the sieve, the measure, units, classes, events, a displaced contract; the engine's detector is proven on three contract days.
- Requests: no name, no key; 403 / 418 / 429 stop the run; an answer that is none is asked four times, then stops.
- **Drops without a count:** stable, leveraged and unnamed symbols (text 4). **No line in the card** `kb/task/TK-1125.md` (text 7).
- **Memory:** `/dev/shm/tk1125-spot-market` may go once these texts are in: the archive gives it again in half an hour. Worth keeping if a wider page is ever asked: the 104 pair-days of own falls under 0.03 %, 99 MB.

## 7. Texts
Stopping:
1. **Result, after the first paragraph:** «The no is for the fine step only. The cut of 0.01 % is borrowed from the futures' seen days (H-501). At 0.02 % there are 105 falls on 37 coins, INIT 37 %; **at 0.03 % the gate would be met: 168 falls, 58 coins, 23 %**; at 0.05 % 269 on 91. With 500 $ printed at the extreme: 15, 27, 42, 64. Under 0.01 % no reading meets it: 83 falls with nothing left out.» And «The count is the answer» → «For the fine step the count is the answer».
2. **Result, a point:** «Why no page on the wider step now: the spot's fee takes 0.12 R more a lot than the futures', and the futures' lots at a step of 0.01 - 0.05 % made 0.12 - 0.17 R (seen days, model). About nothing would be left. No price after a spot fall was read, so this is a reason to wait, not a proof.»

Not stopping:
3. **«Not a shadow»:** «58 had a silent contract» → «58 had a contract without a blow of 5 %; 33 of these fell 1 % and more within a second in the minute before or after». «INIT's 38 are three days, 34 of them on INITUSDC.»
4. **Universe:** «Out: 28 stable or fiat pairs, 48 leveraged tokens, 9 symbols no quote of the list fits; LYNUSDT is not on the spot. Of 1 264 pairs left 820 traded.»
5. **Limits:** «U and USD1 (42.5 B$) are outside the gate; the verifier counted them: 5 own fine falls on 3 coins, no change. Lira pairs (311) are not counted.»
6. **Limits:** «Rises are not in the gate: spot is sold only from stock or borrowed on margin.»
7. **Card TK-1125:** «Spot (H-563, 25.12, `spot-market.md`): 64 own falls of 5 % on the fine step, 12 coins, the gate of 100 / 20 not met; under 0.03 % 168 on 58, but the fee of 0.2 % leaves about nothing there (model). Waits.»

## 8. A direction
Coins with no contract at all: 122 falls on 38 coins. There the stick exists on the spot alone, and nobody leans on a contract beside it. If the spot is opened again, this is the group to ask first.

## Not checked
The base fee on the exchange's page; the lira pairs; the $ at the extreme (their numbers); candles against prints on days under 2.9 %; «own» on U and USD1 where the contract's day was not read (so 5 is the most).

Reproduce: `kb/task/TK-1125/spot-market/verifier/` (`recount.rs`, `grid.rs`, `contract.rs`, `out.txt`), `rustc --edition 2021 -O` on srv.
