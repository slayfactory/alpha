# Exit family by the expected class of the window (main selector, base = 600-s time-out)

Expected class = what the coin's earlier bursts expect (A: >= 80 % back within 1 s; B: a break; C: other; unknown: fewer than 3 earlier). Sums and counts only.


## Base fills by the time from the fill to the exit, by expected class and vessel (n / $)


### expected class A: 443 fills, +1,520 $; wins 304, tails 90

| fill_to_exit | win | small minus | tail |
|---|---|---|---|
| <= 1 s | 92 / +1,195 | 0 / +0 | 0 / +0 |
| 1-3 s | 8 / +150 | 0 / +0 | 0 / +0 |
| 3-10 s | 6 / +165 | 0 / +0 | 0 / +0 |
| 10-30 s | 29 / +705 | 0 / +0 | 0 / +0 |
| 30-120 s | 46 / +687 | 0 / +0 | 0 / +0 |
| 120-600 s | 62 / +794 | 0 / +0 | 0 / +0 |
| 600 s (the time-out) | 61 / +534 | 49 / -117 | 90 / -2,593 |

### expected class B: 0 fills, +0 $; wins 0, tails 0

| fill_to_exit | win | small minus | tail |
|---|---|---|---|
| <= 1 s | 0 / +0 | 0 / +0 | 0 / +0 |
| 1-3 s | 0 / +0 | 0 / +0 | 0 / +0 |
| 3-10 s | 0 / +0 | 0 / +0 | 0 / +0 |
| 10-30 s | 0 / +0 | 0 / +0 | 0 / +0 |
| 30-120 s | 0 / +0 | 0 / +0 | 0 / +0 |
| 120-600 s | 0 / +0 | 0 / +0 | 0 / +0 |
| 600 s (the time-out) | 0 / +0 | 0 / +0 | 0 / +0 |

### expected class C: 8090 fills, +15,246 $; wins 6148, tails 1257

| fill_to_exit | win | small minus | tail |
|---|---|---|---|
| <= 1 s | 946 / +6,844 | 17 / -15 | 0 / +0 |
| 1-3 s | 267 / +1,436 | 0 / +0 | 0 / +0 |
| 3-10 s | 543 / +3,369 | 0 / +0 | 0 / +0 |
| 10-30 s | 775 / +5,343 | 0 / +0 | 0 / +0 |
| 30-120 s | 1241 / +10,441 | 1 / -0 | 0 / +0 |
| 120-600 s | 1373 / +13,369 | 0 / +0 | 0 / +0 |
| 600 s (the time-out) | 1003 / +7,405 | 667 / -1,522 | 1257 / -31,425 |

### expected class unknown: 0 fills, +0 $; wins 0, tails 0

| fill_to_exit | win | small minus | tail |
|---|---|---|---|
| <= 1 s | 0 / +0 | 0 / +0 | 0 / +0 |
| 1-3 s | 0 / +0 | 0 / +0 | 0 / +0 |
| 3-10 s | 0 / +0 | 0 / +0 | 0 / +0 |
| 10-30 s | 0 / +0 | 0 / +0 | 0 / +0 |
| 30-120 s | 0 / +0 | 0 / +0 | 0 / +0 |
| 120-600 s | 0 / +0 | 0 / +0 | 0 / +0 |
| 600 s (the time-out) | 0 / +0 | 0 / +0 | 0 / +0 |

## Per exit rule: the same fills changed, by expected class (tails cut = base tail that is not a tail under the rule; wins lost = base win that nets <= 0 under the rule; n / $ change)


### exit at 1 s if not back

| expected_class | tails_cut | tails_smaller | wins_lost | wins_cut_short | all_changed_same_fills |
|---|---|---|---|---|---|
| A | 43 / +1,335 | 23 / +461 | 89 / -1,693 | 93 / -1,165 | 302 / -1,075 |
| B | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |
| C | 540 / +12,797 | 81 / +2,548 | 1152 / -11,858 | 1324 / -8,689 | 3605 / -4,606 |
| ? | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |

