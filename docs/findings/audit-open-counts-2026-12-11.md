# Four counts the framing audit left open (TK-997), 11.12.2026

Owner 11.12 (verbatim): «Пусть фейбл все проверит а то ты как всегда бля зафреймишь данные так что никаких выводо из них не сделаешь и все гипотезы хуйня окажутся просто потому что ты так сказал» · 07.12 «ищешь чтобы ниче не работало?». Source: `docs/research/reviews/framing-audit-2026-12-11.md`. Pre-registration PS-1365 (`kb/task/TK-997/prereg.md`, commit 88009d13f, written before any count was read); card `kb/task/TK-997.md`; code `tools/p42/tk997/`. Counts on stored rows, no engine run, no download. SHORT trades (a stop is a rise); position = deposit; seen data, descriptive: sizes, not proofs. Verdict rule «net > 0 in both years».

## Owner table

| line | number | by year (2025 / 2026) | what it costs | verdict |
|---|---|---|---|---|
| 1. Entry with a wall under it against the same entry without a wall (book line; M = market before the wall) | **+41,7 bps per entry** (interval by day [+0,8; +69,2]; limit before the wall +52,9 [+17,0; +88,4]; into the wall +31,9 [−16,2; +64,7]) | M +127,8 (28 wall entries) / +20,5 (97); L +139,7 (20) / +40,8 (80); I +120,0 (9) / +13,8 (39) | the wall entries themselves are ≈ 0 or negative (M −9,6 bps); the book line has ≈ 138 kept entries a month in 100 coins; to see THIS difference step (B) needs 93–172 wall trades (2026 alone 104–596), not 611–779 | wall beats no wall in BOTH years in all 24 per-year rows (3 entries × filled / all placed × 2 scopes × 2 years), interval above 0 in 9 of 12 all-years rows; 2026 alone above 0 only for the limit entry. A plus: «плюс, отличим от нуля» for M and L over both years, I «не отличим» |
| 2a. Do not buy back (take profit) while a long-liquidation cluster runs — hold to the cluster end | **32 of 78** trades with a cluster in life have a take fill inside it (109 fills: 31 wins, 1 small minus, 0 stops); held to the end: wins −0,03 %, small −0,01, stops 0 → **−0,00 pp a month** (best case: never wrong +0,03) | +0,05 pp / −0,03 pp (K5N + e +0,06 / −0,02) | stops are not touched (no stop trade reaches a take); the whole count moves 0,3 % of the deposit in 15 months | not a lever: net > 0 in 2025 only, and the 2025 plus equals a random place of the life (38 % of random windows do as well); 2026 worse than 100 % of random windows |
| 2b. Opposite: exit at once at the cluster start | −1,00 pp a month always fires (stops +4,54 % on 4, small +0,18 on 13, wins −20,16 on 61); never-wrong ceiling +0,77 | −1,77 / −0,63 (K5N + e −0,85 / −0,70) | the 61 wins pay | not a lever |
| 3. Far take only on «busy coin» trades (coin 24 h trade count ≥ median) | marked setups: **−0,27 / +0,71 pp a month** (K0N), −0,27 / +0,78 (K5N); all trades +1,37 / +0,16, +0,65 / +0,41 | marked −0,27 / +0,71 · unmarked +1,65 / −0,37 | far take leaves the stops unchanged (10 of 10) and turns wins into small minuses (marked 2025: small 52 → 71, wins 64 → 45) | net > 0 in both years FAILS: the mark flips with the year (2025 marked at the bottom of random subsets, 2026 at the top); far take on all trades stays the better number in 2025 |
| 4. Bid wall within 10 bps under the level at our own fill | **8 of 86** wall trades are stops = **9,3 of 100** (no wall 5,2 of 100: 20 of 387; base of the covered 5,9; all 616: 6,8); interval [4,8; 17,3]; exact p against the covered base 0,137 | 2025: wall 10,3 of 100 (6 of 58) / no wall 7,4 (10 of 136) / base 8,2 · 2026: wall 7,1 (2 of 28) / no wall 4,0 (10 of 251) / base 4,3 | coverage 473 of 616 trades, 28 of 42 stops (86 wall trades = 18 %); wall trades net +7,5 % in 15 months (stops −64,7, small −27,0, wins +99,2) → skip them −0,49 pp a month (−1,71 / +0,10), size them up +0,49 (+1,71 / −0,10, 28 wall trades in 2026); per trade wall +0,09 % against +0,70 % without | not distinguishable: ratio 1,58 ≥ 1,5 but the lower bound 4,8 is below the base 5,9; skip net > 0 in both years FAILS (2025 −1,71); the second definition (flags 62 % of trades) shows stops 5,8 against 6,1 — no difference |

