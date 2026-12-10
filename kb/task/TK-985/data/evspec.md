### EVENT SPEC calculator (amendment 11, PS-1349) — the yardstick for arm-3 event rules; stored first-come rows, position = deposit, L1

Exit at the event at a loss of x of the price from lot 1's entry; in P the open size is lot 1 = half the position; «overall» uses the trade's final size (approximation). % = of the deposit. S = saving per caught stop; C = cost per false alarm (win / small; C̄ = mix-weighted). p* = break-even precision = C̄ ÷ (S + C̄). Bias: cf exits exactly at −x with the measured fee — no market-exit spread / slippage, and wins that exited as maker would pay taker — so S is overstated, C understated and p* biased low; read the x 0,5 row as «x 0,3 + 20 bps». Base rates and the false-alarm mix are over all trades of the state, not over the trades that reach −x (b_x comes from the arm-3 tape). Targets: R:R is read only with month ≥ today (false alarms turn wins into small losses and raise R:R while the month falls — deviation from PS-1349 §3, stated). The smallest precision (of 100 firings N future stops) that reaches the target at recall r; MDE: the smallest precision the sample can show at 2 SE.


## K0N + e · Aug–Dec 2025 · P — N 240 trades (5 months), stops 20 (in P at the stop: 17), wins 123, small 97, lot 2 rejected (lot 1 alone for life) 79; month now +3,05 %

Stops / trades on the arm-3 window (2026 ends 13.11): 20 / 240 (stops after 13.11: 0). Break-even at S ± 2 SE (S 1,30 ± 0,21): 19…25 of 100.

Base rate (over all trades of the state, not over trades that reach −x): of 100 trades 8,3 end as a stop. Measured: stop −1,48 %, win +0,43 %, small −0,12 %.

| exit x | cf on a stop / win / small | S per caught stop | C on a win | C on a small | C̄ | break-even: of 100 firings N stops | lift over base |
|---|---|---|---|---|---|---|---|
| −0,2 % | −0,13 / −0,13 / −0,13 | 1,35 | 0,55 | +0,01 | 0,31 | 19 | ×2,3 |
| −0,3 % | −0,18 / −0,18 / −0,18 | 1,30 | 0,60 | +0,06 | 0,36 | 22 | ×2,6 |
| −0,5 % | −0,28 / −0,28 / −0,28 | 1,20 | 0,70 | +0,16 | 0,46 | 28 | ×3,3 |
| −1,0 % | −0,53 / −0,53 / −0,53 | 0,95 | 0,95 | +0,41 | 0,71 | 43 | ×5,2 |

Targets at x = 0,3 % — of 100 firings N must be future stops (recall r = share of stops caught):

| recall r | month +4 % | month +5 % | R:R 2 | R:R 3 |
|---|---|---|---|---|
| 0,25 | 52 | not reachable | not reachable | not reachable |
| 0,50 | 31 | 53 | not reachable | not reachable |
| 0,75 | 28 | 36 | 22 | not reachable |
| 1,00 | 26 | 31 | 22 | 50 |

MDE (stops over the period n = 20; firings k = r · n ÷ p): smallest precision distinguishable from the base rate at 2 SE / shown to pay (lower bound: p* taken as exact; p − 2 SE > p* = 22): r 0,5 → 16 / 43; r 1,0 → 13 / 35 (of 100).

## K0N + e · Aug–Dec 2025 · overall — N 247 trades (5 months), stops 20 (in P at the stop: 17), wins 128, small 99; month now +3,05 %

Stops / trades on the arm-3 window (2026 ends 13.11): 20 / 247 (stops after 13.11: 0). Break-even at S ± 2 SE (S 1,27 ± 0,18): 25…31 of 100.

Base rate (over all trades of the state, not over trades that reach −x): of 100 trades 8,1 end as a stop. Measured: stop −1,48 %, win +0,45 %, small −0,13 %.

| exit x | cf on a stop / win / small | S per caught stop | C on a win | C on a small | C̄ | break-even: of 100 firings N stops | lift over base |
|---|---|---|---|---|---|---|---|
| −0,2 % | −0,15 / −0,20 / −0,22 | 1,33 | 0,65 | +0,09 | 0,41 | 24 | ×2,9 |
| −0,3 % | −0,21 / −0,28 / −0,30 | 1,27 | 0,73 | +0,18 | 0,49 | 28 | ×3,4 |
| −0,5 % | −0,32 / −0,44 / −0,47 | 1,16 | 0,89 | +0,35 | 0,65 | 36 | ×4,4 |
| −1,0 % | −0,61 / −0,83 / −0,89 | 0,87 | 1,28 | +0,76 | 1,06 | 55 | ×6,8 |

