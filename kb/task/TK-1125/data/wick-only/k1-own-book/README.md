# TK-1125 K1 — h6c on every armed window, the coin's own book decides when to stand aside (executor, 18.12.2026)

**Result (seen data, one month, a description, nothing registered, no critic record; label: direction; results = the month 14.10–13.11.2026 only).** Against the stored h6c, K1 is above on **31 of 56 coins**, equal on 18, below on 7 (net $ per coin, |diff| < 0.5 $ = equal; counts of rows, not sums). What is the rule itself, not just «more windows» (K1 against the same h6c on **every** window): above on **6** (UAI −2 554 → −575, PTB −299 → −40, Q −242 → 0, LIGHT −240 → 0, CYBER −22 → 0, XPIN −11 → 0), below on **7** (IRYS +45 → −135, 1000RATS +90 → 0, XAN +58 → −12, APR, BLUAI, ERA, MOVR: +14 … +17 → 0), equal on 43. **The larger part of the gain over the stored h6c is the windows, not the rule**: on all windows h6c is above the stored one by more than 50 $ on 19 coins (AGT +119 → +1 179, BULLA +201 → +747, PARTI 0 → +360, AKE +30 → +201, EVAA 0 → +180 …) and below on 5 (UAI, Q, LIGHT, LYN, SIREN).

Owner words: «Сделки все есть? Можно отдавать супер критику на разьеб и допил?» · «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «помнишь что главное турбо скорость везде всегда?» · «причем тут 9 месяцев если я говорил вообще про один?» (the results below are the month only; the earlier data is the walk-forward history of the decisions, not a result column).
Thesis (brief): h6c run on every armed window, standing aside per coin only when that coin's own earlier h6c fills (at least 10) sum to a loss, beats the inherited base-ladder stand-aside rule per coin. Source: turbo-critic record `docs/research/reviews/tk1125-turbo-critic-2026-12-18-h6c.md` (A1, K1).
**Reading: partly.** Per coin and as a count the thesis holds against the inherited rule (31 above, 7 below), but what the own book adds on top of «trade every window» rests on four coins (UAI, Q, PTB, LIGHT; 6 above / 7 below / 43 equal) and costs IRYS, and **two coins it does not protect: LYN −391 and SIREN −435** (no stored window — the base rule stood aside on both; K1 traded 35 of 35 and 27 of 27 of their month windows).

## The one caveat that changes the decision

**K1 stops a coin only after its own book has turned, so the first loss is always taken.** UAI's book first turned negative on 02.11 13:58 UTC and flickered around zero until the afternoon of 03.11 (11 of the 24 windows of those two days traded; none after): the −619 of 05.11 and the −1 454 of 08.11 (the stack of the stored h6c) fall into the stood-aside part, the +21 (01.11), −457 (02.11) and −140 (03.11) before the turn stay (−575 $ in all). Q is the other way round: its book from the months before 14.10 was already a loss with at least 10 fills, so K1 stood aside on all 118 month windows (0 fills) — the +110 of the stored h6c on Q is lost together with the −242 of the all-windows h6c. A burst on a coin whose book is short (under 10 closed fills) or positive is not touched at all (LYN, SIREN).

## Per coin — the month 14.10–13.11.2026 (the coins the critic record names; all 56 coins: `tables-month.md`, `per-coin-month.csv`, `risk-month.csv`)

Three rows per coin: **h6c-stored** (the stored h6c: the 5 713 windows the base ladder's money kept, entry mode frozen per window; `h6-fills.csv.gz`), **h6c-all** (the same h6c on every one of the 11 689 armed windows, entry = maker), **K1** (h6c-all without the windows the coin's own book stood aside from). Capital = the most positions open at one moment (both sides) × 500 $; net and drawdown in % of that capital (running realised $ by exit time, start 0); worst fill in % of its own 500-$ position; losses in a row = the longest run of fills with net < 0 in the order of exit. No pooled sum, no average; a coin with no fill in a variant keeps its row (0 fills).

