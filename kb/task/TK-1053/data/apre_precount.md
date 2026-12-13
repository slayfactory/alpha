# TK-1053 step 0: the A-pre pre-count on stored prints (descriptive, seen data, no engine run; raw before fees / funding / engine fills; model lines carry the market-exit cost 4,5 bps once)

Pool 626 setups, first-come base trades 615; with a complete 24 h window and prints: 614 (2025 247 · 2026 367). Rows written: 943 (id 41: 486, id 42: 457). k 6 = +6R = 15 % of the fill; fp 10.

## A. How long is the place free: hours from the fill to the next first-come base entry (the pre-emption moment)

| n with a next entry | p10 / p25 / p50 / p75 / p90 (hours) | next entry inside 1 h · 4 h · 24 h (n) | next entry after the cap (n, no pre-emption) |
|---|---|---|---|
| 614 | 1.65 / 5.06 / 12.86 / 25.40 / 42.37 | 32 · 128 · 448 | 166 + 0 none |

## B. How the far part ends (n; sum / mean of the far return, % of far notional, raw; every exit carries the 4,5 bps exit cost), by year

| structure | year | n | take n | pre-empted n | stop n | cap n | sum % (take / pre / stop / cap) | mean % per far part | base net mean % of the same trades |
|---|---|---|---|---|---|---|---|---|---|
| H0 structure (stop / cap only) | 2025 | 247 | 0 | 0 | 147 | 100 | +0 / +0 / -890 / +927 | +0.15 | +0.062 |
| H0 structure (stop / cap only) | 2026 | 367 | 0 | 0 | 187 | 180 | +0 / +0 / -1132 / +1456 | +0.88 | +0.095 |
| H0 structure (stop / cap only) | all | 614 | 0 | 0 | 334 | 280 | +0 / +0 / -2022 / +2383 | +0.59 | +0.081 |
| plain take +6R (no pre-emption) | 2025 | 247 | 37 | 0 | 141 | 69 | +556 / +0 / -853 / +335 | +0.15 | +0.062 |
| plain take +6R (no pre-emption) | 2026 | 367 | 68 | 0 | 177 | 122 | +1002 / +0 / -1072 / +595 | +1.43 | +0.095 |
| plain take +6R (no pre-emption) | all | 614 | 105 | 0 | 318 | 191 | +1558 / +0 / -1925 / +930 | +0.92 | +0.081 |
| A-pre p10k6 (take or pre-empt) | 2025 | 247 | 15 | 114 | 101 | 17 | +231 / +373 / -611 / +69 | +0.25 | +0.062 |
| A-pre p10k6 (take or pre-empt) | 2026 | 367 | 35 | 151 | 144 | 37 | +516 / +478 / -872 / +159 | +0.77 | +0.095 |
| A-pre p10k6 (take or pre-empt) | all | 614 | 50 | 265 | 245 | 54 | +747 / +851 / -1483 / +228 | +0.56 | +0.081 |
| A-pre p10h0 (pre-empt only) | 2025 | 247 | 0 | 121 | 104 | 22 | +0 / +472 / -630 / +208 | +0.20 | +0.062 |
| A-pre p10h0 (pre-empt only) | 2026 | 367 | 0 | 170 | 146 | 51 | +0 / +826 / -884 / +337 | +0.76 | +0.095 |
| A-pre p10h0 (pre-empt only) | all | 614 | 0 | 291 | 250 | 73 | +0 / +1297 / -1514 / +545 | +0.54 | +0.081 |

## C. Raw MODEL of the money at fp 10 (pp of the deposit a month; Δ = fp/100 × Σ (far return − base net of the same trade) / 16 months; before fees on the far entry, funding and engine fills)

The base trade's own net stands for what the fp share would have earned on the base ladder; the far entry is the base fill (no extra fee on the entry). Calibration: the plain take model against the stored engine reading B at fp 10 (+1,54 pp a month, Sharpe 3,79, `disp.md`).

| structure | Δ model pp a month: 2025 / 2026 / pooled | note |
|---|---|---|
| H0 (structure only, B-like: no pre-emption) | +0.44 / +2.63 / **+1.95** | stored engine B H0 fp 10 = +0,53 (`disp.md`, F0n) |
| plain take +6R (B-like) | +0.43 / +4.46 / **+3.20** | stored engine B = +1,54 (F3n scaled) |
| A-pre p10k6 | +0.94 / +2.24 / **+1.83** | no stored comparator: a model; the occupancy price +1,10 pp a month (reading A) is absent by construction |
| A-pre p10h0 | +0.69 / +2.22 / **+1.74** | the structure price of A-pre |

The model counts trades with a complete 24 h window only (614 of 615 for the base; the first-come set is the base's own: A-pre has no displacement by construction, an overlap of the far exit with the next entry is of the order of the 4 ms latency and is counted at the engine gate G0-h).
