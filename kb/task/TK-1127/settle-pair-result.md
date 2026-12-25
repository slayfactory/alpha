# TK-1127 / H-578: the past, read once (PS-1574)

25.12.2026, executor; no critic or verifier yet. Page `settle-pair-draft.md` at 8af947fda, registered PS-1574. Raw output, committed before this text: `settle-pair/past-read/` (commit 1dceef902), wall 169 s on srv.

## The word: **the pair pays** (measured, x 8 %, 500 $ a leg, 48 half hours of 2024 - 11.12.2025)
| sum without the best T | mean $ per T | mean - t × error (t 1.678) |
|---|---|---|
| **+ 867.91** | **+ 23.15** | **+ 11.45** |

- Sum + 1 111.36 $ on 84 contracts, 13 $ a contract (the seen 11: 41 $).
- T above zero **22 of 48**, contracts 26 of 84. **His 90 % (44 of 48): not reached.**
- 55 of 84 contracts had no fill at all: they paid entry and fees. The money is in 29.
- Best T + 243 (21.02.2025, AMB), worst T - 71 (17.03.2025, BNX). Without the best two contracts + 776.
- Largest fall by T in order: 71 $ (from 21.02 to 17.03.2025).

## Parts, no word of their own
| by half year (of T) | contracts | T | T above zero | $ |
|---|---|---|---|---|
| 2024 first | 19 | 9 | 2 | + 56 |
| 2024 second | 15 | 11 | 3 | + 75 |
| 2025 first | 17 | 9 | 5 | + 366 |
| 2025 second (to 11.12) | 33 | 19 | 12 | + 614 |

| part | contracts (above zero) | T | $ | mean per T |
|---|---|---|---|---|
| before 6.08.2025 | 52 (11) | 30 | + 497 | + 16.6 |
| from 6.08.2025 | 32 (15) | 18 | + 615 | + 34.2 |
| 60-min average (to 11.11.2024) | 25 (2) | 15 | + 51 | + 3.4 |
| 30-min average | 59 (24) | 33 | + 1 060 | + 32.1 |

Same sign before and from the fund's rule. The 60-minute days gave almost nothing.

**Profit in three parts:** distance of the limits from F **+ 1 415**, F running while a leg is alone - 161, entry, fees, funding - 143. The yes does not rest on F running.

**One side carries it:** long only + 12, short only + 1 099. The long is sold on a jump over F; the short left open rides the contract down into the settlement. A short alone with the same orders is a row beside, not the named trade.

## Beside ($, 84 contracts; contracts above zero)
| x | 2 % | 3 % | 5 % | **8 %** | 12 % |
|---|---|---|---|---|---|
| moved onto the bound | + 954 (61) | + 859 (48) | + 1 044 (40) | **+ 1 111 (26)** | + 987 (15) |
| rejected | + 917 (60) | + 828 (48) | + 1 024 (40) | + 954 (26) | + 841 (15) |

| row | x 3 % | x 8 % |
|---|---|---|
| lone leg's limit 1 % off F | + 859 (53) | + 959 (25) |
| entry T - 240 | + 930 (49) | + 1 138 (25) |
| leg 1 000 $ | + 1 716 | + 2 223 |
| leg 5 000 $ | + 8 632 | + 11 487 |
| placebo, a day before | - 141 (7) | - 125 (3) |
| **limits laid before the ban, no pair** | + 234 (46) | + 220 (24) |

- **Limits laid before the ban, no pair**, x 8 %: + 380 before 6.08.2025, - 161 from it. Worse than the pair.
- **Second form** (last minute before the ban, price off F, take the side to F): off 2 %: 7 contracts, 6 above zero, + 543; off 3 %: 5 of 5, + 454; off 5 or 8 %: 3 of 3, + 379. AMB is 244 of each. Too few to read.
- **Seen 11 beside** (x 8 %): + 446, 8 of 11 contracts, 5 of 7 T.

## Money (**model**: the past's sum / 23.4 months)
| leg | $ a month | capital that stands | a month |
|---|---|---|---|
| 500 $ | 47 | 1 008 $ | 4.7 % |
| 1 000 $ | 95 | 2 017 $ | 4.7 % |

