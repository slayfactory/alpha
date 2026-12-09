# Level + acceleration + wall — fresh hostile critic of the owner's idea (Fable), 2026-12-10

Critic thread `thr_kzckrya5qh` (Fable 5.2), coordinator `thr_ty6ae9r46y`. Descriptive cuts of stored trades only: no new grid, no
pre-registration, no Chronicle verdict. Everything below that looks good is **«found on these data»** until the check of §7 is run.

Owner 10.12 (verbatim, the idea):
«слушай твоя стратегия НЕ лишена смысла. но она работает на высокой волатильности и на коротких периодах. я не знаю точно на каких и на
какой волатильности, но могу сказать что в лонг это точно работало при ускорении после пробоев. возможно точно также это будет работать в шорт» ·
«возможно это вообще можно будет совместить с поиском стен под разъедание» ·
«типа совместить уровень + стенку + предикт на проедание с рассчетом на перехай на волатильной монете с плечамми» · «пусть фейбл идею разъебет».

Owner 10.12 on the critic's five job items (verbatim, relayed by the coordinator):
«1 - "после пробоя" не условие, это скорее моя заметка, что я видел такое после пробоя, но по факту это следствие ускорения а не самого пробоя» ·
«2 - да» · «3 - да но мне кажется это надо после завершения исследования по проеданиям» · «4 - не понял о чем речь» · «5 - хз наверно».

Object: the fixed 30-day-extreme rule (top-100 by 90-day volume, 30-day extreme ≥ 3 days old, first approach within 10 bps, previous-minute
move ≤ 38 bps, taker entry, take +200 bps beyond the level, stop 150 bps, exit after 30 min, Bybit VIP 3 3,5 / 1,4 bps, 500 $ per trade).
Trades: the independent reviewer's bar model for 2024 / 2025 / 2026 (n 444 / 520 / 560, review `tk975-fable2-2026-12-10.md`), reproduced here
one to one (same n, Σ gross equal to 0,1 bps, also the no-cap set n 1 787 / 4 091) and given features; 2026 tick rows as the fill cross-check.

## Verdict

1. **The owner's main claim is visible and it is the best lead on this rule so far.** Entries where the coin has already run ≥ 118 bps
   toward the level in the 15 minutes before the touch (a quarter of the trades) earn **+39,4 bps per trade [+26,2; +52,8]** over three
   years; the other three quarters earn +9,8 [+2,9; +17,2]. By year +35,7 / +33,1 / +52,2 (lower edge > 0 each year). On 2026 real prints
   the same trades give +46,3 [+17,6; +71,8] (250-ms entry +45,7). Known at entry, so tradable. Honest size after the search: ≈ +25 … +30
   (mean of seven related «hot» measures), and the gap to calm entries is clear in 2024 and 2026 and absent in 2025 (+22 vs +20).
2. **Outside the ten best days of a year all the money of the rule sits in these hot entries**: hot +25,7 / +23,5 / +36,2, the rest
   +0,9 / −4,3 / −6,1.
3. **Longs: yes in all three years** (hot longs +46,7 / +68,5 / +48,3). **Shorts: not shown** — hot shorts +8,2 / +17,6 / +56,2, one year of
   three.
4. **Speed in the last minute is the opposite**: on 2026 prints a 60-s move of 80–150 bps before the touch gives −2,9, above 150 bps −33,5
   (−52,1 with a 250-ms entry). The run of the last 15 minutes pays; a spike in the last minute costs.
5. **«Ускорение после пробоя» is hindsight.** Trades that stand > 50 bps beyond the level five minutes later end at +87 … +114; a new entry
   made at that moment earns −18 … +11 (intervals cover 0). Chasing it adds nothing.
6. **Level + wall + eat forecast cannot be judged today**: 6 of 735 rule trades fall on a coin-day that has wall frames, 3 of them have a
   wall near the level. Design only after the walls-money study (owner). Structural objections are listed in §5.
7. **Leverage**: a 1,5 % stop is not liquidated up to ≈ ×15; the account breaks earlier from the series of minuses and from the order book.
   ×3 = drawdown 24–31 % (28–40 % with bad stop fills), ×5 = 38–47 % (44–59 %), ×10 = 67–74 %. A year without its ten best days at ×3 is
   ×1,3 with a 39 % drawdown (2026); at ×10 it loses.

## 1. Acceleration and volatility known at entry (item 1)

