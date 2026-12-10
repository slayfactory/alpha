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

## Ladder В-271 (amendment 12, PS-1352; critic round 14 items 1–4) — the next rung per line × deposit, x = 0,3 %

Level = TK-984 month % with the book depth cost at the deposit (position = deposit, L1, engine p 1 basis; not recomputed); level SE = sd of its months ÷ √months (TK-984 tables-b PRIMARY months). Target = the next rung (below 2 → 2, 2 → 3, 3 → 4, 4 → 5; nothing above 5); a gap to the next rung < 1 SE = «at the rung within noise». The event-spec model runs on the stored first-come engine rows; d = level − engine month = **the p 1 basis (replacement trades) + the depth cost** together (K0N + e Aug–Dec 2025 at 500 $: d +0,21 is the p 1 basis alone, 3,05 → 3,26), carried as a constant shift. Approximation: a false alarm turns a (often take-exited) win or a small loss into a market exit that pays the book at D again — not added; its size per market exit (TK-984, Σ size cost over the 500 $ replay of the rt + trail + stop market exits ÷ their n, % of the deposit) is printed beside; so the required p is a lower bound. Required p = of 100 firings N future stops at recall r; stops to remove = at p = 100 (no false alarm) the smallest share of stops caught → n a month; R:R at that point and at p(r 0,5). Beside: break-even p*, MDE «pays» (p − 2 SE > p*) and MDE «reaches the target» (p − 2 SE > the required p), r 0,5 / 1,0.

