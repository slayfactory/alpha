# TK-914 — prereg DRAFT (not filed, not run): far take «hold» on two subgroups

Status: draft for the coordinator; not in the Chronicle, no cell run on new data. Everything below the line «seen» was found on 2025 + 2026 («найдено на этих данных»).

## Question

Does holding 50 % of each lot to a far take X = 10 NATR (24 h, the 2,5 % stop, no return exit on that half; engine keys `fp=50 fz=10000 fza=-1 fzf=-1 fzt=1440`, L-710 H10) earn more than the base on a subgroup where the far take is reached more often — and without the drawdown it costs on all trades?

## Cells (≤ 3), base K5N (and K0N as reference, same cells)

| cell | far take applied to | why (mechanism, before the numbers of this task where available) |
|---|---|---|
| F-X | coins with no Binance spot pair at the signal (TK-911 grp X) | TK-911 SP7 (before this task): futures-only coins run further, MFE_4h +0,6…+0,95 NATR in all 4 base × year cells |
| F-H | signals 08:00–11:59 GMT+4 | none known; found by the hour split of this task |
| F-all | every trade (= L-710 H10 on the K bases) | reference: is the subgroup better than the plain cell |

## Data

Unseen only: (a) 2024 (not on srv: futures ticks start 12.12.2024 — needs the TK-901 / TK-904 download and window build for 2024), or (b) the forward window from 25.11.2026 as an observation until it holds ≥ 3 months of trades. The coordinator chooses; 2025 and 2026 are burned for this question.

## Rule (fixed before the run)

A cell passes if, against its base, on the check data: ΔΣ > 0 in each half (2024 H1 / H2, or each forward month block), AND max dd ≤ 1,2 × base dd, AND Sharpe ≥ base Sharpe; mechanism check — far-take reach rate (hits / (hits + new far stops)) above the break-even rate (mean new-stop loss / (mean hit gain + mean new-stop loss)) of the same cell. Report: Σ, Sharpe, dd $ and % of margin, re-high (п. 35), p = 1 column (п. 44), trade lists of hits and new stops by month.

## Seen on 2025 / 2026 (derived cells, `data/far-stats.md`) — for the record, not a check

| cell · base | 2025 Σ (base) · dd (base) | 2026 Σ (base) · dd (base) | 2026 A2 Δ | rule on these data |
|---|---|---|---|---|
| F-X · K5N | +1 365,5 (+346,9) · 250,8 (223,4) | +1 591,1 (+1 014,5) · 231,2 (120,6) | −144 | 2025 pass; 2026 fail (dd, A2, Sharpe 2,75 < 3,45) |
| F-H · K5N | +1 031,6 (+346,9) · 221,9 (223,4) | +1 469,0 (+1 014,5) · 195,6 (120,6) | −69 | 2025 pass; 2026 fail (dd, A2, Sharpe 3,07 < 3,45) |
| F-all · K5N | +1 894,9 (+346,9) · 267,8 (223,4) | +1 824,2 (+1 014,5) · 377,9 (120,6) | +45 | 2025 pass; 2026 fail (dd, Sharpe 2,47 < 3,45) |
| F-X · K0N | +1 509,4 (+744,5) · 308,9 (230,6) | +1 465,7 (+724,4) · 297,6 (120,6) | −291 | fail both (dd) |
| F-H · K0N | +1 632,7 (+744,5) · 229,1 (230,6) | +1 105,2 (+724,4) · 229,0 (120,6) | −144 | 2025 pass; 2026 fail |

## Engine

A per-trade switch for the far part (a key by an ftab column or by the signal hour) does not exist; the full H10 cell + a per-trade pick is exact only while no slot effect appears (0 extra trades, 17 of 1 013 base trades vanished in H10 on these data).
