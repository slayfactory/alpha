## (b) RAW event return of all readable episodes — no control, no re-match (critic round 22 item 2; description of the stored rows)

+ = price down after the anchor, bps from the quasi-mid at the anchor second; down / up = beyond ±6.3 bps (cost scale, not a net result). Resumption = a new long-liquidation print of the coin in (anchor, anchor + h] (end anchor only; the end anchor already holds 30 s without a print).

### 1. All readable episodes, every horizon

| anchor | h | episodes (valid) | mean bps | median bps | of 100: down (> 0) | of 100: down > 6,3 | of 100: up > 6,3 | of 100: a new print within h |
|---|---|---|---|---|---|---|---|---|
| start | 5 s | 83246 | -0.6 | -0.5 | 43 | 24 | 29 | — |
| start | 15 s | 80026 | -0.5 | -1.3 | 44 | 31 | 38 | — |
| start | 30 s | 78116 | -0.1 | -1.8 | 45 | 35 | 42 | — |
| start | 60 s | 76389 | +0.9 | -2.5 | 46 | 38 | 45 | — |
| start | 120 s | 74888 | +1.7 | -2.7 | 47 | 41 | 46 | — |
| start | 300 s | 73015 | +2.7 | -2.9 | 48 | 43 | 48 | — |
| end | 5 s | 72762 | -0.5 | +0.0 | 45 | 23 | 25 | 6 |
| end | 15 s | 72176 | -1.1 | +0.0 | 47 | 32 | 34 | 15 |
| end | 30 s | 71548 | -0.6 | +0.0 | 48 | 36 | 38 | 25 |
| end | 60 s | 71255 | +0.2 | -0.0 | 48 | 40 | 41 | 38 |
| end | 120 s | 70475 | +0.2 | -1.6 | 48 | 41 | 45 | 53 |
| end | 300 s | 69255 | +0.8 | -1.6 | 48 | 44 | 47 | 72 |

### 1b. Raw price path after the anchor by flush size — mean / median bps (episodes valid); + = price down


**end anchor**

| flush class | 5 s | 15 s | 30 s | 60 s | 120 s | 300 s |
|---|---|---|---|---|---|---|
| all readable episodes | -0.5 / +0.0 (72762) | -1.1 / +0.0 (72176) | -0.6 / +0.0 (71548) | +0.2 / -0.0 (71255) | +0.2 / -1.6 (70475) | +0.8 / -1.6 (69255) |
| prior 5-min move ≤ −300 bps (the biggest flushes) | -2.3 / -2.7 (3574) | -5.9 / -7.5 (3569) | -4.9 / -10.6 (3552) | +1.0 / -11.7 (3546) | +0.5 / -17.5 (3540) | -6.7 / -21.2 (3507) |
| prior 5-min move −300 … −150 bps | -0.9 / -0.7 (9343) | -1.7 / -2.5 (9276) | -1.1 / -3.1 (9224) | +1.0 / -4.9 (9226) | +1.4 / -5.9 (9122) | +2.0 / -7.2 (9002) |
| prior 5-min move −150 … −75 bps | -0.4 / +0.0 (15702) | -0.6 / -0.7 (15582) | -0.4 / -0.6 (15478) | -0.1 / -1.3 (15379) | -0.7 / -3.4 (15278) | +0.4 / -3.9 (15116) |
| prior 5-min move −75 … 0 bps | -0.1 / +0.0 (26293) | -0.1 / +0.0 (26170) | +0.0 / +0.0 (26006) | +0.1 / +0.0 (26107) | -0.1 / -0.5 (25851) | +1.1 / -0.0 (25566) |
| prior 5-min move > 0 (price rose into the cluster) | -0.5 / +0.0 (8762) | -2.4 / +0.0 (8752) | -2.1 / +0.0 (8761) | -3.7 / +0.0 (8781) | -4.2 / +1.5 (8739) | -2.2 / +4.1 (8740) |
| episode lasted 0 s after the start anchor (3 prints, then 30 s quiet) | -0.2 / +0.0 (28452) | -0.6 / +0.0 (28157) | -0.3 / +0.0 (27896) | -0.3 / +0.0 (27730) | +0.0 / -0.9 (27353) | +2.5 / +0.0 (26836) |
| episode lasted 1–30 s | -0.4 / +0.0 (31884) | -0.9 / +0.0 (31632) | -0.4 / +0.0 (31327) | +0.1 / -0.1 (31197) | -0.9 / -1.7 (30847) | +0.2 / -2.0 (30357) |
| episode lasted 31–120 s | -0.9 / +0.0 (11646) | -2.4 / +0.0 (11611) | -1.6 / +0.0 (11544) | +1.7 / -0.0 (11557) | +3.0 / -2.4 (11502) | +0.4 / -3.7 (11291) |
| episode lasted 121–600 s | -5.3 / -1.2 (779) | -8.6 / -5.4 (775) | -4.8 / -7.4 (780) | +0.4 / -7.4 (770) | +3.8 / -12.6 (772) | -33.1 / -18.8 (770) |
| episode lasted > 600 s | -0.7 / -0.7 (1) | -11.3 / -11.3 (1) | -263.1 / -263.1 (1) | -425.5 / -425.5 (1) | -196.3 / -196.3 (1) | +67.0 / +67.0 (1) |

