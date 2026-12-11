## (b) RAW event return of all readable episodes — no control, no re-match (critic round 22 item 2; description of the stored rows)

+ = price down after the anchor, bps from the quasi-mid at the anchor second; down / up = beyond ±6.3 bps (cost scale, not a net result). Resumption = a new long-liquidation print of the coin in (anchor, anchor + h] (end anchor only; the end anchor already holds 30 s without a print).

### 1. All readable episodes, every horizon

| anchor | h | episodes (valid of all) | mean bps | median bps | of 100: down (> 0) | of 100: down > 6,3 | of 100: up > 6,3 | of 100: a new print within h |
|---|---|---|---|---|---|---|---|---|
| start | 5 s | 83246 of 91129 | -0.6 | -0.5 | 43 | 24 | 29 | — |
| start | 15 s | 80026 of 91129 | -0.5 | -1.3 | 44 | 31 | 38 | — |
| start | 30 s | 78116 of 91129 | -0.1 | -1.8 | 45 | 35 | 42 | — |
| start | 60 s | 76389 of 91129 | +0.9 | -2.5 | 46 | 38 | 45 | — |
| start | 120 s | 74888 of 91129 | +1.7 | -2.7 | 47 | 41 | 46 | — |
| start | 300 s | 73015 of 91129 | +2.7 | -2.9 | 48 | 43 | 48 | — |
| end | 5 s | 72762 of 91129 | -0.5 | +0.0 | 45 | 23 | 25 | 6 |
| end | 15 s | 72176 of 91129 | -1.1 | +0.0 | 47 | 32 | 34 | 15 |
| end | 30 s | 71548 of 91129 | -0.6 | +0.0 | 48 | 36 | 38 | 25 |
| end | 60 s | 71255 of 91129 | +0.2 | -0.0 | 48 | 40 | 41 | 38 |
| end | 120 s | 70475 of 91129 | +0.2 | -1.6 | 48 | 41 | 45 | 53 |
| end | 300 s | 69255 of 91129 | +0.8 | -1.6 | 48 | 44 | 47 | 72 |

### 1b. Raw price path after the anchor by flush size; + = price down

The median alone misleads for the big flushes: the median says «price up» (−21 … −27 bps at 5 min) but the mean is only −3 … −7: a small majority bounces, a large minority keeps falling and falls far enough to offset most of the bounce in the mean. Read the «of 100: up / down beyond 6,3» table with the mean beside it, never the median alone. Valid n = episodes whose price is readable at the horizon; «of all» = every episode of the class (the valid share falls with the horizon and is not a random loss).


**end anchor** — mean / median bps (valid of all)

