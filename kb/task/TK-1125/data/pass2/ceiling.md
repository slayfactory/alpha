# TK-1125 pass 2, item 2: the ceiling as a count (модель; seen months 2026-06 … 13.11; descriptive)

ceiling a month = in-state coin-hours of the month (all coins, `hours.md`) × fills per in-state coin-hour (the sample) × money per fill. The sample's in-state hours are the 100-ms tape hours of its coin-days with the same range definition; fills = the fills whose trailing 60-min range at the fill is >= x %. Money per fill = net bps (L 4 ms) × size / 1e4, size = min(cap X, capA, capX of the exit for wins) — no queue, no impact, the level's capacity = the notional printed in the sweep. The rate uses one set (the new random set is the unbiased one but holds 34 in-state hours; the old set was picked by same-day size and is shown beside). NOT a forecast: the rate per fill comes from days picked by their own total, and the parts not counted (the pick, the exit queue, many coins falling together, capacity and loss moving together) are what a number of this size marks; it is read again after the un-picked count of TK-1125 pass 3.

## Range >= 10 %

Line A = size min(X, capA) (exit always completes), line B = size min(X, capA, capX) for wins, losses in full (see section 5 of the report).

| set | cut | coin-days | in-state coin-hours | fills | fills per in-state hour | mean hold s (L 4 ms) | open fills per in-state coin (avg) | net / fill, bps | A $ per fill at X = 500 | at 1k | at 10k | B $ per fill at 1k | at 10k |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| old | k 4 · buy under | 159 | 1462.1 | 4260 | 2.91 | 276 | 0.22 | +19.8 | +0.78 | +1.35 | +5.53 | -1.00 | -23.44 |
| old | k 4 · sell over | 159 | 1462.1 | 4234 | 2.90 | 296 | 0.24 | -35.9 | -1.50 | -2.67 | -15.20 | -4.79 | -43.61 |
| old | k 8 · buy under | 159 | 1462.1 | 908 | 0.62 | 355 | 0.06 | +63.7 | +2.88 | +5.50 | +25.73 | +2.21 | -16.68 |
| old | k 8 · sell over | 159 | 1462.1 | 1115 | 0.76 | 390 | 0.08 | -83.0 | -3.02 | -5.20 | -26.03 | -7.96 | -63.19 |
| old | k 16 · buy under | 159 | 1462.1 | 109 | 0.07 | 448 | 0.01 | +81.4 | +3.60 | +6.35 | -8.03 | +2.66 | -40.53 |
| old | k 16 · sell over | 159 | 1462.1 | 263 | 0.18 | 426 | 0.02 | +84.3 | +3.88 | +7.31 | +53.01 | +5.08 | -10.91 |
| new | k 4 · buy under | 160 | 34.3 | 70 | 2.04 | 339 | 0.19 | +9.5 | +0.09 | -0.04 | +10.13 | -2.05 | -21.38 |
| new | k 4 · sell over | 160 | 34.3 | 66 | 1.92 | 356 | 0.19 | -14.3 | -0.77 | -0.87 | +1.66 | -3.64 | -27.46 |
| new | k 8 · buy under | 160 | 34.3 | 15 | 0.44 | 439 | 0.05 | +89.6 | +4.48 | +9.10 | +42.46 | +0.83 | -20.64 |
| new | k 8 · sell over | 160 | 34.3 | 11 | 0.32 | 497 | 0.04 | +24.9 | +0.31 | +0.70 | +43.30 | +0.70 | +24.21 |
| new | k 16 · buy under | 160 | 34.3 | 2 | 0.06 | 559 | 0.01 | +650.1 | +32.50 | +65.01 | +616.78 | +5.88 | +17.61 |
| new | k 16 · sell over | 160 | 34.3 | 1 | 0.03 | 600 | 0.00 | +55.6 | +2.78 | +5.56 | +55.65 | +5.56 | +55.65 |

Ceiling a month, buy under: the month's in-state coin-hours of all coins (`hours.md`) × the set's fills per in-state hour × the set's A $ per fill; cell = fills a month ; $ a month at X = 500 (= pp of a 500 $ deposit × 5) ; $ a month at X = 10k. Old = days picked by same-day size (not tradable), new = random days (few in-state hours, thin).

