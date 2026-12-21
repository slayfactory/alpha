# TK-1125 MACD exit, stage B (live ledger) on the two host books — tables of the registered grid, no verdict (21.12.2026)

Owner words: «давай внедрять выход по макди … 0.25 … дефолт 2 39 15 … перебор … по виду гистограммы» · «попробовать разные варианты с новым приколом с макди» · «везде ли так. надо проверять».

Registered: Chronicle **L-1058** (amendment to PS-1432, linked L-1049, L-1055, TK-1125), recorded before any grid row; text `kb/task/TK-1125/macd-exit/prereg-draft.md` (turbo-critic FIX P1 – P6 applied; the second reading is `docs/research/reviews/tk1125-turbo-critic-2026-12-21-macd-prereg.md`). Tune months only (Oct 1 – 31, Nov 1 – 30, Dec 1 – 18 2026); Feb – Jul are not read.

**What this file is.** Stage B of the registered grid: the same exit cells as in § 2 – 3 of the entry, each run as a LIVE book (a signal exit frees the slot, so the book takes other entries), on both host books (H-J = run J's best by S; H-H = run H's best, the smoke host), 4 phases with the bucket offset paired (`mo` 0 / 62 / 125 / 187 ms), 385 rows a pass (OFF + 352 MACD cells + 32 baselines), 8 passes. Every number is written by `alpha-wickentry retune macd-tables` (Rust) from the driver's `book.tsv` / `coin3.tsv` / `fills.tsv`; `tools/p42/tk1125/macd_md.py` only formats.

**What this file is not.** Stage A (frozen entries, option `mh`, not built) did not run, so there is no paired Z, no X-a, X-b (re-deal), X-c, X-d, X-e, X-g, no offset table, no cost rows, no L4 / L5 / M1 – M4 shape columns, and **no word of the read rule is given**: every word needs X-a, so the words column reads «not read: stage A missing» for every cell. What it prints is what stage B alone can say: money, the reject bars (a), (e), (p), the labels (b), (c), (d), (h), X-f (net at or above the host's OFF net in each of Oct, Nov, Dec at the median phase), S and S_own, and the split of the lots against the host's OFF book. A stage-B net mixes the exit with slot turnover (entry § 6): the split in `.5` is there so that it is never read as exit skill. The «% of OFF» column is the money beside every row (entry § 5, P2).

**Counter line (the unit is named, P6).** New in this file: 384 cells a host × 2 hosts = 768 base strings, stage B only (stage A would add the offset and cost rows); selection count: best of 352 exit cells on one host (12 pre-named), 2 hosts, 4 phases with paired bucket offsets, after 48 133 prior base strings and ≥ 41 078 looks on one trade, 3 tune months, 0 untuned days, both hosts picked from the same three months.

Medians are over the 4 phases (the mean of the two middle ones); months are the book's blocks by exit day (the reducer's rule of run J); the band is the largest minus the smallest 3-month net over the 4 phases; a cell's labels are letters of L-1049: b = fewer than 100 positions per 30 days in some block, c = net without the 3 best coins below 0, d = end-of-tape exits above 5 % of fills or 10 % of |net|, h = net per 1 000 $ of mean open notional below 0.9 × the host's OFF; «rejected by» letters are the bars (a) a tune block below zero in some phase, (e) peak open above D0 = 10 000 $, (p) a phase without rows. The 12 pre-named cells are the default 2 / 39 / 15 × {R, G, T} × 2 modes × 2 readings; m1 = the MACD exit replaces the take (the record's X), m2 = the earlier print of the MACD exit and the take (the record's W); closed = decision at the bar end, intra = every print.


## H-J: run J's best by S (edge:36 of run I; E6 0.25)
**Gates** (`gates-H-J.txt`):

```
pass H-J-p0: book rows 1155 (cells x blocks), cells with lots 385
pass H-J-p250: book rows 1155 (cells x blocks), cells with lots 385
pass H-J-p500: book rows 1155 (cells x blocks), cells with lots 385
pass H-J-p750: book rows 1155 (cells x blocks), cells with lots 385
OFF H-J: S 41.8515 S_own 52.3143 peak open 8000 net median-phase 13433.10 (months 4831.06 / 4457.35 / 4068.74)
S_ref 41.8515 S_here 41.8515 equal_to_4_digits true
ref_equal 12 of 12 (phase x block rows of run J cell 0: net, positions, lots, fp_all)
lots_vs_book_max_abs_diff_usd 0.000000
distinct_fill_sets_phase0 375 of 385 cells (fp_in), distinct_books 377 (fp_all)
```
**Passes** (rows = OFF + 384; wall model 36 + 0.75 x 385 = 325 s a pass, stop rule 650 s):

```
H-J-p0 rows=385 cores=8 load_at_start=3.93 4.96 5.43 waited_for_lock_s=0 | rc=0 wall_s=326 wall_per_row_s=0.847 load_at_end=10.46 8.58 6.86 fills_bytes=478290985 dir_bytes=1119052678 | rss_peak_gb=4.592552185058594
H-J-p250 rows=385 cores=8 load_at_start=10.46 8.58 6.86 waited_for_lock_s=0 | rc=0 wall_s=329 wall_per_row_s=0.855 load_at_end=8.40 9.02 7.63 fills_bytes=486564862 dir_bytes=1142878424 | rss_peak_gb=4.694793701171875
H-J-p500 rows=385 cores=8 load_at_start=14.32 13.32 10.57 waited_for_lock_s=574 | rc=0 wall_s=435 wall_per_row_s=1.130 load_at_end=10.61 12.15 11.11 fills_bytes=512477069 dir_bytes=1195768430 | rss_peak_gb=4.551933288574219
H-J-p750 rows=385 cores=8 load_at_start=12.25 12.22 11.29 waited_for_lock_s=142 | rc=0 wall_s=340 wall_per_row_s=0.883 load_at_end=7.13 10.34 10.91 fills_bytes=507432712 dir_bytes=1186295959 | rss_peak_gb=4.809368133544922
```
**Counts** (`summary-H-J.tsv`; exit cells = the MACD cells, medians over the 4 phases):

| scope | exit cells | net >= OFF | X-f | rejected (a) | rejected (e) | best % of OFF | median % of OFF | best baseline | its net $ | exit cells above it | best exit cell | its net $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| all (baseline = the best of both modes) | 352 | 0 | 0 | 290 | 0 | 45.7 | 19.4 | target 2 % m1 | 14 180 | 0 | T m1 closed 6/52/21 | 6 136 |
| mode 1: macd only | 176 | 0 | 0 | 140 | 0 | 45.7 | 19.1 | target 2 % m1 | 14 180 | 0 | T m1 closed 6/52/21 | 6 136 |
| mode 2: macd or take | 176 | 0 | 0 | 150 | 0 | 43.5 | 19.7 | target 2 % m2 | 12 171 | 0 | T m2 closed 6/39/21 | 5 842 |

