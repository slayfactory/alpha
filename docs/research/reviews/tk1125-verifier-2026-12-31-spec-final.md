# TK-1125 verifier: does the final text give the trade? (`spec-v10.md`, titled v11, master d7f6bbb27)

**BLIND PART, committed before any stored send, lot, `src/wickentry/`, `looks/` or older verifier record was opened.**

Second engine: `tk1125-verifier-2026-12-31-spec-final.rs.txt` (Rust, 790 lines, from sections 0 - 16 alone). Days 14 April, 7 June (the June day with the fewest stored book hours), 4, 28 and 30 December 2026; every contract but LYNUSDT; one grid, start 125 ms. Shared with the project: the tick store, the minute bars and the program that answers a stored book at a moment.

| day | sends | refused | fills | version 4 lots | $ without the brake |
|---|---|---|---|---|---|
| 14 April | 156 | 1 | 82 | 22 | 29.78 |
| 7 June | 15 | 0 | 4 | 2 | -2.28 |
| 4 December | 434 | 0 | 229 | 23 | 55.08 |
| 28 December | 36 | 0 | 19 | 12 | 55.32 |
| 30 December | 50 | 1 | 22 | 9 | 0.47 |

## Hashes (sha256, first 16)

| day | sends.tsv | lots.tsv |
|---|---|---|
| 14 April | 0020a59fb541587a | 70948bb5b3126874 |
| 7 June | 6c21db72bd5857bc | c25fb4b7e916a7ce |
| 4 December | 9b7c772934bdea42 | 38593a74ec988e7c |
| 28 December | f6e2e9181c7cec21 | d7b1888c504a6670 |
| 30 December | 8e8374c1e9f39625 | a92af533a8cc8820 |

## Where the text left a choice (written while coding)

| # | section | my choice | the other reading |
|---|---|---|---|
| K1 | 0.1 | last half hour: no blow after end - 1 860 s | «window» is not defined; the engine's window may end elsewhere |
| K2 | 1.5 | step of the arithmetic = the step of 1.2 (day before) | the step of the day itself, or of the day the window starts |
| K3 | 2.2, 4.1 | equal 5 % and 2 % count, exact integers | the stored engine's binary rounding (R1) |
| K4 | 2.3, 5 | a new blow of the coin and side sends its own order while an older one still rests | one order a coin and side |
| K5 | 5, 12.2 | the life already bounds the wait for the first bounce: no send after its end | the life counts only from the send |
| K6 | 6.3 | the last picture stamped at or before the arrival's ms, any age; prints strictly after its stamp, the arrival's ms included | before the arrival; older than 2 000 ms = none, as in 11.4 |
| K7 | 6.3 | «moved past a print» = the quote becomes the print's price; prints of both sides move it | one step past the print; only the other side's prints |
| K8 | 6.5, 12.2 | after a refusal the life is that of the latest extreme, checked at the news | the old life must also still run |
| K9 | 7.1, 9.3 | «the fill's print» = the first print of that ms beyond our price | the first matching print, or the ms's first print |
| K10 | 8.2 | $ of a print = its own price x coins; shared print by print, in time order | at our price; shared by the sum |
| K11 | 8.3 | B from the 14 kept distances, spread evenly; an extreme above the best bid counts 0; the stop on the wrong side of the best = «cannot bound» = factor 1; any age | the real levels; factor 0 |
| K12 | 9A | the limit takes prints in [trigger + 4, trigger + 104) ms | without the arrival's ms, as 6.1; or with the last instant |
| K13 | 9A | the two book sales are of what is left; either one missing = no addition | of the whole lot |
| K14 | 10.1 | a third of the coins after 8.3 | of the coins before it |
| K15 | 11.3 | a bar that falls from favour straight through zero is an exit | «in our favour» asks that the lower bar is still above zero |
| K16 | 11.4 | no book: 2 steps worse, no band charge (needs the lots of cell 1504 over the whole range) | the charge |
| K17 | 9, 11 | the stop wins when its print is before the bar's end; at the same ms the colour wins | the stop wins until the exit's arrival |
| K18 | 13, 14 | each day starts with an empty deposit and a fall of zero | carried from the day before |