| month | in-state coin-hours | k 4 old | k 4 new | k 8 old | k 8 new | k 16 old | k 16 new |
|---|---|---|---|---|---|---|---|
| 2026-06 | 4,318 | 12,579 ; +9,814 ; +69,539 | 8,800 ; +757 ; +89,107 | 2,681 ; +7,716 ; +68,982 | 1,886 ; +8,452 ; +80,070 | 322 ; +1,159 ; -2,583 | 251 ; +8,173 ; +155,080 |
| 2026-07 | 3,043 | 8,865 ; +6,916 ; +49,007 | 6,202 ; +533 ; +62,798 | 1,890 ; +5,438 ; +48,615 | 1,329 ; +5,956 ; +56,429 | 227 ; +816 ; -1,821 | 177 ; +5,760 ; +109,291 |
| 2026-08 | 4,132 | 12,038 ; +9,391 ; +66,545 | 8,421 ; +724 ; +85,271 | 2,566 ; +7,383 ; +66,012 | 1,805 ; +8,088 ; +76,623 | 308 ; +1,109 ; -2,472 | 241 ; +7,821 ; +148,402 |
| 2026-09 | 3,315 | 9,657 ; +7,534 ; +53,385 | 6,756 ; +581 ; +68,407 | 2,058 ; +5,923 ; +52,957 | 1,448 ; +6,488 ; +61,469 | 247 ; +889 ; -1,983 | 193 ; +6,274 ; +119,054 |
| 2026-10 | 3,179 | 9,261 ; +7,225 ; +51,196 | 6,479 ; +557 ; +65,603 | 1,974 ; +5,680 ; +50,786 | 1,388 ; +6,222 ; +58,949 | 237 ; +853 ; -1,902 | 185 ; +6,017 ; +114,173 |
| 2026-11 | 1,197 | 3,488 ; +2,721 ; +19,284 | 2,440 ; +210 ; +24,710 | 744 ; +2,140 ; +19,129 | 523 ; +2,344 ; +22,204 | 89 ; +321 ; -716 | 70 ; +2,266 ; +43,005 |

Ceiling a month, sell over: the month's in-state coin-hours of all coins (`hours.md`) × the set's fills per in-state hour × the set's A $ per fill; cell = fills a month ; $ a month at X = 500 (= pp of a 500 $ deposit × 5) ; $ a month at X = 10k. Old = days picked by same-day size (not tradable), new = random days (few in-state hours, thin).

| month | in-state coin-hours | k 4 old | k 4 new | k 8 old | k 8 new | k 16 old | k 16 new |
|---|---|---|---|---|---|---|---|
| 2026-06 | 4,318 | 12,503 ; -18,730 ; -189,981 | 8,297 ; -6,384 ; +13,756 | 3,293 ; -9,958 ; -85,708 | 1,383 ; +427 ; +59,876 | 777 ; +3,010 ; +41,166 | 126 ; +350 ; +6,996 |
| 2026-07 | 3,043 | 8,811 ; -13,200 ; -133,888 | 5,847 ; -4,499 ; +9,694 | 2,320 ; -7,018 ; -60,402 | 975 ; +301 ; +42,197 | 547 ; +2,121 ; +29,011 | 89 ; +247 ; +4,930 |
| 2026-08 | 4,132 | 11,964 ; -17,924 ; -181,801 | 7,940 ; -6,109 ; +13,163 | 3,151 ; -9,530 ; -82,018 | 1,323 ; +409 ; +57,298 | 743 ; +2,880 ; +39,393 | 120 ; +335 ; +6,695 |
| 2026-09 | 3,315 | 9,598 ; -14,379 ; -145,848 | 6,370 ; -4,901 ; +10,560 | 2,528 ; -7,645 ; -65,798 | 1,062 ; +328 ; +45,966 | 596 ; +2,310 ; +31,603 | 97 ; +269 ; +5,371 |
| 2026-10 | 3,179 | 9,205 ; -13,790 ; -139,868 | 6,109 ; -4,700 ; +10,127 | 2,424 ; -7,332 ; -63,100 | 1,018 ; +315 ; +44,082 | 572 ; +2,216 ; +30,307 | 93 ; +258 ; +5,151 |
| 2026-11 | 1,197 | 3,467 ; -5,194 ; -52,683 | 2,301 ; -1,770 ; +3,815 | 913 ; -2,762 ; -23,768 | 383 ; +118 ; +16,604 | 215 ; +835 ; +11,416 | 35 ; +97 ; +1,940 |

## Range >= 30 %

Line A = size min(X, capA) (exit always completes), line B = size min(X, capA, capX) for wins, losses in full (see section 5 of the report).

