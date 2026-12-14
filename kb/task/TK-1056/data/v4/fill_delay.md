# TK-1056 v4 - fill delay of the touch line and the mirrored long (model on stored rows; money per fill in bps net of 6, P1 unless named)

## 1. Touch line, real, b = 1.0 %: fills / mean by delay after the break print

| anchor | all | <= 3 ms | 3 ms - 0.3 s | 0.3 - 1 s | 1 - 5 s | > 5 s |
|---|---|---|---|---|---|---|
| A0 level | 341 / -10.9 | 13 / +94.0 | 3 / +27.3 | 6 / -72.7 | 9 / +27.3 | 310 / -15.6 |
| A1 10 bps | 351 / -5.9 | 22 / +84.9 | 3 / +27.3 | 8 / -56.0 | 20 / +44.0 | 298 / -15.0 |
| A2 30 bps | 375 / -0.3 | 56 / +79.7 | 6 / +60.7 | 16 / -18.5 | 30 / +0.7 | 267 / -17.5 |
| A3 50 bps | 394 / +6.7 | 110 / +57.6 | 19 / -11.3 | 13 / +1.7 | 32 / -37.2 | 220 / -10.5 |
| A4 75 bps | 416 / +3.6 | 179 / +29.9 | 40 / -21.0 | 22 / -6.0 | 46 / -23.4 | 129 / -14.0 |

## 2. Retained fills: touch fills whose delay is above a placement delay (the fills the order would still catch; fills replaced by a later first touch are not in - an approximation, not the exact line)

| anchor | > 3.5 ms | > 20 ms | > 100 ms | > 240 ms | > 300 ms | > 1000 ms |
|---|---|---|---|---|---|---|
| A0 level | 328 / -15.1 | 328 / -15.1 | 327 / -15.4 | 326 / -15.1 | 325 / -15.4 | 319 / -14.4 |
| A1 10 bps | 329 / -12.0 | 329 / -12.0 | 328 / -12.3 | 327 / -12.0 | 326 / -12.3 | 318 / -11.2 |
| A2 30 bps | 319 / -14.4 | 318 / -14.7 | 315 / -15.1 | 314 / -15.5 | 313 / -15.8 | 297 / -15.7 |
| A3 50 bps | 284 / -13.0 | 277 / -12.1 | 273 / -12.2 | 269 / -12.3 | 265 / -13.2 | 252 / -13.9 |
| A4 75 bps | 237 / -16.2 | 222 / -15.6 | 212 / -17.0 | 203 / -16.0 | 197 / -15.3 | 175 / -16.4 |

## 3. Same-millisecond and 1-3 ms counts (touch line)

| anchor | fills | 0 ms | 1 ms | 2 ms | 3 ms | 4-10 ms |
|---|---|---|---|---|---|---|
| A0 level | 341 | 7 | 4 | 0 | 2 | 0 |
| A1 10 bps | 351 | 9 | 9 | 3 | 1 | 0 |
| A2 30 bps | 375 | 30 | 15 | 7 | 4 | 0 |
| A3 50 bps | 394 | 59 | 31 | 16 | 4 | 3 |
| A4 75 bps | 416 | 98 | 55 | 18 | 8 | 12 |

## 4. Mirrored reclaim long on lat1 (model: same fill, same 6 bps; take = the short's stop distance, stop = the short's take distance)

| anchor | fills | P1 (s 1 % / t 1 %) | P3 (take 1 % / stop 2 %) |
|---|---|---|---|
| A0 level | 339 | -0.2 | +5.0 |
| A1 10 bps | 348 | -0.1 | +3.2 |
| A2 30 bps | 370 | +0.9 | -1.1 |
| A3 50 bps | 384 | +0.8 | +2.3 |
| A4 75 bps | 404 | +2.6 | -2.2 |
