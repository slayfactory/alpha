# TK-1125 refusal counters of the 3 live controls (book v3 with the print-holding funnel and rs_none, phase 0; counts per tune block, share of the base named on the line)

Made by `python tools/p42/tk1125/retune_drops_table.py book.tsv cells.tsv 0` from `book.tsv` in this directory (srv `/data/tk1125/retune-drops-c/ctrl/`). The reducer's own tables (median phase of each control: 250 / 750 / 750) are in `retune-report-ctrl.md`; the two agree on 396 values. Seconds counted "of all selector seconds" include seconds with no print; the lines "of selector seconds that hold a print" count only the seconds in which an entry could happen. Phases 0 / 250 / 500 / 750 of one control differ by clock offset only: `python … book.tsv cells.tsv all` pools them.

identity checks over 36 book rows: 0 breaks

### cell 0 `live-r3` — phase 0

| counter | October | November | December 1-18 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1 519 | 1 635 | 1 032 | 4 186 |
| · no armed second: the selector arms none — of calls | 3 (0.2 %) | 0 (0.0 %) | 3 (0.3 %) | 6 (0.1 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 13 (0.9 %) | 13 (0.8 %) | 9 (0.9 %) | 35 (0.8 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 9 390 892 | 10 165 823 | 6 182 210 | 25 738 925 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 9 041 563 (96.3 %) | 9 795 848 (96.4 %) | 5 991 608 (96.9 %) | 24 829 019 (96.5 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · left armed — of all selector seconds | 349 329 (3.7 %) | 369 975 (3.6 %) | 190 602 (3.1 %) | 909 906 (3.5 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 6 996 947 (74.5 %) | 7 612 428 (74.9 %) | 4 528 120 (73.2 %) | 19 137 495 (74.4 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 6 678 971 (95.5 %) | 7 277 811 (95.6 %) | 4 356 729 (96.2 %) | 18 313 511 (95.7 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · left armed — of selector seconds that hold a print | 317 976 (4.5 %) | 334 617 (4.4 %) | 171 391 (3.8 %) | 823 984 (4.3 %) |
| rung-seconds with a print (the lines below) | 5 968 180 | 6 310 137 | 3 223 778 | 15 502 095 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 3 345 563 (56.1 %) | 3 473 864 (55.1 %) | 1 689 639 (52.4 %) | 8 509 066 (54.9 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 86 (0.0 %) | 160 (0.0 %) | 82 (0.0 %) | 328 (0.0 %) |
| · no print reaches the level — of rung-seconds | 2 620 991 (43.9 %) | 2 834 388 (44.9 %) | 1 533 063 (47.6 %) | 6 988 442 (45.1 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 1 540 (0.0 %) | 1 725 (0.0 %) | 994 (0.0 %) | 4 259 (0.0 %) |
| fill attempts | 1 540 | 1 725 | 994 | 4 259 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 485 (31.5 %) | 535 (31.0 %) | 338 (34.0 %) | 1 358 (31.9 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 1 055 (68.5 %) | 1 190 (69.0 %) | 656 (66.0 %) | 2 901 (68.1 %) |
| rungs dead after a gate refusal (H2) | 485 | 535 | 338 | 1 358 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 1 720 523 | 2 123 916 | 1 400 532 | 5 244 971 |
| filled rungs not re-armed (H5) — of fills | 1 055 (100.0 %) | 1 190 (100.0 %) | 656 (100.0 %) | 2 901 (100.0 %) |

### cell 1 `live-r2` — phase 0

| counter | October | November | December 1-18 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1 519 | 1 635 | 1 032 | 4 186 |
| · no armed second: the selector arms none — of calls | 3 (0.2 %) | 0 (0.0 %) | 3 (0.3 %) | 6 (0.1 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 13 (0.9 %) | 13 (0.8 %) | 9 (0.9 %) | 35 (0.8 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 1 (0.1 %) | 0 (0.0 %) | 1 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 9 390 892 | 10 165 823 | 6 182 210 | 25 738 925 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 9 041 563 (96.3 %) | 9 795 848 (96.4 %) | 5 991 608 (96.9 %) | 24 829 019 (96.5 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 65 376 (18.7 %) | 65 604 (17.7 %) | 35 498 (18.6 %) | 166 478 (18.3 %) |
| · left armed — of all selector seconds | 283 953 (3.0 %) | 304 371 (3.0 %) | 155 104 (2.5 %) | 743 428 (2.9 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 6 996 947 (74.5 %) | 7 612 428 (74.9 %) | 4 528 120 (73.2 %) | 19 137 495 (74.4 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 6 678 971 (95.5 %) | 7 277 811 (95.6 %) | 4 356 729 (96.2 %) | 18 313 511 (95.7 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 61 548 (19.4 %) | 61 828 (18.5 %) | 33 221 (19.4 %) | 156 597 (19.0 %) |
| · left armed — of selector seconds that hold a print | 256 428 (3.7 %) | 272 789 (3.6 %) | 138 170 (3.1 %) | 667 387 (3.5 %) |
| rung-seconds with a print (the lines below) | 4 910 237 | 5 250 602 | 2 658 795 | 12 819 634 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 2 712 580 (55.2 %) | 2 858 797 (54.4 %) | 1 378 031 (51.8 %) | 6 949 408 (54.2 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 61 (0.0 %) | 121 (0.0 %) | 51 (0.0 %) | 233 (0.0 %) |
| · no print reaches the level — of rung-seconds | 2 196 412 (44.7 %) | 2 390 363 (45.5 %) | 1 279 977 (48.1 %) | 5 866 752 (45.8 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 1 184 (0.0 %) | 1 321 (0.0 %) | 736 (0.0 %) | 3 241 (0.0 %) |
| fill attempts | 1 184 | 1 321 | 736 | 3 241 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 1 184 (100.0 %) | 1 321 (100.0 %) | 736 (100.0 %) | 3 241 (100.0 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5) — of fills | 1 184 (100.0 %) | 1 321 (100.0 %) | 736 (100.0 %) | 3 241 (100.0 %) |

### cell 2 `best-r2-w60` — phase 0

| counter | October | November | December 1-18 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1 519 | 1 635 | 1 032 | 4 186 |
| · no armed second: the selector arms none — of calls | 3 (0.2 %) | 0 (0.0 %) | 3 (0.3 %) | 6 (0.1 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 13 (0.9 %) | 13 (0.8 %) | 9 (0.9 %) | 35 (0.8 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 9 390 892 | 10 165 823 | 6 182 210 | 25 738 925 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 9 041 563 (96.3 %) | 9 795 848 (96.4 %) | 5 991 608 (96.9 %) | 24 829 019 (96.5 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 58 274 (16.7 %) | 57 805 (15.6 %) | 30 686 (16.1 %) | 146 765 (16.1 %) |
| · left armed — of all selector seconds | 291 055 (3.1 %) | 312 170 (3.1 %) | 159 916 (2.6 %) | 763 141 (3.0 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 6 996 947 (74.5 %) | 7 612 428 (74.9 %) | 4 528 120 (73.2 %) | 19 137 495 (74.4 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 6 678 971 (95.5 %) | 7 277 811 (95.6 %) | 4 356 729 (96.2 %) | 18 313 511 (95.7 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 56 043 (17.6 %) | 55 650 (16.6 %) | 29 370 (17.1 %) | 141 063 (17.1 %) |
| · left armed — of selector seconds that hold a print | 261 933 (3.7 %) | 278 967 (3.7 %) | 142 021 (3.1 %) | 682 921 (3.6 %) |
| rung-seconds with a print (the lines below) | 4 995 032 | 5 410 318 | 2 751 987 | 13 157 337 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 2 080 992 (41.7 %) | 2 394 245 (44.3 %) | 1 126 977 (41.0 %) | 5 602 214 (42.6 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 32 (0.0 %) | 67 (0.0 %) | 58 (0.0 %) | 157 (0.0 %) |
| · no print reaches the level — of rung-seconds | 2 912 742 (58.3 %) | 3 014 981 (55.7 %) | 1 624 249 (59.0 %) | 7 551 972 (57.4 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 1 266 (0.0 %) | 1 025 (0.0 %) | 703 (0.0 %) | 2 994 (0.0 %) |
| fill attempts | 1 266 | 1 025 | 703 | 2 994 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 1 266 (100.0 %) | 1 025 (100.0 %) | 703 (100.0 %) | 2 994 (100.0 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5) — of fills | 1 266 (100.0 %) | 1 025 (100.0 %) | 703 (100.0 %) | 2 994 (100.0 %) |

