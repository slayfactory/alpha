# R3 thesis table — the largest drawdown at >= 90 % of the ex-UAI money: cap alone, re-entry alone, joint

| gate | role | cell | largest_dd_pct | largest_dd_coin | exUAI_pct_of_base | UAI_pct | trades | reentry_fills |
|---|---|---|---|---|---|---|---|---|
| nogate | neutral (no cap, no re-entry) | nogate-capnone-reoff | 53.6 | UAIUSDT | 100 | -51.2 | 1998 | 0 |
| nogate | best cap alone (>= 90 %) | nogate-cap6-reoff | 37.2 | UAIUSDT | 99 | -34.8 | 1959 | 0 |
| nogate | re-entry alone | nogate-capnone-reon | 53.5 | UAIUSDT | 141 | -51.1 | 2713 | 715 |
| nogate | best joint (>= 90 %) | nogate-cap4-reon | 25.7 | UAIUSDT | 126 | -23.9 | 2525 | 693 |
| gate0.33 | neutral (no cap, no re-entry) | gate0.33-capnone-reoff | 13.7 | LYNUSDT | 91 | -1.2 | 1357 | 0 |
| gate0.33 | best cap alone (>= 90 %) | none passes 90 % |  |  |  |  |  |  |
| gate0.33 | re-entry alone | gate0.33-capnone-reon | 13.7 | LYNUSDT | 126 | -1.2 | 1726 | 369 |
| gate0.33 | best joint (>= 90 %) | gate0.33-cap6-reon | 13.7 | LYNUSDT | 120 | -1.2 | 1716 | 369 |
