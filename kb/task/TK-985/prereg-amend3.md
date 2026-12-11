# TK-985 amendment 3 — Part 4 design: tune the strategy to a thought experiment (written 10.12.2026; design only, no run)

Owner 10.12 (verbatim, relayed by the coordinator): «ну и после этого мыслеэксперимента и вывода гипотезы мы конечно же должны пойти выяснить возможно ли оттюнить страту под мыслеэксперимент чтобы стата сошлась в то матожидание которое мы посчитали». Owner's concern: «оптимизировать ретроспективу и переобучаться».

Chain per thought experiment (first: stops → 0):

(a) **Targets written BEFORE any run** (from the calculator `tools/p42/tk985/calc.py`, PS-1335 item 1; whole deposit, L1, simple month %; selection year 2025, check year 2026). Stops → 0, K0N + e (per month, now → target):
| year | stops n · % | small losses n · avg % | wins n · avg % | month % |
|---|---|---|---|---|
| 2025 now | 3,0 · −1,55 | 18,3 · −0,14 | 20,9 · +0,48 | +2,96 |
| 2025 target T = 3 % | 0 (ex-stops at ≤ −1,53 % each, or ≤ +33,8 small) | ≤ 18,3 + 33,8 | ≥ 20,9 − 9,5 | ≥ 3 |
| 2025 target T = 5 % | 0 (ex-stops ≤ −0,86 % each, or ≤ +19,1 small) | ≤ 18,3 + 19,1 | ≥ 20,9 − 5,4 | ≥ 5 |
| 2026 target T = 5 % | 0 (ex-stops ≤ −0,75 %, or ≤ +12,2 small) | ≤ 13,3 + 12,2 | ≥ 19,2 − 3,5 | ≥ 5 |
K5N + e targets from the same calculator table (2025 ceiling 6,01 %, T = 5 % → ≤ +7,4 small / ≤ −0,41 % per ex-stop; 2026 ceiling 6,09 %, → ≤ +9,0 / ≤ −0,80 %). The budget is shared: any mix of extra small losses, lost wins and ex-stop losses whose sum ≤ the room (ceiling − T) meets the target; the table gives each vessel alone.

(b) **Candidate mechanisms, fixed now** (each with its measured exchange rate from Part 2 / Part 3 printed beside before choosing): M1 no hard stop (s 10 %, Part 3 cells); M2 wide stop s 4 %; M3 exit at the stop-coming fire (TK-968 xbe / H-294 stored rows); M4 the best pure-skip family of Part 2 by net $ per removed stop on 2025 (named in the read before the run). At most these 4; the number tried is stated in every table.

(c) **One engine run per chosen mechanism** (only those whose measured rate fits the 2025 budget on paper), both bases, 23 windows; comparison «measured vessels vs the pre-written target» per year and per month: stops n · %, small n · %, wins n · %, month %, plus days to a new high, stops / minuses in a row, WR, R:R, Sharpe. **Verdict per mechanism** = distance to the target per vessel (which vessel missed and by how much), 2025 = selection, 2026 = check; a mechanism «meets» only if 2026 month % ≥ T with the vessels within the budget. No parameter tuning on the result (a second iteration = a new amendment with its count). A grid winner is not a setup.

Status: design only; the run waits for Part 3 (engine) and the coordinator's srv slot.