Best working number of the four: **wall entry +41,7 … +52,9 bps against the same entry without a wall, positive in both years** (one caveat: it is a better entry among bad ones — the wall entries are ≈ 0 net, and 2025 carries 28 trades). Ledger lines for `VESSELS.md § 5`: see the card (`kb/task/TK-997.md`, «Proposed § 5 rows»).

## Count 4 in three lines (stops / small minuses / wins), covered trades only (473 of 616; 28 of 42 stops)

Wall = ONE bid level within 10 bps under the level, ≥ 12 500 $, resting 10 s before our fill (primary, PS-1365 § 4). Σ in % of the deposit, «of 100» = stops per 100 trades [Wilson interval]. Per month not read (pre-registered by year).

| group | trades | stops n · Σ % | small minuses n · Σ % | wins n · Σ % | stops of 100 |
|---|---|---|---|---|---|
| wall, all | 86 | 8 · −64,65 | 41 · −27,02 | 37 · +99,21 | 9,3 [4,8; 17,3] |
| no wall, all | 387 | 20 · −152,22 | 137 · −81,82 | 230 · +504,78 | 5,2 [3,4; 7,8] |
| wall 2025 | 58 | 6 · −45,05 | 27 · −17,60 | 25 · +71,24 | 10,3 [4,8; 20,8] |
| no wall 2025 | 136 | 10 · −70,56 | 50 · −30,32 | 76 · +170,09 | 7,4 [4,0; 13,0] |
| wall 2026 | 28 | 2 · −19,60 | 14 · −9,42 | 12 · +27,97 | 7,1 [2,0; 22,6] |
| no wall 2026 | 251 | 10 · −81,66 | 87 · −51,50 | 154 · +334,69 | 4,0 [2,2; 7,2] |

Base of the covered: 28 stops of 473 = 5,9 of 100 (2025 8,2; 2026 4,3). Exact p of the wall stops against the base: all 0,137, 2025 0,344, 2026 0,341. Wall trades win less (43 % against 59 %) and earn less per trade (+0,09 % against +0,70 %; 2025 +0,15 / +0,51, 2026 −0,04 / +0,80 — arithmetic on the printed sums, not pre-registered), yet the stop count alone cannot be told from the base.

Second definition (beside, not primary; max bid notional between the level and the best bid ÷ median bid notional ≥ 5): flags 294 of 473 trades (62 %), stops 5,8 of 100 (17 of 294) against 6,1 (11 of 179), p 0,575; wall trades +0,72 % per trade against +0,37 % (2025 +0,64 / −0,10, 2026 +0,78 / +0,63). «Size up» on this flag reads +13,69 pp a month (+16,78 / +12,20) only because the flag is most of the book — it is the base, not a lever. The two definitions point in opposite directions per trade: no lever from either.

Not tested: another wall size / band / age (one definition by rule); the 14 stops outside the stored windows (the interval above is on 28); the thickness of the whole book at the fill beyond one level.

Deviation from the brief: the brief named TK-988 / TK-986 stored snapshots; the TK-988 `.t956` store covers 7 of the 616 trades, so the stored TK-955 book windows (audited in TK-986) are read — 473 of 616. Unit `tk997-p4`, `/data/tk997/p4.json`.