| flush class | 5 s | 15 s | 30 s | 60 s | 120 s | 300 s |
|---|---|---|---|---|---|---|
| all readable episodes | -0.5 / +0.0 (72762 of 91129) | -1.1 / +0.0 (72176 of 91129) | -0.6 / +0.0 (71548 of 91129) | +0.2 / -0.0 (71255 of 91129) | +0.2 / -1.6 (70475 of 91129) | +0.8 / -1.6 (69255 of 91129) |
| prior 5-min move ≤ −300 bps (the biggest flushes) | -2.3 / -2.7 (3574 of 3588) | -5.9 / -7.5 (3569 of 3588) | -4.9 / -10.6 (3552 of 3588) | +1.0 / -11.7 (3546 of 3588) | +0.5 / -17.5 (3540 of 3588) | -6.7 / -21.2 (3507 of 3588) |
| prior 5-min move −300 … −150 bps | -0.9 / -0.7 (9343 of 9555) | -1.7 / -2.5 (9276 of 9555) | -1.1 / -3.1 (9224 of 9555) | +1.0 / -4.9 (9226 of 9555) | +1.4 / -5.9 (9122 of 9555) | +2.0 / -7.2 (9002 of 9555) |
| prior 5-min move −150 … −75 bps | -0.4 / +0.0 (15702 of 16533) | -0.6 / -0.7 (15582 of 16533) | -0.4 / -0.6 (15478 of 16533) | -0.1 / -1.3 (15379 of 16533) | -0.7 / -3.4 (15278 of 16533) | +0.4 / -3.9 (15116 of 16533) |
| prior 5-min move −75 … 0 bps | -0.1 / +0.0 (26293 of 27888) | -0.1 / +0.0 (26170 of 27888) | +0.0 / +0.0 (26006 of 27888) | +0.1 / +0.0 (26107 of 27888) | -0.1 / -0.5 (25851 of 27888) | +1.1 / -0.0 (25566 of 27888) |
| prior 5-min move > 0 (price rose into the cluster) | -0.5 / +0.0 (8762 of 8976) | -2.4 / +0.0 (8752 of 8976) | -2.1 / +0.0 (8761 of 8976) | -3.7 / +0.0 (8781 of 8976) | -4.2 / +1.5 (8739 of 8976) | -2.2 / +4.1 (8740 of 8976) |
| episode lasted 0 s after the start anchor (3 prints, then 30 s quiet) | -0.2 / +0.0 (28452 of 39858) | -0.6 / +0.0 (28157 of 39858) | -0.3 / +0.0 (27896 of 39858) | -0.3 / +0.0 (27730 of 39858) | +0.0 / -0.9 (27353 of 39858) | +2.5 / +0.0 (26836 of 39858) |
| episode lasted 1–30 s | -0.4 / +0.0 (31884 of 37710) | -0.9 / +0.0 (31632 of 37710) | -0.4 / +0.0 (31327 of 37710) | +0.1 / -0.1 (31197 of 37710) | -0.9 / -1.7 (30847 of 37710) | +0.2 / -2.0 (30357 of 37710) |
| episode lasted 31–120 s | -0.9 / +0.0 (11646 of 12741) | -2.4 / +0.0 (11611 of 12741) | -1.6 / +0.0 (11544 of 12741) | +1.7 / -0.0 (11557 of 12741) | +3.0 / -2.4 (11502 of 12741) | +0.4 / -3.7 (11291 of 12741) |
| episode lasted 121–600 s | -5.3 / -1.2 (779 of 819) | -8.6 / -5.4 (775 of 819) | -4.8 / -7.4 (780 of 819) | +0.4 / -7.4 (770 of 819) | +3.8 / -12.6 (772 of 819) | -33.1 / -18.8 (770 of 819) |
| episode lasted > 600 s | -0.7 / -0.7 (1 of 1) | -11.3 / -11.3 (1 of 1) | -263.1 / -263.1 (1 of 1) | -425.5 / -425.5 (1 of 1) | -196.3 / -196.3 (1 of 1) | +67.0 / +67.0 (1 of 1) |

**end anchor** — of 100 valid episodes: up beyond 6.3 bps / down beyond 6.3 bps, and the mean beside

