# N2 cross-window check, latency 4 ms (new run `/data/tk1125/wick-n2`)

Fills entered while the coin already had `cap` or more same-side positions open (cap column; all windows of the coin together), and while a same-side position at the same price was open. `year` = the whole tape of the run (2025-12-12 .. 2026-11-13), `month` = entry date 14.10 - 13.11 UTC.

| variant | cap | fills (year) | over the cap (year) | over the cap (month) | same price open (year) | same price open (month) |
|---|---|---|---|---|---|---|
| h6c | - | 3907 | - | - | 366 | 54 |
| h6c+Gd | - | 3555 | - | - | 0 | 0 |
| nr | - | 3249 | - | - | 315 | 41 |
| nr+Gd | - | 2957 | - | - | 0 | 0 |
| nr+Gd+cap2 | 2 | 2275 | 7 | 4 | 0 | 0 |
| c: cap1 | 1 | 1600 | 4 | 2 | 0 | 0 |
| a: gate10 | - | 2699 | - | - | 0 | 0 |
| a: gate8 | - | 2496 | - | - | 0 | 0 |
| a: gate12 | - | 2802 | - | - | 0 | 0 |
| a: gate15 | - | 2879 | - | - | 0 | 0 |
| b: gate10+cap1 | 1 | 1550 | 3 | 2 | 0 | 0 |
| d: gate10+BE60 | - | 2590 | - | - | 0 | 0 |
| d: gate10+BE120 | - | 2655 | - | - | 0 | 0 |
| d: gate10+BE300 | - | 2684 | - | - | 0 | 0 |
| d2: gate10+tout60 | - | 2699 | - | - | 0 | 0 |
| d2: gate10+tout120 | - | 2699 | - | - | 0 | 0 |
| d2: gate10+tout300 | - | 2699 | - | - | 0 | 0 |
| e: gate10+stop10V | - | 2607 | - | - | 0 | 0 |
| e: gate10+stop15V | - | 2662 | - | - | 0 | 0 |
| e: gate10+stop20V | - | 2677 | - | - | 0 | 0 |
| f: gate10+leg1V | - | 2522 | - | - | 0 | 0 |
| f: gate10+leg0.5V | - | 2458 | - | - | 0 | 0 |
| f: gate10+leg2V | - | 2595 | - | - | 0 | 0 |
| g: gate10+stop15V+tout120 | - | 2667 | - | - | 0 | 0 |

Fills over the cap (first 12 per variant):
- nr+Gd+cap2: AINUSDT long entry 06.11 08:53:28.471 GMT+4 price 0.11585, 2 open before
- nr+Gd+cap2: AINUSDT long entry 06.11 08:53:28.473 GMT+4 price 0.11498, 3 open before
- nr+Gd+cap2: ICNTUSDT short entry 07.11 15:22:01.181 GMT+4 price 0.3123, 2 open before
- nr+Gd+cap2: ICNTUSDT short entry 07.11 15:22:01.852 GMT+4 price 0.3127, 3 open before
- nr+Gd+cap2: PTBUSDT short entry 05.08 18:29:19.546 GMT+4 price 0.0009, 2 open before
- nr+Gd+cap2: PTBUSDT short entry 05.08 18:29:19.621 GMT+4 price 0.000902, 3 open before
- nr+Gd+cap2: SKYAIUSDT short entry 22.05 15:03:00.647 GMT+4 price 0.26614, 2 open before
- c: cap1: AINUSDT long entry 06.11 08:53:28.471 GMT+4 price 0.11585, 1 open before
- c: cap1: ICNTUSDT short entry 07.11 15:22:01.181 GMT+4 price 0.3123, 1 open before
- c: cap1: PTBUSDT short entry 05.08 18:29:19.546 GMT+4 price 0.0009, 1 open before
- c: cap1: SKYAIUSDT short entry 22.05 15:03:00.647 GMT+4 price 0.26614, 1 open before
- b: gate10+cap1: AINUSDT long entry 06.11 08:54:31.853 GMT+4 price 0.12253, 1 open before
- b: gate10+cap1: ICNTUSDT short entry 07.11 15:22:09.684 GMT+4 price 0.3133, 1 open before
- b: gate10+cap1: SKYAIUSDT short entry 22.05 15:03:00.647 GMT+4 price 0.26614, 1 open before