| line · period · pool | deposit | level ± SE → rung · target | gap to target (SE) | d (p 1 basis + depth) | engine month needed | p at r 0,25 / 0,5 / 0,75 / 1,0 | stops to remove (p 100): r · n a month (of) | R:R (p 100 · p at r 0,5) | p* · MDE pays r 0,5 / 1,0 | MDE reaches target r 0,5 / 1,0 | depth per extra market exit % |
|---|---|---|---|---|---|---|---|---|---|---|---|
| K0N + e · Aug–Dec 2025 · overall | 500 $ | +3,26 ± 2,34 → 3 · **4** | 0,74 (0,3 SE) **at the rung within noise** | +0,21 | +3,79 (now +3,05) | 48 / 36 / 33 / 32 | 0,15 · 0,60 (4,00) | 1,39 · 1,72 | 28 · 51 / 43 | 61 / 48 | 0,000 (n 232) |
| K0N + e · Aug–Dec 2025 · overall | 2500 $ | +2,20 ± 2,26 → 2 · **3** | 0,80 (0,4 SE) **at the rung within noise** | −0,85 | +3,85 (now +3,05) | 51 / 36 / 33 / 32 | 0,16 · 0,64 (4,00) | 1,40 · 1,72 | 28 · 51 / 43 | 61 / 48 | -0,069 (n 232) |
| K0N + e · Aug–Dec 2025 · overall | 5000 $ | +1,18 ± 2,20 → below 2 · **2** | 0,82 (0,4 SE) **at the rung within noise** | −1,87 | +3,87 (now +3,05) | 53 / 37 / 33 / 32 | 0,17 · 0,68 (4,00) | 1,41 · 1,72 | 28 · 51 / 43 | 62 / 48 | -0,090 (n 232) |
| K0N + e · Aug–Dec 2025 · P | 500 $ | +3,26 ± 2,34 → 3 · **4** | 0,74 (0,3 SE) **at the rung within noise** | +0,21 | +3,79 (now +3,05) | 40 / 29 / 26 / 25 | 0,15 · 0,60 (4,00) | 1,32 · 1,75 | 22 · 43 / 35 | 52 / 39 | 0,000 (n 232) |
| K0N + e · Aug–Dec 2025 · P | 2500 $ | +2,20 ± 2,26 → 2 · **3** | 0,80 (0,4 SE) **at the rung within noise** | −0,85 | +3,85 (now +3,05) | 43 / 29 / 27 / 25 | 0,16 · 0,64 (4,00) | 1,33 · 1,75 | 22 · 43 / 35 | 52 / 39 | -0,069 (n 232) |
| K0N + e · Aug–Dec 2025 · P | 5000 $ | +1,18 ± 2,20 → below 2 · **2** | 0,82 (0,4 SE) **at the rung within noise** | −1,87 | +3,87 (now +3,05) | 44 / 30 / 27 / 25 | 0,16 · 0,64 (4,00) | 1,33 · 1,75 | 22 · 43 / 35 | 53 / 39 | -0,090 (n 232) |
| K0N + e · 2026 · overall | 500 $ | +3,25 ± 0,77 → 3 · **4** | 0,75 (1,0 SE) **at the rung within noise** | +0,00 | +4,00 (now +3,25) | not reachable / 43 / 36 / 33 | 0,27 · 0,54 (2,00) | 1,57 · 1,80 | 26 · 47 / 39 | 67 / 48 | 0,000 (n 363) |
| K0N + e · 2026 · overall | 2500 $ | +2,18 ± 0,78 → 2 · **3** | 0,82 (1,0 SE) | −1,07 | +4,07 (now +3,25) | not reachable / 46 / 37 / 33 | 0,30 · 0,60 (2,00) | 1,61 · 1,81 | 26 · 47 / 39 | 70 / 48 | -0,132 (n 363) |
| K0N + e · 2026 · overall | 5000 $ | +1,17 ± 0,80 → below 2 · **2** | 0,83 (1,0 SE) | −2,08 | +4,08 (now +3,25) | not reachable / 46 / 37 / 34 | 0,30 · 0,60 (2,00) | 1,61 · 1,81 | 26 · 47 / 39 | 70 / 49 | -0,165 (n 363) |
| K0N + e · 2026 · P | 500 $ | +3,25 ± 0,77 → 3 · **4** | 0,75 (1,0 SE) **at the rung within noise** | +0,00 | +4,00 (now +3,25) | not reachable / 43 / 33 / 29 | 0,31 · 0,56 (1,82) | 1,72 · 1,98 | 22 · 43 / 35 | 68 / 44 | 0,000 (n 363) |
| K0N + e · 2026 · P | 2500 $ | +2,18 ± 0,78 → 2 · **3** | 0,82 (1,0 SE) | −1,07 | +4,07 (now +3,25) | not reachable / 47 / 34 / 30 | 0,34 · 0,62 (1,82) | 1,75 · 1,98 | 22 · 43 / 35 | 72 / 45 | -0,132 (n 363) |
| K0N + e · 2026 · P | 5000 $ | +1,17 ± 0,80 → below 2 · **2** | 0,83 (1,0 SE) | −2,08 | +4,08 (now +3,25) | not reachable / 47 / 35 / 30 | 0,35 · 0,64 (1,82) | 1,77 · 1,98 | 22 · 43 / 35 | 72 / 45 | -0,165 (n 363) |
| K5N + e · Aug–Dec 2025 · overall | 500 $ | +3,85 ± 2,19 → 3 · **4** | 0,15 (0,1 SE) **at the rung within noise** | +0,00 | +4,00 (now +3,85) | 33 / 31 / 31 / 30 | 0,04 · 0,14 (3,40) | 1,44 · 1,86 | 29 · 55 / 46 | 57 / 47 | 0,000 (n 205) |
| K5N + e · Aug–Dec 2025 · overall | 2500 $ | +2,87 ± 2,16 → 2 · **3** | 0,13 (0,1 SE) **at the rung within noise** | −0,98 | +3,98 (now +3,85) | 32 / 31 / 30 / 30 | 0,04 · 0,14 (3,40) | 1,44 · 1,86 | 29 · 55 / 46 | 57 / 47 | -0,072 (n 205) |
| K5N + e · Aug–Dec 2025 · overall | 5000 $ | +1,92 ± 2,14 → below 2 · **2** | 0,08 (0,0 SE) **at the rung within noise** | −1,93 | +3,93 (now +3,85) | 31 / 30 / 30 / 30 | 0,02 · 0,07 (3,40) | 1,42 · 1,86 | 29 · 55 / 46 | 56 / 47 | -0,094 (n 205) |
| K5N + e · Aug–Dec 2025 · P | 500 $ | +3,85 ± 2,19 → 3 · **4** | 0,15 (0,1 SE) **at the rung within noise** | +0,00 | +4,00 (now +3,85) | 26 / 25 / 25 / 24 | 0,04 · 0,14 (3,40) | 1,36 · 1,92 | 23 · 47 / 38 | 50 / 39 | 0,000 (n 205) |
| K5N + e · Aug–Dec 2025 · P | 2500 $ | +2,87 ± 2,16 → 2 · **3** | 0,13 (0,1 SE) **at the rung within noise** | −0,98 | +3,98 (now +3,85) | 26 / 25 / 24 / 24 | 0,04 · 0,14 (3,40) | 1,36 · 1,92 | 23 · 47 / 38 | 50 / 39 | -0,072 (n 205) |
| K5N + e · Aug–Dec 2025 · P | 5000 $ | +1,92 ± 2,14 → below 2 · **2** | 0,08 (0,0 SE) **at the rung within noise** | −1,93 | +3,93 (now +3,85) | 25 / 24 / 24 / 24 | 0,02 · 0,07 (3,40) | 1,34 · 1,92 | 23 · 47 / 38 | 48 / 39 | -0,094 (n 205) |
| K5N + e · 2026 · overall | 500 $ | +3,90 ± 0,80 → 3 · **4** | 0,10 (0,1 SE) **at the rung within noise** | −0,00 | +4,00 (now +3,90) | 32 / 29 / 29 / 28 | 0,06 · 0,08 (1,36) | 1,52 · 1,91 | 27 · 54 / 44 | 57 / 46 | 0,000 (n 302) |
| K5N + e · 2026 · overall | 2500 $ | +2,99 ± 0,81 → 2 · **3** | 0,01 (0,0 SE) **at the rung within noise** | −0,91 | +3,91 (now +3,90) | 28 / 27 / 27 / 27 | 0,01 · 0,01 (1,36) | 1,48 · 1,89 | 27 · 54 / 44 | 54 / 45 | -0,137 (n 302) |
| K5N + e · 2026 · overall | 5000 $ | +2,14 ± 0,81 → 2 · **3** | 0,86 (1,1 SE) | −1,76 | +4,76 (now +3,90) | not reachable / 79 / 48 / 40 | 0,45 · 0,61 (1,36) | 1,96 · 2,02 | 27 · 54 / 44 | 95 / 60 | -0,171 (n 302) |
| K5N + e · 2026 · P | 500 $ | +3,90 ± 0,80 → 3 · **4** | 0,10 (0,1 SE) **at the rung within noise** | −0,00 | +4,00 (now +3,90) | 27 / 24 / 24 / 23 | 0,06 · 0,08 (1,36) | 1,48 · 2,02 | 22 · 47 / 38 | 50 / 39 | 0,000 (n 302) |
| K5N + e · 2026 · P | 2500 $ | +2,99 ± 0,81 → 2 · **3** | 0,01 (0,0 SE) **at the rung within noise** | −0,91 | +3,91 (now +3,90) | 23 / 23 / 23 / 22 | 0,01 · 0,01 (1,36) | 1,44 · 2,02 | 22 · 47 / 38 | 49 / 38 | -0,137 (n 302) |
| K5N + e · 2026 · P | 5000 $ | +2,14 ± 0,81 → 2 · **3** | 0,86 (1,1 SE) | −1,76 | +4,76 (now +3,90) | not reachable / 71 / 41 / 34 | 0,45 · 0,61 (1,36) | 1,95 · 2,03 | 22 · 47 / 38 | 91 / 53 | -0,171 (n 302) |
