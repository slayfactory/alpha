# TK-1125: the risk row on February - July 2026 (read once, 27.12.2026)

Owner: «я про новое. что снизит рисковую нагрузку» · «ну давай глянем палки. если дед энд то поштормим куда идти»

The rule, its yes and what was tried: `new-days-freeze.md` § 4, «Three risk levers in one book». **LS was taken from the eight on / off rows of `risk-set.md` after they were read** (LST alone was named before; written here 27.12 on the verifier's word, the frozen page is not touched once the days are open). **LS is read first: a no for LS makes a yes for LST not count.** The row's band ends are 5 %, not the 2.5 % of § 3. No say in the money.

Reader: the verified binary (sha256 `efe24df6…`), `ONLY=risk` of `tools/p42/tk1125/new-days/run.sh`, once; tables `new-days-run/2026-02-01_2026-07-31/risk/`. $ = mean of the four grids, one 500 $ deposit a grid, fine step unless said. In every cell: **February - July (in brackets the seen days, 1.10 - 18.12, warm books)**.

## The answer (fine step)

| | ratio of pluses over minuses to live's, the wider band | $ to live's | the row's yes | largest fall, live -> row |
|---|---|---|---|---|
| LS, first reading (carries the word) | 1.13 [1.02; 1.26] | 0.87 | **yes** | 179 -> 214 $ |
| LST, first reading (carries the word) | 1.39 [1.27; 1.53] | 0.94 | **yes** | 179 -> 109 $ |
| LS, second reading | 1.20 [1.11; 1.30] | 0.90 | yes | 68 -> 72 $ |
| LST, second reading | 1.41 [1.29; 1.56] | 0.93 | yes | 68 -> 53 $ |
| LS, seen days | 1.30 [1.16; 1.49] | 0.97 | yes | 52 -> 32 $ |
| LST, seen days | 1.57 [1.36; 1.85] | 0.95 | yes | 52 -> 32 $ |

The yes is about pluses over minuses. **The smaller largest fall of the seen days is not there for LS** (the fall is not part of the yes, the page said so).

## The defect (§ 5: described, its lot counted without its $, both printed, the first carries the word)

BABYUSDT, a short of the one-clock cells filled at 1780651800842 ms (June), entry 0.01369: its exit 13 ms later is priced **0.9298** by the warm book, 68 times the entry (the model's exit is 0.01392). The lot of 140 $ reads **-9 373 $**. It is in the look's own one-clock table of every contract too (`one-clock-live/full.tsv`, worst -9 372.8 $), and it is in live, LS and LST alike.

- Every contract: the first reading is unreadable (live -6 189 $).
- Fine step: the lot itself is not there, but a lot without a walked exit is charged the mean of the worst quarter of the gaps between model and book in its band of day volume, and this gap is in it. So the first reading charges such lots far too much: worst lot -122 $ (LS -173), live's fall 179 $. The look's own one-clock table, charged from cell 1504, reads live 2 141 $ and a fall of 68 $; the second reading here reads 2 142 and 68.
- Second reading: copies of the two walks with that lot's $ set to 0 (model and book), same binary and books (`tools/p42/tk1125/risk-set/febjul-defect.sh`, `row-defect-lot-zeroed.tsv`). Not a repair: no price is put in its place. By § 5 it does not take the word unless a verifier who has not seen the $ calls the first run invalid.
- Not removed, seen beside it: SOONUSDT (fine step, April) exits at 0.3 by the warm book against 0.208 by the model, -24 $ on 99 $, the worst fine-step lot of the second reading. The other lots of the two walks that lost 1 000 bps and more by the book or the model: TRADOOR and PRL (book against model within 13 %) and YALA (no book, the model's price).

## Counts

Walk rows checked for a tick file on every day of their life: 21 333, without: 0. Book hours the vendor lacks: 39 (live), 36 (life); lots without a book before the send: 316 of 12 445 (live), 240 of 8 888 (life). Books on a warm-up with a break: 452 of 3 159 sends, 614 of 4 589 exits. The month «2026-08» is the evening of 31 July after 20:00 UTC (§ 2a counts it to the last month). Wall 565 s.

«$ less that» = the row's $ less live's $ made smaller to the row's largest fall. «won, %» = pm / (pm + win over loss) of the reader's columns.

## Fine step, all lots

| | live | LS | LST | LST, arrival ms dead |
|---|---|---|---|---|
| $ | 2009 (955) | 1741 (923) | 1894 (912) | 1873 (895) |
| % of 500 $ | 402 (191) | 348 (185) | 379 (182) | 375 (179) |
| largest fall, $ | 179 (52) | 214 (32) | 109 (32) | 109 (32) |
| mean of the five deepest falls, $ | 82 (40) | 82 (26) | 53 (21) | 53 (21) |
| trades | 1120 (406) | 821 (288) | 823 (288) | 823 (288) |
| won, % | 54 (56) | 57 (61) | 63 (68) | 63 (68) |
| minuses, $ | -2736 (-1001) | -1806 (-601) | -1347 (-440) | -1359 (-446) |
| pluses over minuses | 1.73 (1.95) | 1.96 (2.54) | 2.41 (3.07) | 2.38 (3.01) |
| times live's | 1.00 (1.00) | 1.13 (1.30) | 1.39 (1.57) | 1.37 (1.54) |
| 3-day blocks, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 1.03 .. 1.26 (1.16 .. 1.49) | 1.28 .. 1.54 (1.40 .. 1.83) | 1.26 .. 1.52 (1.37 .. 1.78) |
| coin-days, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 1.02 .. 1.26 (1.15 .. 1.47) | 1.27 .. 1.53 (1.36 .. 1.85) | 1.25 .. 1.51 (1.33 .. 1.81) |
| $ times live's | 1.00 (1.00) | 0.87 (0.97) | 0.94 (0.95) | 0.93 (0.94) |
| live made smaller to the row's fall, $ | 2009 (955) | 2411 (582) | 1225 (582) | 1225 (582) |
| $ less that | -0 (+0) | -670 (+341) | +669 (+329) | +648 (+312) |
| win over loss | 1.50 (1.53) | 1.50 (1.63) | 1.39 (1.42) | 1.38 (1.41) |
| lots of 3 risks and more | 46 (24) | 37 (20) | 8 (4) | 8 (4) |
| worst lot, $ | -121.9 (-17.4) | -173.3 (-17.4) | -82.0 (-17.4) | -82.0 (-17.4) |

## Fine step, long

| | live | LS | LST | LST, arrival ms dead |
|---|---|---|---|---|
| $ | 812 (526) | 791 (462) | 868 (395) | 867 (395) |
| largest fall, $ | 168 (32) | 211 (21) | 112 (18) | 112 (18) |
| mean of the five deepest falls, $ | 74 (24) | 71 (16) | 42 (13) | 42 (13) |
| trades | 514 (154) | 384 (106) | 385 (106) | 385 (106) |
| won, % | 53 (59) | 57 (66) | 64 (71) | 64 (71) |
| minuses, $ | -1334 (-338) | -949 (-189) | -692 (-148) | -692 (-148) |
| pluses over minuses | 1.61 (2.56) | 1.83 (3.44) | 2.25 (3.67) | 2.25 (3.67) |
| times live's | 1.00 (1.00) | 1.14 (1.35) | 1.40 (1.43) | 1.40 (1.43) |
| 3-day blocks, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 0.98 .. 1.38 (1.05 .. 1.66) | 1.24 .. 1.69 (1.11 .. 1.90) | 1.24 .. 1.69 (1.11 .. 1.90) |
| coin-days, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 0.98 .. 1.35 (1.06 .. 1.74) | 1.25 .. 1.62 (1.11 .. 1.96) | 1.25 .. 1.62 (1.11 .. 1.96) |

## Fine step, short

| | live | LS | LST | LST, arrival ms dead |
|---|---|---|---|---|
| $ | 1197 (429) | 950 (461) | 1026 (516) | 1006 (499) |
| largest fall, $ | 57 (68) | 62 (52) | 33 (41) | 35 (41) |
| mean of the five deepest falls, $ | 47 (44) | 40 (31) | 27 (22) | 29 (22) |
| trades | 605 (252) | 437 (182) | 438 (182) | 438 (182) |
| won, % | 54 (54) | 56 (58) | 63 (67) | 63 (66) |
| minuses, $ | -1402 (-664) | -857 (-412) | -654 (-292) | -667 (-298) |
| pluses over minuses | 1.85 (1.65) | 2.11 (2.12) | 2.57 (2.77) | 2.51 (2.68) |
| times live's | 1.00 (1.00) | 1.14 (1.29) | 1.39 (1.68) | 1.35 (1.62) |
| 3-day blocks, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 1.03 .. 1.25 (1.12 .. 1.54) | 1.25 .. 1.55 (1.43 .. 2.12) | 1.22 .. 1.51 (1.37 .. 2.04) |
| coin-days, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 1.02 .. 1.26 (1.10 .. 1.54) | 1.23 .. 1.57 (1.38 .. 2.11) | 1.20 .. 1.53 (1.34 .. 2.03) |

## Fine step, by month, $

| month | live | LS | LST | LST, arrival ms dead |
|---|---|---|---|---|
| 2026-02 | 127 | 92 | 131 | 131 |
| 2026-03 | 38 | 71 | 157 | 157 |
| 2026-04 | 520 | 425 | 458 | 446 |
| 2026-05 | 460 | 386 | 327 | 327 |
| 2026-06 | 520 | 468 | 492 | 485 |
| 2026-07 | 328 | 298 | 328 | 327 |
| 2026-08 | 15 | 0 | 0 | 0 |
| seen 2026-10 | 569 | 510 | 475 | 471 |
| seen 2026-11 | 271 | 268 | 269 | 264 |
| seen 2026-12 | 114 | 144 | 168 | 159 |

## Every contract (a row beside), all lots

| | live | LS | LST | LST, arrival ms dead |
|---|---|---|---|---|
| $ | -6189 (1264) | -6524 (1213) | -6238 (1268) | -6269 (1239) |
| % of 500 $ | -1238 (253) | -1305 (243) | -1248 (254) | -1254 (248) |
| largest fall, $ | 9373 (143) | 9383 (74) | 9380 (73) | 9383 (73) |
| mean of the five deepest falls, $ | 2135 (82) | 2143 (55) | 2082 (46) | 2083 (46) |
| trades | 3056 (1142) | 2200 (811) | 2211 (826) | 2211 (826) |
| won, % | 52 (49) | 55 (50) | 61 (59) | 61 (58) |
| minuses, $ | -18789 (-3082) | -15297 (-1725) | -14214 (-1394) | -14233 (-1406) |
| pluses over minuses | 0.67 (1.41) | 0.57 (1.70) | 0.56 (1.91) | 0.56 (1.88) |
| times live's | 1.00 (1.00) | 0.85 (1.21) | 0.84 (1.35) | 0.83 (1.33) |
| 3-day blocks, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 0.77 .. 1.23 (1.11 .. 1.31) | 0.72 .. 1.36 (1.23 .. 1.49) | 0.72 .. 1.35 (1.22 .. 1.46) |
| coin-days, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 0.76 .. 1.17 (1.10 .. 1.33) | 0.72 .. 1.31 (1.23 .. 1.50) | 0.72 .. 1.31 (1.21 .. 1.48) |
| $ times live's | 1.00 (1.00) | 1.05 (0.96) | 1.01 (1.00) | 1.01 (0.98) |
| live made smaller to the row's fall, $ | -6189 (1264) | -6195 (650) | -6193 (644) | -6195 (644) |
| $ less that | +0 (+0) | -329 (+563) | -45 (+624) | -74 (+594) |
| win over loss | 0.61 (1.48) | 0.46 (1.73) | 0.35 (1.35) | 0.36 (1.34) |
| lots of 3 risks and more | 140 (54) | 117 (52) | 20 (16) | 20 (16) |
| worst lot, $ | -9372.8 (-26.2) | -9372.8 (-19.8) | -9372.8 (-19.8) | -9372.8 (-19.8) |

## Every contract (a row beside), long

| | live | LS | LST | LST, arrival ms dead |
|---|---|---|---|---|
| $ | 1635 (850) | 1544 (676) | 1682 (644) | 1674 (631) |
| largest fall, $ | 794 (87) | 957 (72) | 788 (71) | 788 (71) |
| mean of the five deepest falls, $ | 252 (59) | 254 (40) | 222 (35) | 223 (35) |
| trades | 1694 (565) | 1295 (406) | 1303 (415) | 1303 (415) |
| won, % | 52 (50) | 55 (50) | 61 (58) | 60 (58) |
| minuses, $ | -5414 (-1447) | -3782 (-874) | -3129 (-729) | -3134 (-735) |
| pluses over minuses | 1.30 (1.59) | 1.41 (1.77) | 1.54 (1.88) | 1.53 (1.86) |
| times live's | 1.00 (1.00) | 1.08 (1.12) | 1.18 (1.19) | 1.18 (1.17) |
| 3-day blocks, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 0.93 .. 1.30 (1.00 .. 1.24) | 1.02 .. 1.42 (1.04 .. 1.34) | 1.02 .. 1.42 (1.03 .. 1.31) |
| coin-days, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 0.97 .. 1.23 (0.98 .. 1.27) | 1.05 .. 1.35 (1.04 .. 1.36) | 1.04 .. 1.35 (1.02 .. 1.34) |

## Every contract (a row beside), short

| | live | LS | LST | LST, arrival ms dead |
|---|---|---|---|---|
| $ | -7823 (414) | -8068 (537) | -7920 (624) | -7943 (607) |
| largest fall, $ | 9376 (131) | 9383 (81) | 9382 (74) | 9382 (74) |
| mean of the five deepest falls, $ | 1980 (80) | 1952 (51) | 1934 (45) | 1934 (45) |
| trades | 1362 (577) | 905 (404) | 908 (412) | 908 (412) |
| won, % | 52 (48) | 55 (49) | 62 (59) | 62 (59) |
| minuses, $ | -13375 (-1635) | -11515 (-851) | -11085 (-665) | -11099 (-671) |
| pluses over minuses | 0.41 (1.25) | 0.30 (1.63) | 0.29 (1.94) | 0.28 (1.91) |
| times live's | 1.00 (1.00) | 0.72 (1.30) | 0.69 (1.55) | 0.69 (1.52) |
| 3-day blocks, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 0.65 .. 1.29 (1.15 .. 1.49) | 0.61 .. 1.51 (1.31 .. 1.85) | 0.61 .. 1.49 (1.28 .. 1.83) |
| coin-days, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 0.65 .. 1.28 (1.14 .. 1.50) | 0.61 .. 1.49 (1.34 .. 1.81) | 0.60 .. 1.47 (1.32 .. 1.78) |

## Every contract (a row beside), by month, $

| month | live | LS | LST | LST, arrival ms dead |
|---|---|---|---|---|
| 2026-02 | 300 | 379 | 378 | 378 |
| 2026-03 | 42 | 150 | 212 | 212 |
| 2026-04 | 415 | 147 | 339 | 327 |
| 2026-05 | 681 | 541 | 563 | 559 |
| 2026-06 | -8222 | -8401 | -8401 | -8412 |
| 2026-07 | 574 | 659 | 671 | 666 |
| 2026-08 | 21 | 0 | 0 | 0 |
| seen 2026-10 | 706 | 610 | 630 | 613 |
| seen 2026-11 | 379 | 418 | 396 | 391 |
| seen 2026-12 | 179 | 184 | 242 | 234 |

## Second reading (the defect lot without its $): fine step, all lots

| | live | LS | LST | LST, arrival ms dead |
|---|---|---|---|---|
| $ | 2142 (955) | 1925 (923) | 1986 (912) | 1965 (895) |
| % of 500 $ | 428 (191) | 385 (185) | 397 (182) | 393 (179) |
| largest fall, $ | 68 (52) | 72 (32) | 53 (32) | 56 (32) |
| mean of the five deepest falls, $ | 60 (40) | 53 (26) | 37 (21) | 37 (21) |
| trades | 1120 (406) | 821 (288) | 823 (288) | 823 (288) |
| won, % | 54 (56) | 57 (61) | 63 (68) | 63 (68) |
| minuses, $ | -2614 (-1001) | -1633 (-601) | -1265 (-440) | -1277 (-446) |
| pluses over minuses | 1.82 (1.95) | 2.18 (2.54) | 2.57 (3.07) | 2.54 (3.01) |
| times live's | 1.00 (1.00) | 1.20 (1.30) | 1.41 (1.57) | 1.40 (1.54) |
| 3-day blocks, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 1.12 .. 1.28 (1.16 .. 1.49) | 1.30 .. 1.55 (1.40 .. 1.83) | 1.28 .. 1.54 (1.37 .. 1.78) |
| coin-days, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 1.11 .. 1.30 (1.15 .. 1.47) | 1.29 .. 1.55 (1.36 .. 1.85) | 1.27 .. 1.53 (1.33 .. 1.81) |
| $ times live's | 1.00 (1.00) | 0.90 (0.97) | 0.93 (0.95) | 0.92 (0.94) |
| live made smaller to the row's fall, $ | 2142 (955) | 2264 (582) | 1673 (582) | 1767 (582) |
| $ less that | +0 (+0) | -339 (+341) | +312 (+329) | +198 (+312) |
| win over loss | 1.57 (1.53) | 1.66 (1.63) | 1.48 (1.42) | 1.47 (1.41) |
| lots of 3 risks and more | 46 (24) | 37 (20) | 8 (4) | 8 (4) |
| worst lot, $ | -23.7 (-17.4) | -23.7 (-17.4) | -23.7 (-17.4) | -23.7 (-17.4) |

## Second reading: fine step, long

| | live | LS | LST | LST, arrival ms dead |
|---|---|---|---|---|
| $ | 946 (526) | 975 (462) | 960 (395) | 959 (395) |
| largest fall, $ | 76 (32) | 60 (21) | 39 (18) | 39 (18) |
| mean of the five deepest falls, $ | 52 (24) | 39 (16) | 29 (13) | 29 (13) |
| trades | 514 (154) | 384 (106) | 385 (106) | 385 (106) |
| won, % | 53 (59) | 57 (66) | 64 (71) | 64 (71) |
| minuses, $ | -1212 (-338) | -776 (-189) | -611 (-148) | -611 (-148) |
| pluses over minuses | 1.78 (2.56) | 2.26 (3.44) | 2.57 (3.67) | 2.57 (3.67) |
| times live's | 1.00 (1.00) | 1.27 (1.35) | 1.45 (1.43) | 1.44 (1.43) |
| 3-day blocks, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 1.16 .. 1.41 (1.05 .. 1.66) | 1.27 .. 1.72 (1.11 .. 1.90) | 1.27 .. 1.72 (1.11 .. 1.90) |
| coin-days, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 1.16 .. 1.40 (1.06 .. 1.74) | 1.27 .. 1.68 (1.11 .. 1.96) | 1.27 .. 1.67 (1.11 .. 1.96) |

## Second reading: fine step, short

| | live | LS | LST | LST, arrival ms dead |
|---|---|---|---|---|
| $ | 1197 (429) | 950 (461) | 1026 (516) | 1006 (499) |
| largest fall, $ | 57 (68) | 62 (52) | 33 (41) | 35 (41) |
| mean of the five deepest falls, $ | 47 (44) | 40 (31) | 27 (22) | 29 (22) |
| trades | 605 (252) | 437 (182) | 438 (182) | 438 (182) |
| won, % | 54 (54) | 56 (58) | 63 (67) | 63 (66) |
| minuses, $ | -1402 (-664) | -857 (-412) | -654 (-292) | -667 (-298) |
| pluses over minuses | 1.85 (1.65) | 2.11 (2.12) | 2.57 (2.77) | 2.51 (2.68) |
| times live's | 1.00 (1.00) | 1.14 (1.29) | 1.39 (1.68) | 1.35 (1.62) |
| 3-day blocks, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 1.03 .. 1.25 (1.12 .. 1.54) | 1.25 .. 1.55 (1.43 .. 2.12) | 1.22 .. 1.51 (1.37 .. 2.04) |
| coin-days, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 1.02 .. 1.26 (1.10 .. 1.54) | 1.23 .. 1.57 (1.38 .. 2.11) | 1.20 .. 1.53 (1.34 .. 2.03) |

## Second reading (the defect lot without its $): every contract, all lots

| | live | LS | LST | LST, arrival ms dead |
|---|---|---|---|---|
| $ | 5045 (1264) | 4503 (1213) | 4469 (1268) | 4437 (1239) |
| % of 500 $ | 1009 (253) | 901 (243) | 894 (254) | 887 (248) |
| largest fall, $ | 122 (143) | 81 (74) | 60 (73) | 60 (73) |
| mean of the five deepest falls, $ | 95 (82) | 64 (55) | 48 (46) | 48 (46) |
| trades | 3056 (1142) | 2200 (811) | 2211 (826) | 2211 (826) |
| won, % | 53 (49) | 56 (50) | 62 (59) | 61 (58) |
| minuses, $ | -7631 (-3082) | -4306 (-1725) | -3541 (-1394) | -3561 (-1406) |
| pluses over minuses | 1.66 (1.41) | 2.05 (1.70) | 2.26 (1.91) | 2.25 (1.88) |
| times live's | 1.00 (1.00) | 1.23 (1.21) | 1.36 (1.35) | 1.35 (1.33) |
| 3-day blocks, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 1.17 .. 1.30 (1.11 .. 1.31) | 1.28 .. 1.46 (1.23 .. 1.49) | 1.27 .. 1.45 (1.22 .. 1.46) |
| coin-days, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 1.17 .. 1.30 (1.10 .. 1.33) | 1.28 .. 1.45 (1.23 .. 1.50) | 1.28 .. 1.44 (1.21 .. 1.48) |
| $ times live's | 1.00 (1.00) | 0.89 (0.96) | 0.89 (1.00) | 0.88 (0.98) |
| live made smaller to the row's fall, $ | 5045 (1264) | 3372 (650) | 2481 (644) | 2481 (644) |
| $ less that | +0 (+0) | +1131 (+563) | +1988 (+624) | +1957 (+594) |
| win over loss | 1.49 (1.48) | 1.63 (1.73) | 1.41 (1.35) | 1.42 (1.34) |
| lots of 3 risks and more | 140 (54) | 118 (52) | 20 (16) | 20 (16) |
| worst lot, $ | -33.2 (-26.2) | -25.9 (-19.8) | -24.2 (-19.8) | -24.2 (-19.8) |

## Second reading: every contract, long

| | live | LS | LST | LST, arrival ms dead |
|---|---|---|---|---|
| $ | 2892 (850) | 2806 (676) | 2694 (644) | 2686 (631) |
| largest fall, $ | 134 (87) | 104 (72) | 77 (71) | 78 (71) |
| mean of the five deepest falls, $ | 90 (59) | 65 (40) | 51 (35) | 51 (35) |
| trades | 1694 (565) | 1295 (406) | 1303 (415) | 1303 (415) |
| won, % | 53 (50) | 56 (50) | 61 (58) | 61 (58) |
| minuses, $ | -4216 (-1447) | -2548 (-874) | -2144 (-729) | -2149 (-735) |
| pluses over minuses | 1.69 (1.59) | 2.10 (1.77) | 2.26 (1.88) | 2.25 (1.86) |
| times live's | 1.00 (1.00) | 1.25 (1.12) | 1.34 (1.19) | 1.33 (1.17) |
| 3-day blocks, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 1.17 .. 1.34 (1.00 .. 1.24) | 1.24 .. 1.46 (1.04 .. 1.34) | 1.24 .. 1.45 (1.03 .. 1.31) |
| coin-days, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 1.17 .. 1.33 (0.98 .. 1.27) | 1.24 .. 1.44 (1.04 .. 1.36) | 1.24 .. 1.44 (1.02 .. 1.34) |

## Second reading: every contract, short

| | live | LS | LST | LST, arrival ms dead |
|---|---|---|---|---|
| $ | 2153 (414) | 1697 (537) | 1775 (624) | 1751 (607) |
| largest fall, $ | 74 (131) | 43 (81) | 39 (74) | 39 (74) |
| mean of the five deepest falls, $ | 60 (80) | 38 (51) | 31 (45) | 31 (45) |
| trades | 1362 (577) | 905 (404) | 908 (412) | 908 (412) |
| won, % | 53 (48) | 56 (49) | 62 (59) | 62 (59) |
| minuses, $ | -3415 (-1635) | -1758 (-851) | -1397 (-665) | -1412 (-671) |
| pluses over minuses | 1.63 (1.25) | 1.97 (1.63) | 2.27 (1.94) | 2.24 (1.91) |
| times live's | 1.00 (1.00) | 1.21 (1.30) | 1.39 (1.55) | 1.37 (1.52) |
| 3-day blocks, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 1.12 .. 1.30 (1.15 .. 1.49) | 1.29 .. 1.51 (1.31 .. 1.85) | 1.28 .. 1.49 (1.28 .. 1.83) |
| coin-days, 5 .. 95 % | 1.00 .. 1.00 (1.00 .. 1.00) | 1.12 .. 1.30 (1.14 .. 1.50) | 1.27 .. 1.53 (1.34 .. 1.81) | 1.26 .. 1.51 (1.32 .. 1.78) |