Targets at x = 0,3 % — of 100 firings N must be future stops (recall r = share of stops caught):

| recall r | month +4 % | month +5 % | R:R 2 | R:R 3 |
|---|---|---|---|---|
| 0,25 | 61 | not reachable | not reachable | not reachable |
| 0,50 | 39 | 63 | not reachable | not reachable |
| 0,75 | 34 | 45 | 32 | not reachable |
| 1,00 | 33 | 39 | 28 | 74 |

MDE (stops over the period n = 20; firings k = r · n ÷ p): smallest precision distinguishable from the base rate at 2 SE / shown to pay (lower bound: p* taken as exact; p − 2 SE > p* = 28): r 0,5 → 15 / 51; r 1,0 → 13 / 43 (of 100).

## K0N + e · 2026 · P — N 356 trades (11 months), stops 20 (in P at the stop: 18), wins 199, small 137, lot 2 rejected (lot 1 alone for life) 108; month now +3,25 %

Stops / trades on the arm-3 window (2026 ends 13.11): 20 / 345 (stops after 13.11: 0). Break-even at S ± 2 SE (S 1,34 ± 0,27): 19…26 of 100.

Base rate (over all trades of the state, not over trades that reach −x): of 100 trades 5,6 end as a stop. Measured: stop −1,52 %, win +0,41 %, small −0,11 %.

| exit x | cf on a stop / win / small | S per caught stop | C on a win | C on a small | C̄ | break-even: of 100 firings N stops | lift over base |
|---|---|---|---|---|---|---|---|
| −0,2 % | −0,13 / −0,13 / −0,13 | 1,39 | 0,54 | +0,02 | 0,33 | 19 | ×3,4 |
| −0,3 % | −0,18 / −0,18 / −0,18 | 1,34 | 0,59 | +0,07 | 0,38 | 22 | ×3,9 |
| −0,5 % | −0,28 / −0,28 / −0,28 | 1,24 | 0,69 | +0,17 | 0,48 | 28 | ×5,0 |
| −1,0 % | −0,53 / −0,53 / −0,53 | 0,99 | 0,94 | +0,42 | 0,73 | 42 | ×7,5 |

Targets at x = 0,3 % — of 100 firings N must be future stops (recall r = share of stops caught):

| recall r | month +4 % | month +5 % | R:R 2 | R:R 3 |
|---|---|---|---|---|
| 0,25 | not reachable | not reachable | not reachable | not reachable |
| 0,50 | 43 | not reachable | not reachable | not reachable |
| 0,75 | 33 | 88 | 22 | not reachable |
| 1,00 | 29 | 51 | 22 | 31 |

MDE (stops over the period n = 20; firings k = r · n ÷ p): smallest precision distinguishable from the base rate at 2 SE / shown to pay (lower bound: p* taken as exact; p − 2 SE > p* = 22): r 0,5 → 11 / 43; r 1,0 → 9 / 35 (of 100).

## K0N + e · 2026 · overall — N 379 trades (11 months), stops 22 (in P at the stop: 18), wins 211, small 146; month now +3,25 %

Stops / trades on the arm-3 window (2026 ends 13.11): 22 / 368 (stops after 13.11: 0). Break-even at S ± 2 SE (S 1,41 ± 0,26): 23…30 of 100.

Base rate (over all trades of the state, not over trades that reach −x): of 100 trades 5,8 end as a stop. Measured: stop −1,62 %, win +0,42 %, small −0,12 %.

| exit x | cf on a stop / win / small | S per caught stop | C on a win | C on a small | C̄ | break-even: of 100 firings N stops | lift over base |
|---|---|---|---|---|---|---|---|
| −0,2 % | −0,16 / −0,20 / −0,23 | 1,47 | 0,62 | +0,11 | 0,41 | 22 | ×3,8 |
| −0,3 % | −0,21 / −0,27 / −0,32 | 1,41 | 0,69 | +0,19 | 0,49 | 26 | ×4,4 |
| −0,5 % | −0,33 / −0,42 / −0,49 | 1,29 | 0,84 | +0,37 | 0,65 | 33 | ×5,8 |
| −1,0 % | −0,63 / −0,80 / −0,92 | 0,99 | 1,22 | +0,80 | 1,05 | 51 | ×8,8 |

Targets at x = 0,3 % — of 100 firings N must be future stops (recall r = share of stops caught):