All features use closed minutes before the touch minute only. Thresholds are the 2024 terciles, applied unchanged to 2025 and 2026.
`net bps [day-bootstrap 95 %]`, n in brackets.

| known at entry (high = upper 2024 tercile) | bucket | 2024 | 2025 | 2026 | pooled | months + |
|---|---|---|---|---|---|---|
| **move toward the level over the last 15 min** (edges 69 / 118 bps) | low | +10,3 (148) | +18,9 (180) | +4,1 (265) | +10,1 [+3,1; +17,7] | 23 / 35 |
| | mid | +13,6 (148) | +14,0 (212) | +1,1 (189) | +9,5 [−1,4; +20,0] | 23 / 35 |
| | **high** | **+35,7 [+16,7; +54,8]** (148) | **+33,1 [+8,8; +57,1]** (128) | **+52,2 [+27,1; +75,2]** (106) | **+39,4 [+26,2; +52,8]** (382) | 29 / 35 |
| coin realised vol of the last 24 h (edges 395 / 549 bps) | low | +12,4 | +13,1 | +6,3 | +9,6 [+1,5; +18,1] | 22 / 35 |
| | mid | +10,6 | +21,7 | +12,0 | +15,3 [+5,3; +25,8] | 25 / 35 |
| | **high** | +36,6 [+18,3; +55,9] (148) | +27,0 [+2,9; +51,5] (161) | +32,5 [+3,1; +59,4] (95) | **+31,8 [+19,0; +45,2]** (404) | 29 / 35 |
| coin range of the last 60 min (edges 161 / 243 bps) | low / mid / high | +6,3 / +7,1 / +46,2 | +20,0 / +15,3 / +27,4 | +3,2 / +22,0 / +23,0 | +8,4 / +14,8 / +32,8 | 21 / 23 / 28 |
| move toward the level over the last 60 min (edges 129 / 219) | low / mid / high | +7,7 / +2,3 / +49,7 | +20,1 / +15,2 / +27,8 | +3,7 / +23,5 / +16,1 | +9,1 / +14,3 / +32,5 | 22 / 25 / 26 |
| move toward the level over the last 5 min (edges 42 / 69) | low / mid / high | −10,2 / +34,1 / +35,7 | +18,6 / +25,4 / +16,7 | +4,0 / +25,6 / +11,9 | +5,3 / +28,0 / +22,4 | 18 / 28 / 27 |
| 5-min range vs the coin's normal 5-min range of 24 h (edges 1,4 / 2,2) | low / mid / high | +12,2 / +19,0 / +28,5 | +23,0 / +27,9 / +3,4 | +1,8 / +11,6 / +24,2 | +12,6 / +19,9 / +20,4 | 27 / 26 / 22 |
| 5-min volume vs the mean 5-min volume of 24 h (edges 1,6 / 3,1) | low / mid / high | +14,2 / +21,2 / +24,3 | +28,3 / +12,8 / +19,6 | −1,7 / +13,7 / +26,0 | +13,5 / +15,5 / +23,8 | 20 / 27 / 23 |
| coin 30-day volatility, daily (edges 3,6 / 5,0 %) | low / mid / high | +0,7 / +24,0 / +34,9 | +4,3 / +35,4 / +16,6 | +8,9 / +7,3 / +27,4 | +5,8 / +22,8 / +24,6 | 21 / 24 / 26 |
| 24-h vol vs the coin's own 30-day norm (fixed 0,8 / 1,5) | calm / normal / expanded | +1,2 / +20,1 / +40,7 (43) | +19,7 / +17,4 / +62,9 (29) | +17,2 / +8,8 / +19,9 (61) | +15,3 / +15,5 / +36,0 [+15,4; +57,7] | 18 / 23 / 21 |
| previous-minute move inside the rule's cap (fixed 5 / 15 bps) | < 5 / 5–15 / 15–38 | +21,7 / +17,7 / +20,3 | — / +27,7 / +19,3 | −11,7 / +13,6 / +13,0 | −1,2 / +19,2 / +17,4 | — |

- The seven «hot» measures are one factor seen seven ways (rank correlation 0,5–0,9 among the 15-min / 60-min moves, 60-min range and
  24-h vol); the 15-min run is the best of them, so its +39,4 is the top of a searched family. Family mean of the high buckets: 2024 +36,7,
  2025 +22,1, 2026 +26,6, pooled **+29,0**; of the low buckets +7,6 / +20,3 / +3,1, pooled +9,8. **Hot minus calm is +29 in 2024, +23 in
  2026 and ≈ +2 in 2025** — two years of three; hot is never worse than calm.