**start anchor** (the duration classes are look-ahead for a start anchor)

| flush class | 5 s | 15 s | 30 s | 60 s | 120 s | 300 s |
|---|---|---|---|---|---|---|
| all readable episodes | -0.6 / -0.5 (83246) | -0.5 / -1.3 (80026) | -0.1 / -1.8 (78116) | +0.9 / -2.5 (76389) | +1.7 / -2.7 (74888) | +2.7 / -2.9 (73015) |
| prior 5-min move ≤ −300 bps (the biggest flushes) | -1.9 / -5.7 (3163) | -1.7 / -13.1 (3147) | -0.7 / -16.8 (3140) | +0.7 / -19.0 (3128) | +2.5 / -20.3 (3104) | -3.2 / -27.1 (3069) |
| prior 5-min move −300 … −150 bps | -1.0 / -2.8 (10337) | -1.1 / -5.0 (10210) | -1.3 / -7.5 (10131) | -1.8 / -10.5 (9984) | -2.0 / -13.0 (9856) | -0.7 / -10.9 (9673) |
| prior 5-min move −150 … −75 bps | -0.4 / -1.1 (18584) | -0.5 / -2.2 (18176) | +0.0 / -2.9 (17757) | -0.2 / -4.6 (17575) | +1.2 / -4.9 (17260) | +0.2 / -6.5 (16976) |
| prior 5-min move −75 … 0 bps | +0.0 / -0.0 (27248) | +0.1 / -0.4 (26646) | +0.2 / -0.7 (26357) | +0.4 / -0.9 (26073) | +0.4 / -1.1 (25817) | +0.1 / -1.9 (25461) |
| prior 5-min move > 0 (price rose into the cluster) | -1.5 / +0.0 (8306) | -1.5 / +0.0 (8266) | -3.1 / -0.3 (8254) | -5.9 / -1.0 (8242) | -6.3 / +0.0 (8234) | +2.7 / +5.1 (8209) |
| episode lasted 0 s after the start anchor (3 prints, then 30 s quiet) | -6.1 / -3.1 (34362) | -12.0 / -6.7 (32182) | -15.8 / -9.0 (31191) | -15.9 / -9.3 (30517) | -15.4 / -9.5 (29914) | -13.8 / -9.0 (29105) |
| episode lasted 1–30 s | +2.4 / +0.6 (35981) | +2.3 / +1.0 (35027) | -4.3 / -1.8 (34083) | -10.8 / -4.7 (33118) | -10.4 / -5.6 (32445) | -10.7 / -6.3 (31621) |
| episode lasted 31–120 s | +5.4 / +1.3 (12130) | +20.5 / +7.6 (12049) | +48.5 / +23.3 (12077) | +67.9 / +29.6 (11985) | +59.9 / +26.2 (11760) | +61.3 / +22.3 (11525) |
| episode lasted 121–600 s | +6.2 / +2.6 (772) | +25.4 / +10.8 (767) | +63.6 / +32.0 (764) | +132.2 / +76.3 (768) | +287.5 / +191.8 (768) | +293.5 / +163.2 (763) |
| episode lasted > 600 s | -86.1 / -86.1 (1) | +16.8 / +16.8 (1) | -41.5 / -41.5 (1) | -140.2 / -140.2 (1) | -41.0 / -41.0 (1) | +1759.1 / +1759.1 (1) |

### 2. Slices — start anchor, h = 60 s