### exit at 3 s if not back

| expected_class | tails_cut | tails_smaller | wins_lost | wins_cut_short | all_changed_same_fills |
|---|---|---|---|---|---|
| A | 36 / +1,219 | 26 / +411 | 84 / -1,818 | 90 / -942 | 294 / -1,168 |
| B | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |
| C | 567 / +13,692 | 113 / +2,914 | 1133 / -12,281 | 1542 / -9,397 | 3962 / -4,468 |
| ? | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |

### exit at 10 s if not back

| expected_class | tails_cut | tails_smaller | wins_lost | wins_cut_short | all_changed_same_fills |
|---|---|---|---|---|---|
| A | 34 / +754 | 28 / +846 | 64 / -1,095 | 101 / -967 | 292 / -471 |
| B | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |
| C | 604 / +14,607 | 199 / +4,920 | 1149 / -14,160 | 1672 / -9,877 | 4493 / -3,457 |
| ? | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |

### exit at 30 s if not back

| expected_class | tails_cut | tails_smaller | wins_lost | wins_cut_short | all_changed_same_fills |
|---|---|---|---|---|---|
| A | 31 / +1,046 | 32 / +536 | 52 / -1,047 | 93 / -741 | 266 / -182 |
| B | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |
| C | 527 / +11,598 | 255 / +5,704 | 936 / -12,632 | 1577 / -8,743 | 4292 / -3,112 |
| ? | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |

### exit at the coins own p50 return time

| expected_class | tails_cut | tails_smaller | wins_lost | wins_cut_short | all_changed_same_fills |
|---|---|---|---|---|---|
| A | 46 / +1,379 | 25 / +489 | 92 / -1,724 | 98 / -1,217 | 315 / -1,096 |
| B | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |
| C | 598 / +13,372 | 112 / +2,953 | 1306 / -13,373 | 1646 / -9,768 | 4341 / -6,226 |
| ? | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |

### exit at the coins own p90 return time

| expected_class | tails_cut | tails_smaller | wins_lost | wins_cut_short | all_changed_same_fills |
|---|---|---|---|---|---|
| A | 39 / +1,273 | 22 / +315 | 74 / -1,396 | 82 / -920 | 281 / -661 |
| B | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |
| C | 621 / +14,539 | 202 / +4,550 | 1284 / -15,164 | 1841 / -10,412 | 4936 / -5,557 |
| ? | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |

### price stop 1 x the wick depth past the fill

| expected_class | tails_cut | tails_smaller | wins_lost | wins_cut_short | all_changed_same_fills |
|---|---|---|---|---|---|
| A | 1 / +6 | 12 / +512 | 28 / -716 | 6 / -37 | 82 / -407 |
| B | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |
| C | 40 / +678 | 213 / +3,903 | 342 / -5,084 | 53 / -345 | 1105 / -1,979 |
| ? | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |

### price stop 2 x the wick depth past the fill

| expected_class | tails_cut | tails_smaller | wins_lost | wins_cut_short | all_changed_same_fills |
|---|---|---|---|---|---|
| A | 0 / +0 | 7 / +329 | 11 / -289 | 9 / -65 | 50 / -185 |
| B | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |
| C | 9 / +277 | 137 / +2,448 | 200 / -3,537 | 117 / -293 | 849 / -2,533 |
| ? | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |

### base (600-s time-out) + the side stands aside after a break exit

| expected_class | tails_cut | tails_smaller | wins_lost | wins_cut_short | all_changed_same_fills |
|---|---|---|---|---|---|
| A | 1 / +11 | 0 / +0 | 0 / +0 | 1 / -4 | 4 / +13 |
| B | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |
| C | 55 / +1,362 | 0 / +0 | 28 / -296 | 401 / -1,680 | 645 / +164 |
| ? | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |

### exit at 1 s if not back + the side stands aside after a break exit