| coin | variant | fills | net $ | capital $ | net % | drawdown $ | drawdown % | worst fill % | losses in a row |
|---|---|---|---|---|---|---|---|---|---|
| AGTUSDT | h6c-stored | 47 | +119 | 3000 | +4.0 | 135 | 4.5 | -7.1 | 4 |
| AGTUSDT | h6c-all | 128 | +1179 | 3000 | +39.3 | 135 | 4.5 | -7.1 | 5 |
| AGTUSDT | K1 | 128 | +1179 | 3000 | +39.3 | 135 | 4.5 | -7.1 | 5 |
| AINUSDT | h6c-stored | 165 | +980 | 5000 | +19.6 | 65 | 1.3 | -7.5 | 9 |
| AINUSDT | h6c-all | 220 | +1014 | 5000 | +20.3 | 160 | 3.2 | -7.5 | 7 |
| AINUSDT | K1 | 220 | +1014 | 5000 | +20.3 | 160 | 3.2 | -7.5 | 7 |
| ARIAUSDT | h6c-stored | 143 | +141 | 3000 | +4.7 | 85 | 2.8 | -5.6 | 4 |
| ARIAUSDT | h6c-all | 143 | +141 | 3000 | +4.7 | 85 | 2.8 | -5.6 | 5 |
| ARIAUSDT | K1 | 143 | +141 | 3000 | +4.7 | 85 | 2.8 | -5.6 | 5 |
| BRUSDT | h6c-stored | 7 | +84 | 1000 | +8.4 | 0 | 0.0 | 0.9 | 0 |
| BRUSDT | h6c-all | 7 | +84 | 1000 | +8.4 | 0 | 0.0 | 0.9 | 0 |
| BRUSDT | K1 | 7 | +84 | 1000 | +8.4 | 0 | 0.0 | 0.9 | 0 |
| BULLAUSDT | h6c-stored | 43 | +201 | 2500 | +8.0 | 41 | 1.6 | -4.4 | 3 |
| BULLAUSDT | h6c-all | 130 | +747 | 3500 | +21.3 | 138 | 3.9 | -12.8 | 4 |
| BULLAUSDT | K1 | 130 | +747 | 3500 | +21.3 | 138 | 3.9 | -12.8 | 4 |
| EPICUSDT | h6c-stored | 28 | +68 | 2000 | +3.4 | 16 | 0.8 | -0.8 | 7 |
| EPICUSDT | h6c-all | 29 | +76 | 2000 | +3.8 | 13 | 0.7 | -1.1 | 4 |
| EPICUSDT | K1 | 29 | +76 | 2000 | +3.8 | 13 | 0.7 | -1.1 | 4 |
| ICNTUSDT | h6c-stored | 15 | -35 | 3000 | -1.2 | 104 | 3.5 | -6.1 | 6 |
| ICNTUSDT | h6c-all | 17 | +20 | 3000 | +0.7 | 104 | 3.5 | -6.1 | 6 |
| ICNTUSDT | K1 | 17 | +20 | 3000 | +0.7 | 104 | 3.5 | -6.1 | 6 |
| IRYSUSDT | h6c-stored | 23 | +45 | 2000 | +2.2 | 162 | 8.1 | -8.3 | 4 |
| IRYSUSDT | h6c-all | 23 | +45 | 2000 | +2.2 | 184 | 9.2 | -8.3 | 7 |
| IRYSUSDT | K1 | 13 | -135 | 2000 | -6.8 | 182 | 9.1 | -7.7 | 7 |
| PTBUSDT | h6c-stored | 23 | -265 | 2500 | -10.6 | 309 | 12.3 | -13.4 | 6 |
| PTBUSDT | h6c-all | 45 | -299 | 2500 | -11.9 | 422 | 16.9 | -13.4 | 5 |
| PTBUSDT | K1 | 2 | -40 | 1000 | -4.0 | 40 | 4.0 | -4.5 | 2 |
| QUSDT | h6c-stored | 98 | +110 | 4000 | +2.8 | 437 | 10.9 | -19.0 | 9 |
| QUSDT | h6c-all | 320 | -242 | 4500 | -5.4 | 1302 | 28.9 | -28.1 | 13 |
| QUSDT | K1 | 0 | 0 | - | - | - | - | - | - |
| UAIUSDT | h6c-stored | 38 | -1469 | 5000 | -29.4 | 1569 | 31.4 | -33.5 | 10 |
| UAIUSDT | h6c-all | 87 | -2554 | 5000 | -51.1 | 2674 | 53.5 | -33.5 | 19 |
| UAIUSDT | K1 | 36 | -575 | 5000 | -11.5 | 610 | 12.2 | -11.1 | 14 |