- Difference «15-min run ≥ 118» minus the rest, day bootstrap: 2024 +23,8 [+0,5; +47,9], 2025 +16,9 [−9,2; +42,4], 2026 +49,3 [+22,5; +74,7],
  pooled +29,6 [+14,7; +44,0]. For the 24-h vol: pooled +19,8 [+5,5; +33,9], no single year clear of 0 except 2024.
- Not an artefact of the bar model: 483 of the 603 tick trades of 2026 match the bar rows; on prints the hot ones (n 76) give +46,3
  [+17,6; +71,8] (bars +47,5; 250-ms entry +45,7), the rest (n 407) +4,0 [−5,1; +13,2]. 2024 and 2025 have no prints.
- What the acceleration does to the two cost lines (pooled): the hot quarter holds 25 % of the trades, **46 % of the takes, 40 % of the
  stops and 18 % of the small losses**, 57 % of Σ. It turns small time-exit minuses into takes or stops; stop share 14,9 % vs 7,4 %, take
  share 30,6 % vs 11,8 %, sd per trade 131 vs 99 bps. It is not a skip filter: the three calm quarters still earn +9,8, so skipping them
  removes money; it is a place to put more size.
- **Speed in the last minute, beyond the rule's cap, on 2026 prints** (30-day extreme, any speed, top-100):

| 60-s move before the touch | n | net bps [95 %] | 250-ms entry | takes | stops |
|---|---|---|---|---|---|
| ≤ 10 bps | 72 | +13,4 [−2,7; +31,6] | +13,3 | 6 | 2 |
| 10–38 | 531 | +13,6 [+4,4; +23,1] | +13,0 | 85 | 39 |
| 38–80 | 631 | +15,9 [+1,7; +29,7] | +14,5 | 167 | 123 |
| 80–150 | 403 | −2,9 [−22,3; +17,6] | −7,1 | 134 | 153 |
| > 150 | 438 | **−33,5 [−66,8; −5,9]** | **−52,1** | 172 | 242 |

  Takes rise from 16 % to 39 % of trades, stops from 7 % to 55 %, and the entry gets expensive. On bars the same buckets look harmless
  (> 80 bps: +2,0 / +8,6 / −1,3 by year) because the bar model charges one flat entry slip — do not read the fast buckets on bars.

Owner key metrics, «15-min run ≥ 118 bps» against the rest (bars, 500 $ per trade; day = entry day):

| year · set | n | net bps | win | R:R | wins n · $ | stops n · $ | small losses n · $ | max minuses / stops in a row | Sharpe (daily) | max days to a new high | months + |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2024 all | 444 | +19,9 | 51 % | 1,50 | 227 · +1 223 | 44 · −345 | 173 · −436 | 8 / 3 | 3,8 | 93 | 10 / 12 |
| 2024 **hot** | 148 | **+35,7** | 54 % | 1,65 | 80 · +546 | 19 · −149 | 49 · −132 | 5 / 2 | 3,5 | 46 | 10 / 12 |
| 2024 rest | 296 | +11,9 | 50 % | 1,37 | 147 · +677 | 25 · −196 | 124 · −304 | 7 / 3 | 1,9 | 117 | 9 / 12 |
| 2025 all | 520 | +20,4 | 50 % | 1,54 | 262 · +1 476 | 58 · −455 | 200 · −489 | 10 / 3 | 2,8 | 58 | 9 / 12 |
| 2025 **hot** | 128 | **+33,1** | 53 % | 1,57 | 68 · +483 | 24 · −188 | 36 · −82 | 5 / 3 | 2,6 | 63 | 10 / 12 |
| 2025 rest | 392 | +16,3 | 49 % | 1,50 | 194 · +993 | 34 · −267 | 164 · −407 | 12 / 3 | 2,0 | 97 | 7 / 12 |
| 2026 all | 560 | +12,2 | 46 % | 1,61 | 259 · +1 239 | 40 · −314 | 261 · −583 | 18 / 3 | 2,4 | 79 | 9 / 12 |
| 2026 **hot** | 106 | **+52,2** | 59 % | 1,69 | 63 · +465 | 14 · −110 | 29 · −78 | 5 / 2 | 3,6 | 57 | 10 / 12 |
| 2026 rest | 454 | +2,9 | 43 % | 1,44 | 196 · +774 | 26 · −204 | 232 · −505 | 15 / 3 | 0,6 | 115 | 7 / 12 |

