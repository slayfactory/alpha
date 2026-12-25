# H-576: the hour in which Binance changes a contract's margin tiers (TK-1127)

Label only, no verdict. Task of 25.12.2026 (coordinator), owner: «а ты пробовал ивент дривен приколы?».

## The rows, committed before any price
Code `looks/src/notices/tiers/` (`alpha-look notices-tiers --stage parse | count`). Tables: `margin-tiers/tiers.tsv` (a row a post
and contract), `drops.tsv`, `parse.txt`.

- Posts: 110 past (title has «tier» and «leverage», not a delisting, released 1.01.2024 - 11.12.2025) and the 3 of the seen days.
- Rows kept: 511. Open half 175, closed half 287, 1 April 2025 7, seen 42. Days of T: 37 open, 37 closed (days in order, odd =
  open; 1 April 2025 apart).
- Open positions: the post says they are affected in 505 rows, not affected in 6.
- Class (largest notional at the old top leverage, maintenance rate at 50 000 $): counts in `parse.txt`.

Dropped, a contract row each:

| rows | why |
|---|---|
| 398 | the post was released at or after the time of the change: nobody could stand ready |
| 36 | time of the change outside 1.01.2024 - 11.12.2025 |
| 10 | COIN-M table |
| 2 | LYNUSDT (owner's word) |
| 1 | no daily files for the contract (the post writes APRAUSDT) |
| 1 | post without a USDⓈ-M table (COIN-M only) |

Added to the brief's words: the row «released at or after T»; a comparison day that is a day of the closed half is not read either.

## The counts, open half (175 rows, 35 posts)
Tables: `margin-tiers/counts.tsv` (all measured), `looks.tsv` (a row per contract and day). A stick: a 1-minute candle of 5 %
range or more. Other days: the same coin, the same hour, 7 days and 1 day before and 1 day after.

**The bar for a page was «at least twice the sticks of the other hours». It is not reached: 1.6 times. No page is written, the
closed half stays closed.**

| share of contracts with a stick | day of T | other days | difference, 95 % by posts (points) |
|---|---|---|---|
| hour [T, T+60) | 4.6 % (8 of 175) | 2.9 % (11 of 375) | -1.7 to +5.5 |
| T-60 to T+180 | 9.1 % | 7.5 % | -4.7 to +8.6 |
| 5 % within 1 s, hour | 1.1 % (2) | 1.3 % (5) | -2.0 to +1.7 |
| 5 % within 1 s, T-60 to T+180 | 2.9 % | 3.5 % | -4.1 to +2.6 |

- Tighter 8.5 % against 5.4 % in the hour; looser none of 44 (none of 99 on other days); mixed and same none in the hour.
- Announced a day or more ahead: 3.3 % against 1.1 % (4 and 3 cases, a group picked after the look). 2 - 24 h: 14.3
  against 11.8; under 2 h: 5.3 against 6.7.
- A coin calm the day before (24 h range up to 11.9 %): no stick in the hour on either side. A stormy one: 6.9 against 6.2.
- When in the hour: the 8 cases are too few for a place. Sticky minutes after T+60 are more on the day of T (33 against 18 a
  100 looks), one contract (UXLINK, 23.09.2025) holds many of them.
- Which way, how far: the widest minute of the 8 closed up in 3, down in 5; median widest minute 6.0 % (other days: up 8, down 3, 7.2 %).
- Way from T, mean (median), %, before fees; a short is the mirror:

| | +5 | +15 | +60 | +180 |
|---|---|---|---|---|
| day of T | 0.11 (0.03) | 0.06 (0.02) | 0.39 (0.33) | 0.36 (0.23) |
| other days | -0.02 (0.03) | 0.00 (0.05) | 0.24 (0.17) | -0.30 (-0.04) |

- Open interest from T-5: at +60 mean -0.22 % against +0.16 %, up in 41 % against 53 %; at +180 -0.30 against -0.12.

### Can the side be known before T? A count, no model
Way at +60 on the day of T, open rows below / above the middle of each sign (mean %, share up): funding 0.47, 59 % / 0.15, 62 %;
top traders' positions long/short 0.61, 58 % / 0.16, 62 %; top traders' accounts 0.25, 53 % / 0.52, 67 %; all accounts 0.31,
53 % / 0.46, 67 %; way of the 24 h before 0.23, 63 % / 0.57, 65 %; open interest in dollars over the new tier 0.71, 71 % /
-0.12, 58 %. No band was drawn. On the 8 sticky hours the groups are of 0 to 6 rows: nothing to read.

### The own rows
- 1 April 2025 (7 contracts, post 3 h ahead, T = 10:30): ACTUSDT a stick from minute +2, widest minute 59 %, way at +60 -52 %;
  the other six have no stick in the hour.
- The seen days (42 rows): hour 4.8 % against 2.4 %; VELODROMEUSDT 16 % at minute +30 on 16.10.

## What was not as asked, and what was not checked
- A post released at or after T is dropped (398 rows): the change was not known beforehand.
- A comparison day that is a day of the closed half is not read: day -7 is missing for 80 of 175 open rows, day +1 for 38,
  day -1 and the 24 h before for 30. The storm groups hold 145 rows.
- Prints (the 1 s move) are read only where a sticky minute exists in the window.
- The split by «existing positions are affected» is 171 rows against 4: it cannot be read.
- Not checked: the post bodies may have been edited after release (the page says only its release time); no critic, no verifier.

## Machines
Count stage on srv: unit `tk1127-tiers-count`, 6 min, peak memory 0.6 GB.