| slice | episodes (valid) | mean bps | median bps | of 100: down > 6,3 | of 100: up > 6,3 | of 100: a new print within h |
|---|---|---|---|---|---|---|
| all readable episodes | 76389 | +0.9 | -2.5 | 38 | 45 | — |
| matched (primary line) | 35574 | +0.4 | -1.7 | 36 | 42 | — |
| unmatched (no quiet moment of the same prior move) | 40815 | +1.5 | -3.6 | 39 | 47 | — |
| prior 1-min move: lowest third (≤ -75.7 bps, the biggest falls) | 23018 | -1.1 | -10.2 | 40 | 52 | — |
| prior 1-min move: middle third | 21783 | +0.5 | -2.9 | 38 | 45 | — |
| prior 1-min move: highest third (> -33.1 bps) | 22178 | +0.1 | -0.4 | 34 | 36 | — |
| prior 5-min move ≤ −300 bps (the biggest flushes) | 3128 | +0.7 | -19.0 | 41 | 55 | — |
| prior 5-min move −300 … −150 bps | 9984 | -1.8 | -10.5 | 39 | 53 | — |
| prior 5-min move −150 … −75 bps | 17575 | -0.2 | -4.6 | 38 | 48 | — |
| prior 5-min move −75 … 0 bps | 26073 | +0.4 | -0.9 | 34 | 38 | — |
| prior 5-min move > 0 (price rose into the cluster) | 8242 | -5.9 | -1.0 | 43 | 45 | — |
| episode lasted 0 s after the start anchor (3 prints, then 30 s quiet) | 30517 | -15.9 | -9.3 | 26 | 55 | — |
| episode lasted 1–30 s | 33118 | -10.8 | -4.7 | 33 | 48 | — |
| episode lasted 31–120 s | 11985 | +67.9 | +29.6 | 74 | 13 | — |
| episode lasted 121–600 s | 768 | +132.2 | +76.3 | 88 | 7 | — |
| episode lasted > 600 s | 1 | -140.2 | -140.2 | 0 | 100 | — |
| the 10 % of coins with the most episodes | 39790 | +0.1 | -1.6 | 37 | 43 | — |
| the other 90 % of coins | 36599 | +1.8 | -3.7 | 38 | 47 | — |

### 2. Slices — end anchor, h = 60 s

| slice | episodes (valid) | mean bps | median bps | of 100: down > 6,3 | of 100: up > 6,3 | of 100: a new print within h |
|---|---|---|---|---|---|---|
| all readable episodes | 71255 | +0.2 | -0.0 | 40 | 41 | 38 |
| matched (primary line) | 36825 | +0.2 | +0.0 | 38 | 38 | 35 |
| unmatched (no quiet moment of the same prior move) | 34430 | +0.3 | -1.2 | 42 | 45 | 41 |
| prior 1-min move: lowest third (≤ -75.7 bps, the biggest falls) | 10677 | -1.0 | -6.6 | 42 | 50 | 49 |
| prior 1-min move: middle third | 14023 | +2.2 | +0.0 | 43 | 44 | 43 |
| prior 1-min move: highest third (> -33.1 bps) | 42137 | -0.5 | +0.0 | 38 | 38 | 34 |
| prior 5-min move ≤ −300 bps (the biggest flushes) | 3546 | +1.0 | -11.7 | 42 | 52 | 51 |
| prior 5-min move −300 … −150 bps | 9226 | +1.0 | -4.9 | 42 | 49 | 42 |
| prior 5-min move −150 … −75 bps | 15379 | -0.1 | -1.3 | 41 | 44 | 38 |
| prior 5-min move −75 … 0 bps | 26107 | +0.1 | +0.0 | 36 | 35 | 36 |
| prior 5-min move > 0 (price rose into the cluster) | 8781 | -3.7 | +0.0 | 44 | 43 | 40 |
| episode lasted 0 s after the start anchor (3 prints, then 30 s quiet) | 27730 | -0.3 | +0.0 | 40 | 41 | 33 |
| episode lasted 1–30 s | 31197 | +0.1 | -0.1 | 40 | 41 | 39 |
| episode lasted 31–120 s | 11557 | +1.7 | -0.0 | 41 | 43 | 44 |
| episode lasted 121–600 s | 770 | +0.4 | -7.4 | 38 | 51 | 50 |
| episode lasted > 600 s | 1 | -425.5 | -425.5 | 0 | 100 | 100 |
| the 10 % of coins with the most episodes | 39054 | -0.6 | -0.3 | 38 | 40 | 42 |
| the other 90 % of coins | 32201 | +1.2 | +0.0 | 41 | 43 | 33 |

### 2. Slices — start anchor, h = 300 s