| flush class | 5 s | 15 s | 30 s | 60 s | 120 s | 300 s |
|---|---|---|---|---|---|---|
| all readable episodes | 25 up / 23 down, mean -0.5 | 34 up / 32 down, mean -1.1 | 38 up / 36 down, mean -0.6 | 41 up / 40 down, mean +0.2 | 45 up / 41 down, mean +0.2 | 47 up / 44 down, mean +0.8 |
| prior 5-min move ≤ −300 bps (the biggest flushes) | 44 up / 37 down, mean -2.3 | 51 up / 40 down, mean -5.9 | 52 up / 41 down, mean -4.9 | 52 up / 42 down, mean +1.0 | 54 up / 43 down, mean +0.5 | 53 up / 45 down, mean -6.7 |
| prior 5-min move −300 … −150 bps | 36 up / 31 down, mean -0.9 | 44 up / 37 down, mean -1.7 | 47 up / 41 down, mean -1.1 | 49 up / 42 down, mean +1.0 | 50 up / 44 down, mean +1.4 | 50 up / 45 down, mean +2.0 |
| prior 5-min move −150 … −75 bps | 26 up / 24 down, mean -0.4 | 37 up / 33 down, mean -0.6 | 41 up / 38 down, mean -0.4 | 44 up / 41 down, mean -0.1 | 47 up / 42 down, mean -0.7 | 48 up / 44 down, mean +0.4 |
| prior 5-min move −75 … 0 bps | 15 up / 15 down, mean -0.1 | 25 up / 25 down, mean -0.1 | 31 up / 31 down, mean +0.0 | 35 up / 36 down, mean +0.1 | 40 up / 38 down, mean -0.1 | 43 up / 43 down, mean +1.1 |
| prior 5-min move > 0 (price rose into the cluster) | 31 up / 32 down, mean -0.5 | 38 up / 39 down, mean -2.4 | 41 up / 41 down, mean -2.1 | 43 up / 44 down, mean -3.7 | 44 up / 46 down, mean -4.2 | 45 up / 49 down, mean -2.2 |
| episode lasted 0 s after the start anchor (3 prints, then 30 s quiet) | 23 up / 21 down, mean -0.2 | 33 up / 31 down, mean -0.6 | 37 up / 36 down, mean -0.3 | 41 up / 40 down, mean -0.3 | 44 up / 41 down, mean +0.0 | 45 up / 45 down, mean +2.5 |
| episode lasted 1–30 s | 25 up / 23 down, mean -0.4 | 34 up / 31 down, mean -0.9 | 38 up / 36 down, mean -0.4 | 41 up / 40 down, mean +0.1 | 45 up / 41 down, mean -0.9 | 47 up / 44 down, mean +0.2 |
| episode lasted 31–120 s | 28 up / 25 down, mean -0.9 | 36 up / 34 down, mean -2.4 | 40 up / 38 down, mean -1.6 | 43 up / 41 down, mean +1.7 | 46 up / 41 down, mean +3.0 | 48 up / 43 down, mean +0.4 |
| episode lasted 121–600 s | 39 up / 27 down, mean -5.3 | 49 up / 34 down, mean -8.6 | 51 up / 35 down, mean -4.8 | 51 up / 38 down, mean +0.4 | 54 up / 37 down, mean +3.8 | 56 up / 38 down, mean -33.1 |
| episode lasted > 600 s | 0 up / 0 down, mean -0.7 | 100 up / 0 down, mean -11.3 | 100 up / 0 down, mean -263.1 | 100 up / 0 down, mean -425.5 | 100 up / 0 down, mean -196.3 | 0 up / 100 down, mean +67.0 |

**start anchor** — mean / median bps (valid of all) (the duration classes are look-ahead for a start anchor)

