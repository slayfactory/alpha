# H-576: the hour in which Binance changes a contract's margin tiers (TK-1127)

Label only, no verdict. Task of 25.12.2026 (coordinator), owner: «а ты пробовал ивент дривен приколы?». The verifier returned
b9e4e888c (`docs/research/reviews/tk1127-verifier-2026-12-25-margin-tiers.md`); the numbers here are those after the repair.

## The rows
Code `looks/src/notices/tiers/` (`alpha-look notices-tiers --stage parse | count`). Tables: `margin-tiers/tiers.tsv` (a row a post
and contract), `drops.tsv`, `parse.txt`. The first tables were committed before any price (56d2ccd3e).

- Posts: 110 past (title has «tier» and «leverage», not a delisting, released 1.01.2024 - 11.12.2025) and the 3 of the seen days.
- Rows kept: 548. Open half 202, closed half 297, 1 April 2025 7, seen 42. Days of T: 37 open, 37 closed (days in order, odd =
  open; 1 April 2025 apart). No day changed its half in the repair.
  T is the start: many posts say the update takes up to 30 minutes or an hour.
- Open positions: the post says they are affected in 542 rows, not affected in 6.
- Class (largest notional at the old top leverage, maintenance rate at 50 000 $): counts in `parse.txt`; no row is «unknown».

Dropped, a contract row each:

| rows | why |
|---|---|
| 398 | the post was released at or after the time of the change: nobody could stand ready |
| 36 | time of the change outside 1.01.2024 - 11.12.2025 |
| 10 | COIN-M table |
| 2 | LYNUSDT (owner's word) |
| 1 | no daily files for the contract (the post writes APRAUSDT) |
| 1 | post without a USDⓈ-M table (COIN-M only) |
| 1 | named in a post without a table: ZECUSDT, the exchange took it out (note of 10.10.2025) |

At the 398: 46 of those 47 posts say «has updated», the 47th lists two past times; all 398 rows leave open positions alone.

Added to the brief's words: the row «released at or after T»; a comparison day that is a day of the closed half is not read either.

## The counts, open half (202 rows, 35 posts)
Tables: `margin-tiers/counts.tsv` (all measured), `looks.tsv` (a row per contract and day). A stick: a 1-minute candle of 5 %
range or more. Other days: the same coin, the same hour, 7 days and 1 day before and 1 day after.

**The bar for a page was «at least twice the sticks of the other hours». It is not reached: 1.46 times. No page is written, the
closed half stays closed.**

| share of contracts with a stick | day of T | other days | difference, 95 % by posts (points) |
|---|---|---|---|
| hour [T, T+60) | 4.0 % (8 of 202) | 2.7 % (12 of 443) | -1.6 to +4.7 |
| T-60 to T+180 | 7.9 % (16) | 8.8 % (39) | -9.3 to +8.2 |
| 5 % within 1 s, hour | 1.0 % (2) | 1.1 % (5) | -1.8 to +1.5 |
| 5 % within 1 s, T-60 to T+180 | 2.5 % (5) | 3.8 % (17) | -5.1 to +2.5 |

The 8 cases are 6 coins, all tightened, 5 of the 8 in a storm (3 not read). 19 of the 39 wide cases of other days are one market
minute, 21.11.2025 07:34. With a true ratio of 2 this many rows would show 2 or more only half the time (the verifier's draw, on
175 rows): under the bar, not «no difference».

- Tighter 7.3 % against 4.8 % in the hour; looser none of 46 (none of 103 on other days); mixed and same none in the hour.
- Announced a day or more ahead: 2.7 % against 1.1 % (4 and 4 cases, a group picked after the look). 2 - 24 h: 14.3 against 11.8;
  under 2 h: 5.3 against 6.7.
- A coin calm the day before (24 h range up to 11.2 %): no stick in the hour on either side. A stormy one: 5.8 against 5.6.
- When in the hour: the 8 cases are too few for a place. Sticky minutes after T+60 are more on the day of T (29 against 19 a
  100 looks); one contract (UXLINK, 23.09.2025) holds 44 of the 58.
- Which way, how far: the widest minute of the 8 closed up in 3, down in 5; median 6.0 % (other days: up 8, down 4, 6.9 %).
- Way from T, mean (median), %, before fees; a short is the mirror:

| | +5 | +15 | +60 | +180 |
|---|---|---|---|---|
| day of T | 0.11 (0.04) | 0.05 (0.02) | 0.37 (0.28) | 0.40 (0.20) |
| other days | -0.02 (0.03) | 0.01 (0.06) | 0.25 (0.19) | -0.36 (-0.04) |

- Open interest from T-5: at +60 mean -0.23 % against +0.17 %, up in 42 % against 53 %; at +180 -0.38 against -0.06.

### Can the side be known before T? A count, no model
Way at +60 on the day of T, open rows below / above the middle of each sign (mean %, share up): funding 0.44, 64 % / 0.13, 61 %;
top traders' positions long/short 0.55, 60 % / 0.18, 65 %; top traders' accounts 0.23, 55 % / 0.50, 70 %; all accounts 0.32,
56 % / 0.41, 69 %; way of the 24 h before 0.22, 70 % / 0.52, 64 %; open interest in dollars over the new tier 0.64, 76 % /
-0.06, 61 %. No band was drawn. On the 8 sticky hours the groups are of 0 to 6 rows: nothing to read.

### The own rows
- 1 April 2025 (7 contracts, post 3 h ahead, T = 10:30): ACTUSDT a stick from minute +2, widest minute 59 %, way at +60 -52 %;
  the other six have no stick in the hour.
- The seen days (42 rows): hour 4.8 % against 2.4 %; VELODROMEUSDT 16 % at minute +30 on 16.10.

## The repair after the verifier's RETURN
- A heading longer than 160 bytes is a heading; a Chinese contract name is a name.
- The four bodies cut at 20 000 characters were fetched whole; a body of exactly that length now stops the stage.
- A row with one tier takes the side whose table it continues, never the side of a blank; what fits none makes the class
  «unknown» (none is left).
- Every contract a post names is a row or a line of `drops.tsv`.
- Slips of the posts, read as evidently meant: a rate typed `0.65.00%` (0.65); a bound typed short (the other bound keeps the
  order).
- 37 rows are new (27 open, 10 closed), no old row is gone; the 739 earlier looks are equal again (only `class` and the open
  interest over the new tier moved, in rows whose tables were mended). The 108 looks the verifier made of the 27 lost open rows
  agree (95 equal, 13 are closed days in both).

## What was not as asked, and what was not checked
- The whole open half was counted again (7 min), not only the 27 lost rows.
- A post released at or after T is dropped (398 rows): the change was not known beforehand.
- A comparison day that is a day of the closed half is not read: day -7 is missing for 93 of 202 open rows, day +1 for 38,
  day -1 and the 24 h before for 30. The storm groups hold 172 rows.
- Prints (the 1 s move) are read only where a sticky minute exists in the window.
- The split by «existing positions are affected» is 198 rows against 4: it cannot be read.
- Nine bodies carry a dated amendment; two were changed on the day of T (202889, 237886).
- Not read again since the verifier: the repair.

## Machines
Count stage on srv: unit `tk1127-tiers-count`, 7 min, peak memory 0.7 GB.
