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