| flush class | 5 s | 15 s | 30 s | 60 s | 120 s | 300 s |
|---|---|---|---|---|---|---|
| all readable episodes | -0.6 / -0.5 (83246 of 91129) | -0.5 / -1.3 (80026 of 91129) | -0.1 / -1.8 (78116 of 91129) | +0.9 / -2.5 (76389 of 91129) | +1.7 / -2.7 (74888 of 91129) | +2.7 / -2.9 (73015 of 91129) |
| prior 5-min move ≤ −300 bps (the biggest flushes) | -1.9 / -5.7 (3163 of 3165) | -1.7 / -13.1 (3147 of 3165) | -0.7 / -16.8 (3140 of 3165) | +0.7 / -19.0 (3128 of 3165) | +2.5 / -20.3 (3104 of 3165) | -3.2 / -27.1 (3069 of 3165) |
| prior 5-min move −300 … −150 bps | -1.0 / -2.8 (10337 of 10406) | -1.1 / -5.0 (10210 of 10406) | -1.3 / -7.5 (10131 of 10406) | -1.8 / -10.5 (9984 of 10406) | -2.0 / -13.0 (9856 of 10406) | -0.7 / -10.9 (9673 of 10406) |
| prior 5-min move −150 … −75 bps | -0.4 / -1.1 (18584 of 19029) | -0.5 / -2.2 (18176 of 19029) | +0.0 / -2.9 (17757 of 19029) | -0.2 / -4.6 (17575 of 19029) | +1.2 / -4.9 (17260 of 19029) | +0.2 / -6.5 (16976 of 19029) |
| prior 5-min move −75 … 0 bps | +0.0 / -0.0 (27248 of 28200) | +0.1 / -0.4 (26646 of 28200) | +0.2 / -0.7 (26357 of 28200) | +0.4 / -0.9 (26073 of 28200) | +0.4 / -1.1 (25817 of 28200) | +0.1 / -1.9 (25461 of 28200) |
| prior 5-min move > 0 (price rose into the cluster) | -1.5 / +0.0 (8306 of 8474) | -1.5 / +0.0 (8266 of 8474) | -3.1 / -0.3 (8254 of 8474) | -5.9 / -1.0 (8242 of 8474) | -6.3 / +0.0 (8234 of 8474) | +2.7 / +5.1 (8209 of 8474) |
| episode lasted 0 s after the start anchor (3 prints, then 30 s quiet) | -6.1 / -3.1 (34362 of 39858) | -12.0 / -6.7 (32182 of 39858) | -15.8 / -9.0 (31191 of 39858) | -15.9 / -9.3 (30517 of 39858) | -15.4 / -9.5 (29914 of 39858) | -13.8 / -9.0 (29105 of 39858) |
| episode lasted 1–30 s | +2.4 / +0.6 (35981 of 37710) | +2.3 / +1.0 (35027 of 37710) | -4.3 / -1.8 (34083 of 37710) | -10.8 / -4.7 (33118 of 37710) | -10.4 / -5.6 (32445 of 37710) | -10.7 / -6.3 (31621 of 37710) |
| episode lasted 31–120 s | +5.4 / +1.3 (12130 of 12741) | +20.5 / +7.6 (12049 of 12741) | +48.5 / +23.3 (12077 of 12741) | +67.9 / +29.6 (11985 of 12741) | +59.9 / +26.2 (11760 of 12741) | +61.3 / +22.3 (11525 of 12741) |
| episode lasted 121–600 s | +6.2 / +2.6 (772 of 819) | +25.4 / +10.8 (767 of 819) | +63.6 / +32.0 (764 of 819) | +132.2 / +76.3 (768 of 819) | +287.5 / +191.8 (768 of 819) | +293.5 / +163.2 (763 of 819) |
| episode lasted > 600 s | -86.1 / -86.1 (1 of 1) | +16.8 / +16.8 (1 of 1) | -41.5 / -41.5 (1 of 1) | -140.2 / -140.2 (1 of 1) | -41.0 / -41.0 (1 of 1) | +1759.1 / +1759.1 (1 of 1) |

**start anchor** — of 100 valid episodes: up beyond 6.3 bps / down beyond 6.3 bps, and the mean beside