| set | cut | coin-days | in-state coin-hours | fills | fills per in-state hour | mean hold s (L 4 ms) | open fills per in-state coin (avg) | net / fill, bps | A $ per fill at X = 500 | at 1k | at 10k | B $ per fill at 1k | at 10k |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| old | k 4 · buy under | 159 | 241.4 | 790 | 3.27 | 261 | 0.24 | +33.8 | +1.09 | +1.68 | +16.76 | -1.53 | -29.27 |
| old | k 4 · sell over | 159 | 241.4 | 702 | 2.91 | 300 | 0.24 | -58.2 | -2.77 | -5.40 | -26.87 | -8.61 | -75.89 |
| old | k 8 · buy under | 159 | 241.4 | 200 | 0.83 | 295 | 0.07 | +177.0 | +7.43 | +13.88 | +60.51 | +8.70 | -1.53 |
| old | k 8 · sell over | 159 | 241.4 | 197 | 0.82 | 391 | 0.09 | -90.6 | -3.70 | -6.50 | -9.76 | -10.38 | -68.15 |
| old | k 16 · buy under | 159 | 241.4 | 21 | 0.09 | 369 | 0.01 | +393.7 | +13.29 | +22.67 | +96.30 | +13.60 | +49.34 |
| old | k 16 · sell over | 159 | 241.4 | 50 | 0.21 | 294 | 0.02 | +353.7 | +16.00 | +30.47 | +237.80 | +23.32 | +63.08 |
| new | k 4 · buy under | 160 | 1.9 | 3 | 1.60 | 414 | 0.18 | +27.0 | +1.35 | +2.70 | +98.99 | +2.70 | +54.26 |
| new | k 4 · sell over | 160 | 1.9 | 4 | 2.13 | 88 | 0.05 | +279.7 | +13.99 | +27.97 | +277.44 | +20.05 | +115.16 |
| new | k 8 · buy under | 160 | 1.9 | 1 | 0.53 | 600 | 0.09 | -64.0 | -3.20 | -4.35 | -4.35 | -4.35 | -4.35 |

Ceiling a month, buy under: the month's in-state coin-hours of all coins (`hours.md`) × the set's fills per in-state hour × the set's A $ per fill; cell = fills a month ; $ a month at X = 500 (= pp of a 500 $ deposit × 5) ; $ a month at X = 10k. Old = days picked by same-day size (not tradable), new = random days (few in-state hours, thin).

| month | in-state coin-hours | k 4 old | k 4 new | k 8 old | k 8 new | k 16 old | k 16 new |
|---|---|---|---|---|---|---|---|
| 2026-06 | 263 | 860 ; +934 ; +14,417 | 420 ; +566 ; +41,555 | 218 ; +1,618 ; +13,175 | 140 ; -448 ; -609 | 23 ; +304 ; +2,202 | n/a |
| 2026-07 | 233 | 763 ; +829 ; +12,788 | 372 ; +502 ; +36,859 | 193 ; +1,435 ; +11,686 | 124 ; -397 ; -540 | 20 ; +270 ; +1,953 | n/a |
| 2026-08 | 379 | 1,241 ; +1,347 ; +20,797 | 606 ; +817 ; +59,946 | 314 ; +2,334 ; +19,006 | 202 ; -646 ; -878 | 33 ; +438 ; +3,176 | n/a |
| 2026-09 | 215 | 703 ; +764 ; +11,789 | 343 ; +463 ; +33,981 | 178 ; +1,323 ; +10,774 | 114 ; -366 ; -498 | 19 ; +249 ; +1,800 | n/a |
| 2026-10 | 257 | 840 ; +913 ; +14,088 | 410 ; +553 ; +40,607 | 213 ; +1,581 ; +12,874 | 137 ; -438 ; -595 | 22 ; +297 ; +2,151 | n/a |
| 2026-11 | 91 | 297 ; +322 ; +4,970 | 145 ; +195 ; +14,326 | 75 ; +558 ; +4,542 | 48 ; -154 ; -210 | 8 ; +105 ; +759 | n/a |

Ceiling a month, sell over: the month's in-state coin-hours of all coins (`hours.md`) × the set's fills per in-state hour × the set's A $ per fill; cell = fills a month ; $ a month at X = 500 (= pp of a 500 $ deposit × 5) ; $ a month at X = 10k. Old = days picked by same-day size (not tradable), new = random days (few in-state hours, thin).

| month | in-state coin-hours | k 4 old | k 4 new | k 8 old | k 8 new | k 16 old | k 16 new |
|---|---|---|---|---|---|---|---|
| 2026-06 | 263 | 764 ; -2,116 ; -20,539 | 560 ; +7,829 ; +155,297 | 214 ; -794 ; -2,092 | n/a | 54 ; +871 ; +12,945 | n/a |
| 2026-07 | 233 | 678 ; -1,876 ; -18,217 | 496 ; +6,944 ; +137,746 | 190 ; -704 ; -1,856 | n/a | 48 ; +773 ; +11,482 | n/a |
| 2026-08 | 379 | 1,102 ; -3,052 ; -29,628 | 807 ; +11,293 ; +224,022 | 309 ; -1,145 ; -3,018 | n/a | 79 ; +1,257 ; +18,673 | n/a |
| 2026-09 | 215 | 625 ; -1,730 ; -16,795 | 458 ; +6,402 ; +126,991 | 175 ; -649 ; -1,711 | n/a | 45 ; +712 ; +10,585 | n/a |
| 2026-10 | 257 | 747 ; -2,067 ; -20,070 | 547 ; +7,650 ; +151,751 | 210 ; -776 ; -2,044 | n/a | 53 ; +851 ; +12,649 | n/a |
| 2026-11 | 91 | 263 ; -729 ; -7,081 | 193 ; +2,699 ; +53,538 | 74 ; -274 ; -721 | n/a | 19 ; +300 ; +4,463 | n/a |