| recall r | month +4 % | month +5 % | R:R 2 | R:R 3 |
|---|---|---|---|---|
| 0,25 | not reachable | not reachable | not reachable | not reachable |
| 0,50 | 43 | not reachable | not reachable | not reachable |
| 0,75 | 36 | 68 | 27 | not reachable |
| 1,00 | 33 | 48 | 26 | 76 |

MDE (stops over the period n = 22; firings k = r · n ÷ p): smallest precision distinguishable from the base rate at 2 SE / shown to pay (lower bound: p* taken as exact; p − 2 SE > p* = 26): r 0,5 → 11 / 47; r 1,0 → 9 / 39 (of 100).

## K5N + e · Aug–Dec 2025 · P — N 213 trades (5 months), stops 17 (in P at the stop: 15), wins 110, small 86, lot 2 rejected (lot 1 alone for life) 68; month now +3,85 %

Stops / trades on the arm-3 window (2026 ends 13.11): 17 / 213 (stops after 13.11: 0). Break-even at S ± 2 SE (S 1,26 ± 0,21): 21…27 of 100.

Base rate (over all trades of the state, not over trades that reach −x): of 100 trades 8,0 end as a stop. Measured: stop −1,44 %, win +0,45 %, small −0,12 %.

| exit x | cf on a stop / win / small | S per caught stop | C on a win | C on a small | C̄ | break-even: of 100 firings N stops | lift over base |
|---|---|---|---|---|---|---|---|
| −0,2 % | −0,13 / −0,13 / −0,13 | 1,31 | 0,58 | +0,01 | 0,33 | 20 | ×2,5 |
| −0,3 % | −0,18 / −0,18 / −0,18 | 1,26 | 0,63 | +0,06 | 0,38 | 23 | ×2,9 |
| −0,5 % | −0,28 / −0,28 / −0,28 | 1,16 | 0,73 | +0,16 | 0,48 | 29 | ×3,7 |
| −1,0 % | −0,53 / −0,53 / −0,53 | 0,91 | 0,98 | +0,41 | 0,73 | 44 | ×5,6 |

Targets at x = 0,3 % — of 100 firings N must be future stops (recall r = share of stops caught):

| recall r | month +4 % | month +5 % | R:R 2 | R:R 3 |
|---|---|---|---|---|
| 0,25 | 27 | not reachable | not reachable | not reachable |
| 0,50 | 25 | 40 | not reachable | not reachable |
| 0,75 | 25 | 32 | 24 | not reachable |
| 1,00 | 24 | 30 | 24 | 29 |

MDE (stops over the period n = 17; firings k = r · n ÷ p): smallest precision distinguishable from the base rate at 2 SE / shown to pay (lower bound: p* taken as exact; p − 2 SE > p* = 23): r 0,5 → 16 / 47; r 1,0 → 13 / 38 (of 100).

## K5N + e · Aug–Dec 2025 · overall — N 220 trades (5 months), stops 17 (in P at the stop: 15), wins 115, small 88; month now +3,85 %

Stops / trades on the arm-3 window (2026 ends 13.11): 17 / 220 (stops after 13.11: 0). Break-even at S ± 2 SE (S 1,24 ± 0,18): 26…33 of 100.

Base rate (over all trades of the state, not over trades that reach −x): of 100 trades 7,7 end as a stop. Measured: stop −1,44 %, win +0,48 %, small −0,13 %.

| exit x | cf on a stop / win / small | S per caught stop | C on a win | C on a small | C̄ | break-even: of 100 firings N stops | lift over base |
|---|---|---|---|---|---|---|---|
| −0,2 % | −0,15 / −0,20 / −0,22 | 1,30 | 0,68 | +0,10 | 0,43 | 25 | ×3,2 |
| −0,3 % | −0,20 / −0,28 / −0,31 | 1,24 | 0,76 | +0,18 | 0,51 | 29 | ×3,8 |
| −0,5 % | −0,32 / −0,44 / −0,48 | 1,13 | 0,92 | +0,35 | 0,67 | 37 | ×4,8 |
| −1,0 % | −0,59 / −0,83 / −0,91 | 0,85 | 1,31 | +0,78 | 1,08 | 56 | ×7,2 |

Targets at x = 0,3 % — of 100 firings N must be future stops (recall r = share of stops caught):

| recall r | month +4 % | month +5 % | R:R 2 | R:R 3 |
|---|---|---|---|---|
| 0,25 | 33 | not reachable | not reachable | not reachable |
| 0,50 | 31 | 48 | not reachable | not reachable |
| 0,75 | 31 | 40 | 30 | not reachable |
| 1,00 | 30 | 37 | 30 | 56 |

