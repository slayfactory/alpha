# N2 cross-window check, latency 2 ms (new run `/data/tk1125/wick-n2x-lat2`, compared with the first run `/data/tk1125/wick-n2-lat2`)

Fills entered while the coin already had `cap` or more same-side positions open (cap column; all windows of the coin together), and while a same-side position at the same price was open. `year` = the whole tape of the run (2025-12-12 .. 2026-11-13), `month` = entry date 14.10 - 13.11 UTC.

| variant | cap | fills (year) | over the cap (year) | over the cap (month) | same price open (year) | same price open (month) | removed by the carry (year / month) | added | same fill, other exit |
|---|---|---|---|---|---|---|---|---|---|
| h6c | - | 3913 | - | - | 362 | 54 | 0 / 0 | 0 | 0 |
| h6c+Gd | - | 3565 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| nr | - | 3246 | - | - | 311 | 41 | 0 / 0 | 0 | 0 |
| nr+Gd | - | 2959 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| nr+Gd+cap2 | 2 | 2269 | 0 | 0 | 0 | 0 | 7 / 4 | 0 | 0 |
| c: cap1 | 1 | 1596 | 0 | 0 | 0 | 0 | 4 / 2 | 0 | 0 |
| a: gate10 | - | 2708 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| a: gate8 | - | 2504 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| a: gate12 | - | 2807 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| a: gate15 | - | 2882 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| b: gate10+cap1 | 1 | 1548 | 0 | 0 | 0 | 0 | 3 / 2 | 0 | 0 |
| d: gate10+BE60 | - | 2593 | - | - | 0 | 0 | 9 / 1 | 4 | 0 |
| d: gate10+BE120 | - | 2659 | - | - | 0 | 0 | 7 / 1 | 2 | 0 |
| d: gate10+BE300 | - | 2691 | - | - | 0 | 0 | 3 / 1 | 1 | 0 |
| d2: gate10+tout60 | - | 2708 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| d2: gate10+tout120 | - | 2708 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| d2: gate10+tout300 | - | 2708 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| e: gate10+stop10V | - | 2616 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| e: gate10+stop15V | - | 2670 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| e: gate10+stop20V | - | 2686 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| f: gate10+leg1V | - | 2530 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| f: gate10+leg0.5V | - | 2465 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| f: gate10+leg2V | - | 2603 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |
| g: gate10+stop15V+tout120 | - | 2675 | - | - | 0 | 0 | 0 / 0 | 0 | 0 |

Month net $ per coin that moved between the first run and this one (a coin with any difference in a variant's month $; the variants with a cap only):

| coin | variant | first run: fills / net $ | carry: fills / net $ | Δ $ |
|---|---|---|---|---|
| AINUSDT | nr+Gd+cap2 | 84 / +420 | 82 / +418 | -2 |
| ICNTUSDT | nr+Gd+cap2 | 12 / -20 | 10 / -8 | +12 |
| AINUSDT | c: cap1 | 62 / +267 | 61 / +267 | +1 |
| ICNTUSDT | c: cap1 | 8 / -0 | 7 / +6 | +6 |
| AINUSDT | b: gate10+cap1 | 60 / +248 | 59 / +276 | +28 |
| ICNTUSDT | b: gate10+cap1 | 8 / +1 | 7 / +6 | +5 |
