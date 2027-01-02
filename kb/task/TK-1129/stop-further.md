---
id: TK-1129-stop-further
type: note
---
# The stop on the exchange further out (H-662, PS-1583) and the base of the year (2.01)

**No further-out cell works by the registered rule: 0.5 % beyond the level makes more $ at a worse risk/reward in both sets. The best
working setting stays the stop at the level (live now): v4 fall 11.66 % / R:R 1.75 / 2 904 $, C 10.84 / 1.70 / 5 879 a year.**
Backtest, 1.02 - 31.12.2026, one 500 $ deposit, mean of four grids, launch brake; engine's exits (anchored on our own 9A sale), the
exchange's stop sells at its level from +9 ms. Cells: fall % / R:R / $ / lots. Rows: `stop-further/rows.tsv` (modelled).

| 4 \| 11 ms at 294, year | version 4 | C | C half |
|---|---|---|---|
| **stop at the level (live)** | **11.66 / 1.75 / 2904 / 2173** | **10.84 / 1.70 / 5879 / 4277** | **9.20 / 1.82 / 5610 / 4268** |
| no stop on the exchange | 10.86 / 1.63 / 3484 / 2155 | 10.59 / 1.60 / 6594 / 4232 | 8.35 / 1.71 / 6233 / 4216 |
| 0.25 % beyond | 10.96 / 1.66 / 3020 / 2166 | 10.89 / 1.59 / 5976 / 4275 | 8.23 / 1.69 / 5692 / 4256 |
| **0.5 % beyond (main)** | 11.19 / 1.61 / 3058 / 2165 | 12.10 / 1.57 / 6012 / 4268 | 8.05 / 1.67 / 5745 / 4252 |
| 1 % beyond | 11.86 / 1.57 / 3017 / 2168 | 11.03 / 1.52 / 6008 / 4264 | 9.32 / 1.64 / 5711 / 4251 |
| level, Feb - Jul | 11.66 / 1.76 / 2249 | 8.65 / 1.65 / 4855 | 7.43 / 1.79 / 4615 |
| 0.5 %, Feb - Jul | 11.19 / 1.60 / 2274 | 8.78 / 1.52 / 4940 | 7.10 / 1.65 / 4691 |
| level, 1 Oct - 18 Dec | 9.95 / 1.51 / 193 | 10.54 / 1.69 / 345 | 7.60 / 1.87 / 426 |
| 0.5 %, 1 Oct - 18 Dec | 9.53 / 1.57 / 316 | 10.28 / 1.55 / 332 | 7.80 / 1.77 / 411 |

**Shown only, the crowd's wait 6 ms (the first day's dummies answer 5 - 6):** level 9.36 / 1.91 / 5039 (v4), 8.25 / 1.78 / 9096 (C),
7.44 / 1.84 / 7340 (half); no stop 6023 / 10351 / 8228 $; 0.5 % 5316 / 9489 / 7538 $. **The year hangs on this wait more than on any stop.**

**The critic's rows.** No stop: his 3481 | 6592 | 6234 $, here 3484 | 6594 | 6233. Stop at the level: his 3164 | 5908 | 5621 (falls 10.46 |
11.75 | 10.34), here 2904 | 5879 | 5610. Lot by lot (v4, raw -136 $): where our own sale and the exchange's got the same print he kept
that print (295 lots), and he judged «touched before the stop stands» by the exit's ms. The reader now does both by the rule.

**Live check, thin.** MAGMAUSDT 1.01 14:08 had no stop on the exchange (our limit sold 3.34131 over the level 3.29404): neither way.
BANUSDT 2.01 09:00:45: one exchange stop refused (-2021), one rejected at the trigger; 83 coins at the level by our limit, 24 at 0.18717
by market. No exchange stop has filled yet: «sells at its level» rests on the probe. `NEW` stamps of 11 stops: 5 - 53 ms, middle 9.

**By month, level | 0.5 % beyond** (v4 $; C $): Feb 162 | 155; 161 | 162. Mar 204 | 236; 314 | 366. Apr 542 | 559; 1154 | 1193.
May 627 | 575; 1248 | 1209. Jun 443 | 491; 1385 | 1404. Jul 272 | 258; 594 | 606. Aug 301 | 323; 581 | 665. Sep 70 | 60; 3 | -7.
Oct 63 | 142; 142 | 143. Nov 46 | 88; 95 | 105. Dec 175 | 171; 202 | 166. Falls, R:R and lots by month are in the rows.

**A dead line** (our own sale of a touch silent for 1 s | 10 s, every touch of the year), version 4:

| year, fall / R:R / $ | on time | silent 1 s | silent 10 s | worst lot $, on time / 1 s / 10 s |
|---|---|---|---|---|
| stop at the level | 11.66 / 1.75 / 2904 | 11.72 / 1.62 / 3098 | 11.50 / 1.58 / 3426 | -21 / -41 / -43 |
| 0.5 % beyond | 11.19 / 1.61 / 3058 | 11.33 / 1.37 / 3385 | 19.54 / 1.28 / 3694 | -21 / -41 / -63 |
| no stop on the exchange | 10.86 / 1.63 / 3484 | 11.37 / 1.19 / 4090 | 16.17 / 0.71 / 3072 | -58 / -63 / -63 |

The $ rise with silence (over this year a late sale catches bounces); the price is the tail: lots under -20 $ go 4 -> 5 -> 11 (level),
4 -> 7 -> 15 (0.5 %), 5 -> 16 -> 78 (none). C: worst -29 / -41 / -43, -29 / -41 / -63, -58 / -63 / -63.
Not counted: our limit at the level resting beside the far stop (both for the same coins), a far stop's own slippage beyond one print.
How: `xdoor money ... 4,11,294:stop,stophalf,stop6,stophalf6` (`late.rs` `exchange_stop`, `far_stop`), `exit-gap.sh stops`.