Counts over the 56 coins with a fill in at least one variant (`counts-month.md`; rows, not sums): K1 against h6c-stored — net $ higher 31 / equal 18 / lower 7; drawdown $ lower 7 / equal 24 / higher 25; worst fill better 10 / equal 21 / worse 25. K1 against h6c-all — net $ higher 6 / equal 43 / lower 7; drawdown $ lower 8 / equal 47 / higher 1; worst fill better 8 / equal 44 / worse 4. The higher drawdown $ of K1 on 25 coins against the stored is more windows traded, not a weaker rule.

## What was run

`tools/p42/tk1125/wick_k1.py` (run), `wick_k1_agg.py` (the K1 rule `k1_decisions`, the tables, the layer), `run_wick_k1.sh`, tests `test_wick_k1.py` (8, srv). srv, the decoded-tape cache, the same kernel as h6c (`wick_burst_kernel.machines4`, setting 13 of `wick_h6.py`: leg-speed depth V₁₀, W 10 s, 10 rungs a side, the coin's own floor, no rung rule, gate 1-s range ≥ 1.5 σ, exit at the live centre, 500 $, maker 1.4 / taker 3.5 bps, 4 ms; walk-forward, tape only up to the decision), the same selector.
- **Windows:** the 11 689 armed windows of the main selector = the 5 713 stored (`frozen.npz`) + 5 841 the base rule stood aside + 135 it had not decided (`skipped.npz` of the critic probe; 151 coins). One pass, every window independent. **Entry = maker on every window** (no frozen mode exists on the windows the base rule did not keep; on the stored windows the frozen exit-variant index is kept, as in the critic's probe `mk`): 13 296 fills, 0 decoder fallbacks.
- **K1 rule (`k1_decisions`):** a window is traded unless, at its start D, the same coin's h6c-all fills that **closed before D** (t_out < D) number at least 10 and sum to a net loss (< 0 $). The book is the h6c-all fills of **every** armed window of the coin — the windows it stands aside from are still paper-traded, so the book can recover. The book runs over the whole sample (12.2025 on), only the month is reported.
- **Reconcile (`reconcile-critic.csv`, `reconcile-brief-figures.csv`, `reconcile-stored.csv`):** the run against the critic's probe fill by fill — the stored windows 4 155 / 4 155 and the skipped windows 9 141 / 9 141 fills, key (coin, window, rung, side, entry ms), max |Δnet| = 0.0 bps, max |Δt_out| = 0 ms. The brief's seen-data month figures reproduce: AGT +119 / +1 179 / +1 179, BULLA +263 / +747 / +747, UAI −1 454 / −2 554 / −575, PTB −299 / −299 / −40, AIN +1 000 / +1 014 / +1 014, IRYS +45 / +45 / −135, Q +110 / → 0 (K1). **One difference: Q on all windows is −242 here, −257 in the critic record — by entry date −242.0, by window start −257.1 (a window opened before 14.10 00:00 UTC enters fills in the month); the month here is by entry date, as in the other tables of this task.** Against the stored `h6-fills.csv.gz` on the stored windows: 2 933 fills in both (2 932 equal, one exit differs by 44 bps), 1 222 only in this run and 974 only in the stored — the windows whose frozen mode was the reaction (the stored fills there are reaction fills; the h6c-stored row above is the true stored one).
- Windows of the month (`windows-by-coin.csv`): 1 831 armed = 706 stored + 1 125 the base rule stood aside (the critic's count); K1 traded 1 433, stood aside 398.

## Trades-tab layer `wk-k1`

2 180 fills (entries 14.10–13.11.2026 — the month only, owner; 47 coins) of K1 exported by `wick_trades_export.py --layers k1` from the run dir `k1-own-book` (srv `/data/tk1125/wick-layers/src/k1-own-book`, written by `wick_k1_agg.py layer`): per-coin `k1_usd` reconciled to the cent before any write (max |page − csv| = 0.0 $; the csv keeps the exporter's name `per-coin-last-2-months.csv`, the file holds the month), $ to the cent 2 180 / 2 180, page sum = stored $ 2 180 / 2 180 (Σ $ 3 822.16, the page check, not a result), a tape print at the exact entry and exit ms 2 180 / 2 180; export 61 s (`export.log`). The other layers show 14.09–13.11; this one is one month.
**Published.** Before publishing the live `TR_RUNS` was read from the served `trades.js` (19 entries: base … h9; VERSION 20:48 UTC; `live-tr-runs-before-publish.txt`) and read again right before the upload (unchanged); the app was published with the same 19 + `wk-k1` (`publish.sh --no-restart` from `d0320109f`, md5 of all 20 files = the SHA); afterwards the served `TR_RUNS` has 20 entries, every earlier one kept in the same order, and `data/runs/wk-k1/trades/index.json`, `wk-h9`, `wk-h8` answer 200 (`#trades/wk-k1/0`). Master moved (the critic review landed) before the publish: merged into the branch, the registry (`wick_page_layers.json`, `wick_trades_export.LAYERS`, `LAYER_ORDER`, `App.tsx` `TR_RUNS`) = master + k1.

## Wall

Run (one maker variant, 151 coins, 11 689 windows, 13 296 fills) **601 s on 3 shards** of a shared srv (load 4–7 of 8 cores, other TK-1125 executors beside; 28 min CPU); base: the critic probe, 433 s for 11 variants × 5 713 windows on 4 processes. **Deviation from the speed lever:** the brief said to reuse `skip-fills.csv.gz`; the 5 976 skipped windows were re-run instead (about half of the 601 s) so that one code path produces every row and the critic's fills reconcile fill by fill (9 141 / 9 141); with the reuse the run would have been the 5 713 stored windows only. Aggregation 5 s; layer export 61 s; tests 14 s.

## Next

1. One protocol registered before the run on the unopened window 14.11–13.12.2026 (the critic's Next 4): K1 against the base rule and against a random stand-aside on the same share of windows (1 000 draws), per coin; dropped when the own-book count (31 / 7) is inside the null's p95.
2. A trailing book (the last 10 closed fills, not the cumulative sum) and a book that also marks the open positions to market: K1 turns after the first losing days (UAI 02.11) and stays out through a recovery (IRYS) — not run.
3. LYN and SIREN (−391, −435; no stored window): a coin whose book is under 10 fills trades every window; a first-window guard per coin from the tape (not from the book) is the open question.
4. K1 as a row of the same run with H9's cap (the stack) and the critic's K8 / K4 exit.

## Files

`fills.csv.gz` (every h6c-all fill, 13 296: the critic's fill columns + `src` 0 stored / 1 stood aside / 2 not decided, `k1` = its window is traded, `coin` = symbol), `windows.csv.gz` (the 11 689 windows: floor, armed seconds, fills, `k1`), `risk-month.csv` (coin × variant), `per-coin-month.csv` (one row per coin, the three variants side by side), `tables-month.md` (every coin), `key-coins-month.md`, `counts-month.md`, `windows-by-coin.csv`, `reconcile-critic.csv`, `reconcile-brief-figures.csv`, `reconcile-stored.csv`, `export.log`, `live-tr-runs-before-publish.txt`. Code: `tools/p42/tk1125/wick_k1.py`, `wick_k1_agg.py`, `run_wick_k1.sh`, `test_wick_k1.py`; registry: `wick_page_layers.json` (`k1`), `wick_page_runs.LAYER_ORDER`, `wick_trades_export.LAYERS`, `App.tsx` `TR_RUNS`.

## Pre-check

`test_wick_k1.py` 8 passed; with `test_wick_trades.py`, `test_wick_page.py`, `test_wick_h6c.py`, `test_wick_h9.py`: 38 passed, 1 failed — `test_wick_page.py::test_specs_are_complete_and_titles_russian` (`h2` has no `arm_ref`; not touched by K1, the same failure as in the H9 pre-check). `python tools/kb.py check`: 1077 cards, 7290 links, 0 errors, 0 warnings.