| slice | episodes (valid) | mean bps | median bps | of 100: down > 6,3 | of 100: up > 6,3 | of 100: a new print within h |
|---|---|---|---|---|---|---|
| all readable episodes | 73015 | +2.7 | -2.9 | 43 | 48 | — |
| matched (primary line) | 34804 | +0.4 | -2.6 | 42 | 47 | — |
| unmatched (no quiet moment of the same prior move) | 38211 | +4.7 | -3.3 | 45 | 48 | — |
| prior 1-min move: lowest third (≤ -75.7 bps, the biggest falls) | 22347 | +1.8 | -9.3 | 45 | 51 | — |
| prior 1-min move: middle third | 20952 | +0.0 | -4.7 | 43 | 49 | — |
| prior 1-min move: highest third (> -33.1 bps) | 21757 | +0.9 | -0.5 | 42 | 43 | — |
| prior 5-min move ≤ −300 bps (the biggest flushes) | 3069 | -3.2 | -27.1 | 44 | 53 | — |
| prior 5-min move −300 … −150 bps | 9673 | -0.7 | -10.9 | 44 | 51 | — |
| prior 5-min move −150 … −75 bps | 16976 | +0.2 | -6.5 | 43 | 50 | — |
| prior 5-min move −75 … 0 bps | 25461 | +0.1 | -1.9 | 41 | 45 | — |
| prior 5-min move > 0 (price rose into the cluster) | 8209 | +2.7 | +5.1 | 49 | 45 | — |
| episode lasted 0 s after the start anchor (3 prints, then 30 s quiet) | 29105 | -13.8 | -9.0 | 39 | 52 | — |
| episode lasted 1–30 s | 31621 | -10.7 | -6.3 | 41 | 50 | — |
| episode lasted 31–120 s | 11525 | +61.3 | +22.3 | 60 | 32 | — |
| episode lasted 121–600 s | 763 | +293.5 | +163.2 | 86 | 10 | — |
| episode lasted > 600 s | 1 | +1759.1 | +1759.1 | 100 | 0 | — |
| the 10 % of coins with the most episodes | 39259 | -0.7 | -2.2 | 43 | 47 | — |
| the other 90 % of coins | 33756 | +6.6 | -3.9 | 44 | 48 | — |

### 2. Slices — end anchor, h = 300 s

| slice | episodes (valid) | mean bps | median bps | of 100: down > 6,3 | of 100: up > 6,3 | of 100: a new print within h |
|---|---|---|---|---|---|---|
| all readable episodes | 69255 | +0.8 | -1.6 | 44 | 47 | 72 |
| matched (primary line) | 36115 | +0.9 | -1.2 | 43 | 45 | 69 |
| unmatched (no quiet moment of the same prior move) | 33140 | +0.6 | -2.4 | 46 | 48 | 75 |
| prior 1-min move: lowest third (≤ -75.7 bps, the biggest falls) | 10455 | +7.9 | -2.6 | 47 | 49 | 82 |
| prior 1-min move: middle third | 13562 | +3.4 | -1.6 | 46 | 47 | 75 |
| prior 1-min move: highest third (> -33.1 bps) | 41304 | -2.3 | -1.6 | 43 | 46 | 70 |
| prior 5-min move ≤ −300 bps (the biggest flushes) | 3507 | -6.7 | -21.2 | 45 | 53 | 82 |
| prior 5-min move −300 … −150 bps | 9002 | +2.0 | -7.2 | 45 | 50 | 76 |
| prior 5-min move −150 … −75 bps | 15116 | +0.4 | -3.9 | 44 | 48 | 72 |
| prior 5-min move −75 … 0 bps | 25566 | +1.1 | -0.0 | 43 | 43 | 70 |
| prior 5-min move > 0 (price rose into the cluster) | 8740 | -2.2 | +4.1 | 49 | 45 | 81 |
| episode lasted 0 s after the start anchor (3 prints, then 30 s quiet) | 26836 | +2.5 | +0.0 | 45 | 45 | 68 |
| episode lasted 1–30 s | 30357 | +0.2 | -2.0 | 44 | 47 | 74 |
| episode lasted 31–120 s | 11291 | +0.4 | -3.7 | 43 | 48 | 77 |
| episode lasted 121–600 s | 770 | -33.1 | -18.8 | 38 | 56 | 77 |
| episode lasted > 600 s | 1 | +67.0 | +67.0 | 100 | 0 | 100 |
| the 10 % of coins with the most episodes | 38694 | -1.5 | -0.9 | 44 | 46 | 78 |
| the other 90 % of coins | 30561 | +3.6 | -2.9 | 44 | 48 | 65 |
