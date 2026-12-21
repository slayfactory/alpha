# TK-1125 liquidity labels (В-352): turnover and raggedness around every entry of the wk-rh layer — LABELS only, nothing is removed

Layer: run H best (cell 32, phase 0, blocks Oct 1 – Dec 18 2026), 1 681 lots, 83 coins (`/data/tk1125/retune-site-rh/dump/fills.tsv`, the dump of `wick_trades_rh.sh`; each lot is a 500 $ notional: median of net $ / net bps = 500.00 $). Code: `src/wickentry/liquidity.rs` (`alpha-wickentry retune liquidity`), driver `tools/p42/tk1125/liquidity.sh`, independent recount `tools/p42/tk1125/liquidity_crosscheck.py`. Card: [[В-352]], [[TK-1125]].

Owner words (21.12.2026): «вот такие монеты мы не торгуем LYNUSDT посмотри они не двигаются там буквально не будет косаря или двух косарей объёма» · «по фильтру ликвидности - сразу видно гди ликвидности хуй и где не будет торговаться - где график рваный как LYN».

## Answer (counts; a label, not a reading of better or worse money)

- **LYNUSDT is caught by the owner's bar (1 k$ or 2 k$ traded) only in Dec 1–18, and only in part; in Oct and Nov it is caught by no turnover bar up to 100 k$ in the 5-min window.** At 2 k$: 1-min window 0/10 Oct, 0/11 Nov, 4/29 Dec; 5-min 0 / 0 / 2; 15-min 0 / 0 / 0; hold 0 / 0 / 3 (of its lots).
- LYNUSDT's own tape: median traded $ in the minute before the entry 354 k$ (Oct, 10 lots), 144 k$ (Nov, 11 lots), **2.9 k$ (Dec, 29 lots, p10 1.7 k$)**. Its price went 0.021 (9 Dec) → 0.0076 (15 Dec) → 0.0004 (17 Dec); the lots of 16–17 Dec have 0.4–5.6 k$ in the minute and 81–98 % of the 1-s bins of the 5-min window empty (`tables.md` § 1c).
- What the 1 k$ / 2 k$ bar labels in the whole layer (all months, 1-min window): **2 / 4 lots of 1 681, 1 coin of 83 (LYNUSDT), net 72 / 68 $; none in Oct and Nov.** At the 5-min window 0 / 2 lots, at 15 min 0 / 0.
- Ranked by the median 5-min turnover of a coin's lots (coins with ≥ 5 lots, 55 of 83), LYNUSDT is the 2nd lowest (137 k$); the lowest, PLAYUSDT (5 lots), is 92 k$. The five lowest (PLAYUSDT, LYNUSDT, PTBUSDT, SHELLUSDT, TOWNSUSDT) have a median 1-min turnover of 37 – 128 k$; the five highest are shown below with them.
- Raggedness measures that label LYNUSDT in all three months do it at bars that also label hundreds of other lots (§ 4); the ones that are selective label almost only its Dec lots.

## Drop basis (В-350)

| part | content |
|---|---|
| whose notion | the owner's: «вот такие монеты мы не торгуем LYNUSDT посмотри они не двигаются там буквально не будет косаря или двух косарей объёма» and «где график рваный как LYN»; the formulas below are OURS (his words have no unit, no window and no formula) |
| formula | `to_W` = traded $ (price x quantity of the coin's prints) in the W = 1 / 5 / 15 minutes before the entry print and from the entry print to the exit print; raggedness measures § 2; the bars are ours (the owner's 1 k$ and 2 k$ read as $ in the window; 5 k$ … 1 M$ are a curve) |
| detector check | LYNUSDT caught in each month: turnover 1 k$ / 2 k$: Oct 0, Nov 0, Dec 2–4 of 29 (1-min window); the lots of the other 82 coins labelled at the same bars: 0 / 0 of 1 631 (1-min window); not checked against any other episode the owner named (he named only LYNUSDT) |
| removed | **0 lots, 0 coins**: this pass labels; it writes `lots-turnover.tsv` and removes nothing from the layer |

By В-350 the formulas stay labels: «ours» and not checked as a detector of his notion beyond one coin.

## 1 Our readings (each is ours)