MDE (stops over the period n = 17; firings k = r · n ÷ p): smallest precision distinguishable from the base rate at 2 SE / shown to pay (lower bound: p* taken as exact; p − 2 SE > p* = 29): r 0,5 → 15 / 55; r 1,0 → 13 / 46 (of 100).

## K5N + e · 2026 · P — N 301 trades (11 months), stops 15 (in P at the stop: 13), wins 178, small 108, lot 2 rejected (lot 1 alone for life) 94; month now +3,90 %

Stops / trades on the arm-3 window (2026 ends 13.11): 15 / 291 (stops after 13.11: 0). Break-even at S ± 2 SE (S 1,43 ± 0,35): 18…27 of 100.

Base rate (over all trades of the state, not over trades that reach −x): of 100 trades 5,0 end as a stop. Measured: stop −1,61 %, win +0,42 %, small −0,11 %.

| exit x | cf on a stop / win / small | S per caught stop | C on a win | C on a small | C̄ | break-even: of 100 firings N stops | lift over base |
|---|---|---|---|---|---|---|---|
| −0,2 % | −0,13 / −0,13 / −0,13 | 1,48 | 0,55 | +0,02 | 0,35 | 19 | ×3,8 |
| −0,3 % | −0,18 / −0,18 / −0,18 | 1,43 | 0,60 | +0,07 | 0,40 | 22 | ×4,4 |
| −0,5 % | −0,28 / −0,28 / −0,28 | 1,33 | 0,70 | +0,17 | 0,50 | 27 | ×5,5 |
| −1,0 % | −0,53 / −0,53 / −0,53 | 1,08 | 0,95 | +0,42 | 0,75 | 41 | ×8,2 |

Targets at x = 0,3 % — of 100 firings N must be future stops (recall r = share of stops caught):

| recall r | month +4 % | month +5 % | R:R 2 | R:R 3 |
|---|---|---|---|---|
| 0,25 | 27 | not reachable | not reachable | not reachable |
| 0,50 | 24 | not reachable | 22 | not reachable |
| 0,75 | 24 | 54 | 22 | not reachable |
| 1,00 | 23 | 40 | 22 | 24 |

MDE (stops over the period n = 15; firings k = r · n ÷ p): smallest precision distinguishable from the base rate at 2 SE / shown to pay (lower bound: p* taken as exact; p − 2 SE > p* = 22): r 0,5 → 11 / 47; r 1,0 → 9 / 38 (of 100).

## K5N + e · 2026 · overall — N 318 trades (11 months), stops 15 (in P at the stop: 13), wins 188, small 115; month now +3,90 %

Stops / trades on the arm-3 window (2026 ends 13.11): 15 / 308 (stops after 13.11: 0). Break-even at S ± 2 SE (S 1,40 ± 0,33): 23…32 of 100.

Base rate (over all trades of the state, not over trades that reach −x): of 100 trades 4,7 end as a stop. Measured: stop −1,61 %, win +0,43 %, small −0,12 %.

| exit x | cf on a stop / win / small | S per caught stop | C on a win | C on a small | C̄ | break-even: of 100 firings N stops | lift over base |
|---|---|---|---|---|---|---|---|
| −0,2 % | −0,15 / −0,19 / −0,23 | 1,46 | 0,62 | +0,11 | 0,43 | 23 | ×4,8 |
| −0,3 % | −0,21 / −0,27 / −0,32 | 1,40 | 0,70 | +0,20 | 0,51 | 27 | ×5,6 |
| −0,5 % | −0,32 / −0,42 / −0,49 | 1,29 | 0,85 | +0,37 | 0,67 | 34 | ×7,2 |
| −1,0 % | −0,60 / −0,79 / −0,93 | 1,01 | 1,22 | +0,81 | 1,07 | 51 | ×10,9 |

Targets at x = 0,3 % — of 100 firings N must be future stops (recall r = share of stops caught):

| recall r | month +4 % | month +5 % | R:R 2 | R:R 3 |
|---|---|---|---|---|
| 0,25 | 32 | not reachable | not reachable | not reachable |
| 0,50 | 29 | not reachable | 64 | not reachable |
| 0,75 | 29 | 61 | 27 | not reachable |
| 1,00 | 28 | 47 | 27 | 59 |

MDE (stops over the period n = 15; firings k = r · n ÷ p): smallest precision distinguishable from the base rate at 2 SE / shown to pay (lower bound: p* taken as exact; p − 2 SE > p* = 27): r 0,5 → 10 / 54; r 1,0 → 8 / 44 (of 100).
