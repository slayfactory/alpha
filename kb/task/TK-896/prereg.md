# TK-896 — size score: good signs minus warning signs set the position size (one fixed scheme; written BEFORE any A1 sign test and any A2 number)

Owner 06.12 (verbatim): «если у нас есть бусты для роста. тогда нужны и дебафы. порассуждай туда» → «ну попробуй это как то обыграть так, чтобы это не выглядело переоптимизацией и чтобы выглядело логично».

**Base** K5N = engine `c5n` (В-257), 327 trades 01.01–04.12, Σ +1 111,1 $ (engine net × 5: 500 $ margin, lev 5, p = 3), 19 stops. Halves: A1 = entry days 01.01–30.06 (192 trades), A2 = 01.07–24.11 (126), F = 25.11–04.12 (9) and December are observations only. Derived on the trade list (p = 3 never binds; the size multiplies the whole trade P&L, both lots, stop included), as TK-884 / 886 / 893 / 894.

## 1. Seven candidate signs — each has a written market reason; thresholds are the ones of the ORIGINAL tasks (nothing is fitted here)

Good signs (+1 each):
- **S1** 3-day rise 13,5–33,8 % (TK-881): late buyers have chased the coin, the level meets a stretched crowd, so the reversal has fuel and stops are rare.
- **R30** the coin had a base trade within the last 30 days (TK-882): its levels are an arena that already works (not a new-listing print); the gain sits 1–30 d after the previous trade.
- **OIup** 24-h open interest rising, `d24h ≥ 0` (TK-894 O2): fresh positions piled into the move; when the level holds they close and feed the fall.

