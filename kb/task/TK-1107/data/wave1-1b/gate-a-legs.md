# TK-1107 gate — the vendor book against the public tape at the leg (TK-989 gate b), measured on the stored legs and captured books

Legs read: 1571 (size 500, TK-989 legs.csv ∩ TK-984 captured books); sign: + = the raw book top at tb is worse for us than the last same-side tape print ≤ tb + τ, bps. Median per cell; n beside.

## 1. dev at τ = 0 and the τ that minimises the median |dev| (a clock offset shows as a sharp minimum at τ ≠ 0, the same in every class)

| class | year | n | median dev(0) bps | share |dev(0)| > 20 bps | τ* (ms, min of median |dev|) | median |dev(τ*)| | median |dev(0)| |
|---|---|---|---|---|---|---|---|---|
| e1 | 2025 | 226 | +3.6 | 4 % | +0 | 3.6 | 3.6 |
| e1 | 2026 | 340 | +4.2 | 4 % | +0 | 4.2 | 4.2 |
| e12 | 2025 | 7 | +3.5 | 29 % | -900 | 2.6 | 3.5 |
| e12 | 2026 | 23 | +2.6 | 9 % | +0 | 2.6 | 2.6 |
| e2 | 2025 | 127 | +3.9 | 4 % | +0 | 3.9 | 3.9 |
| e2 | 2026 | 188 | +4.9 | 7 % | +0 | 5.0 | 5.0 |
| rt | 2025 | 170 | +5.3 | 15 % | +0 | 5.3 | 5.3 |
| rt | 2026 | 310 | +5.5 | 12 % | +0 | 5.6 | 5.6 |
| stop | 2025 | 21 | +3.7 | 0 % | +0 | 3.7 | 3.7 |
| stop | 2026 | 21 | +3.7 | 5 % | -50 | 3.2 | 3.7 |
| trail | 2025 | 65 | +3.3 | 14 % | +0 | 3.3 | 3.3 |
| trail | 2026 | 73 | +6.6 | 14 % | +0 | 6.8 | 6.8 |

median |dev(τ)| for class rt on the τ grid (ms: bps), both years pooled:
  -3000: 14.2 · -2700: 13.5 · -2400: 13.4 · -2100: 13.3 · -1800: 13.2 · -1500: 11.8 · -1200: 11.7 · -900: 11.6 · -600: 10.8 · -300: 8.9 · 0: 5.4 · 300: 9.3 · 600: 10.0 · 900: 11.5 · 1200: 11.4 · 1500: 11.4 · 1800: 11.4 · 2100: 11.4 · 2400: 11.4 · 2700: 11.4 · 3000: 11.4

median |dev(τ)| for class e1 on the τ grid (ms: bps), both years pooled:
  -3000: nan · -2700: nan · -2400: nan · -2100: nan · -1800: nan · -1500: nan · -1200: nan · -900: 15.5 · -600: 10.1 · -300: 7.2 · 0: 3.9 · 300: 7.8 · 600: 7.9 · 900: 8.9 · 1200: 9.6 · 1500: 10.0 · 1800: 9.9 · 2100: 10.1 · 2400: 10.3 · 2700: 10.7 · 3000: 11.7

## 2. what the offset rides on (return exits, rt)

| era | n | median dev(0) | median age A - tb ms | median half-spread bps | median drift of the tape into tb (bps, + = against us) |
|---|---|---|---|---|---|
| 100ms | 10 | +1.8 | 30 | 0.9 | +6.5 |
| 25ms | 206 | +5.3 | 15 | 1.7 | +0.0 |
| 50ms | 231 | +5.5 | 23 | 1.4 | +0.0 |
| step | 33 | +6.7 | 31 | 2.5 | +0.0 |

rt legs by the size of dev(0), what the tape did before tb:
| dev(0) bucket bps | n | share | median drift into tb | median half-spread | share of legs where the book top lies above every same-side print within ±1 s of tb |
|---|---|---|---|---|---|
| (-1e+09, 0] | 34 | 7 % | +3.6 | 1.2 | 0 % |
| (0, 5] | 186 | 39 % | +1.7 | 1.2 | 23 % |
| (5, 20] | 190 | 40 % | +0.0 | 2.2 | 21 % |
| (20, 50] | 55 | 11 % | -4.3 | 3.4 | 18 % |
| (50, 100] | 7 | 1 % | -47.2 | 1.3 | 29 % |

rt legs: Spearman rank correlation of dev(0) with drift -0.31, with half-spread +0.45, with age -0.16 (n 406)

## 3. entry legs as the control (the same book, the same tape, the sell side)

- e1: n 566, median dev(0) +3.9 bps, share above 20 bps 4 %, median half-spread 1.4
- e2: n 315, median dev(0) +4.8 bps, share above 20 bps 6 %, median half-spread 1.4
- trail: n 138, median dev(0) +5.2 bps, share above 20 bps 13 %, median half-spread 1.6
- stop: n 42, median dev(0) +3.7 bps, share above 20 bps 2 %, median half-spread 1.2