| flush class | 5 s | 15 s | 30 s | 60 s | 120 s | 300 s |
|---|---|---|---|---|---|---|
| all readable episodes | 29 up / 24 down, mean -0.6 | 38 up / 31 down, mean -0.5 | 42 up / 35 down, mean -0.1 | 45 up / 38 down, mean +0.9 | 46 up / 41 down, mean +1.7 | 48 up / 43 down, mean +2.7 |
| prior 5-min move ≤ −300 bps (the biggest flushes) | 50 up / 38 down, mean -1.9 | 54 up / 38 down, mean -1.7 | 55 up / 39 down, mean -0.7 | 55 up / 41 down, mean +0.7 | 54 up / 43 down, mean +2.5 | 53 up / 44 down, mean -3.2 |
| prior 5-min move −300 … −150 bps | 43 up / 32 down, mean -1.0 | 49 up / 36 down, mean -1.1 | 51 up / 38 down, mean -1.3 | 53 up / 39 down, mean -1.8 | 53 up / 41 down, mean -2.0 | 51 up / 44 down, mean -0.7 |
| prior 5-min move −150 … −75 bps | 32 up / 26 down, mean -0.4 | 41 up / 33 down, mean -0.5 | 45 up / 36 down, mean +0.0 | 48 up / 38 down, mean -0.2 | 49 up / 41 down, mean +1.2 | 50 up / 43 down, mean +0.2 |
| prior 5-min move −75 … 0 bps | 18 up / 16 down, mean +0.0 | 28 up / 25 down, mean +0.1 | 34 up / 30 down, mean +0.2 | 38 up / 34 down, mean +0.4 | 42 up / 38 down, mean +0.4 | 45 up / 41 down, mean +0.1 |
| prior 5-min move > 0 (price rose into the cluster) | 35 up / 32 down, mean -1.5 | 40 up / 38 down, mean -1.5 | 43 up / 41 down, mean -3.1 | 45 up / 43 down, mean -5.9 | 46 up / 45 down, mean -6.3 | 45 up / 49 down, mean +2.7 |
| episode lasted 0 s after the start anchor (3 prints, then 30 s quiet) | 37 up / 12 down, mean -6.1 | 51 up / 15 down, mean -12.0 | 56 up / 19 down, mean -15.8 | 55 up / 26 down, mean -15.9 | 53 up / 33 down, mean -15.4 | 52 up / 39 down, mean -13.8 |
| episode lasted 1–30 s | 24 up / 31 down, mean +2.4 | 32 up / 38 down, mean +2.3 | 41 up / 34 down, mean -4.3 | 48 up / 33 down, mean -10.8 | 49 up / 37 down, mean -10.4 | 50 up / 41 down, mean -10.7 |
| episode lasted 31–120 s | 22 up / 33 down, mean +5.4 | 17 up / 53 down, mean +20.5 | 8 up / 76 down, mean +48.5 | 13 up / 74 down, mean +67.9 | 22 up / 67 down, mean +59.9 | 32 up / 60 down, mean +61.3 |
| episode lasted 121–600 s | 24 up / 40 down, mean +6.2 | 19 up / 57 down, mean +25.4 | 10 up / 77 down, mean +63.6 | 7 up / 88 down, mean +132.2 | 5 up / 94 down, mean +287.5 | 10 up / 86 down, mean +293.5 |
| episode lasted > 600 s | 100 up / 0 down, mean -86.1 | 0 up / 100 down, mean +16.8 | 100 up / 0 down, mean -41.5 | 100 up / 0 down, mean -140.2 | 100 up / 0 down, mean -41.0 | 0 up / 100 down, mean +1759.1 |

### 2. Slices — start anchor, h = 60 s

| slice | episodes (valid of all) | mean bps | median bps | of 100: down > 6,3 | of 100: up > 6,3 | of 100: a new print within h |
|---|---|---|---|---|---|---|
| all readable episodes | 76389 of 91129 | +0.9 | -2.5 | 38 | 45 | — |
| matched (primary line) | 35574 of 37657 | +0.4 | -1.7 | 36 | 42 | — |
| unmatched (no quiet moment of the same prior move) | 40815 of 53472 | +1.5 | -3.6 | 39 | 47 | — |
| prior 1-min move: lowest third (≤ -75.7 bps, the biggest falls) | 23018 of 23926 | -1.1 | -10.2 | 40 | 52 | — |
| prior 1-min move: middle third | 21783 of 23926 | +0.5 | -2.9 | 38 | 45 | — |
| prior 1-min move: highest third (> -33.1 bps) | 22178 of 23925 | +0.1 | -0.4 | 34 | 36 | — |
| prior 5-min move ≤ −300 bps (the biggest flushes) | 3128 of 3165 | +0.7 | -19.0 | 41 | 55 | — |
| prior 5-min move −300 … −150 bps | 9984 of 10406 | -1.8 | -10.5 | 39 | 53 | — |
| prior 5-min move −150 … −75 bps | 17575 of 19029 | -0.2 | -4.6 | 38 | 48 | — |
| prior 5-min move −75 … 0 bps | 26073 of 28200 | +0.4 | -0.9 | 34 | 38 | — |
| prior 5-min move > 0 (price rose into the cluster) | 8242 of 8474 | -5.9 | -1.0 | 43 | 45 | — |
| episode lasted 0 s after the start anchor (3 prints, then 30 s quiet) | 30517 of 39858 | -15.9 | -9.3 | 26 | 55 | — |
| episode lasted 1–30 s | 33118 of 37710 | -10.8 | -4.7 | 33 | 48 | — |
| episode lasted 31–120 s | 11985 of 12741 | +67.9 | +29.6 | 74 | 13 | — |
| episode lasted 121–600 s | 768 of 819 | +132.2 | +76.3 | 88 | 7 | — |
| episode lasted > 600 s | 1 of 1 | -140.2 | -140.2 | 0 | 100 | — |
| the 10 % of coins with the most episodes | 39790 of 41395 | +0.1 | -1.6 | 37 | 43 | — |
| the other 90 % of coins | 36599 of 49734 | +1.8 | -3.7 | 38 | 47 | — |