| expected_class | tails_cut | tails_smaller | wins_lost | wins_cut_short | all_changed_same_fills |
|---|---|---|---|---|---|
| A | 23 / +791 | 23 / +376 | 44 / -747 | 58 / -462 | 185 / -80 |
| B | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |
| C | 304 / +6,623 | 62 / +1,706 | 561 / -5,877 | 831 / -4,552 | 2100 / -1,888 |
| ? | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |

### exit at 3 s if not back + the side stands aside after a break exit

| expected_class | tails_cut | tails_smaller | wins_lost | wins_cut_short | all_changed_same_fills |
|---|---|---|---|---|---|
| A | 23 / +891 | 24 / +297 | 51 / -811 | 47 / -406 | 191 / -71 |
| B | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |
| C | 309 / +6,525 | 91 / +2,316 | 577 / -6,384 | 886 / -4,404 | 2227 / -1,663 |
| ? | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |

### exit at 10 s if not back + the side stands aside after a break exit

| expected_class | tails_cut | tails_smaller | wins_lost | wins_cut_short | all_changed_same_fills |
|---|---|---|---|---|---|
| A | 25 / +468 | 16 / +669 | 45 / -851 | 65 / -493 | 196 / -251 |
| B | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |
| C | 353 / +7,489 | 110 / +2,422 | 603 / -6,857 | 965 / -5,063 | 2525 / -1,594 |
| ? | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |

### exit at 30 s if not back + the side stands aside after a break exit

| expected_class | tails_cut | tails_smaller | wins_lost | wins_cut_short | all_changed_same_fills |
|---|---|---|---|---|---|
| A | 23 / +855 | 35 / +449 | 31 / -369 | 66 / -394 | 201 / +615 |
| B | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |
| C | 340 / +7,270 | 133 / +3,347 | 532 / -6,900 | 978 / -4,928 | 2639 / -548 |
| ? | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |

### exit at the coins own p50 return time + the side stands aside after a break exit

| expected_class | tails_cut | tails_smaller | wins_lost | wins_cut_short | all_changed_same_fills |
|---|---|---|---|---|---|
| A | 23 / +795 | 23 / +376 | 44 / -747 | 59 / -475 | 188 / -92 |
| B | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |
| C | 334 / +7,402 | 89 / +2,343 | 626 / -6,648 | 936 / -5,041 | 2391 / -1,659 |
| ? | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |

### exit at the coins own p90 return time + the side stands aside after a break exit

| expected_class | tails_cut | tails_smaller | wins_lost | wins_cut_short | all_changed_same_fills |
|---|---|---|---|---|---|
| A | 26 / +911 | 21 / +272 | 46 / -746 | 52 / -412 | 197 / +79 |
| B | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |
| C | 351 / +7,093 | 127 / +2,735 | 616 / -6,930 | 1025 / -5,351 | 2684 / -1,955 |
| ? | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |

### price stop 1 x the wick depth past the fill + the side stands aside after a break exit

| expected_class | tails_cut | tails_smaller | wins_lost | wins_cut_short | all_changed_same_fills |
|---|---|---|---|---|---|
| A | 2 / +11 | 13 / +510 | 22 / -723 | 3 / -35 | 79 / -420 |
| B | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |
| C | 44 / +1,164 | 190 / +4,497 | 229 / -3,995 | 121 / -628 | 905 / +499 |
| ? | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |

### price stop 2 x the wick depth past the fill + the side stands aside after a break exit

| expected_class | tails_cut | tails_smaller | wins_lost | wins_cut_short | all_changed_same_fills |
|---|---|---|---|---|---|
| A | 0 / +0 | 9 / +383 | 6 / -178 | 1 / -4 | 28 / +13 |
| B | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |
| C | 45 / +1,171 | 148 / +2,748 | 129 / -2,515 | 278 / -1,319 | 931 / -457 |
| ? | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 | 0 / +0 |