Warning signs (−1 each):
- **OIdn** 24-h OI falling AND below its 7-day mean, `d24h < 0 & lvl7 < 0` (TK-894 O1): the rise is short covering with no new buyers, a squeeze can run through the level (13 of 19 stops sit in falling OI).
- **quiet** coin NATR30 ≤ 3 % (TK-863 / 866 / 867 / 869): in a quiet coin a break is news, not noise — the first take is reached 71 % vs 88 % and the win rate is 43 % vs 59 % (TK-869 / 866).
- **warm** near-overheated, 1,0 ≤ `l685_n` < 1,25 (TK-878 ratio of the last-hour prints to the coin's 24-h hourly mean; ≥ 1,25 is already skipped in the base): the same crowd as the overheated skip at a weaker dose.
- **old** the level has been active > 2 h (TK-880a): a level that stood for hours has been touched and eaten before, the orders behind it are thinner.

**Dropped before any number (no reason at entry):** «lot 2 not yet filled» (TK-888: 141 lot-1-only trades hold 15 of 17 stops) — the lot-2 fill happens AFTER entry, it cannot be a sign. Its entry-time form is the lot split **w2 30** (lot 1 70 % / lot 2 30 %, engine cell, exact): it is not a sign and not part of the score; it sits on top of any line and is shown with and without it. Also dropped: S2 (failed K5N on dd, TK-881) and S3 calm coin (contradicts «quiet» as a warning; not in the brief).

## 2. The ONE scheme (no grid, no second set of multipliers)

score = (number of good signs that fired) − (number of warning signs that fired), using only the signs that pass §3.
size = **×1,5 at score ≥ +1 · ×1 at 0 · ×0,75 at −1 · ×0,5 at ≤ −2** (the size multiplies the trade's whole P&L, both lots).
**Raw** variant = the sizes as written (mean size may exceed 1: more risk). **Budget-neutral** variant = every size × c, with c = 1 / (mean size over the A1 trades); c is fixed on A1 and applied unchanged to A1, A2, F (risk is not increased by construction on A1).

## 3. Which signs enter — decided on A1 only (before any A2 number of this scheme)

A sign enters the score if, in A1 on the K5N trades at ×1 (no size, no w2), the flagged set has n ≥ 15 AND its mean $/trade differs from the rest's in the stated direction (good: set mean > rest mean; warning: set mean < rest mean). A tie or the wrong direction = the sign is out. No threshold of any sign is touched. The decision is one table in the card (A1 only; A2 is not printed in that step).

## 4. Ladder check (the test of the idea, both halves)

Levels: score ≥ +1 | 0 | −1 | ≤ −2 (the four size classes), K5N P&L at ×1. In each of A1 and A2: mean $/trade must be non-decreasing with the score and the stop share (stops / trades of the level) non-increasing with the score (ties allowed; levels with n < 10 in the half are shown but left out of the monotonicity test). Reading: as the score falls, $/trade falls and the stop share rises. **If either metric is not monotone in A2 → the scheme fails** (no edit afterwards: no sign swap, no multiplier change). The same ladder by raw score value (−3 … +3) is shown, descriptive.

## 5. Lines compared on K5N (all derived on the K5N list; w2 30 = engine cell `w30` of TK-893, same trades, same flags)

- K5N; **L3** (TK-893 stack: size ×1,5 on S1 or R30, on w2 30; control Σ +1 724,9, Sharpe 4,27, dd 91,2, gap 35 d, A1 +943,6 / A2 +841,0); **«R»** (S1 or R30 ×1,5 without w2; control +1 542,5 / 4,32 / 90,0); **O3** (TK-894: skip OIdn + size ×1,5 on OIup; control Σ +1 667,4, Sharpe 5,10, dd 81,7 / 42,3, gap 15 d, ΔΣ +231,7 / +319,6).
- **Score line raw** and **neutral**, each without and with w2 30 on top (O3 + w2 30 as well).
Controls must reproduce to 0,1 $; otherwise the run stops and the mismatch is reported.
Columns: n, Σ, % margin, Sharpe, dd $ and %, longest days to a new high with dates, mean / p90, wins n·avg, non-stop losses n·avg, stops n·Σ, Σ A1 / A2 / F / Dec, ΔΣ vs K5N A1 / A2, dd A1 / A2, mean size A1 / A2, worst single loss $, peak simultaneous margin (sum of the sizes of overlapping trades × 500 $), monthly Σ. A p = 1 column is not computed (needs engine cells; reference only).

## 6. Rule and readings (written now, applied unchanged)

- **Rule per variant (raw / neutral)**, as in TK-886 / 893 / 894: ΔΣ > 0 vs K5N in A1 AND A2, and dd of each half ≤ 1,2 × K5N's (A1 ≤ 105,0 $, A2 ≤ 77,2 $).
- **The scheme works** if the ladder is monotone in A1 and A2 (§4) AND the neutral variant passes the rule (the raw variant adds risk by construction; the neutral one carries the information). Otherwise it fails; both variants are reported.
- Yardsticks (context, not part of the rule): excess of ΔΣ over random sizing — the same size vector shuffled over the trades of the half, 10 000 shuffles, one-sided p (A1, A2, ALL, raw and neutral); day-block bootstrap CI of ΔΣ vs K5N per half (block ⌈n^(1/3)⌉, 10 000); stop enrichment of the warning sets; wins / non-stop losses / stops separately per level; monthly Σ; Σ without the best trade; leave-one-sign-out rows (observation, never used to edit the scheme).
- A stop-driven gain is a gain (п. 46): stops are reported as n and Σ, never as «rests on N stops».

## 7. What was already seen (honest disclosure; «найдено на этих данных»)

- A2 is NOT untouched for the individual signs. TK-881 S1 (band from TK-807 on the same months, the A1 maximum of its 9 neighbours): K5N ΔΣ A1 +152,1 / A2 +101,9. TK-882 / 893 R30: +123,5 / +144,3. TK-894 OIup / OIdn: the 24-h feature was chosen from 7 features after seeing both halves and PS-1176 already quoted the O1 set Σ; O2 +227,0 / +250,7, O1 +4,7 / +68,9. quiet: TK-866 on K0 (436 trades): NATR30 ≤ 3 Σ −69,2 vs > 3 Σ +832,3 (both halves read). warm: TK-893 skip of l685_n ≥ 1,0 on K5N: ΔΣ −112,8 / −23,4 (the set earned money in both halves, so it is expected to fail §3; it stays a candidate because it is in the brief). old: TK-893 skip on K5N: A1 −65,7. Lines: L3 Σ +1 724,9 (A1 +943,6 / A2 +841,0) and O3 Σ +1 667,4 were seen in full.
- What is new and not seen by anyone: the SCORE (signs added with one fixed ladder of sizes), its ladder by level, the neutral rescale and every number of the score lines. The score is run once on A2 with the scheme as written here; the A2 number does not feed back into the sign set or the sizes.
- Counts only (no P&L) were looked at before this filing: sign counts A1 / A2 / ALL, undefined values (act_h 3, d24h 1, lvl7 7: the sign does not fire), max `l685_n` 1,245.

## 8. Trial counter

Inherited ≈ 690 (TK-893) + ≈ 45 (TK-894 OI looks) on the same months. New here: 7 sign tests in A1, 1 scheme × 2 variants × 2 (± w2 30) = 4 line rows, the ladder (2 halves × 2 metrics), 3 control lines, leave-one-out rows (≤ 7), 1 shuffle test per variant. Everything looked at goes into the final count in the card.

## 9. Not tested

Other multipliers / ladders, weights other than ±1, signs added later, a size cap, the live engine key (a size by score needs per-coin cached 24-h / 7-d OI, the 3-day return, NATR30, the print ratio and the level age in the bot — an engine task), p = 1, a holdout (none exists: F is 9 trades). A pass is «found on these data» for the signs; a forward check is the real test.
