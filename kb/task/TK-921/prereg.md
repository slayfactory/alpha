TK-921 base recheck (framing audit TK-920 rows A1-1, A1-2, A1-11, A1-12, B1-4). Written 06.12.2026 before any new number of this task. No threshold is chosen here; every rule below is fixed.

Data. 2025 = TK-904 run (12 monthly windows, owned entry days 01.01–31.12.2025); 2026 = TK-903 gate splice (01.01–04.12.2026), as joined by TK-906 (/data/tk906/trades.csv). Money = engine net × 5 (500 $ margin, lev 5, p = 3). Pooled = both years' daily P&L series concatenated.

Item 1 — overheated skip: K0N (cn) vs K5N (c5n), per year and pooled: Σ, Sharpe (daily, calendar days), max dd, positive months. Removed trades on three lines — stops (kind stop) n·$, small minuses (non-stop, pnl ≤ 0) n·$, wins (pnl > 0) n·$ — each beside the expected value under random removal of the same count (share f of trades × the base line), hypergeometric P for the stop count. ΔΣ interval: block bootstrap by calendar day, block ⌈n^{1/3}⌉, 10 000 resamples, 95 %.

Item 2 — coin-own heat when BTC is calm (h3 = 1 and btc_hot < 1,25, the TK-906 split; trades with undefined btc_hot reported separately): the same three lines per year and pooled; derived variant K0N + coin-own-heat-only = K0N minus those trades (static, valid as K5N = K0N − h3 rows, TK-906). The splits looked at so far are counted and stated.

Item 3 — nc24 = 190 000: one engine run (binary alpha-tk903.ecd4e417, same windows / tick stores / graph / --ftab @hot) of c0, cn, c5n (gate: byte-equal to the TK-904 / TK-903 trade files; a window that differs is reported, not used silently) and c0x / cnx / c5nx = the same keys without nc24. Comparison cnx vs cn (main), c0x vs c0 and c5nx vs c5n (info): trades removed and added by the key on the three lines, expected counts, Δ with the day-bootstrap interval, per year and pooled.

Reading (fixed): an element «holds» if ΔΣ > 0 in 2025 AND in 2026 and the pooled day-bootstrap interval excludes 0; «harmful» if pooled ΔΣ < 0 and one year is negative; otherwise «фрейминг / not shown» (n, expected count, the three lines and the split count reported, п. 48). The base decision stays the owner's: options K5N / K0N / K0N + coin-own-heat-only (and the nc24 variants) with Σ per year, Sharpe, dd, months.