### 2. Slices — end anchor, h = 60 s

| slice | episodes (valid of all) | mean bps | median bps | of 100: down > 6,3 | of 100: up > 6,3 | of 100: a new print within h |
|---|---|---|---|---|---|---|
| all readable episodes | 71255 of 91129 | +0.2 | -0.0 | 40 | 41 | 38 |
| matched (primary line) | 36825 of 39030 | +0.2 | +0.0 | 38 | 38 | 35 |
| unmatched (no quiet moment of the same prior move) | 34430 of 52099 | +0.3 | -1.2 | 42 | 45 | 41 |
| prior 1-min move: lowest third (≤ -75.7 bps, the biggest falls) | 10677 of 11057 | -1.0 | -6.6 | 42 | 50 | 49 |
| prior 1-min move: middle third | 14023 of 15198 | +2.2 | +0.0 | 43 | 44 | 43 |
| prior 1-min move: highest third (> -33.1 bps) | 42137 of 45220 | -0.5 | +0.0 | 38 | 38 | 34 |
| prior 5-min move ≤ −300 bps (the biggest flushes) | 3546 of 3588 | +1.0 | -11.7 | 42 | 52 | 51 |
| prior 5-min move −300 … −150 bps | 9226 of 9555 | +1.0 | -4.9 | 42 | 49 | 42 |
| prior 5-min move −150 … −75 bps | 15379 of 16533 | -0.1 | -1.3 | 41 | 44 | 38 |
| prior 5-min move −75 … 0 bps | 26107 of 27888 | +0.1 | +0.0 | 36 | 35 | 36 |
| prior 5-min move > 0 (price rose into the cluster) | 8781 of 8976 | -3.7 | +0.0 | 44 | 43 | 40 |
| episode lasted 0 s after the start anchor (3 prints, then 30 s quiet) | 27730 of 39858 | -0.3 | +0.0 | 40 | 41 | 33 |
| episode lasted 1–30 s | 31197 of 37710 | +0.1 | -0.1 | 40 | 41 | 39 |
| episode lasted 31–120 s | 11557 of 12741 | +1.7 | -0.0 | 41 | 43 | 44 |
| episode lasted 121–600 s | 770 of 819 | +0.4 | -7.4 | 38 | 51 | 50 |
| episode lasted > 600 s | 1 of 1 | -425.5 | -425.5 | 0 | 100 | 100 |
| the 10 % of coins with the most episodes | 39054 of 41395 | -0.6 | -0.3 | 38 | 40 | 42 |
| the other 90 % of coins | 32201 of 49734 | +1.2 | +0.0 | 41 | 43 | 33 |

### 2. Slices — start anchor, h = 300 s