- Capital: two legs at 5× (200 $ per 500 $ leg) plus the mark's worst loss to cover, for the half hour with most contracts (5). The delisting day's leverage tier was not checked.
- The furthest against a leg left alone: **28.1 %** (PORT3); the largest margin asked: 95 $ per 500 $ leg.
- The page's model said about 145 $ a month at 500 $; **the past gives 47**.

## Attack
**Every contract past 50 $ either way, minute by minute** (`minutes.tsv`; «sell» = the limit that closes the long):

| contract | $ | what happened |
|---|---|---|
| AMB 21.02.25 | + 245 | sell filled at -29, price 10 - 16 % over F; index fell 49 % in the hour. 37 distance, **209 F running** |
| SKATE 10.12.25 | + 90 | both, -28 and -26; thin: 1.5 k and 0.5 k $ beyond. 66 + 25 |
| ALPHA 23.09.25 | + 84 | both in the first minute, price - 16 to + 10 % off F. 90 distance |
| BSW 15.09.25 | + 83 | both, -26 and -17. 73 distance |
| NEIROETH 26.09.25 | - 78 | sell at -29; price stayed 9 % over F to T. 38, **- 109 running** |
| LINA 27.03.25 | + 75 | sell at -25, then the index fell. 37 + 40 |
| BAKE 03.10.25 | + 73 | sell at -25. 42 + 39 |
| BNX 17.03.25 | - 71 | sell at -29 (0.74 M $ in the minute); price stayed 6 - 9 % over F. 35, **- 104 running** |
| MEMEFI 11.08.25 | + 67 | sell at -22. 36 + 33 |
| UXLINK 26.09.25 | + 58 | sell at -30, price 6 - 12 % over F. 36 + 23 |
| HIFI 03.10.25 | + 55 | sell at -29 (107 k $ beyond). 40 + 16 |

- **Settlement print against the average:** 36 of 84 have no print at or after T (settled at the average). Of the 48 with one, 32 differ by more than 0.3 %, 17 by more than 1 %, at most 10.2 % (NEIROETH; BNX 9.7 %). On the seen it was 2 of 11. **So «the block of prints» is a doubtful settlement price on the past.** All 84 settled at the average instead: sum + 1 282, without the best T + 1 039, mean - t × error + 15.40: the word is the same.
- **Index frozen:** none (`index.tsv`; longest run of one close 4 minutes, REEF, 8 flat minutes). Large one-minute steps: LEVER 48 %, AIA 26 %, AMB 15 %. Whether the index's composition was changed is not in the data.
- **Entry prints more than 1 s late:** 43 of 84. On time: 41 contracts, + 945 (30 T, mean - t × error + 13.62). 1 - 9 s: 24, + 83; 10 - 59 s: 18, + 85. Only STMX is past 60 s (64 s, the limits already standing): no fill, - 2 $.
- **Thin books:** contracts with under 5 000 $ printed beyond both limits together: 57 (mostly no fill), sum + 15. A filled leg with under 5 000 $ beyond it: 5 contracts, + 182; without them + 929, mean - t × error + 8.58.
- **The bound:** one order on it (LEVER). Rejected instead of moved, that contract costs 157 $; the word holds (+ 954, about + 6 mean - t × error).
- Funding: nothing paid.

## Not checked
- ADL, our place in the queue, our own size in the book, whether both closing orders stand in hedge mode after the ban (only a live hour tells).
- What the exchange really settled each contract at; the leverage tier and the bound of the day; insurance fund and ADL trades are not in aggTrades.
- The fill rule asks for a print strictly beyond the limit; how much of that print a 500 $ order would get is not modelled.

## Deviations
- No new variant after the read, no tuning. The reader was run a second time on the same files to add `minutes.tsv` and `index.tsv`; the seven raw tables came out byte for byte the same.
- Sums by half year, the fall by T, thin and late subsets, the all-at-average check and the capital: a glue script over the raw tables, `tools/p42/tk1127/settle_result.py`; no rule rests on them.
- SNT has no futures files and is not in the 84.