Hot by month, `n · net bps (stops n · $; small losses n · $)`:
2024 — 01 6 · +18 (1 · −8; 2 · −5) | 02 20 · +45 (1 · −8; 7 · −14) | 03 16 · −23 (6 · −47; 4 · −9) | 04 10 · +10 (1 · −8; 5 · −20) |
05 8 · +52 (1 · −8; 2 · −2) | 06 16 · +46 (4 · −31; 2 · −4) | 07 10 · +21 (1 · −8; 4 · −15) | 08 4 · +138 (0; 0) | 09 11 · −23 (1 · −8; 7 · −21) |
10 9 · +5 (2 · −16; 4 · −12) | 11 33 · +67 (1 · −8; 11 · −29) | 12 5 · +123 (0; 1 · −1).
2025 — 01 17 · +13 (4 · −31; 5 · −16) | 02 12 · +12 (2 · −16; 4 · −10) | 03 11 · +18 (4 · −31; 0) | 04 10 · +83 (0; 4 · −4) |
05 13 · +69 (1 · −8; 4 · −6) | 06 20 · −2 (4 · −31; 8 · −22) | 07 15 · +57 (3 · −24; 3 · −9) | 08 8 · +82 (0; 3 · −9) | 09 6 · +114 (1 · −8; 0) |
10 5 · +38 (1 · −8; 2 · −3) | 11 7 · −57 (3 · −24; 1 · −2) | 12 (to 12.12) 3 · — .
2026 (from 13.12.2025) — 12.25 + 01 19 · +90 (1 · −8; 4 · −9) | 02 10 · +72 (3 · −24; 0) | 03 4 · +22 (1 · −8; 1 · −4) | 04 8 · −36 (3 · −24; 3 · −11) |
05 9 · +96 (1 · −8; 0) | 06 5 · −10 (1 · −8; 3 · −2) | 07 5 · +13 (0; 2 · −5) | 08 11 · 0 (2 · −16; 5 · −11) | 09 10 · +111 (0; 2 · −6) |
10 11 · +76 (0; 5 · −13) | 11 11 · +29 (1 · −8; 4 · −17).
(The exact month table with the rest of the base beside it is in `report2.txt` on srv; the 12.2025 row there merges bars before and after
13.12.)

Concentration inside the hot set: without the base's ten best days hot stays +25,7 / +23,5 / +36,2 (n 125 / 106 / 78) while the rest is
+0,9 / −4,3 / −6,1; without its own ten best days hot is +18,1 / +7,5 / +27,8. Only 22–28 of the 77–95 trades of the base's ten best days
are hot — the filter is not «the burst days under another name».

### Is it just «volatile × liquid coins» of the pool map? (coordinator 10.12; pool labels of the executor's run joined, not recomputed)