- **Window and unit:** traded $ summed over the window (not per minute). Look-backs `[t_in - W, t_in)` for W = 1, 5, 15 min (the entry print itself is out); hold `[t_in, t_out)`. A 1 k$ bar per minute is the same as a 5 k$ bar in the 5-min window, so the 5 k$ … 1 M$ rows show other units (a per-second reading: 1 k$ per second is 60 k$ per minute).
- **Month** = the `job` of the dump (the calendar block of the coin job in which the lot was walked: Oct, Nov, Dec 1–18). The book assigns a position to the block of its close; the two splits differ for positions that cross a month end (net by `job`: Oct 4 860.12 / Nov 3 082.53 / Dec 2 187.94; the book's Oct 4 860.12 / Nov 3 001.84 / Dec 2 268.63; the total is 10 130.59 in both). LYNUSDT by `job` is Oct 262 / Nov −172 / Dec 788, the coordinator's split.
- **Bins** start at the window start (`t_in - W`), not on the clock minute. 1-s bin / 1-min bin empty = no print inside it.
- **flat** = 1-min bins with prints and high = low / 1-min bins with prints (undefined when no bin has a print). **Jump** = |p - previous distinct p| between CONSECUTIVE DISTINCT print prices, in % of the previous price and in ticks; median and p90 over the window's jumps (undefined with fewer than two distinct prices). **dist** = distinct prices inside each 1-min bin, median over the W bins (an empty bin counts 0). **Tick** = the engine's `tick_of` (gcd of price differences, the first 200 000 prints) of the coin's UTC day of the entry; `tick_pct` = tick / entry price.
- **Labelled** = value below the bar (turnover, dist) or at least the bar (the rest). An undefined value (NaN) is never labelled and is counted in `curve.tsv` (`undefined`): it is 0 in every row of this layer (every window held at least two distinct prices).
- All lots stay in every table; the five lowest / highest coins are chosen by the median `to_5m` among coins with ≥ 5 lots (55 of 83; all 83 are in `coins.tsv`).

## 2 Turnover ($ traded) around the entry: median / p10 over the coin's lots

| coin | set | lots | net $ | 1m median | 1m p10 | 5m median | 5m p10 | 15m median | 15m p10 | hold median | hold p10 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| LYNUSDT | focus | 50 | 878 | 49 025 | 2 134 | 136 573 | 5 528 | 358 754 | 7 718 | 96 829 | 4 507 |
| PLAYUSDT | lowest | 5 | 43 | 66 218 | 58 322 | 91 716 | 83 820 | 327 121 | 319 224 | 268 501 | 116 608 |
| PTBUSDT | lowest | 20 | 85 | 37 367 | 16 471 | 149 686 | 66 716 | 648 490 | 143 132 | 16 132 | 14 |
| SHELLUSDT | lowest | 6 | 18 | 127 648 | 87 020 | 150 235 | 109 608 | 208 215 | 167 665 | 815 167 | 338 351 |
| TOWNSUSDT | lowest | 6 | 85 | 67 889 | 55 592 | 152 557 | 79 806 | 359 097 | 100 181 | 268 415 | 87 443 |
| IRYSUSDT | highest | 26 | -689 | 2 627 421 | 653 278 | 8 171 165 | 2 348 705 | 28 178 401 | 4 272 443 | 21 473 077 | 1 937 867 |
| EDENUSDT | highest | 8 | 98 | 941 710 | 858 643 | 4 974 814 | 2 463 896 | 9 524 476 | 5 456 026 | 2 421 165 | 557 790 |
| EVAAUSDT | highest | 72 | 303 | 1 327 535 | 577 419 | 3 422 474 | 1 427 877 | 7 971 760 | 3 435 943 | 2 989 435 | 285 142 |
| PIPPINUSDT | highest | 13 | 20 | 899 657 | 487 179 | 3 112 808 | 1 231 529 | 10 976 650 | 3 411 629 | 911 539 | 609 |
| IOTXUSDT | highest | 10 | 52 | 1 215 573 | 631 435 | 3 093 233 | 997 277 | 7 523 715 | 3 183 965 | 7 624 026 | 3 551 683 |

LYNUSDT by month (the same columns; the raggedness medians are at the 5-min window; `tables.md` § 1b):

| month | lots | net $ | 1m median | 1m p10 | 5m median | 5m p10 | 15m median | 15m p10 | hold median | hold p10 | e1s | e1m | flat | jmed % | jp90 % | jmed tk | jp90 tk | dist | tick % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Oct | 10 | 262 | 353 505 | 150 913 | 829 505 | 478 795 | 1 144 838 | 1 039 782 | 773 523 | 202 273 | 0.047 | 0 | 0 | 0.039 | 0.079 | 1 | 2 | 37 | 0.039 |
| Nov | 11 | -172 | 144 210 | 143 482 | 640 901 | 170 206 | 879 920 | 260 632 | 1 701 027 | 849 206 | 0.087 | 0 | 0 | 0.046 | 0.092 | 1 | 2 | 43 | 0.047 |
| Dec 1-18 | 29 | 788 | 2 861 | 1 675 | 6 527 | 3 751 | 33 613 | 7 007 | 20 970 | 2 955 | 0.897 | 0 | 0 | 0.645 | 1.31 | 1 | 2.1 | 3 | 0.129 |

The five highest coins have 0 % empty 1-s bins at 5 min; the lowest five have 3 – 59 % (PTB 3 %, PLAY 44 %, TOWNS 55 %, SHELL 59 %); LYN Dec 90 %. The raggedness tables beside turnover for the same coins and the three windows are in `tables.md` § 2.1 – 2.3. LYN lot by lot (UTC time, price, turnover, raggedness): `tables.md` § 1c.

## 3 What the turnover bar labels (all lots): lots / coins with a labelled lot (coins whose every lot is labelled) / net $ of the labelled lots

| window | bar $ | Oct (731 lots, 46 coins) | Nov (577, 39) | Dec 1-18 (373, 42) | all (1 681, 83) | LYNUSDT Oct / Nov / Dec of 10 / 11 / 29 |
|---|---|---|---|---|---|---|
| 1m | 1 000 | 0 / 0 (0) / 0 | 0 / 0 (0) / 0 | 2 / 1 (0) / 72 | 2 / 1 (0) / 72 | 0 / 0 / 2 |
| 1m | 2 000 | 0 / 0 (0) / 0 | 0 / 0 (0) / 0 | 4 / 1 (0) / 68 | 4 / 1 (0) / 68 | 0 / 0 / 4 |
| 1m | 5 000 | 0 / 0 (0) / 0 | 0 / 0 (0) / 0 | 19 / 1 (0) / 668 | 19 / 1 (0) / 668 | 0 / 0 / 19 |
| 1m | 10 000 | 0 / 0 (0) / 0 | 0 / 0 (0) / 0 | 21 / 2 (0) / 696 | 21 / 2 (0) / 696 | 0 / 0 / 20 |
| 5m | 1 000 | 0 / 0 (0) / 0 | 0 / 0 (0) / 0 | 0 / 0 (0) / 0 | 0 / 0 (0) / 0 | 0 / 0 / 0 |
| 5m | 2 000 | 0 / 0 (0) / 0 | 0 / 0 (0) / 0 | 2 / 1 (0) / -87 | 2 / 1 (0) / -87 | 0 / 0 / 2 |
| 5m | 5 000 | 0 / 0 (0) / 0 | 0 / 0 (0) / 0 | 4 / 1 (0) / 85 | 4 / 1 (0) / 85 | 0 / 0 / 4 |
| 5m | 10 000 | 0 / 0 (0) / 0 | 0 / 0 (0) / 0 | 19 / 1 (0) / 632 | 19 / 1 (0) / 632 | 0 / 0 / 19 |
| 15m | 1 000 | 0 / 0 (0) / 0 | 0 / 0 (0) / 0 | 0 / 0 (0) / 0 | 0 / 0 (0) / 0 | 0 / 0 / 0 |
| 15m | 2 000 | 0 / 0 (0) / 0 | 0 / 0 (0) / 0 | 0 / 0 (0) / 0 | 0 / 0 (0) / 0 | 0 / 0 / 0 |
| 15m | 5 000 | 0 / 0 (0) / 0 | 0 / 0 (0) / 0 | 1 / 1 (0) / 13 | 1 / 1 (0) / 13 | 0 / 0 / 1 |
| 15m | 10 000 | 0 / 0 (0) / 0 | 0 / 0 (0) / 0 | 13 / 1 (0) / 475 | 13 / 1 (0) / 475 | 0 / 0 / 13 |
| hold | 1 000 | 12 / 7 (0) / 1 | 9 / 6 (0) / -3 | 7 / 4 (0) / 288 | 28 / 15 (0) / 286 | 0 / 0 / 3 |
| hold | 2 000 | 14 / 7 (0) / -2 | 12 / 6 (0) / -6 | 8 / 4 (0) / 288 | 34 / 15 (0) / 280 | 0 / 0 / 3 |
| hold | 5 000 | 14 / 7 (0) / -2 | 13 / 6 (0) / -6 | 16 / 6 (0) / 633 | 43 / 17 (0) / 625 | 0 / 0 / 9 |
| hold | 10 000 | 20 / 9 (0) / 2 | 15 / 8 (0) / -1 | 19 / 6 (0) / 665 | 54 / 20 (0) / 666 | 0 / 0 / 12 |

Longer curve (all lots, 1-min window): 20 k$ 26 lots / 3 coins; 50 k$ and up in `curve.tsv`. LYNUSDT at the 1-min window reaches Oct / Nov only at 200 k$ (3 / 10, 9 / 11 lots).

Reading of the hold rows (measured): the hold of a lot is short (median 506 s, p10 12 s, p90 1 390 s), and 26 of the 28 lots under 1 k$ in the hold window held under 10 s (23 of them 0.0 s), so a low hold turnover is a short hold, not a quiet coin. Under 1 k$ in the hold window: Oct 12 lots (net 1 $), Nov 9 (−3 $), Dec 7 (288 $), 15 coins.

## 4 Raggedness measures (labels): which bar labels LYNUSDT, and how many other lots it labels

Full curve for every measure, window and bar, per month: `curve.tsv`, `tables.md` § 3. Measures that label **at least one LYNUSDT lot in every month** (the others label only its Dec lots), with what they label in the whole layer (lots / coins with a labelled lot (coins whose every lot is labelled) / net $):

| measure (window), bar | LYN Oct / Nov / Dec of 10 / 11 / 29 | all lots | coins | net $ |
|---|---|---|---|---|
| jmed_pct (any window) ≥ 0.02 % | 10 / 11 / 29 | 608 – 621 | 52 – 53 (32) | 4 973 – 5 131 |
| jp90_pct 1m ≥ 0.1 % | 6 / 2 / 29 | 368 | 51 (9) | 4 358 |
| jp90_pct 5m ≥ 0.1 % | 4 / 2 / 29 | 285 | 45 (10) | 3 545 |
| jp90_pct 15m ≥ 0.1 % | 3 / 2 / 29 | 225 | 36 (8) | 2 562 |
| dist 15m ≤ 10 | 3 / 4 / 22 | 110 | 16 (3) | 1 396 |
| dist 15m ≤ 20 | 8 / 7 / 29 | 303 | 42 (11) | 2 037 |
| tick_pct ≥ 0.01 % | 10 / 11 / 29 | 790 | 70 (53) | 5 758 |
| tick_pct ≥ 0.02 % | 10 / 11 / 20 | 469 | 46 (30) | 3 800 |

The measures that label at least 14 of LYNUSDT's 29 Dec lots and at most 40 lots in the whole layer (none labels an Oct lot, one labels 2 Nov lots):

| measure (window) | bar | LYN Oct / Nov / Dec | all lots | coins (whole) | net $ |
|---|---|---|---|---|---|
| e1s 1m | ≥ 0.75 | 0 / 0 / 20 | 20 | 1 (0) | 685 |
| e1s 1m | ≥ 0.9 | 0 / 0 / 14 | 14 | 1 (0) | 321 |
| e1s 5m | ≥ 0.75 | 0 / 2 / 20 | 26 | 3 (0) | 685 |
| e1s 5m | ≥ 0.9 | 0 / 0 / 14 | 14 | 1 (0) | 374 |
| e1s 15m | ≥ 0.75 | 0 / 0 / 20 | 32 | 5 (0) | 894 |
| jmed_pct (any window) | ≥ 0.2 % | 0 / 0 / 20 | 22 | 2 (0) | 712 |
| jp90_pct 5m | ≥ 0.5 % | 0 / 0 / 20 | 27 | 4 (0) | 836 |
| jp90_pct 5m | ≥ 1 % | 0 / 0 / 17 | 19 | 3 (0) | 716 |
| jp90_pct 15m | ≥ 0.5 % | 0 / 0 / 20 | 21 | 2 (0) | 730 |
| dist 1m | ≤ 20 | 0 / 0 / 20 | 22 | 2 (0) | 706 |
| to 1m | < 5 000 $ | 0 / 0 / 19 | 19 | 1 (0) | 668 |

The selection rule of this second table (at least 14 of the 29 Dec lots, at most 40 lots in all) was written after the numbers were seen: it is a reading of the curve, not a bar. `e1m` (share of 1-min bins with no print) labels at most 2 of LYNUSDT's lots at any bar and `flat` at most 2 (5-min) or 10 (15-min, ≥ 0.25); the tick-based jumps (`jmed_tk`, `jp90_tk`) label 0 / 0 / 10 of them at every bar: the day's tick estimate is 1e-5 on 16 Dec (20:49 lot: tick 0.66 % of the price) and 1e-7 on 17 Dec (06:25 lot: 0.011 %), so a jump of 100 ticks is the same 1.6 – 3 % move.

## 5 Fill realism: our 500 $ lot against the window's turnover (share = lot / turnover)

| window | lots | median | p90 | p99 | > 1 % | > 10 % | > 50 % | > 100 % |
|---|---|---|---|---|---|---|---|---|
| 1m | 1 681 | 0.108 % | 0.49 % | 11 % | 58 | 19 | 2 | 1 |
| 5m | 1 681 | 0.041 % | 0.22 % | 7.2 % | 24 | 4 | 0 | 0 |
| 15m | 1 681 | 0.019 % | 0.12 % | 1.4 % | 20 | 1 | 0 | 0 |
| hold, one lot | 1 681 | 0.025 % | 0.31 % | 989 % | 102 | 43 | 28 | 21 |
| hold, the whole position's lots | 1 681 | 0.063 % | 0.66 % | 989 % | 138 | 54 | 35 | 23 |

The 21 lots with a share above 100 % in the hold window are holds of under 0.1 s (20 lots) and 9.2 s (1 lot) with under 500 $ traded; at the look-backs one lot is above 100 % once (1-min window) and never (5-, 15-min). Gross reading: a lot is a small part of the turnover of its window for almost every lot (median 0.04 % at 5 min); the lots where it is not are the LYNUSDT Dec tail and the short holds.

## 6 Checks

- Unit and scale: BTCUSDT 15.10.2026 sums to 17.7 bn $ over 1 823 901 prints, LYNUSDT 6.1 M$ over 39 968 prints (Python `ev_tape.read_day_file`); the bar's unit is $ of price x quantity.
- Rust tests (`bash tools/vps-check.sh . test liquidity`, srv): 10 passed, 0 failed (half-open sums, quantile, a hand-counted 3-minute window, empty window, no tick, curve per month, NaN never labelled, realism shares, the fills reader, the coin ranking).
- Independent recount (`liquidity_crosscheck.py`, Python `ev_tape` reader + numpy, srv, 49 s): 54 lots (every 42nd lot, every 5th LYNUSDT lot, the three longest holds) × 29 columns: max relative difference 4.1e-10 (10 printed digits), 0 values off by more than 1e-8.
- Tape: 0 lots with an unread look-back of 1 681; the median notional of a lot 500.00 $.
- Reconciliation to the layer: 1 681 lots, net 10 130.59 $ = the dump's total (Oct 4 860.12 as in the book; the Nov / Dec split by `job` differs from the book's by 80.69 $, see § 1); LYNUSDT 50 lots, net 878 $ (Oct 262 / Nov −172 / Dec 788) as the coordinator counted. The pass reads the dump's `fills.tsv` and does not rerun the engine.

