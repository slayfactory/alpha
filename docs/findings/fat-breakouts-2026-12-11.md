# TK-990 — the fattest breakouts: what they are, how often, can we catch more (11.12.2026)

Side: our lines K0N + e 0,25 and K5N + e 0,25 are SHORT trades; level L = the support; **g = depth beyond the level (+ = price below L, the trade's direction)**; distances in bps / NATR. Pre-registration PS-1361 (`kb/task/TK-990/prereg.md`), amendments PS-1362 (void counts) / **PS-1363** (thresholds), critic rounds 1–3 PASS. Data: tick store from 28.06.2025, minute store, stored TK-960 engine rows; block T = entries 01.07.2025 – 13.11.2026 (forward days untouched), 1087 readable breakouts (918 traded by the two lines first-come P_L, 655 seen-only levels of other stored cells P_O; 442 in block M are minute-resolution only, ceiling input, not read here). Seen line: one top-30 print on the duplicated P_O pool was seen before the dedupe correction (coins and dates visible); the thresholds were fixed by rule and did not move.

## Answer (owner's three questions)

1. **What were the fattest.** Fat = ≥ 670 bps beyond the level within 60 min of the confirmed break (pooled P90; 96 of 981 confirmed breaks; the same 96 at ≥ 12 NATR is 97). The top-30 ([table](fat-breakouts-top30-2026-12-11.md)): 8 009 bps (ALPINE 01.10) down to 1 287 bps; **21 of 30 are class C** (pierced a little, came back through the level past the guard, then went far later — 19 of 30 retested first), 5 B (retest then on), 4 A (far at once); peak 29 min after the break on average; median coin NATR 0,84 % against 0,50 % pooled — the fat live in the more volatile coins. 25 of the 30 we traded, 5 not (entry zone).
2. **How often.** 9,8 of 100 confirmed breaks (traded levels 11,3, seen-only 7,2); 5,6 a month; **every one of 17 months has ≥ 1, 15 have ≥ 3, 10 have ≥ 5**; 87 distinct days, 78 coins, top-3-day share 9,4 % (03.11.2025: 5), top-3-coin share 11,5 %: not a few flush days. The cascade day 10.10.2025 has only 2 breakouts in the population (1 fat) and 11.10 4 (0 fat), all tapes readable — the engine barely traded that day, so the big cascade is NOT in this study. Of the 96: 70 traded by the lines (fc = 1), 26 not (23 entry zone > 25 bps, 1 night, 1 hot hour, 1 other).
3. **Can we catch more.** Ceiling (hindsight, bound — no rule reaches it): left on the table at 60 min K0N 97,5 pp a month (fat trades only 36,2); K5N 78,9 (25,7). The row that matches the idea, **perfect classifier + a fixed far take at 670 bps**: K0N +21,6 pp a month (T25 22,8 / T26 20,8; 70 fat traded), K5N +17,5 (56 fat traded) — against the gap to the next TK-984 rung 0,1–0,8 pp; label: engine fill line, no depth, a perfect classifier is not available. Of the 70 fat K0N trades 10 sat through ≥ 250 bps against the position before the peak (only reachable by 'пересидка') and 2 ended as a stop; we took +26 bps net on average of 45 wins / 23 small minuses / 2 stops. A real classifier: **visible at entry** (outside the 16,2 pp band, same sign in 2025 and 2026, top day removed): E3 coin 24 h trade count ≥ median 69 vs 48 of 100 (+21 pp, holds under the NATR label +21), E10 consolidation share in the 120-min band ≥ median 31 vs 56 (−25, fat sit in LESS consolidation), E12 coin move in the trade direction over the prior 15 min ≥ median 70 vs 48 (+22; NATR label only +6). E4 (NATR ≥ median, +24) is NOT visible: sign flips under the NATR label (−3), association by construction. After the break: K2 tick count in the first 10 s ≥ median 66 vs 48 (+18, band 11,9). Not separated (inside the band): hour block, h3, entry gap, setup age, pivots, cascade width, pivot gap, coin 24 h move, BTC 60 min. E15 breadth is degenerate (median 0: the engine candidate table is sparse). Intervals are wide (Wilson ± 10 pp at n = 96).

## Four pictures («из 100» readable breakouts, n = 1087, shares are barrier-driven — see the base line)

Driftless base: a path from +c reaches far (2 NATR) before fail (0,15 NATR back) in ≈ 14 of 100 (critic round 2): A + B = 26,4 of 100 readable (29,3 of confirmed) is about twice that, C = 63,8 is NOT «63 of 100 fail», it is mostly a retest of a noisy line.

| picture | of 100 | K0N traded (fc = 1) n: wins / small minuses / stops | mean net bps |
|---|---|---|---|
| P1 far with, at once (class A; `A_near` 53 of 161) | 14,8 | 105: 79 / 23 / 3 | +69,2 |
| P3 pierced, retested, then WITH (B) | 11,6 | 83: 58 / 22 / 3 | +39,4 |
| P4 pierced, retested, then AGAINST (D2 ∪ C_re) | 49,7 | 336: 150 / 173 / 13 | −5,6 |
| P2 far AGAINST beyond the setup (flag, overlaps C / D / A / B: C+adv 544, A+adv 100, B+adv 92, D1+adv 87) | 77,4 | 486: 239 / 203 / 44 | −9,3 |

P2 is a flag over a window up to 3 h long and fires on 77 of 100: it does not separate; read as «far against happens in most lives, the engine exit comes earlier», not as «77 % are stopped» (K0N stops 44 of 486 = 9 %).

## Class × vessel (K0N + e, fc = 1, block T, n / pp a month; monthly counts in `/data/tk990/out/class_vessel_month.csv`)

| class | n | wins | small minuses | stops |
|---|---|---|---|---|
| A far at once | 105 | 79 / +4,55 | 23 / −0,19 | 3 / −0,23 |
| B retest, then on | 83 | 58 / +2,14 | 22 / −0,18 | 3 / −0,34 |
| C pierced and came back | 422 | 208 / +2,73 | 199 / −1,45 | 15 / −1,52 |
| D never broke | 35 | 4 / +0,03 | 8 / −0,10 | 23 / −2,22 |
| sum | 645 | 349 / +9,45 | 252 / −1,92 | 44 / −4,31 → **+3,22** |

The sum ties to the realised K0N 3,22 pp. **The stops live in D** (23 of 44 stops, −2,22 of −4,31 pp from 5 % of trades) and in C (15, −1,52); K5N same shape (A +4,01 / B +1,96 / C +2,58 wins; D stops 16 / −1,52). T25 / T26 splits of the same table: A +5,47 / +4,01, C wins +3,09 / +2,52, D stops −3,50 / −1,48 (`report.py`). E (stall) is empty in the data (n = 0): no path stayed inside (−c, +F) for 60 min; the classifier can return it (plant case).

## Gates and limits

G-natr PASS (take1 / take8 = 1,000 / 5,000 NATR on 99,9 % / 100 % of 1214 ladders); G-touch exact-ms 94,0 % (< 95 %, ≤ 15 ms 100 %, 6 touched trades without a tape touch) and G-tape (533 of 1087 entry prices lie exactly 1,00 bp below the tape: engine entry = print − 1 bp) are recorded deviations, definitions not changed. Population = stored engine trades and other stored cells only (K0N: 2 715 signals, 122 entry-rejected beyond + 5 stale; signals no cell traded are missing). Ceilings are hindsight bounds; the far-take row has no fill model beyond the engine line (TK-989 open). n of fat 96 against 885: features inside ± 10 pp are «not separated», not «absent». Trials printed 15 E + 3 K; the band is day-intact circular shifts (5 000) on the max |diff|.

## Hypotheses (vessel rows, not rules)

| vessel | reason | pp a month | ceiling (hindsight) | data that sees it |
|---|---|---|---|---|
| wins — far take on busy coins / fast breaks | E3 + K2 survive the bands and the NATR label; fat 69 / 66 of 100 against 48 | not claimed | perfect classifier + far take 670: K0N +21,6 / K5N +17,5 | tick store (tick count in the first 10 s), `nc24` |
| stops — D never confirmed | 23 of 44 K0N stops; E5 entry gap ≥ median 71 of 100 in D vs 50 (descriptive) | −2,22 pp of stops | the whole D stop line | entry zone, tick path after the signal |
| wins — widen the entry zone | 23 of 26 untraded fat are entry-zone rejects but fat share there 7,9 % vs 11,3 % on traded levels: no richer | not claimed | n/a | engine entry-rejected log |