| slice | episodes (valid of all) | mean bps | median bps | of 100: down > 6,3 | of 100: up > 6,3 | of 100: a new print within h |
|---|---|---|---|---|---|---|
| all readable episodes | 73015 of 91129 | +2.7 | -2.9 | 43 | 48 | — |
| matched (primary line) | 34804 of 37657 | +0.4 | -2.6 | 42 | 47 | — |
| unmatched (no quiet moment of the same prior move) | 38211 of 53472 | +4.7 | -3.3 | 45 | 48 | — |
| prior 1-min move: lowest third (≤ -75.7 bps, the biggest falls) | 22347 of 23926 | +1.8 | -9.3 | 45 | 51 | — |
| prior 1-min move: middle third | 20952 of 23926 | +0.0 | -4.7 | 43 | 49 | — |
| prior 1-min move: highest third (> -33.1 bps) | 21757 of 23925 | +0.9 | -0.5 | 42 | 43 | — |
| prior 5-min move ≤ −300 bps (the biggest flushes) | 3069 of 3165 | -3.2 | -27.1 | 44 | 53 | — |
| prior 5-min move −300 … −150 bps | 9673 of 10406 | -0.7 | -10.9 | 44 | 51 | — |
| prior 5-min move −150 … −75 bps | 16976 of 19029 | +0.2 | -6.5 | 43 | 50 | — |
| prior 5-min move −75 … 0 bps | 25461 of 28200 | +0.1 | -1.9 | 41 | 45 | — |
| prior 5-min move > 0 (price rose into the cluster) | 8209 of 8474 | +2.7 | +5.1 | 49 | 45 | — |
| episode lasted 0 s after the start anchor (3 prints, then 30 s quiet) | 29105 of 39858 | -13.8 | -9.0 | 39 | 52 | — |
| episode lasted 1–30 s | 31621 of 37710 | -10.7 | -6.3 | 41 | 50 | — |
| episode lasted 31–120 s | 11525 of 12741 | +61.3 | +22.3 | 60 | 32 | — |
| episode lasted 121–600 s | 763 of 819 | +293.5 | +163.2 | 86 | 10 | — |
| episode lasted > 600 s | 1 of 1 | +1759.1 | +1759.1 | 100 | 0 | — |
| the 10 % of coins with the most episodes | 39259 of 41395 | -0.7 | -2.2 | 43 | 47 | — |
| the other 90 % of coins | 33756 of 49734 | +6.6 | -3.9 | 44 | 48 | — |

### 2. Slices — end anchor, h = 300 s

| slice | episodes (valid of all) | mean bps | median bps | of 100: down > 6,3 | of 100: up > 6,3 | of 100: a new print within h |
|---|---|---|---|---|---|---|
| all readable episodes | 69255 of 91129 | +0.8 | -1.6 | 44 | 47 | 72 |
| matched (primary line) | 36115 of 39030 | +0.9 | -1.2 | 43 | 45 | 69 |
| unmatched (no quiet moment of the same prior move) | 33140 of 52099 | +0.6 | -2.4 | 46 | 48 | 75 |
| prior 1-min move: lowest third (≤ -75.7 bps, the biggest falls) | 10455 of 11057 | +7.9 | -2.6 | 47 | 49 | 82 |
| prior 1-min move: middle third | 13562 of 15198 | +3.4 | -1.6 | 46 | 47 | 75 |
| prior 1-min move: highest third (> -33.1 bps) | 41304 of 45220 | -2.3 | -1.6 | 43 | 46 | 70 |
| prior 5-min move ≤ −300 bps (the biggest flushes) | 3507 of 3588 | -6.7 | -21.2 | 45 | 53 | 82 |
| prior 5-min move −300 … −150 bps | 9002 of 9555 | +2.0 | -7.2 | 45 | 50 | 76 |
| prior 5-min move −150 … −75 bps | 15116 of 16533 | +0.4 | -3.9 | 44 | 48 | 72 |
| prior 5-min move −75 … 0 bps | 25566 of 27888 | +1.1 | -0.0 | 43 | 43 | 70 |
| prior 5-min move > 0 (price rose into the cluster) | 8740 of 8976 | -2.2 | +4.1 | 49 | 45 | 81 |
| episode lasted 0 s after the start anchor (3 prints, then 30 s quiet) | 26836 of 39858 | +2.5 | +0.0 | 45 | 45 | 68 |
| episode lasted 1–30 s | 30357 of 37710 | +0.2 | -2.0 | 44 | 47 | 74 |
| episode lasted 31–120 s | 11291 of 12741 | +0.4 | -3.7 | 43 | 48 | 77 |
| episode lasted 121–600 s | 770 of 819 | -33.1 | -18.8 | 38 | 56 | 77 |
| episode lasted > 600 s | 1 of 1 | +67.0 | +67.0 | 100 | 0 | 100 |
| the 10 % of coins with the most episodes | 38694 of 41395 | -1.5 | -0.9 | 44 | 46 | 78 |
| the other 90 % of coins | 30561 of 49734 | +3.6 | -2.9 | 44 | 48 | 65 |