## 7 What the bar could see (limits)

- The window before the entry is the window after the engine's own trigger: entries come after bursts, so the look-back is the active part of a coin's day. LYNUSDT's average over a whole UTC day (15.10.2026: 6.1 M$ = 4.2 k$ per minute) is 84 times lower than its pre-entry 1-min median in Oct (354 k$). A coin-level measure («монеты не двигаются»: the coin's turnover per minute over its day) is a different measure and is NOT computed here.
- LYNUSDT's Oct and Nov lots are labelled by no turnover bar up to 100 k$ (5-min window) and by 2 of 21 lots at the selective raggedness bars of § 4 (e1s 5m ≥ 0.75: 2 Nov lots); their medians show 0 empty minutes, a 1-tick median jump and 37 – 43 distinct prices per minute. The owner's «рваный как LYN» fits the 15 – 17 Dec tail (price 0.0076 → 0.0004, −94 %): our reading, he named no date.
- One example coin: a detector «checked» on one coin in one month. The curve is a label; a rule (a bar) needs more named episodes than LYNUSDT.
- The hold window mixes liquidity with the length of the hold; the tick-based jump measures change scale when a coin is re-ticked.

## Files

`lots-turnover.tsv` (every lot, every measure: `to_*`, `e1s_*`, `e1m_*`, `flat_*`, `jmed_pct_*`, `jp90_pct_*`, `jmed_tk_*`, `jp90_tk_*`, `dist_*`, `tick_pct`), `coins.tsv` (median / p10 / p90 per coin and column), `curve.tsv` (per month, column, bar: lots, undefined, removed, coins, net $, focus), `realism.tsv`, `tables.md` (all tables incl. LYN lot by lot), `summary.json`. Rerun: `bash tools/p42/tk1125/liquidity.sh build | run | fetch` (srv, under `flock /data/p42-engine.lock`).
