# TK-1125 P2 — the fill model of the R2 base: size printed AT and THROUGH the level, three sizes of a fill (executor, 18.12.2026)

**Result (label: direction; seen data, ONE month 14.10–13.11.2026 by UTC entry date, the R2 best run's 1 472 fills on 51 coins, nothing registered, no critic record; tape counts = измерено, money under a size rule = модель).**
**(1) Capping each 500 $ fill at the notional printed through the level moves the pooled money by −3.3 % (min(500, T), window 1 s) and −2.9 % (min(500, T + A/2)), not by more than 10 %; across the three windows (4 ms / 100 ms / 1 s) it moves +1.7 % / −1.3 % / −3.3 %, the sign is not stable. The largest drawdown stays 17.2 % (PTB) against 17.6 % (4 ms and 100 ms windows: 16.0 %, IRYS); no coin's drawdown rises by more than 0.25 pp (largest rise: AKE +0.09 pp under (b), XAN +0.24 pp under (d)).**
**(2) The printed size is under 500 $ on 29 of 1 472 fills (2.0 % of 2–3 %, 1.3 % of 3–5 %, 3.6 % of 5–10 %, 1 of 26 over 10 %), not on 35 % of the 2–5 % fills: the older layer's «35 %» (115 of 330, `r0-one-capital/README.md` §R0b) is the fills whose COUNTED size, a 10 % share of the printed notional, is under 500 $. On the R2 base the same 10 % share model gives 164 of 1 280 fills at 2–5 % (12.8 %) and moves the pooled money by −12.3 % (25 % share: 74 of 1 280, −5.3 %).** So the thesis «money moves by more than 10 %» holds only under the queue-share model at 10 % (a fixed guess of H7, not measured), not under the printed-size caps the brief asked for.

Owner words: «лимиток может быть сколько угодно много» · «все нужно в ПРОЦЕНТАХ!»
Thesis (brief): with the printed size at or through the level capping each 500 $ rung, the money of the R2 base moves by more than 10 % (critic round 2, §6 P2). **Reading: no for (b) and (c) at every window (−3.3 … +1.7 %); yes for (d) only (−12.3 %).**

## What was run

`tools/p42/tk1125/wick_p2_fill_model.py` (`run`, `agg`), `run_wick_p2.sh`, tests `test_wick_p2.py` (5 passed on srv). srv, 4 processes, one pass of the tape over the 1 472 fills, **wall 102 s** (one exit-grid run 205 s, measured round 1); 1 472 of 1 472 prints found at `t_in`, 0 decoder fallbacks, 0 incomplete days.
- **Fills** = `r2-depth-window-gate/layer-run/fills.csv.gz` (the best run grid W60 / floor 2 % / share ≥ 0.33 at 5 / 30 s). A fill is a resting maker order at `level`, taken by the FIRST print strictly through the level (`next_entry_r2`: `sd × (L − p) > ½ tick`), 500 $, `net` in bps (size-independent): $ = net × size / 1e4, no impact.
- **T** = notional printed THROUGH the level, **A** = notional printed AT the level, over the prints from the fill print to `t_in + w` (the fill print included; `<=` as `wick_h3.through`). Windows w = **4 ms** (the latency alone), **100 ms**, **1 000 ms** (primary: the window of H7, so the shares compare with the older layer); fixed before any money was seen. The brief's «4 ms + queue window» has no measured queue length: the three windows stand for it.
- **Sizes** per fill: (a) 500 $ whole (the base, reproduced: 51 of 51 coins to 1e-14, Σ 2 815.04 $); (b) min(500, T); (c) min(500, T + A/2). **Extra, not in the brief** (see deviations): (d) min(500, 10 % × (T + A)), (e) the same at 25 %, a fill under 50 $ dropped — the older layer's H7 rule, window 1 s only.
- **Capital** per coin = the base's fixed capital (`best-cell-per-coin.csv`), the same for (a)–(e); metrics = `wick_e1_metrics` definitions on that capital. Best / worst trade % (of one position), win rate, losses in a row and MFE / MAE do not depend on the size (same fills; for (d), (e) the fills differ and MFE / MAE are blank).

## Numbers (all in `tables.md`, `headline.csv`; per coin in % of the coin's capital, $ last)

| scenario, window | Σ $ pooled (cost column) | vs (a) | share of the base ex-UAI money | largest drawdown (coin) | coins with dd ≥ 10 % | coins whose own $ moves > 10 % |
|---|---|---|---|---|---|---|
| (a) 500 $ whole | 2 815 | | 106.7 % | 17.6 % (PTB) | 3 | |
| (b) min(500, T), 4 ms / 100 ms / 1 s | 2 863 / 2 779 / 2 723 | +1.7 / −1.3 / −3.3 % | 108.6 / 105.8 / 103.4 % | 16.0 (IRYS) / 16.0 (IRYS) / 17.2 (PTB) | 1 / 2 / 2 | 10 / 6 / 4 |
| (c) min(500, T + A/2), 4 ms / 100 ms / 1 s | 2 865 / 2 785 / 2 733 | +1.8 / −1.1 / −2.9 % | 108.5 / 105.9 / 103.8 % | 16.0 (IRYS) / 16.0 (IRYS) / 17.2 (PTB) | 1 / 2 / 2 | 9 / 5 / 5 |
| (d) min(500, 10 % (T + A)), 1 s, 25 fills dropped | 2 469 | −12.3 % | 94.5 % | 16.0 % (IRYS; PTB 14.6) | 2 | 22 |
| (e) the same at 25 %, 13 dropped | 2 665 | −5.3 % | 101.4 % | 16.0 % (IRYS) | 2 | 9 |

Fills under 500 $ by depth bin, window 1 s (fills in the bin; T < 500 / T + A/2 < 500 / 10 % (T + A) < 500): 2–3 %: 816; 16 / 15 / 121; 3–5 %: 464; 6 / 6 / 43; 5–10 %: 166; 6 / 5 / 21; > 10 %: 26; 1 / 1 / 2; < 2 %: none (the 2 % floor holds at the fill). 4 ms window: T < 500 on 62 / 23 / 12 / 1 (7.6 / 5.0 / 7.2 / 3.8 %); 100 ms: 36 / 11 / 8 / 1. The biggest movers of (b), 1 s: PTB −266 → −333 $ (net −10.6 → −13.3 % of its capital, drawdown 17.6 → 17.2 %), AGT 891 → 874, AIN 384 → 394; of (d): AGT 891 → 783 (net 29.7 → 26.1 %), PTB −266 → −336 (drawdown 17.6 → 14.6 %), TAG −149 → −126.

## Reading, and what it does not show

- **What works / what the base is told:** the base's 500 $ is nearly always printed through the level inside a second (1 443 of 1 472); the thin fills are a few coins' (T < 500 at 1 s: PTB 11 fills, AGT 4, AIN / Q / TRUTH / ZEREBRO 2 each). The drawdown headline of R2 (17.6 %) does not depend on the size cap; the money moves by −3 % under a cap.
- **It is the queue share that decides, not the printed size.** A resting order is not filled by what is printed; the share of A + T it gets is the unmeasured number: 10 % → −12.3 % of the money, 25 % → −5.3 %, whole → 0. H7's 10 % and 25 % are fixed rules, not measured on this book.
- **Weak points:** (1) the tape carries no taker side, so A (and T) include prints of the other side: A is an upper bound, which is why (c) is shown beside (b); (2) the model only caps fills the base took (a print through the level); orders that were touched and returned, and fills the base misses, are not in the base and not measured here (descriptive: 110 of 1 472 fills had an at-the-level print in the second before the fill, 58 of them ≥ 500 $: `at-before-bins.csv`); (3) money under a cap is the paired recount of the same fills, no market impact, no minimum notional (the 50 $ rule is only in (d), (e)); (4) the window's sign flip (+1.7 % at 4 ms, −3.3 % at 1 s) shows a size cap at this level is noise on the pooled money; (5) one month, seen data, no null, 23 of 51 coins under 10 trades; a per-coin % moves a lot on a coin with 1–4 fills; (6) capital is the base's fixed capital — a smaller fill on the same capital lowers a coin's % by construction.
- **Development paths:** (i) the queue share is the number to measure (own orders on the live book, or the raw aggTrades `m` flag to split the taker side and price a queue ahead of a 500 $ order); (ii) R7's second month with the fill model written into the engine, so the money and the drawdown carry the same rule; (iii) the touch-and-return fills as their own row, not as a cap.

## Deviations from the brief

1. (d), (e) added: the critic's «35 % under 500 $ printed» is the 10 % share model, so the like-for-like number on the R2 base and its money needed the same rule (window 1 s, written in `H7`, not fitted here). They are labelled apart; (a)–(c) are the brief's.
2. «4 ms + queue window» is three fixed windows (4 ms / 100 ms / 1 s), primary 1 s; no queue length exists in the data.
3. The ex-UAI share is over the E1 base's 55 coins without UAI (reproduces R2's «107 %»: 106.7 %).
4. The task card is not edited (the brief); the branch carries only the data dir, the tool, its run script and its test.

## Files

`tables.md` (A reproduction, B bins per window, C per coin (a)–(e) net % / drawdown % / $ at 1 s, D headline, E full metric set per coin for (a)–(e), F prints at the level before the fill) · `per-coin-metrics.csv` (every coin × scenario × window, the full metric set) · `per-coin-compare-primary.csv` · `headline.csv` · `depth-bins.csv`, `depth-bins-per-coin-primary.csv`, `at-before-bins.csv` (counts) · `fills-printed.csv.gz` (every fill with T / A at 4 / 100 / 1 000 ms, `Apre1000`, depth in %). Run: `STAGE=all NPROC=4 systemd-run --unit=tk1125-p2 --property=Nice=19 --property=MemoryMax=30G bash tools/p42/tk1125/run_wick_p2.sh` on srv (inputs in `/data/tk1125/p2-fill-model/in`, code in `/data/tk1125/code-p2`).