Pool map (all 539 coins, executor's result): month volatility high +14,5 / +12,8 / +9,2 by year, monotone; only «deep» passes its rule.
Inside the top-100 of this file 1 304 of 1 482 labelled trades are already «deep», so depth cannot split further here. Net bps, pooled
three years [95 %] and by year 2024 / 2025 / 2026:

| pool label of the coin-month | hot (15-min run ≥ 118) | rest |
|---|---|---|
| volatility high | +42,7 [+20,9; +62,8] (161): +37,9 / +40,6 / +56,0 | +19,8 [+6,2; +33,7] (256): +26,0 / +29,9 / +7,5 |
| volatility low / mid | **+39,2 [+22,4; +55,1]** (192): +34,7 / +33,6 / +48,1 | +5,5 [−1,9; +13,5] (802): +7,1 / +9,0 / +2,2 |
| deep | +39,5 [+24,8; +54,1] (307): +41,6 / +30,9 / +46,7 | +11,4 [+3,7; +18,8] (997) |
| mid / thin | +40,7 [+8,6; +74,5] (63) | −7,3 [−24,2; +11,8] (115) |
| volatility high AND deep | +45,7 [+20,6; +69,3] (123) | +22,5 [+8,4; +37,2] (228) |
| everything else | +36,5 [+21,1; +52,1] (259): +26,9 / +29,6 / +56,9 | — |
| ranks 1–30 | +51,3 [+25,5; +78,5] (96): +32,1 / +76,3 / +33,3 | +10,4 [−0,3; +21,0] (368) |
| ranks 31–100 | +35,5 [+19,7; +51,1] (286): +36,8 / +12,8 / +57,2 | +9,5 [+1,5; +18,0] (774) |

- **The acceleration at entry is its own factor, not the pool's «volatile × liquid» under another name**: hot entries on calm-month coins
  earn +39 in every year (+35 / +34 / +48), more than calm entries on volatile-month coins (+20, and +7,5 in 2026). The month label adds
  ≈ +3 on top of hot and ≈ +14 on top of calm.
- Where the run is absent, liquidity decides: calm entries on mid / thin coins −7,3, on deep +11,4. So the pool map's «deep» is the floor
  for the calm three quarters; the hot quarter does not need it (small n 63 outside deep).
- Crossings looked at once, n 31–123 per year cell — descriptive.

## 2. Longs and shorts (item 2)

| set | 2024 | 2025 | 2026 | pooled |
|---|---|---|---|---|
| all longs | +17,0 [+5,6; +28,7] (296) | +30,7 [+11,6; +51,3] (162) | +20,8 [+6,2; +36,1] (189) | +21,5 [+13,1; +30,3] (647) |
| all shorts | +25,7 [+5,8; +43,5] (148) | +15,8 [−2,0; +34,7] (358) | +7,9 [−4,9; +19,7] (371) | +14,1 [+4,4; +23,8] (877) |
| **hot longs** | **+46,7 [+25,2; +68,1]** (106) | **+68,5 [+25,6; +113,6]** (39) | **+48,3 [+10,3; +86,6]** (53) | **+51,4 [+33,8; +68,5]** (198) |
| hot shorts | +8,2 [−29,4; +50,2] (42) | +17,6 [−13,1; +45,5] (89) | +56,2 [+23,4; +85,0] (53) | +26,6 [+7,2; +46,4] (184) |
| rest longs | +0,4 [−15,3; +16,8] (190) | +18,7 [+1,3; +37,9] (123) | +10,1 [−3,4; +23,6] (136) | +8,4 [−0,9; +18,0] (449) |
| rest shorts | +32,6 [+11,9; +50,4] (106) | +15,2 [−5,3; +36,8] (269) | −0,2 [−11,4; +11,4] (318) | +10,8 [+0,5; +21,0] (693) |

- «В лонг это точно работало при ускорении» — measured: hot longs are above 0 with the lower edge > 0 in each of the three years; stops
  26 · −204 $, small losses 56 · −145 $ against wins 116 · +858 $ (pooled, 500 $ per trade). On 2026 prints hot longs +51,1 [+11,5; +90,9]
  (n 39).
- «Возможно точно также в шорт» — not shown: hot shorts are carried by 2026; 2024 and 2025 are not separable from 0. Pooled they are
  positive (+26,6), so «не работает» would be as wrong as «работает»: one year of three. Calm shorts went from +32,6 (2024) to −0,2 (2026).
- The no-cap 2026 prints agree: longs hold up to 80 bps a minute (38–80: +30,3 [+8,0; +52,4]), shorts fade earlier (+10,0 [−9,0; +26,2]).

## 3. «Короткие периоды» and the move after the entry

- The trade is short by itself: of 252 takes the median time to the take is 12 min, 25 % inside 5 min, 60 % inside 15 min. Mean open
  profit (gross, exits frozen) +4,1 bps at the end of the entry minute, +9,8 after 2 min, +15,4 after 5, +19,0 after 15, +23,9 at 30.
  Stops come later (median 16 min, 11 % inside 5 min).
- **Hindsight** (cannot be used as a filter): where the price stands 5 minutes after the entry decides the trade — fell back > 10 bps
  below the level: n 626, final −31,0 [−38,0; −24,0]; 50–100 bps beyond: n 164, +86,7; > 100 beyond: n 63, +113,5.
- **The tradable version of the same observation** — a new entry at that moment, same take / stop / time, fresh fees — earns nothing
  extra: after 5 min, +50…+100 beyond → +11,0 [−6,4; +26,8], > +100 → −17,8 [−43,0; +7,9]; after 1 min, +50…+100 → −1,8, > +100 → +27,2
  [−4,3; +55,2] (n 27); after 2 min, +50…+100 → −15,7 [−37,9; +6,7]. The base entry before the break (+17,2) is not beaten by any «wait
  for the acceleration, then enter» cell. An early exit of fallen-back trades does not help either: from that point the trade is ≈ 0
  (+1,1 net of a fresh entry after 5 min), the loss is already made.
- The same holds for «other coins break too»: with ≥ 3 other own-rule entries in the NEXT hour a trade ends +91,9 (hindsight); with ≥ 3 in
  the PREVIOUS hour (known) +20,5 [−8,7; +51,6] — no better than alone (+16,6). The burst days pay the first entries, not the followers.

## 4. Market regime known at entry

| known at entry | 2024 | 2025 | 2026 | pooled |
|---|---|---|---|---|
| BTC 24-h realised vol low / mid / high (edges 196 / 257 bps) | +22,2 / +13,4 / +23,9 | +15,0 / +48,9 / **−15,3** (88) | +19,9 / +12,9 / **−7,0** (126) | +18,6 / +26,3 / +3,6 [−9,4; +16,2] |
| BTC 24-h move: against > 1 % / within ± 1 % / with the trade > 1 % | +4,0 / **+29,5** / +16,5 | +57,7 (15) / **+30,3** / +14,8 | +8,8 / **+23,3** / +6,4 | +18,0 / +27,3 [+16,8; +37,7] / +12,4 [+3,9; +20,8] |
| BTC 60-min move: against / within ± 30 bps / with | +33,0 / +22,7 / +15,8 | +13,3 / +37,3 / +8,7 | +15,0 / +16,3 / +8,4 | +22,8 / +24,8 / +10,5 |

- The volatility that pays is the coin's own. A volatile market (BTC) was the worst bucket in 2025 and 2026.
- A coin breaking its 30-day extreme while BTC is flat beats one carried by a BTC move in all three years; flat minus not-flat +14,0 /
  +13,8 / +16,7, pooled +14,6 [+2,0; +27,5], no single year clear of 0. A lead, not a result. Hot + BTC flat: n 115, +60,0 (a crossing,
  looked at once, small n).

## 5. Level + wall + eat forecast (item 3 — overlap and needs only, no design)

- **Overlap**: the wall frames are 2 978 coin-days of 100 sampled coins, 01.08.2025 – 24.11.2026. Rule trades in that span 735; on those
  100 coins 91; **on a sampled coin-day 6**; with a wall ≥ 3 × normal on the breaking side within ± 30 bps of the level in the entry
  minute **3** (11,6 × / 31 × / 12,7 × normal, 211 k$ / 7 k$ / 105 k$; outcomes +61, −157 stop, −28). Nothing can be read from 3 trades.
- **What it needs**: the wall pass on the rule's own coin-days (735 in the span, ≈ 180 hot) — the same job as the 558 setup coin-days
  already extracted once for the breakout strategy (≈ a day of srv under a 50 % cap, estimate) — and the walls-money answer first.
- **What stands against it before any design** (for the later brief):
  1. The forecast horizon is 2 s and it mostly says «the price is already at the wall» (the single feature «distance to the wall» gives
     0,87–0,91 of the model's 0,95). The trade here lasts 12–30 min and is decided by the 15-min run before the entry and by the day.
  2. A moment when a wall is being eaten is the fastest second of the approach. On prints, entries after a > 150 bps minute lose 33 bps
     and 52 bps with a 250-ms delay. The eat forecast pushes the entry exactly there.
  3. At 3 × normal a wall is not a selection: ≈ 5 300 approached wall episodes per coin-day. A filter needs big walls (≥ 10 ×), and
     then the count: hot entries are ≈ 9–12 a month before any wall condition.
  4. The book comes in ≈ 100-ms batches; a result that exists only at 4 ms is not tradable. The entry of the level rule loses only
     0,3–0,6 bps at 250 ms on the slow approaches — it does not need the speed the wall model needs.
  5. Entering our breakout at the model's fire was tried twice at our own level and lost to the earlier entry; the skip on our setups was
     «не работает».
  6. What a wall could honestly add: (a) a known fill price for size — the book walk limits this rule to ≈ 5 k$ per trade, a standing
     wall at the level is liquidity to buy from; (b) «the wall at the level was pulled / eaten before we got there» as a go / no-go seen
     minutes earlier — a different model («will the level break»), not the 2-s one.

## 6. Leverage in plain words (item 4)

The stop is 1,5 % from the entry. With leverage L one stop costs ≈ 1,6 % × L of the account (stop + fees): ×3 → 4,7 %, ×5 → 7,9 %,
×10 → 15,8 %.

- **Liquidation.** The exchange closes the position when the price goes ≈ (100 % / L − maintenance margin) against it. Model, on the
  assumption of a 1–2,5 % maintenance margin on these coins: ×10 → 7,5–9 % away, ×20 → 2,5–4 %, ×50 → under 1 %, i.e. before the stop.
  Measured over the 142 stops of three years: the worst print of the stop's minute was −159 bps median, −338 at the 1 % tail, **−431
  the worst**; 11 stop minutes went beyond −2 %, 4 beyond −3 %, 1 beyond −4 %. So liquidation does not threaten the 1,5 % stop up to
  ≈ ×15; at ×20 a few stops a year become liquidations; at ×50 every stop is one.
- **What breaks the account earlier is the series of minuses** (8–18 minuses in a row and up to 3 stops in a row every year). One
  position at a time, whole account × L, bars:

| L | 2024 equity × / max drawdown | 2025 | 2026 | drawdown if every stop fills at the worst print of its minute | the year without its ten best days (2024 / 2025 / 2026) |
|---|---|---|---|---|---|
| 1 | ×2,38 / 11 % | ×1,90 / 10 % | ×1,50 / 9 % | 15 / 11 / 10 % | ×1,58 / ×1,25 / ×1,13 (drawdown 12 / 10 / 14 %) |
| 2 | ×5,38 / 21 % | ×3,46 / 19 % | ×2,14 / 17 % | 29 / 21 / 19 % | ×2,40 / ×1,50 / ×1,23 (22 / 19 / 27 %) |
| 3 | ×11,6 / 31 % | ×6,02 / 28 % | ×2,94 / 24 % | 40 / 30 / 28 % | ×3,50 / ×1,74 / ×1,30 (31 / 28 / 39 %) |
| 5 | ×47 / 47 % | ×15,9 / 43 % | ×4,88 / 38 % | 59 / 46 / 44 % | ×6,63 / ×2,10 / ×1,28 (47 / 43 / 58 %) |
| 10 | ×706 / 74 % | ×84 / 71 % | ×8,4 / 67 % | 86 / 74 / 75 % | ×17,0 / ×1,80 / ×0,68 (75 / 73 / 87 %) |
| 20 | — / 96 % | — / 95 % | ×1,18 / 96 % | 99 % | — |

  The big multiples are arithmetic of compounding at a 500-$ fill quality, not a forecast: the order book lets ≈ 5 k$ per trade through
  before the edge is eaten on the whole top-100 (measured book walk of the rule), so account × L ≤ ≈ 5 k$.
- **What «ten best days carry 58–94 % of the profit» means for leverage.** On ≈ 340 days of a year the rule earns about nothing and
  only swings; leverage multiplies that swing for certain. The profit comes on ≈ 10 days that cannot be told in advance (§3: the
  followers of a burst are no better than lone entries), with up to 7–10 signals open at once, of which one position takes one. If those
  days do not come, or come after the drawdown, ×3 gives ×1,3 with a 39 % drawdown and ×10 loses a third of the account (2026 column).
  Model, on the assumption of independent trades: the leverage that maximises growth is 12–16 at the measured mean, **2,4–8 at the lower
  edge of the mean**; half of that is the usual practice → ×1–×4.
- **Leverage only on the hot entries** (the owner's «на волатильной монете с плечами», arithmetic on §1's cut, found on these data): hot
  only, ×3 → ×4,33 / ×2,69 / ×3,61 with drawdown 18 / 15 / 20 %; the whole rule with hot ×3 and the rest ×1 → ×6,19 / ×3,51 / ×3,20 with
  drawdown 21 / 17 / 17 %; the rest alone at ×3 → ×2,22 / ×2,78 / ×0,99 with 28 / 22 / 26 %. The same leverage buys more on the hot
  quarter and nothing on the calm three quarters in 2026.

## 7. Variants, ranked (item 5)

1. **Hot entries of the level rule with more size** (15-min run ≥ 118 bps fixed; longs first, shorts as a separate line).
   Cheapest check: one more year nobody has looked at — 2023 minute bars from the public Binance archive (the reviewer's downloader, as it
   was done for 2024), the fixed rule and the fixed threshold, one read: hot vs rest, longs / shorts, months, stops and small losses apart.
   Beside it, when the 2025 prints now downloading are ready, the 2025 hot trades on prints; and the book walk split hot / calm on the
   161 stored books. **Killed if** in 2023 hot is not above the rest, or hot's lower edge is ≤ 0, or hot on prints at a 250-ms entry and
   2 k$ falls under +10 bps. Kept as «longs only» if only the shorts fail.
2. **The coin breaks alone** (BTC within ± 1 % over 24 h) as a second size lever on the same rule — read in the same 2023 pass, no extra
   run. **Killed if** flat is not above not-flat in 2023, or it adds nothing inside the hot set.
3. **Level + wall** — after the walls-money study, and only in the form «a ≥ 10 × wall stood at the level and was pulled / eaten / still
   stands when we arrive» on the rule's own coin-days (wall pass on ≈ 735 coin-days, descriptive table first, no model). **Killed if**
   fewer than ≈ 100 rule trades in 15 months have such a wall, or the outcome with / without it does not differ. The 2-s eat forecast as
   the entry trigger is the weakest part of the idea (§5, points 1–2) and should not be built first.

Not worth a run: entering after the break has accelerated (§3, measured ≈ 0), an early exit of fallen-back trades (≈ 0), leverage
above ×3 on the whole rule, anything on the > 80 bps last-minute spikes.

## 4-cell check and framing

- «Works on acceleration / high coin volatility, known at entry» → **true + as a lead, found on these data.** Attack: (a) best of 7
  related measures and 17 cut tables — family mean +29 instead of +39; (b) the direction was named by the owner before the cut and the
  thresholds come from 2024, but the choice of the 15-min measure is post hoc; (c) two years of three for the gap (2025 ≈ +2), all three
  for «hot > 0»; (d) n 382, 9–12 trades a month; (e) prints confirm 2026 only; (f) partly mechanical — a volatile coin reaches a fixed
  +200 / −150 bracket more often on both sides — but the win rate (55 vs 47 %), R:R (1,64 vs 1,46) and Sharpe (3,2 vs 1,5) also rise.
- «The same in shorts» → **not decided** (one year of three; pooled +26,6 [+7,2; +46,4]); not a «не работает».
- «Acceleration after the break» as a signal → **true −** for the three «enter later» forms measured (1 / 2 / 5 min, six distance
  buckets, same exits); not tested: other exits after a late entry, adding to an open position.
- «Level + wall + eat» → **no verdict** (3 trades).
- Expected-count note: with ≈ 20 bucket looks, one «significant» bucket by chance is expected; the hot bucket is significant in each of
  three years separately and on a second data source, which chance does not give.

## Weak points

- No pre-registration; one critic, one evening; 2024 / 2025 are a bar model with a flat entry slip (the hot entries are faster — the
  2026 prints say the slip is not worse there, 2024–2025 are unchecked).
- The hot threshold is in bps, not in units of the coin's own volatility; a regime with calmer coins gives fewer hot trades (148 → 128 →
  106 a year already).
- Leverage tables use bar fills, one position at a time and no funding; the liquidation distances are a model (maintenance margin assumed,
  not read per coin and date); size above 500 $ is not in any number of this file.
- Day in my key-metric rows = the entry day (the reviewer used the exit day): 2025 «max days to a new high» 58 here vs 69 there.
- The wall overlap was counted on the bar trades (minute precision) and on episodes of the wall pass as stored; pulled walls and walls
  below 3 × normal are not counted.

## Reproduce

`tools/p42/tk975/critic_combo/`: `cuts.py feat k24|m42 out` → `cuts.py report out` → `cuts.py walls out` → `cuts2.py out` → `cuts3.py` → `cuts4.py` (pool labels × hot).
srv `/data/tk-975/combo/`: `report.txt` (all cut tables by year), `report2.txt` (key metrics, months, tick cross-check, concentration),
`report3.txt` (leverage on hot, BTC-flat difference), `report4.txt` (pool labels × hot), `walls.txt`; units `tk-975-combo-*` (≤ 2 cores, finished). Inputs: the reviewer's
code and rows `/data/tk-975/crit3/`, tick rows `/data/tk-975/v2b/ev/`, wall episodes `/data/tk956/walls/`.