### H-J.1 The host's OFF row and the 12 pre-named cells (the default 2 / 39 / 15; the owner's setting)
| cell | net $ | % of OFF | vs OFF $ | vs best baseline of its mode $ | $ / position | positions | lots | Oct $ | Nov $ | Dec $ | band $ | S | S_own | rejected by | labels | X-f |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| OFF (the host's own exit) | 13 433 | 100.0 | 0 | n/a | 8.66 | 1 557 | 4 054 | 4 831 | 4 457 | 4 069 | 2 216 | 41.85 | 52.31 | - | d | yes |
| G m1 closed 2/39/15 | 9 | 0.1 | -13 424 | -14 171 | 0.01 | 2 960 | 6 649 | 207 | -548 | 387 | 2 903 | -12.11 | -22.02 | rej a | c | no |
| G m1 intra 2/39/15 | -9 024 | -67.2 | -22 457 | -23 204 | -2.00 | 4 476 | 9 842 | -3 403 | -4 201 | -1 255 | 7 207 | -58.45 | -106.27 | rej a | ch | no |
| G m2 closed 2/39/15 | 425 | 3.2 | -13 008 | -11 746 | 0.15 | 2 926 | 6 492 | 491 | -452 | 403 | 2 576 | -10.13 | -18.41 | rej a | c | no |
| G m2 intra 2/39/15 | -7 976 | -59.4 | -21 409 | -20 147 | -1.83 | 4 342 | 9 448 | -2 920 | -3 811 | -1 233 | 6 647 | -53.19 | -96.70 | rej a | ch | no |
| R m1 closed 2/39/15 | 2 517 | 18.7 | -10 916 | -11 663 | 1.13 | 2 234 | 5 228 | 1 003 | 105 | 1 453 | 939 | -3.00 | -5.46 | rej a | - | no |
| R m1 intra 2/39/15 | 2 599 | 19.4 | -10 834 | -11 581 | 1.15 | 2 280 | 5 326 | 912 | 243 | 1 525 | 828 | 0.03 | 0.05 | rej a | - | no |
| R m2 closed 2/39/15 | 2 537 | 18.9 | -10 896 | -9 634 | 1.12 | 2 268 | 5 166 | 1 325 | 21 | 1 169 | 1 048 | -3.14 | -5.71 | rej a | - | no |
| R m2 intra 2/39/15 | 2 624 | 19.5 | -10 809 | -9 547 | 1.14 | 2 312 | 5 258 | 1 293 | 164 | 1 236 | 681 | -0.43 | -0.78 | rej a | - | no |
| T m1 closed 2/39/15 | 2 863 | 21.3 | -10 570 | -11 317 | 1.30 | 2 196 | 5 194 | 307 | 245 | 1 981 | 1 779 | -1.76 | -2.52 | rej a | - | no |
| T m1 intra 2/39/15 | 2 836 | 21.1 | -10 597 | -11 344 | 1.25 | 2 274 | 5 320 | 847 | 233 | 1 836 | 1 462 | -1.95 | -3.55 | rej a | - | no |
| T m2 closed 2/39/15 | 2 815 | 21.0 | -10 618 | -9 356 | 1.26 | 2 232 | 5 134 | 794 | 38 | 1 691 | 1 124 | -5.58 | -7.98 | rej a | - | no |
| T m2 intra 2/39/15 | 2 954 | 22.0 | -10 479 | -9 217 | 1.28 | 2 306 | 5 252 | 1 236 | 88 | 1 693 | 1 668 | -3.32 | -6.03 | rej a | - | no |

### H-J.2 Baselines, 32 cells (every one in both modes)
| cell | net $ | % of OFF | vs OFF $ | vs best baseline of its mode $ | $ / position | positions | lots | Oct $ | Nov $ | Dec $ | band $ | S | S_own | rejected by | labels | X-f |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| OFF (the host's own exit) | 13 433 | 100.0 | 0 | n/a | 8.66 | 1 557 | 4 054 | 4 831 | 4 457 | 4 069 | 2 216 | 41.85 | 52.31 | - | d | yes |
| target 2 % m1 | 14 180 | 105.6 | 747 | 0 | 9.03 | 1 578 | 4 447 | 7 577 | 5 484 | 1 770 | 2 031 | 14.45 | 20.65 | - | dh | no |
| target 1 % m1 | 12 942 | 96.3 | -491 | -1 238 | 7.05 | 1 857 | 5 430 | 6 964 | 4 932 | 1 972 | 2 740 | 16.09 | 24.76 | - | d | no |
| target 2 % m2 | 12 171 | 90.6 | -1 262 | 0 | 7.21 | 1 699 | 4 498 | 4 993 | 4 336 | 2 785 | 760 | 36.68 | 52.41 | - | d | no |
| target 1 % m2 | 12 144 | 90.4 | -1 289 | -27 | 6.29 | 1 932 | 5 398 | 5 338 | 4 119 | 2 529 | 3 136 | 29.44 | 45.29 | - | d | no |
| timer k=240 m1 | 10 605 | 78.9 | -2 828 | -3 575 | 5.81 | 1 806 | 4 537 | 6 194 | 2 556 | 1 871 | 1 754 | 24.04 | 30.05 | - | - | no |
| target 0.5 % m1 | 10 408 | 77.5 | -3 025 | -3 772 | 4.63 | 2 249 | 6 858 | 5 317 | 4 075 | 1 603 | 2 972 | 9.55 | 15.92 | rej a | d | no |
| timer k=240 m2 | 10 327 | 76.9 | -3 106 | -1 844 | 5.55 | 1 876 | 4 524 | 5 834 | 2 172 | 2 276 | 1 032 | 17.97 | 22.47 | - | - | no |
| target 0.5 % m2 | 10 002 | 74.5 | -3 431 | -2 169 | 4.35 | 2 298 | 6 751 | 4 340 | 3 569 | 1 934 | 2 514 | 19.22 | 32.04 | - | d | no |
| timer k=120 m1 | 8 514 | 63.4 | -4 919 | -5 666 | 4.48 | 1 878 | 4 664 | 4 050 | 1 808 | 2 621 | 1 276 | 15.07 | 18.84 | - | - | no |
| timer k=120 m2 | 7 620 | 56.7 | -5 813 | -4 551 | 3.92 | 1 938 | 4 640 | 3 569 | 1 352 | 2 626 | 423 | 8.25 | 10.31 | - | - | no |
| timer k=40 m2 | 6 879 | 51.2 | -6 554 | -5 292 | 3.32 | 2 071 | 4 872 | 2 548 | 1 539 | 2 732 | 166 | 12.51 | 15.63 | - | - | no |
| timer k=40 m1 | 6 562 | 48.9 | -6 871 | -7 618 | 3.22 | 2 022 | 4 912 | 2 192 | 1 790 | 2 380 | 613 | 15.41 | 19.27 | - | - | no |
| first lower close m1 | 4 213 | 31.4 | -9 220 | -9 967 | 1.71 | 2 502 | 5 892 | 1 491 | 1 276 | 1 469 | 1 561 | 7.13 | 12.96 | - | d | no |
| timer k=20 m2 | 3 198 | 23.8 | -10 235 | -8 973 | 1.47 | 2 166 | 5 046 | 1 131 | 332 | 1 599 | 537 | 0.76 | 1.02 | - | - | no |
| first lower close m2 | 3 155 | 23.5 | -10 278 | -9 016 | 1.27 | 2 500 | 5 774 | 825 | 1 188 | 1 280 | 1 423 | 4.74 | 8.62 | - | d | no |
| timer k=20 m1 | 3 141 | 23.4 | -10 292 | -11 039 | 1.48 | 2 126 | 5 096 | 671 | 520 | 1 802 | 815 | 2.07 | 2.76 | - | - | no |
| timer k=10 m1 | 2 566 | 19.1 | -10 867 | -11 614 | 1.15 | 2 236 | 5 276 | 1 164 | 219 | 1 575 | 914 | -2.08 | -3.79 | rej a | - | no |
| timer k=10 m2 | 2 558 | 19.0 | -10 876 | -9 613 | 1.13 | 2 270 | 5 210 | 1 530 | 138 | 1 256 | 863 | -2.02 | -3.68 | rej a | - | no |
| timer k=6 m2 | 2 228 | 16.6 | -11 205 | -9 943 | 0.95 | 2 356 | 5 338 | 1 101 | 341 | 960 | 583 | 1.45 | 2.63 | - | - | no |
| timer k=6 m1 | 2 128 | 15.8 | -11 305 | -12 052 | 0.92 | 2 327 | 5 412 | 816 | 342 | 1 149 | 568 | 0.73 | 1.33 | - | - | no |
| timer k=3 m2 | 2 043 | 15.2 | -11 390 | -10 128 | 0.83 | 2 512 | 5 702 | 936 | 220 | 940 | 2 406 | -3.77 | -6.86 | rej a | c | no |
| timer k=3 m1 | 1 658 | 12.3 | -11 775 | -12 522 | 0.68 | 2 506 | 5 811 | 666 | 188 | 855 | 2 575 | -5.00 | -9.09 | rej a | c | no |
| timer k=4 m2 | 1 568 | 11.7 | -11 865 | -10 603 | 0.65 | 2 406 | 5 434 | 732 | 176 | 983 | 966 | -0.14 | -0.26 | rej a | - | no |
| timer k=8 m2 | 1 548 | 11.5 | -11 885 | -10 623 | 0.68 | 2 297 | 5 255 | 828 | -129 | 986 | 425 | -3.12 | -5.67 | rej a | - | no |
| timer k=8 m1 | 1 481 | 11.0 | -11 952 | -12 699 | 0.66 | 2 266 | 5 324 | 490 | -126 | 1 202 | 509 | -3.49 | -6.34 | rej a | - | no |
| timer k=4 m1 | 1 290 | 9.6 | -12 143 | -12 890 | 0.54 | 2 386 | 5 520 | 397 | 142 | 874 | 1 167 | -1.15 | -2.08 | rej a | - | no |
| timer k=2 m2 | 64 | 0.5 | -13 369 | -12 107 | 0.02 | 2 735 | 6 266 | 203 | -469 | 520 | 3 515 | -12.41 | -22.57 | rej a | c | no |
| timer k=2 m1 | -495 | -3.7 | -13 928 | -14 675 | -0.18 | 2 743 | 6 411 | -218 | -588 | 294 | 3 881 | -15.08 | -27.42 | rej a | ch | no |
| timer k=1 m2 | -1 955 | -14.6 | -15 388 | -14 126 | -0.62 | 3 114 | 7 140 | -438 | -1 403 | -114 | 4 563 | -25.58 | -46.50 | rej a | ch | no |
| timer k=1 m1 | -2 614 | -19.5 | -16 047 | -16 794 | -0.82 | 3 166 | 7 351 | -801 | -1 556 | -257 | 4 937 | -28.07 | -51.04 | rej a | ch | no |
| timer k=0 m2 | -11 026 | -82.1 | -24 459 | -23 197 | -2.35 | 4 668 | 10 158 | -4 006 | -5 075 | -1 860 | 7 462 | -68.06 | -123.75 | rej a | ch | no |
| timer k=0 m1 | -12 391 | -92.2 | -25 824 | -26 571 | -2.56 | 4 819 | 10 600 | -4 546 | -5 522 | -2 036 | 8 229 | -74.27 | -135.04 | rej a | ch | no |

### H-J.2b The best baseline of each family and mode (by net; the timer is the baseline the owner's brief names, with the first lower close and the fixed target)
| cell | net $ | % of OFF | vs OFF $ | vs best baseline of its mode $ | $ / position | positions | lots | Oct $ | Nov $ | Dec $ | band $ | S | S_own | rejected by | labels | X-f |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| OFF (the host's own exit) | 13 433 | 100.0 | 0 | n/a | 8.66 | 1 557 | 4 054 | 4 831 | 4 457 | 4 069 | 2 216 | 41.85 | 52.31 | - | d | yes |
| timer k=240 m1 | 10 605 | 78.9 | -2 828 | -3 575 | 5.81 | 1 806 | 4 537 | 6 194 | 2 556 | 1 871 | 1 754 | 24.04 | 30.05 | - | - | no |
| timer k=240 m2 | 10 327 | 76.9 | -3 106 | -1 844 | 5.55 | 1 876 | 4 524 | 5 834 | 2 172 | 2 276 | 1 032 | 17.97 | 22.47 | - | - | no |
| first lower close m1 | 4 213 | 31.4 | -9 220 | -9 967 | 1.71 | 2 502 | 5 892 | 1 491 | 1 276 | 1 469 | 1 561 | 7.13 | 12.96 | - | d | no |
| first lower close m2 | 3 155 | 23.5 | -10 278 | -9 016 | 1.27 | 2 500 | 5 774 | 825 | 1 188 | 1 280 | 1 423 | 4.74 | 8.62 | - | d | no |
| target 2 % m1 | 14 180 | 105.6 | 747 | 0 | 9.03 | 1 578 | 4 447 | 7 577 | 5 484 | 1 770 | 2 031 | 14.45 | 20.65 | - | dh | no |
| target 2 % m2 | 12 171 | 90.6 | -1 262 | 0 | 7.21 | 1 699 | 4 498 | 4 993 | 4 336 | 2 785 | 760 | 36.68 | 52.41 | - | d | no |

### H-J.3 The 10 exit cells with the largest net and the 5 with the smallest (by money; best of 352, never a winner: no stage A, no re-deal)
| cell | net $ | % of OFF | vs OFF $ | vs best baseline of its mode $ | $ / position | positions | lots | Oct $ | Nov $ | Dec $ | band $ | S | S_own | rejected by | labels | X-f |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| OFF (the host's own exit) | 13 433 | 100.0 | 0 | n/a | 8.66 | 1 557 | 4 054 | 4 831 | 4 457 | 4 069 | 2 216 | 41.85 | 52.31 | - | d | yes |
| T m1 closed 6/52/21 | 6 136 | 45.7 | -7 297 | -8 044 | 2.93 | 2 117 | 5 072 | 2 428 | 1 705 | 2 165 | 976 | 11.26 | 14.07 | - | - | no |
| T m1 closed 6/39/21 | 6 022 | 44.8 | -7 411 | -8 158 | 2.85 | 2 128 | 5 086 | 2 458 | 1 517 | 2 108 | 902 | 12.97 | 17.29 | - | - | no |
| T m2 closed 6/39/21 | 5 842 | 43.5 | -7 591 | -6 329 | 2.73 | 2 167 | 5 034 | 2 887 | 1 229 | 1 806 | 1 346 | 9.55 | 12.73 | - | - | no |
| T m2 closed 6/52/21 | 5 811 | 43.3 | -7 622 | -6 360 | 2.72 | 2 157 | 5 020 | 2 789 | 1 411 | 1 861 | 1 420 | 11.84 | 14.80 | - | - | no |
| T m1 closed 6/26/21 | 5 708 | 42.5 | -7 725 | -8 472 | 2.65 | 2 141 | 5 113 | 2 195 | 1 185 | 2 223 | 942 | 9.04 | 12.91 | - | - | no |
| T m1 closed 6/52/15 | 5 671 | 42.2 | -7 762 | -8 509 | 2.64 | 2 136 | 5 099 | 2 004 | 1 081 | 2 213 | 1 376 | 8.91 | 11.89 | - | - | no |
| T m1 closed 6/39/15 | 5 367 | 40.0 | -8 066 | -8 813 | 2.50 | 2 142 | 5 112 | 2 048 | 1 220 | 2 220 | 1 148 | 8.79 | 12.55 | - | - | no |
| T m2 closed 6/52/15 | 5 267 | 39.2 | -8 166 | -6 904 | 2.42 | 2 174 | 5 046 | 2 462 | 824 | 1 910 | 1 396 | 3.62 | 4.83 | - | - | no |
| T m2 closed 6/26/21 | 5 253 | 39.1 | -8 180 | -6 918 | 2.40 | 2 180 | 5 058 | 2 520 | 930 | 1 910 | 705 | 6.62 | 9.46 | - | - | no |
| T m1 closed 3/52/21 | 5 082 | 37.8 | -8 351 | -9 098 | 2.35 | 2 148 | 5 110 | 1 566 | 1 041 | 2 186 | 1 930 | 7.13 | 10.19 | - | - | no |
| G m1 intra 2/26/15 | -9 675 | -72.0 | -23 108 | -23 855 | -2.12 | 4 539 | 9 999 | -3 609 | -4 420 | -1 357 | 7 455 | -61.84 | -112.44 | rej a | ch | no |
| G m2 intra 2/26/9 | -9 828 | -73.2 | -23 261 | -21 999 | -2.18 | 4 498 | 9 840 | -3 716 | -4 563 | -1 549 | 7 406 | -62.52 | -113.67 | rej a | ch | no |
| G m1 intra 2/52/9 | -10 374 | -77.2 | -23 807 | -24 554 | -2.24 | 4 606 | 10 160 | -4 035 | -4 748 | -1 436 | 7 912 | -65.78 | -119.61 | rej a | ch | no |
| G m1 intra 2/39/9 | -10 525 | -78.3 | -23 958 | -24 705 | -2.27 | 4 620 | 10 202 | -4 148 | -4 829 | -1 449 | 8 046 | -67.00 | -121.81 | rej a | ch | no |
| G m1 intra 2/26/9 | -11 043 | -82.2 | -24 476 | -25 223 | -2.37 | 4 642 | 10 268 | -4 299 | -5 007 | -1 603 | 8 212 | -68.78 | -125.06 | rej a | ch | no |

### H-J.4 By level (exit cells; the periods over the 324 lattice cells, rule / mode / reading over every MACD cell): share of the host's OFF net, median phase
| axis | level | cells | median % of OFF | lowest | highest | rejected (a) | X-f |
|---|---|---|---|---|---|---|---|
| rule | G | 112 | 1.2 | -82.2 | 22.2 | 107 | 0 |
| rule | GT | 4 | -30.1 | -67.7 | 2.6 | 4 | 0 |
| rule | R | 112 | 19.4 | 16.2 | 26.0 | 106 | 0 |
| rule | RG | 4 | -30.9 | -69.7 | 2.4 | 4 | 0 |
| rule | RGT | 4 | -30.9 | -69.7 | 2.4 | 4 | 0 |
| rule | RT | 4 | 19.1 | 18.7 | 19.5 | 4 | 0 |
| rule | T | 112 | 26.1 | 19.7 | 45.7 | 61 | 0 |
| mode | 1 | 176 | 19.1 | -82.2 | 45.7 | 140 | 0 |
| mode | 2 | 176 | 19.7 | -73.2 | 43.5 | 150 | 0 |
| reading | 0 | 176 | 19.0 | -3.6 | 45.7 | 139 | 0 |
| reading | 1 | 176 | 19.9 | -82.2 | 31.1 | 151 | 0 |
| fast | 2 | 108 | 18.9 | -82.2 | 33.3 | 99 | 0 |
| fast | 3 | 108 | 19.1 | -59.5 | 37.8 | 93 | 0 |
| fast | 6 | 108 | 21.4 | -27.1 | 45.7 | 75 | 0 |
| slow | 26 | 108 | 18.9 | -82.2 | 42.5 | 88 | 0 |
| slow | 39 | 108 | 19.8 | -78.3 | 44.8 | 91 | 0 |
| slow | 52 | 108 | 20.0 | -77.2 | 45.7 | 88 | 0 |
| sig | 15 | 108 | 19.5 | -72.0 | 42.2 | 96 | 0 |
| sig | 21 | 108 | 20.7 | -64.8 | 45.7 | 83 | 0 |
| sig | 9 | 108 | 18.1 | -82.2 | 35.1 | 88 | 0 |

### H-J.5 What changed: the lots against the host's OFF row of the same phase (stage B live ledger; median over the 4 phases)
Common = the same coin, side, entry print and rung as in the OFF book; new = taken now, not in OFF; lost = in OFF, not taken now. «Effect on common» = the cell's $ on the common lots minus OFF's $ on them (the exit's own effect on lots both books took; not stage A's Z, which also covers the lots the live book lost). Slot turnover is not exit skill.

| cell | common lots | effect on common $ | new lots | new $ | new $ / lot | lost lots | lost (OFF's $) | same fill set as OFF |
|---|---|---|---|---|---|---|---|---|
| G m1 closed 2/39/15 | 4 008 | -11 302 | 2 638 | -2 210 | -0.83 | 50 | 119 | no |
| G m1 intra 2/39/15 | 4 011 | -12 256 | 5 830 | -10 322 | -1.76 | 48 | 114 | no |
| G m2 closed 2/39/15 | 4 053 | -11 031 | 2 434 | -2 133 | -0.87 | 2 | 35 | no |
| G m2 intra 2/39/15 | 4 052 | -12 094 | 5 391 | -9 463 | -1.75 | 4 | 41 | no |
| R m1 closed 2/39/15 | 4 006 | -10 819 | 1 222 | -60 | -0.05 | 52 | 148 | no |
| R m1 intra 2/39/15 | 4 006 | -10 944 | 1 320 | -43 | -0.03 | 52 | 127 | no |
| R m2 closed 2/39/15 | 4 054 | -10 841 | 1 112 | -157 | -0.14 | 2 | 50 | no |
| R m2 intra 2/39/15 | 4 053 | -10 840 | 1 205 | -121 | -0.10 | 2 | 35 | no |
| T m1 closed 2/39/15 | 4 006 | -10 402 | 1 188 | -50 | -0.05 | 52 | 148 | no |
| T m1 intra 2/39/15 | 4 006 | -10 544 | 1 314 | -69 | -0.04 | 52 | 127 | no |
| T m2 closed 2/39/15 | 4 054 | -10 332 | 1 081 | -286 | -0.26 | 2 | 50 | no |
| T m2 intra 2/39/15 | 4 053 | -10 554 | 1 200 | -192 | -0.15 | 2 | 35 | no |
| T m1 closed 6/52/21 | 4 006 | -8 084 | 1 066 | 994 | 0.93 | 52 | 141 | no |
| T m1 closed 6/39/21 | 4 006 | -8 297 | 1 080 | 1 021 | 0.96 | 52 | 141 | no |
| T m2 closed 6/39/21 | 4 054 | -8 392 | 980 | 704 | 0.73 | 2 | 34 | no |
| T m2 closed 6/52/21 | 4 054 | -8 271 | 966 | 535 | 0.57 | 2 | 34 | no |
| T m1 closed 6/26/21 | 4 006 | -8 710 | 1 108 | 1 098 | 0.96 | 52 | 148 | no |

### H-J.6 Lots by exit kind and by side (median phase; $ in brackets)
| cell | take | end of tape | netted | signal / timer / target | long | short |
|---|---|---|---|---|---|---|
| OFF (the host's own exit) | 3 707 (17 553) | 142 (-3 664) | 197 (-477) | 0 (0) | 1 982 (7 975) | 2 068 (5 643) |
| G m1 closed 2/39/15 | 0 (0) | 0 (0) | 0 (0) | 6 646 (-43) | 3 072 (449) | 3 594 (-529) |
| G m1 intra 2/39/15 | 0 (0) | 0 (0) | 0 (0) | 9 840 (-9 076) | 4 465 (-3 407) | 5 378 (-5 618) |
| G m2 closed 2/39/15 | 288 (669) | 0 (0) | 0 (0) | 6 198 (-244) | 2 962 (718) | 3 543 (-377) |
| G m2 intra 2/39/15 | 274 (619) | 0 (0) | 0 (0) | 9 168 (-8 595) | 4 204 (-2 708) | 5 244 (-5 171) |
| R m1 closed 2/39/15 | 0 (0) | 0 (0) | 0 (0) | 5 228 (2 485) | 2 488 (2 001) | 2 742 (776) |
| R m1 intra 2/39/15 | 0 (0) | 0 (0) | 0 (0) | 5 326 (2 599) | 2 529 (1 964) | 2 799 (756) |
| R m2 closed 2/39/15 | 308 (750) | 0 (0) | 0 (0) | 4 858 (1 787) | 2 434 (1 931) | 2 731 (874) |
| R m2 intra 2/39/15 | 300 (696) | 0 (0) | 0 (0) | 4 958 (1 928) | 2 466 (2 004) | 2 786 (884) |
| T m1 closed 2/39/15 | 0 (0) | 0 (0) | 7 (131) | 5 190 (2 811) | 2 474 (2 897) | 2 721 (-75) |
| T m1 intra 2/39/15 | 0 (0) | 0 (0) | 1 (20) | 5 319 (2 784) | 2 527 (2 443) | 2 796 (599) |
| T m2 closed 2/39/15 | 395 (2 004) | 0 (0) | 2 (33) | 4 740 (859) | 2 422 (2 893) | 2 712 (-58) |
| T m2 intra 2/39/15 | 324 (1 245) | 0 (0) | 0 (0) | 4 928 (1 633) | 2 464 (2 455) | 2 783 (742) |
| T m1 closed 6/52/21 | 0 (0) | 0 (0) | 8 (149) | 5 066 (6 039) | 2 422 (4 124) | 2 652 (1 800) |
| T m1 closed 6/39/21 | 0 (0) | 0 (0) | 8 (149) | 5 080 (5 889) | 2 428 (4 132) | 2 658 (1 788) |
| T m2 closed 6/39/21 | 437 (2 596) | 0 (0) | 3 (54) | 4 594 (3 193) | 2 382 (3 780) | 2 651 (1 728) |
| T m2 closed 6/52/21 | 445 (2 642) | 0 (0) | 3 (54) | 4 574 (3 085) | 2 376 (3 759) | 2 644 (1 742) |
| T m1 closed 6/26/21 | 0 (0) | 0 (0) | 8 (149) | 5 106 (5 575) | 2 440 (4 197) | 2 680 (1 645) |

### H-J.7 By phase and month: net $ at each of the 4 phases (bucket offset paired) and in each month at the median phase
| cell | p0 | p250 | p500 | p750 | band $ | Oct $ | Nov $ | Dec $ |
|---|---|---|---|---|---|---|---|---|
| OFF (the host's own exit) | 15 338 | 13 122 | 13 583 | 13 283 | 2 216 | 4 831 | 4 457 | 4 069 |
| G m1 closed 2/39/15 | 445 | 1 240 | -427 | -1 662 | 2 903 | 207 | -548 | 387 |
| G m1 intra 2/39/15 | -7 233 | -5 665 | -10 816 | -12 872 | 7 207 | -3 403 | -4 201 | -1 255 |
| G m2 closed 2/39/15 | 745 | 1 498 | 105 | -1 078 | 2 576 | 491 | -452 | 403 |
| G m2 intra 2/39/15 | -6 707 | -4 946 | -9 246 | -11 593 | 6 647 | -2 920 | -3 811 | -1 233 |
| R m1 closed 2/39/15 | 2 674 | 3 197 | 2 361 | 2 259 | 939 | 1 003 | 105 | 1 453 |
| R m1 intra 2/39/15 | 2 820 | 2 932 | 2 104 | 2 379 | 828 | 912 | 243 | 1 525 |
| R m2 closed 2/39/15 | 2 645 | 3 225 | 2 429 | 2 177 | 1 048 | 1 325 | 21 | 1 169 |
| R m2 intra 2/39/15 | 2 850 | 3 009 | 2 397 | 2 327 | 681 | 1 293 | 164 | 1 236 |
| T m1 closed 2/39/15 | 1 893 | 3 672 | 3 096 | 2 630 | 1 779 | 307 | 245 | 1 981 |
| T m1 intra 2/39/15 | 2 742 | 3 601 | 2 930 | 2 139 | 1 462 | 847 | 233 | 1 836 |
| T m2 closed 2/39/15 | 2 092 | 3 216 | 3 161 | 2 469 | 1 124 | 794 | 38 | 1 691 |
| T m2 intra 2/39/15 | 3 050 | 3 749 | 2 857 | 2 080 | 1 668 | 1 236 | 88 | 1 693 |
| T m1 closed 6/52/21 | 5 964 | 5 723 | 6 699 | 6 308 | 976 | 2 428 | 1 705 | 2 165 |
| T m1 closed 6/39/21 | 5 670 | 5 743 | 6 572 | 6 302 | 902 | 2 458 | 1 517 | 2 108 |
| T m2 closed 6/39/21 | 5 608 | 5 090 | 6 436 | 6 077 | 1 346 | 2 887 | 1 229 | 1 806 |
| T m2 closed 6/52/21 | 5 669 | 5 137 | 6 557 | 5 953 | 1 420 | 2 789 | 1 411 | 1 861 |
| T m1 closed 6/26/21 | 5 126 | 5 846 | 6 068 | 5 571 | 942 | 2 195 | 1 185 | 2 223 |
| timer k=240 m1 | 9 679 | 10 877 | 10 333 | 11 434 | 1 754 | 6 194 | 2 556 | 1 871 |
| timer k=240 m2 | 10 339 | 10 704 | 9 673 | 10 314 | 1 032 | 5 834 | 2 172 | 2 276 |
| first lower close m1 | 3 648 | 4 779 | 4 831 | 3 270 | 1 561 | 1 491 | 1 276 | 1 469 |
| first lower close m2 | 3 147 | 3 798 | 3 163 | 2 376 | 1 423 | 825 | 1 188 | 1 280 |
| target 2 % m1 | 13 609 | 12 953 | 14 984 | 14 751 | 2 031 | 7 577 | 5 484 | 1 770 |
| target 2 % m2 | 11 670 | 12 285 | 12 431 | 12 057 | 760 | 4 993 | 4 336 | 2 785 |

## H-H: run H's best (E6 0.5; the smoke host)
**Gates** (`gates-H-H.txt`):

```
pass H-H-p0: book rows 1155 (cells x blocks), cells with lots 385
pass H-H-p250: book rows 1155 (cells x blocks), cells with lots 385
pass H-H-p500: book rows 1155 (cells x blocks), cells with lots 385
pass H-H-p750: book rows 1155 (cells x blocks), cells with lots 385
OFF H-H: S 29.0108 S_own 58.0217 peak open 5000 net median-phase 9853.37 (months 4081.75 / 3096.55 / 2343.09)
S_ref 29.0108 S_here 29.0108 equal_to_4_digits true
ref_equal 12 of 12 (phase x block rows of run J cell 32: net, positions, lots, fp_all)
lots_vs_book_max_abs_diff_usd 0.000000
distinct_fill_sets_phase0 307 of 385 cells (fp_in), distinct_books 377 (fp_all)
```
**Passes** (rows = OFF + 384; wall model 36 + 0.75 x 385 = 325 s a pass, stop rule 650 s):

```
H-H-p0 rows=385 cores=8 load_at_start=7.04 9.09 10.32 waited_for_lock_s=203 | rc=0 wall_s=139 wall_per_row_s=0.361 load_at_end=5.74 7.92 9.72 fills_bytes=165307948 dir_bytes=403312847 | rss_peak_gb=3.8192100524902344
H-H-p250 rows=385 cores=8 load_at_start=7.36 7.60 8.97 waited_for_lock_s=364 | rc=0 wall_s=149 wall_per_row_s=0.387 load_at_end=6.98 7.38 8.68 fills_bytes=170976224 dir_bytes=415187751 | rss_peak_gb=3.769489288330078
H-H-p500 rows=385 cores=8 load_at_start=6.58 7.29 8.65 waited_for_lock_s=4 | rc=0 wall_s=192 wall_per_row_s=0.499 load_at_end=8.84 8.14 8.75 fills_bytes=182711525 dir_bytes=443578096 | rss_peak_gb=3.7630462646484375
H-H-p750 rows=385 cores=8 load_at_start=8.72 9.53 9.37 waited_for_lock_s=414 | rc=0 wall_s=267 wall_per_row_s=0.694 load_at_end=12.37 11.83 10.43 fills_bytes=181449353 dir_bytes=441647326 | rss_peak_gb=3.9106788635253906
```
**Counts** (`summary-H-H.tsv`; exit cells = the MACD cells, medians over the 4 phases):

| scope | exit cells | net >= OFF | X-f | rejected (a) | rejected (e) | best % of OFF | median % of OFF | best baseline | its net $ | exit cells above it | best exit cell | its net $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| all (baseline = the best of both modes) | 352 | 0 | 0 | 90 | 0 | 36.2 | 23.6 | target 2 % m1 | 8 170 | 0 | T m2 closed 6/52/21 | 3 569 |
| mode 1: macd only | 176 | 0 | 0 | 47 | 0 | 34.8 | 22.2 | target 2 % m1 | 8 170 | 0 | T m1 closed 6/52/21 | 3 427 |
| mode 2: macd or take | 176 | 0 | 0 | 43 | 0 | 36.2 | 25.3 | target 2 % m2 | 7 771 | 0 | T m2 closed 6/52/21 | 3 569 |

### H-H.1 The host's OFF row and the 12 pre-named cells (the default 2 / 39 / 15; the owner's setting)
| cell | net $ | % of OFF | vs OFF $ | vs best baseline of its mode $ | $ / position | positions | lots | Oct $ | Nov $ | Dec $ | band $ | S | S_own | rejected by | labels | X-f |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| OFF (the host's own exit) | 9 853 | 100.0 | 0 | n/a | 11.33 | 874 | 1 746 | 4 082 | 3 097 | 2 343 | 882 | 29.01 | 58.02 | - | d | yes |
| G m1 closed 2/39/15 | 1 254 | 12.7 | -8 599 | -6 915 | 1.04 | 1 206 | 2 259 | 1 012 | 176 | 199 | 682 | -0.18 | -0.36 | rej a | - | no |
| G m1 intra 2/39/15 | -1 998 | -20.3 | -11 851 | -10 168 | -1.14 | 1 716 | 3 154 | -86 | -1 251 | -585 | 2 520 | -19.48 | -38.97 | rej a | ch | no |
| G m2 closed 2/39/15 | 1 562 | 15.8 | -8 292 | -6 210 | 1.30 | 1 218 | 2 250 | 1 168 | 180 | 249 | 665 | -0.08 | -0.15 | rej a | - | no |
| G m2 intra 2/39/15 | -1 511 | -15.3 | -11 364 | -9 282 | -0.87 | 1 704 | 3 101 | 61 | -1 178 | -496 | 2 318 | -17.68 | -35.36 | rej a | ch | no |
| R m1 closed 2/39/15 | 2 270 | 23.0 | -7 584 | -5 900 | 2.23 | 1 000 | 1 915 | 1 151 | 307 | 743 | 485 | 1.37 | 2.75 | - | - | no |
| R m1 intra 2/39/15 | 2 092 | 21.2 | -7 761 | -6 077 | 2.06 | 1 008 | 1 928 | 1 075 | 331 | 794 | 469 | 2.48 | 4.96 | - | - | no |
| R m2 closed 2/39/15 | 2 503 | 25.4 | -7 350 | -5 268 | 2.41 | 1 022 | 1 923 | 1 446 | 317 | 715 | 518 | 1.87 | 3.75 | - | - | no |
| R m2 intra 2/39/15 | 2 492 | 25.3 | -7 362 | -5 279 | 2.38 | 1 030 | 1 935 | 1 398 | 358 | 759 | 236 | 2.94 | 5.88 | - | - | no |
| T m1 closed 2/39/15 | 2 156 | 21.9 | -7 697 | -6 014 | 2.12 | 995 | 1 914 | 665 | 333 | 842 | 876 | 0.15 | 0.30 | - | - | no |
| T m1 intra 2/39/15 | 2 193 | 22.2 | -7 661 | -5 977 | 2.14 | 1 008 | 1 928 | 1 007 | 315 | 889 | 743 | 0.99 | 1.99 | - | - | no |
| T m2 closed 2/39/15 | 2 360 | 23.9 | -7 494 | -5 412 | 2.33 | 1 017 | 1 922 | 1 047 | 317 | 815 | 839 | 0.65 | 1.30 | - | - | no |
| T m2 intra 2/39/15 | 2 437 | 24.7 | -7 416 | -5 334 | 2.33 | 1 030 | 1 935 | 1 402 | 306 | 898 | 644 | 1.43 | 2.87 | - | - | no |

### H-H.2 Baselines, 32 cells (every one in both modes)
| cell | net $ | % of OFF | vs OFF $ | vs best baseline of its mode $ | $ / position | positions | lots | Oct $ | Nov $ | Dec $ | band $ | S | S_own | rejected by | labels | X-f |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| OFF (the host's own exit) | 9 853 | 100.0 | 0 | n/a | 11.33 | 874 | 1 746 | 4 082 | 3 097 | 2 343 | 882 | 29.01 | 58.02 | - | d | yes |
| target 2 % m1 | 8 170 | 82.9 | -1 684 | 0 | 9.07 | 900 | 1 968 | 4 396 | 2 808 | 1 241 | 2 648 | 3.67 | 6.67 | - | dh | no |
| target 2 % m2 | 7 771 | 78.9 | -2 082 | 0 | 8.37 | 935 | 1 986 | 3 604 | 2 381 | 1 616 | 1 604 | 18.14 | 36.28 | - | d | no |
| target 1 % m1 | 7 657 | 77.7 | -2 197 | -513 | 7.54 | 1 018 | 2 426 | 3 739 | 2 553 | 1 359 | 1 472 | 9.78 | 19.56 | - | d | no |
| target 1 % m2 | 7 471 | 75.8 | -2 382 | -300 | 7.20 | 1 040 | 2 424 | 3 168 | 2 483 | 1 507 | 1 924 | 18.70 | 37.39 | - | d | no |
| target 0.5 % m1 | 6 539 | 66.4 | -3 314 | -1 631 | 5.46 | 1 218 | 3 056 | 3 134 | 2 433 | 1 035 | 1 754 | 10.05 | 20.10 | - | d | no |
| timer k=240 m2 | 6 535 | 66.3 | -3 319 | -1 236 | 6.84 | 946 | 1 836 | 3 330 | 1 632 | 1 598 | 1 155 | 15.25 | 30.50 | - | - | no |
| timer k=240 m1 | 6 346 | 64.4 | -3 508 | -1 824 | 6.78 | 924 | 1 824 | 3 419 | 1 888 | 1 414 | 1 606 | 15.80 | 31.61 | - | - | no |
| target 0.5 % m2 | 6 171 | 62.6 | -3 682 | -1 600 | 4.99 | 1 239 | 3 026 | 2 683 | 2 260 | 1 180 | 1 185 | 15.41 | 30.81 | - | - | no |
| timer k=120 m2 | 5 079 | 51.5 | -4 775 | -2 693 | 5.22 | 958 | 1 854 | 2 271 | 983 | 1 629 | 1 196 | 8.21 | 16.41 | - | - | no |
| timer k=120 m1 | 5 055 | 51.3 | -4 798 | -3 115 | 5.30 | 938 | 1 844 | 2 121 | 1 187 | 1 575 | 1 343 | 9.56 | 19.12 | - | - | no |
| timer k=40 m2 | 4 487 | 45.5 | -5 366 | -3 284 | 4.55 | 992 | 1 886 | 1 724 | 1 188 | 1 452 | 799 | 9.70 | 19.40 | - | - | no |
| timer k=40 m1 | 4 042 | 41.0 | -5 812 | -4 128 | 4.17 | 968 | 1 876 | 1 411 | 1 271 | 1 166 | 843 | 9.75 | 19.50 | - | - | no |
| timer k=20 m2 | 2 714 | 27.5 | -7 139 | -5 057 | 2.63 | 1 014 | 1 916 | 1 224 | 563 | 886 | 737 | 4.09 | 8.19 | - | - | no |
| first lower close m1 | 2 647 | 26.9 | -7 206 | -5 522 | 2.36 | 1 115 | 2 153 | 1 395 | 627 | 625 | 1 152 | 4.67 | 9.34 | - | d | no |
| timer k=10 m2 | 2 548 | 25.9 | -7 306 | -5 223 | 2.46 | 1 028 | 1 932 | 1 600 | 394 | 759 | 362 | 3.03 | 6.07 | - | - | no |
| first lower close m2 | 2 356 | 23.9 | -7 497 | -5 415 | 2.13 | 1 134 | 2 152 | 1 040 | 665 | 691 | 726 | 5.69 | 11.38 | - | - | no |
| timer k=20 m1 | 2 320 | 23.5 | -7 534 | -5 850 | 2.32 | 992 | 1 906 | 818 | 584 | 924 | 954 | 1.82 | 3.65 | - | - | no |
| timer k=3 m2 | 2 296 | 23.3 | -7 557 | -5 475 | 2.15 | 1 071 | 2 028 | 1 359 | 499 | 421 | 555 | 2.31 | 4.61 | - | - | no |
| timer k=6 m2 | 2 292 | 23.3 | -7 562 | -5 479 | 2.20 | 1 037 | 1 942 | 1 334 | 477 | 493 | 306 | 3.78 | 7.57 | - | - | no |
| timer k=10 m1 | 2 282 | 23.2 | -7 572 | -5 888 | 2.26 | 1 006 | 1 925 | 1 272 | 395 | 780 | 396 | 2.60 | 5.20 | - | - | no |
| timer k=4 m2 | 2 184 | 22.2 | -7 669 | -5 587 | 2.06 | 1 044 | 1 952 | 1 272 | 443 | 495 | 344 | 2.07 | 4.14 | - | - | no |
| timer k=8 m2 | 2 004 | 20.3 | -7 849 | -5 767 | 1.91 | 1 030 | 1 934 | 1 236 | 241 | 579 | 308 | 2.01 | 4.02 | - | - | no |
| timer k=3 m1 | 1 979 | 20.1 | -7 875 | -6 191 | 1.89 | 1 056 | 2 026 | 1 205 | 453 | 349 | 663 | 1.21 | 2.41 | - | - | no |
| timer k=6 m1 | 1 941 | 19.7 | -7 912 | -6 228 | 1.90 | 1 016 | 1 935 | 1 072 | 456 | 493 | 525 | 2.67 | 5.34 | - | - | no |
| timer k=4 m1 | 1 851 | 18.8 | -8 002 | -6 318 | 1.77 | 1 026 | 1 946 | 1 095 | 405 | 438 | 442 | 1.02 | 2.05 | rej a | - | no |
| timer k=8 m1 | 1 648 | 16.7 | -8 205 | -6 522 | 1.62 | 1 009 | 1 928 | 947 | 216 | 583 | 516 | 1.35 | 2.70 | - | - | no |
| timer k=2 m2 | 1 421 | 14.4 | -8 433 | -6 350 | 1.22 | 1 162 | 2 174 | 1 106 | 121 | 253 | 815 | -3.33 | -6.66 | rej a | - | no |
| timer k=2 m1 | 1 005 | 10.2 | -8 848 | -7 165 | 0.88 | 1 148 | 2 186 | 960 | 107 | 142 | 952 | -4.50 | -8.99 | rej a | c | no |
| timer k=1 m2 | 673 | 6.8 | -9 180 | -7 098 | 0.52 | 1 304 | 2 458 | 838 | -168 | 64 | 1 434 | -6.32 | -12.65 | rej a | c | no |
| timer k=1 m1 | 309 | 3.1 | -9 544 | -7 860 | 0.25 | 1 294 | 2 482 | 700 | -222 | -47 | 1 536 | -7.36 | -14.72 | rej a | c | no |
| timer k=0 m2 | -2 877 | -29.2 | -12 730 | -10 648 | -1.56 | 1 852 | 3 382 | -359 | -1 795 | -720 | 2 528 | -23.89 | -47.77 | rej a | ch | no |
| timer k=0 m1 | -3 441 | -34.9 | -13 294 | -11 610 | -1.82 | 1 871 | 3 452 | -525 | -1 876 | -836 | 2 814 | -26.01 | -52.03 | rej a | ch | no |

### H-H.2b The best baseline of each family and mode (by net; the timer is the baseline the owner's brief names, with the first lower close and the fixed target)
| cell | net $ | % of OFF | vs OFF $ | vs best baseline of its mode $ | $ / position | positions | lots | Oct $ | Nov $ | Dec $ | band $ | S | S_own | rejected by | labels | X-f |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| OFF (the host's own exit) | 9 853 | 100.0 | 0 | n/a | 11.33 | 874 | 1 746 | 4 082 | 3 097 | 2 343 | 882 | 29.01 | 58.02 | - | d | yes |
| timer k=240 m1 | 6 346 | 64.4 | -3 508 | -1 824 | 6.78 | 924 | 1 824 | 3 419 | 1 888 | 1 414 | 1 606 | 15.80 | 31.61 | - | - | no |
| timer k=240 m2 | 6 535 | 66.3 | -3 319 | -1 236 | 6.84 | 946 | 1 836 | 3 330 | 1 632 | 1 598 | 1 155 | 15.25 | 30.50 | - | - | no |
| first lower close m1 | 2 647 | 26.9 | -7 206 | -5 522 | 2.36 | 1 115 | 2 153 | 1 395 | 627 | 625 | 1 152 | 4.67 | 9.34 | - | d | no |
| first lower close m2 | 2 356 | 23.9 | -7 497 | -5 415 | 2.13 | 1 134 | 2 152 | 1 040 | 665 | 691 | 726 | 5.69 | 11.38 | - | - | no |
| target 2 % m1 | 8 170 | 82.9 | -1 684 | 0 | 9.07 | 900 | 1 968 | 4 396 | 2 808 | 1 241 | 2 648 | 3.67 | 6.67 | - | dh | no |
| target 2 % m2 | 7 771 | 78.9 | -2 082 | 0 | 8.37 | 935 | 1 986 | 3 604 | 2 381 | 1 616 | 1 604 | 18.14 | 36.28 | - | d | no |

### H-H.3 The 10 exit cells with the largest net and the 5 with the smallest (by money; best of 352, never a winner: no stage A, no re-deal)
| cell | net $ | % of OFF | vs OFF $ | vs best baseline of its mode $ | $ / position | positions | lots | Oct $ | Nov $ | Dec $ | band $ | S | S_own | rejected by | labels | X-f |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| OFF (the host's own exit) | 9 853 | 100.0 | 0 | n/a | 11.33 | 874 | 1 746 | 4 082 | 3 097 | 2 343 | 882 | 29.01 | 58.02 | - | d | yes |
| T m2 closed 6/52/21 | 3 569 | 36.2 | -6 284 | -4 202 | 3.56 | 1 007 | 1 910 | 1 710 | 1 137 | 922 | 1 086 | 8.42 | 16.84 | - | - | no |
| T m2 closed 6/39/21 | 3 488 | 35.4 | -6 365 | -4 283 | 3.47 | 1 008 | 1 912 | 1 726 | 983 | 866 | 866 | 7.01 | 14.01 | - | - | no |
| T m1 closed 6/52/21 | 3 427 | 34.8 | -6 426 | -4 743 | 3.48 | 985 | 1 900 | 1 378 | 1 153 | 926 | 729 | 7.40 | 14.80 | - | - | no |
| T m2 closed 6/26/21 | 3 418 | 34.7 | -6 436 | -4 354 | 3.40 | 1 010 | 1 916 | 1 582 | 942 | 935 | 750 | 6.94 | 13.88 | - | - | no |
| T m2 closed 6/52/15 | 3 358 | 34.1 | -6 495 | -4 413 | 3.34 | 1 009 | 1 915 | 1 555 | 877 | 908 | 1 016 | 5.85 | 11.69 | - | - | no |
| T m1 closed 6/39/21 | 3 312 | 33.6 | -6 542 | -4 858 | 3.31 | 988 | 1 902 | 1 381 | 1 049 | 859 | 665 | 6.36 | 12.72 | - | - | no |
| T m2 closed 6/39/15 | 3 286 | 33.4 | -6 567 | -4 485 | 3.26 | 1 010 | 1 915 | 1 560 | 903 | 944 | 956 | 5.82 | 11.63 | - | - | no |
| T m2 intra 6/52/21 | 3 285 | 33.3 | -6 568 | -4 486 | 3.25 | 1 015 | 1 918 | 1 396 | 692 | 978 | 1 101 | 5.40 | 10.81 | - | - | no |
| T m1 closed 6/26/21 | 3 257 | 33.0 | -6 596 | -4 913 | 3.26 | 988 | 1 907 | 1 319 | 979 | 954 | 784 | 7.11 | 14.22 | - | - | no |
| T m2 closed 3/52/21 | 3 191 | 32.4 | -6 662 | -4 580 | 3.16 | 1 012 | 1 915 | 1 355 | 805 | 891 | 1 155 | 5.16 | 10.33 | - | - | no |
| G m1 intra 2/26/15 | -2 264 | -23.0 | -12 118 | -10 434 | -1.28 | 1 748 | 3 220 | -146 | -1 369 | -626 | 2 702 | -20.98 | -41.96 | rej a | ch | no |
| G m2 intra 2/26/9 | -2 299 | -23.3 | -12 152 | -10 070 | -1.29 | 1 794 | 3 282 | -251 | -1 552 | -655 | 2 588 | -22.18 | -44.36 | rej a | ch | no |
| G m1 intra 2/52/9 | -2 560 | -26.0 | -12 413 | -10 729 | -1.42 | 1 784 | 3 291 | -300 | -1 520 | -671 | 2 803 | -22.71 | -45.42 | rej a | ch | no |
| G m1 intra 2/39/9 | -2 643 | -26.8 | -12 496 | -10 812 | -1.47 | 1 793 | 3 310 | -333 | -1 567 | -680 | 2 844 | -23.32 | -46.63 | rej a | ch | no |
| G m1 intra 2/26/9 | -2 858 | -29.0 | -12 712 | -11 028 | -1.56 | 1 812 | 3 348 | -405 | -1 626 | -770 | 2 888 | -24.39 | -48.77 | rej a | ch | no |

### H-H.4 By level (exit cells; the periods over the 324 lattice cells, rule / mode / reading over every MACD cell): share of the host's OFF net, median phase
| axis | level | cells | median % of OFF | lowest | highest | rejected (a) | X-f |
|---|---|---|---|---|---|---|---|
| rule | G | 112 | 14.2 | -29.0 | 25.6 | 77 | 0 |
| rule | GT | 4 | -1.3 | -20.2 | 16.1 | 4 | 0 |
| rule | R | 112 | 24.7 | 19.6 | 30.5 | 0 | 0 |
| rule | RG | 4 | -1.8 | -21.2 | 15.7 | 4 | 0 |
| rule | RGT | 4 | -1.8 | -21.2 | 15.7 | 4 | 0 |
| rule | RT | 4 | 24.2 | 21.2 | 25.4 | 0 | 0 |
| rule | T | 112 | 26.4 | 20.6 | 36.2 | 1 | 0 |
| mode | 1 | 176 | 22.2 | -29.0 | 34.8 | 47 | 0 |
| mode | 2 | 176 | 25.3 | -23.3 | 36.2 | 43 | 0 |
| reading | 0 | 176 | 23.9 | 10.4 | 36.2 | 29 | 0 |
| reading | 1 | 176 | 23.1 | -29.0 | 33.3 | 61 | 0 |
| fast | 2 | 108 | 22.4 | -29.0 | 29.4 | 36 | 0 |
| fast | 3 | 108 | 23.3 | -15.0 | 32.4 | 23 | 0 |
| fast | 6 | 108 | 25.5 | 1.8 | 36.2 | 17 | 0 |
| slow | 26 | 108 | 23.1 | -29.0 | 34.7 | 28 | 0 |
| slow | 39 | 108 | 23.8 | -26.8 | 35.4 | 25 | 0 |
| slow | 52 | 108 | 24.6 | -26.0 | 36.2 | 23 | 0 |
| sig | 15 | 108 | 23.8 | -23.0 | 34.1 | 25 | 0 |
| sig | 21 | 108 | 25.2 | -18.3 | 36.2 | 22 | 0 |
| sig | 9 | 108 | 22.6 | -29.0 | 31.6 | 29 | 0 |

### H-H.5 What changed: the lots against the host's OFF row of the same phase (stage B live ledger; median over the 4 phases)
Common = the same coin, side, entry print and rung as in the OFF book; new = taken now, not in OFF; lost = in OFF, not taken now. «Effect on common» = the cell's $ on the common lots minus OFF's $ on them (the exit's own effect on lots both books took; not stage A's Z, which also covers the lots the live book lost). Slot turnover is not exit skill.

| cell | common lots | effect on common $ | new lots | new $ | new $ / lot | lost lots | lost (OFF's $) | same fill set as OFF |
|---|---|---|---|---|---|---|---|---|
| G m1 closed 2/39/15 | 1 730 | -7 940 | 526 | -726 | -1.40 | 18 | 90 | no |
| G m1 intra 2/39/15 | 1 731 | -8 352 | 1 440 | -3 341 | -2.31 | 18 | 89 | no |
| G m2 closed 2/39/15 | 1 746 | -7 772 | 502 | -705 | -1.43 | 0 | 0 | no |
| G m2 intra 2/39/15 | 1 745 | -8 257 | 1 368 | -3 067 | -2.23 | 0 | 0 | no |
| R m1 closed 2/39/15 | 1 728 | -7 654 | 186 | 112 | 0.58 | 19 | 91 | no |
| R m1 intra 2/39/15 | 1 728 | -7 750 | 199 | 164 | 0.80 | 19 | 91 | no |
| R m2 closed 2/39/15 | 1 746 | -7 497 | 177 | 110 | 0.59 | 0 | 0 | no |
| R m2 intra 2/39/15 | 1 746 | -7 592 | 189 | 172 | 0.87 | 0 | 0 | no |
| T m1 closed 2/39/15 | 1 728 | -7 794 | 185 | 128 | 0.65 | 19 | 91 | no |
| T m1 intra 2/39/15 | 1 728 | -7 780 | 199 | 176 | 0.91 | 19 | 91 | no |
| T m2 closed 2/39/15 | 1 746 | -7 535 | 176 | 114 | 0.60 | 0 | 0 | no |
| T m2 intra 2/39/15 | 1 746 | -7 596 | 189 | 169 | 0.90 | 0 | 0 | no |
| T m2 closed 6/52/21 | 1 746 | -6 193 | 164 | 203 | 1.33 | 0 | 0 | no |
| T m2 closed 6/39/21 | 1 746 | -6 432 | 166 | 280 | 1.61 | 0 | 0 | no |
| T m1 closed 6/52/21 | 1 728 | -6 496 | 172 | 263 | 1.63 | 19 | 91 | no |
| T m2 closed 6/26/21 | 1 746 | -6 720 | 170 | 385 | 2.10 | 0 | 0 | no |
| T m2 closed 6/52/15 | 1 746 | -6 822 | 169 | 297 | 1.61 | 0 | 0 | no |

### H-H.6 Lots by exit kind and by side (median phase; $ in brackets)
| cell | take | end of tape | netted | signal / timer / target | long | short |
|---|---|---|---|---|---|---|
| OFF (the host's own exit) | 1 652 (11 056) | 64 (-1 325) | 30 (31) | 0 (0) | 830 (5 570) | 916 (4 207) |
| G m1 closed 2/39/15 | 0 (0) | 0 (0) | 0 (0) | 2 258 (1 238) | 1 037 (495) | 1 237 (674) |
| G m1 intra 2/39/15 | 0 (0) | 0 (0) | 0 (0) | 3 152 (-2 014) | 1 431 (-897) | 1 762 (-1 105) |
| G m2 closed 2/39/15 | 102 (385) | 0 (0) | 0 (0) | 2 147 (1 194) | 1 034 (720) | 1 237 (834) |
| G m2 intra 2/39/15 | 95 (360) | 0 (0) | 0 (0) | 2 999 (-1 872) | 1 398 (-554) | 1 744 (-859) |
| R m1 closed 2/39/15 | 0 (0) | 0 (0) | 0 (0) | 1 915 (2 253) | 895 (1 042) | 1 020 (1 178) |
| R m1 intra 2/39/15 | 0 (0) | 0 (0) | 0 (0) | 1 928 (2 092) | 900 (1 079) | 1 027 (1 021) |
| R m2 closed 2/39/15 | 107 (415) | 0 (0) | 0 (0) | 1 820 (2 012) | 895 (1 299) | 1 028 (1 225) |
| R m2 intra 2/39/15 | 106 (387) | 0 (0) | 0 (0) | 1 834 (2 059) | 900 (1 301) | 1 035 (1 111) |
| T m1 closed 2/39/15 | 0 (0) | 0 (0) | 1 (14) | 1 912 (2 140) | 895 (1 404) | 1 018 (668) |
| T m1 intra 2/39/15 | 0 (0) | 0 (0) | 0 (0) | 1 928 (2 176) | 900 (1 126) | 1 027 (1 074) |
| T m2 closed 2/39/15 | 138 (981) | 0 (0) | 0 (0) | 1 786 (1 457) | 895 (1 632) | 1 026 (686) |
| T m2 intra 2/39/15 | 111 (538) | 0 (0) | 0 (0) | 1 827 (1 816) | 900 (1 471) | 1 035 (1 159) |
| T m2 closed 6/52/21 | 153 (1 185) | 0 (0) | 0 (0) | 1 762 (2 502) | 890 (1 983) | 1 020 (1 488) |
| T m2 closed 6/39/21 | 152 (1 182) | 0 (0) | 0 (0) | 1 766 (2 452) | 891 (2 000) | 1 021 (1 360) |
| T m1 closed 6/52/21 | 0 (0) | 0 (0) | 1 (14) | 1 899 (3 413) | 888 (1 812) | 1 012 (1 482) |
| T m2 closed 6/26/21 | 147 (1 105) | 0 (0) | 0 (0) | 1 774 (2 449) | 893 (2 013) | 1 022 (1 334) |
| T m2 closed 6/52/15 | 146 (1 136) | 0 (0) | 0 (0) | 1 774 (2 357) | 892 (2 045) | 1 022 (1 269) |

### H-H.7 By phase and month: net $ at each of the 4 phases (bucket offset paired) and in each month at the median phase
| cell | p0 | p250 | p500 | p750 | band $ | Oct $ | Nov $ | Dec $ |
|---|---|---|---|---|---|---|---|---|
| OFF (the host's own exit) | 10 131 | 9 384 | 10 266 | 9 576 | 882 | 4 082 | 3 097 | 2 343 |
| G m1 closed 2/39/15 | 1 457 | 1 476 | 1 052 | 794 | 682 | 1 012 | 176 | 199 |
| G m1 intra 2/39/15 | -1 227 | -1 148 | -2 769 | -3 668 | 2 520 | -86 | -1 251 | -585 |
| G m2 closed 2/39/15 | 1 736 | 1 683 | 1 440 | 1 071 | 665 | 1 168 | 180 | 249 |
| G m2 intra 2/39/15 | -979 | -916 | -2 043 | -3 233 | 2 318 | 61 | -1 178 | -496 |
| R m1 closed 2/39/15 | 1 933 | 2 418 | 2 169 | 2 370 | 485 | 1 151 | 307 | 743 |
| R m1 intra 2/39/15 | 1 935 | 2 185 | 2 000 | 2 405 | 469 | 1 075 | 331 | 794 |
| R m2 closed 2/39/15 | 2 261 | 2 779 | 2 533 | 2 473 | 518 | 1 446 | 317 | 715 |
| R m2 intra 2/39/15 | 2 296 | 2 527 | 2 456 | 2 533 | 236 | 1 398 | 358 | 759 |
| T m1 closed 2/39/15 | 1 380 | 2 256 | 2 113 | 2 199 | 876 | 665 | 333 | 842 |
| T m1 intra 2/39/15 | 1 723 | 2 467 | 2 254 | 2 131 | 743 | 1 007 | 315 | 889 |
| T m2 closed 2/39/15 | 1 831 | 2 421 | 2 670 | 2 298 | 839 | 1 047 | 317 | 815 |
| T m2 intra 2/39/15 | 2 244 | 2 887 | 2 572 | 2 303 | 644 | 1 402 | 306 | 898 |
| T m2 closed 6/52/21 | 3 181 | 3 424 | 4 267 | 3 714 | 1 086 | 1 710 | 1 137 | 922 |
| T m2 closed 6/39/21 | 3 164 | 3 282 | 4 030 | 3 694 | 866 | 1 726 | 983 | 866 |
| T m1 closed 6/52/21 | 3 006 | 3 228 | 3 735 | 3 626 | 729 | 1 378 | 1 153 | 926 |
| T m2 closed 6/26/21 | 2 957 | 3 330 | 3 707 | 3 505 | 750 | 1 582 | 942 | 935 |
| T m2 closed 6/52/15 | 2 696 | 3 390 | 3 712 | 3 326 | 1 016 | 1 555 | 877 | 908 |
| timer k=240 m1 | 5 687 | 6 647 | 6 045 | 7 294 | 1 606 | 3 419 | 1 888 | 1 414 |
| timer k=240 m2 | 5 916 | 6 751 | 6 319 | 7 071 | 1 155 | 3 330 | 1 632 | 1 598 |
| first lower close m1 | 2 274 | 2 756 | 3 426 | 2 539 | 1 152 | 1 395 | 627 | 625 |
| first lower close m2 | 2 284 | 2 428 | 2 935 | 2 209 | 726 | 1 040 | 665 | 691 |
| target 2 % m1 | 7 783 | 7 326 | 9 974 | 8 556 | 2 648 | 4 396 | 2 808 | 1 241 |
| target 2 % m2 | 7 116 | 7 443 | 8 720 | 8 099 | 1 604 | 3 604 | 2 381 | 1 616 |


## What the tables above show (measured, medians over the 4 phases; no word of the read rule: stage A missing)

| | OFF (host exit) | best MACD cell by net | best timer | best fixed target | first lower close |
|---|---|---|---|---|---|
| H-J net $ / positions / $ per position | 13 433 / 1 557 / 8.66 | 6 136 / 2 117 / 2.93 (T m1 closed 6/52/21) | 10 605 / 1 806 / 5.81 (k=240, 60 s, m1) | 14 180 / 1 578 / 9.03 (2 %, m1) | 4 213 / 2 502 / 1.71 (m1) |
| H-H net $ / positions / $ per position | 9 853 / 874 / 11.33 | 3 569 / 1 007 / 3.56 (T m2 closed 6/52/21) | 6 535 / 946 / 6.84 (k=240, m2) | 8 170 / 900 / 9.07 (2 %, m1) | 2 647 / 1 115 / 2.36 (m1) |

- **No MACD cell reaches the host's OFF net**: 0 of 352 on each host at the median phase, and 0 of 352 at any single phase (one-off count over `net_p*` of the cells TSV: the best exit cell's best phase is 6 699 on H-J against OFF's lowest phase 13 122; 4 267 against 9 384 on H-H). Share of OFF: best 45.7 % (H-J), 36.2 % (H-H); median cell 19.4 % / 23.6 %.
- **No MACD cell is above the best baseline of its mode**: 0 of 352 on each host. X-f (net at or above OFF in each of Oct, Nov, Dec): 0 of 352 on each host. Bar (a) (a tune block below zero in some phase) rejects 290 of 352 (H-J) and 90 of 352 (H-H); bar (e) (peak open above D0) rejects none; bar (p) none.
- **The default 2 / 39 / 15, the 12 pre-named cells** (H-J.1, H-H.1): R and T rows 2 092 – 2 954 $ (H-J 18.7 – 22.0 % of OFF, 1.12 – 1.30 $ per position; H-H 21.2 – 25.4 %, 2.06 – 2.41 $ per position); G rows from −9 024 to +1 562 $ (G intrabar is negative on both hosts: every flip of the sign closes at the first print and pays the cost). The three smoked cells of the entry (R closed, T closed, T intrabar on H-H, mode 1) are inside this family and **reproduce to the dollar at phase 0 in the stage-B pass** (1 933 / 1 380 / 1 723, OFF 10 131 = the smoke); their medians over the 4 phases are 2 270 / 2 156 / 2 193.
- **Where the money goes** (H-J.5, H-J.6, median phase, best cell against OFF): OFF's 3 707 take lots earn +17 553 $ (4.73 $ a lot), its 142 end-of-tape lots lose −3 664 $, 197 netted lots −477 $. The best MACD cell has 5 066 signal lots at +6 039 $ (1.19 $ a lot), 8 netted lots +149 $, no end-of-tape lot. On the 4 006 lots both books took the cell is −8 084 $ against OFF (the exit's own effect on common lots); the 1 066 new lots (slot turnover: positions 1 557 → 2 117) add +994 $; 52 lots of OFF are lost (+141 $ in OFF). So the signal exit removes the end-of-tape loss and gives up most of what the take earns; the extra entries it frees do not pay for it. The same picture on H-H (H-H.5, H-H.6).
- **By month and phase** (H-J.7, H-H.7): the best cell is positive in all three months and all four phases but below OFF in each (H-J: Oct 2 428 / Nov 1 705 / Dec 2 165 against 4 831 / 4 457 / 4 069; phases 5 723 – 6 699 against 13 122 – 15 338). The fixed target 2 % (m1) on H-J is above OFF by +747 $ (5.6 %) but unevenly: Oct 7 577, Nov 5 484, Dec 1 770 (OFF 4 831 / 4 457 / 4 069), and its band over the phases (2 031 $) is larger than the gap; on H-H it is −1 684 $. Of the 32 baseline cells, 3 are above OFF in at least one phase on H-J and 0 on H-H.
- **Both hosts say the same**: the order of the three groups (OFF, the baselines, the MACD cells), the best rule (T), the best reading (the closed bar, 10 of the 10 best lattice cells on H-J, 9 on H-H) and the best periods (below) are the same on H-J and H-H («везде ли так»: here yes, on two host books of the same three tune months and the same tape; this is not two independent samples).

## The attack on this result (the seven moves of `docs/research/CRITICAL-THINKING.md` § 2, short)

1. **Speaker off the sentence.** Every number is written by `alpha-wickentry retune macd-tables` from the driver's `book.tsv` / `coin3.tsv` / `fills.tsv`; the gates are green: the OFF row equals run J's book in 12 of 12 phase × block rows (net, positions, lots, fingerprint), S of OFF equals run J's to 4 digits (41.8515 / 29.0108), the lots' $ equal the book's net to 0.000000 on every cell.
2. **The question the number answers.** Stage B answers «what does the book earn if this exit replaces the host's exit», not «does the exit time the move»: a signal exit frees the slot and the book takes other entries (positions +36 % on the best cell of H-J, +15 % on H-H), so the net mixes exit and turnover; the split in `.5` is the only separation here, and Z (the exit's effect on frozen entries) is stage A's, not built.
3. **The object and what the data see.** Two host books (run J's best, run H's best), three tune months, one tape; Feb – Jul are not read. The four phases are one tape under four bucket offsets, so a «0 of 352 at every phase» is four looks at the same trades, not four samples. The exit is read on 0.25-s bars; the intrabar reading is the print.
4. **Whose words are inside the measure.** The default 2 / 39 / 15 is the owner's setting; the lattice (fast 2 / 3 / 6, slow 26 / 39 / 52, sig 9 / 15 / 21), the timer list (k up to 240 = 60 s) and the three target levels are ours. **The best cells sit on the edge of our lattice on every axis**: of the 10 best lattice cells on each host (both modes count), all are rule T, fast 6 (the top of the axis) in 9 of 10, sig 21 (the top) in 7 (H-J) / 8 (H-H) of 10, slow 52 (the top) in 5 of 10 on both; the best timer is the longest (k = 240); the best target is the largest (2 %). The grid has not closed: it does not say the MACD exit is below OFF at fast 12 or slow 78, only that it rises towards the edge and is still at 36 – 46 % of OFF at the edge.
5. **What the bar could see.** (a) rejects a book with a negative tune block, (e) a peak above D0, (p) a missing phase: none of them asks «is the net above OFF», so a cell at 20 % of OFF is not rejected by them (the 62 cells not rejected by (a) on H-J are all far below OFF). Label (h), net per 1 000 $ of mean open notional below 0.9 × OFF, never fires on a MACD cell: the best cell has 18.6 × OFF's value (cell holds are seconds, mean open notional is small), and the bar is not a capital-efficiency reading, so it is not read as one. Every word of the read rule needs X-a (stage A), so none is given.
6. **Open the sum.** By month and by phase (`.7`), by side (`.6`: long and short both below OFF), by kind (`.6`), by lots against OFF (`.5`): the gap is not one month, one phase, one side or a few big lots; it is in the take lots that the signal exit closes early.
7. **Push the way it is not leaning.** Where is the MACD exit above OFF? In no cell, month, phase on either host at the net level; at the per-position level the best MACD cells are at 2.93 (H-J) / 3.56 (H-H) $ against OFF's 8.66 / 11.33 and the best timer's 5.81 / 6.84; the only baseline above OFF is the fixed target on H-J (+747 $, inside its phase band). The way it could still lean: the lattice edge (item 4), the stage-B live ledger taking the same entries (positions +15 – 36 %) with the same sizing, so a larger notional on the shorter hold is a separate question (not asked here).

## Not checked, not built (stage A and the rest; the record L-1058 names them)

- Stage A (frozen entries, option `mh`): the paired Z, X-a, X-b (re-deal), X-c, X-d, X-e, X-g, the offset table, the cost rows, the shape columns M1 – M4 and L4 / L5, the trade-by-trade list of the pre-named cell. **Without X-a no word of the read rule can be printed**: this report has none.
- Clock E (an exit only in a bar with a print), G2 (two lower green bars), the exit print's aggressor side (the tape has none): D-1 .. D-3 of the record.
- A lattice beyond the edge (fast > 6, slow > 52, sig > 21), a timer beyond 60 s, target levels other than 0.5 / 1 / 2 %: a new amendment, not this run.
- Feb – Jul (untuned months), other host books, other sizing.
- The critic's reading of these tables: not done (В-282; the coordinator says no verdict before it).

## Deviations from the plan of the card

- `macd_tables.rs` read `coin3.tsv` by a column `part`; the real file has `phase` (the test fixture had `part`): found on the real outputs, fixed and committed (the tests use the real header now); the first srv run of the tables failed at once with «no column part» and wrote nothing.
- The pass directories on srv were cleaned of `macd-shape.tsv`, `positions*.tsv`, `overlay-*.tsv` (disk 97 – 98 %); `fills.tsv` of the 8 passes stays on srv in `/data/tk1125/retune-macd/stageb/<host>-p<phase>/out/` for a re-run of the tables; the pilot `pilot/pilot-H-H-p0` is untouched.
- Run wall: the 8 passes 139 – 435 s (model 325 s; the stop rule 650 s was never hit); H-J-p500 435 s and H-J-p750 340 s were slowed by a build and an engine run sharing the 8 cores (load 10 – 14).
