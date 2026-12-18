# N2 cross-window check, latency 4 ms (new run `/data/tk1125/wick-n2x`, compared with the first run `/data/tk1125/wick-n2`)

Fills entered while the coin already had `cap` or more same-side positions open (cap column; all windows of the coin together), and while a same-side position at the same price was open. `year` = the whole tape of the run (2025-12-12 .. 2026-11-13), `month` = entry date 14.10 - 13.11 UTC.

| variant | cap | fills (year) | over the cap (year) | over the cap (month) | same price open (year) | same price open (month) | removed by the carry (year / month) | added | same fill, other exit |
|---|---|---|---|---|---|---|---|---|---|
| h6c | - | 3907 | - | - | 366 | 54 | 0 / 0 | 0 | 0 |
| h6c+Gd | - | 3555 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| nr | - | 3249 | - | - | 315 | 41 | 0 / 0 | 0 | 0 |
| nr+Gd | - | 2957 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| nr+Gd+cap2 | 2 | 2268 | 0 | 0 | 0 | 0 | 7 / 4 | 0 | 0 |
| c: cap1 | 1 | 1596 | 0 | 0 | 0 | 0 | 4 / 2 | 0 | 0 |
| a: gate10 | - | 2699 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| a: gate8 | - | 2496 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| a: gate12 | - | 2802 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| a: gate15 | - | 2879 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| b: gate10+cap1 | 1 | 1547 | 0 | 0 | 0 | 0 | 3 / 2 | 0 | 0 |
| d: gate10+BE60 | - | 2585 | - | - | 0 | 0 | 9 / 1 | 4 | 0 |
| d: gate10+BE120 | - | 2650 | - | - | 0 | 0 | 7 / 1 | 2 | 0 |
| d: gate10+BE300 | - | 2682 | - | - | 0 | 0 | 3 / 1 | 1 | 0 |
| d2: gate10+tout60 | - | 2699 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| d2: gate10+tout120 | - | 2699 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| d2: gate10+tout300 | - | 2699 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| e: gate10+stop10V | - | 2607 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| e: gate10+stop15V | - | 2662 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| e: gate10+stop20V | - | 2677 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| f: gate10+leg1V | - | 2522 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| f: gate10+leg0.5V | - | 2458 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| f: gate10+leg2V | - | 2595 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| g: gate10+stop15V+tout120 | - | 2667 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |

Month net $ per coin that moved between the first run and this one (a coin with any difference in a variant's month $; the variants with a cap only):

| coin | variant | first run: fills / net $ | carry: fills / net $ | Δ $ |
|---|---|---|---|---|
| AINUSDT | nr+Gd+cap2 | 84 / +430 | 82 / +428 | -2 |
| ICNTUSDT | nr+Gd+cap2 | 12 / -4 | 10 / +7 | +12 |
| AINUSDT | c: cap1 | 62 / +270 | 61 / +271 | +1 |
| ICNTUSDT | c: cap1 | 8 / +15 | 7 / +22 | +6 |
| AINUSDT | b: gate10+cap1 | 59 / +244 | 58 / +272 | +28 |
| ICNTUSDT | b: gate10+cap1 | 8 / +17 | 7 / +22 | +5 |
