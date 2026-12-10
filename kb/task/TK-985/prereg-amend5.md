# TK-985 amendment 5 — three arms per group; first group = the state «lot 1 open, lot 2 pending» — written 10.12.2026 BEFORE any arm is computed

Owner 10.12 (verbatim, relayed by the coordinator): «нужно прям исследование. если ты пробуешь отменить мыслеэкспериментом все сделки на какую то пачку, то попробуй не только отменять но и покрутить там стопы на снижение либо в тупую либо на основе поведенческих паттернов» · «есть вообще такое в трейдинге? поведенческие паттерны. у нас просто в основном детерминированные правила которые с трудом можно назвать поведением, скорее подстройкой под касательные поведения». Period and budgets: amendment 6 (Aug–Dec 2025 + Jan–Nov 2026, 16 windows).

## 0. The group and why (stored rows, description)

Lot 1 enters e (0,25 %) before the level; lot 2 enters only when the price moves on toward the level to within d (0,05 %), i.e. our way (`lot2_decision`, entry.rs:253); its order is cancelled when lot 1 exits first. The state **P = «lot 1 open, lot 2 not filled»** is known at every moment (causal). Every trade starts in P (except immediate fills) and leaves it at the lot-2 fill or at its exit.

Stops by state at the stop moment (stored TK-960 rows, first-come):

| line · period | stops in P n · $ | stops after the lot-2 fill n · $ | wins ending in P n · $ | small ending in P n · $ |
|---|---|---|---|---|
| K0N + e Aug–Dec 2025 | 17 · −548 | 3 · −192 | 55 · +301 | 32 · −50 |
| K0N + e 2026 | 18 · −619 | 4 · −274 | 104 · +617 | 38 · −54 |
| K5N + e Aug–Dec 2025 | 15 · −484 | 2 · −130 | 49 · +291 | 26 · −41 |
| K5N + e 2026 | 13 · −461 | 2 · −142 | 95 · +571 | 29 · −37 |

So 82–87 % of stops (and of stop $) live in P. The lot-2 cancels «price reached the level first» / «beyond the level at the latency» carry 0 stops (they are the fast run-through) and are not a sub-group. The state **after the level is crossed** holds at most the after-fill stops (3 / 4 and 2 / 2 a period) — the «trap / sweep after the break» patterns can touch only those and are read as description.

Timing in P (both years, description): lot 2 fills a median 18–20 s after lot 1 (75 % within 128 s, 90 % within ≈ 520–530 s); stops in P come a median ≈ 955 s after entry (10 % before 138–226 s).

## 1. Three arms for every group (this one first)

| arm | what | how computed | thesis |
|---|---|---|---|
| A1 cancel | never hold lot 1 alone = enter only at the lot-2 trigger: the trade = lot 2 at full size (2 × net2), trades without a lot-2 fill = 0 | stored rows (`dump2.py` net2), first-come slots re-booked; approximation (lot 2's own exits at 2× size; freed slots not refilled) — labelled | the P-trades are the stop carriers; dropping them costs their wins (P wins above) |
| A2 lower the stop «в тупую» | stop of lot 1 while in P at **s1 ∈ {2,0; 1,5; 1,0; 0,75; 0,5} %** of its entry (base 2,5); from the lot-2 fill both lots at the standard s 2,5 % from their own entries | engine key (new, default off, amendment 5 code; key off = TK-960 byte-equal, G3 of amendment 6); 5 cells × 2 bases × 16 windows = 10 new cells in the Part 3 batch | a trade still in P has not moved our way by e − d; one that goes s1 against us there rarely comes back to a win; cost = the P-trades that dip beyond s1 and later win |
| A3 behavioural trigger | inside P only: a pattern fires → exit, or tighten the stop to the A2 ladder value | design below; a separate amendment with code and counts before any number | see §2 |

Read per arm, per period and month (amendment 6 budgets, T 3 / 4 / 5, no picking): stops n · $, small n · $, wins n · $, month %, ex-stop loss vs allowed (K0N + e T 4: 1,24 / 1,25 %, T 5: 0,99 / 0,75 %), days to a new high, max stops / minuses in a row, WR, R:R, Sharpe; the trades that changed class (stop → small, win → stop / small) with n and $. «Meets» = PS-1338 item 5 (both periods). A2: 5 ladder values tried on 2 bases — stated in every table; the best of 5 is named «best of 5», not a setup. A1 is an approximation and only a budget line.

## 2. A3 — behavioural patterns, design (no thresholds tuned; one value each from its thesis)

Data: tick store (trades with aggressor side) + CryptoHFTData L2 book (Binance, from 28.06.2025), only inside P (lot 1 open, lot 2 pending; short, level below). Every definition uses data ≤ t.

| # | pattern | causal definition at t (in P) | thesis: who is trapped / forced and why the price must go against us | threshold (from the thesis) |
|---|---|---|---|---|
| 1 | absorption on the approach | taker-sell volume toward the level over the last 30 s ≥ 2 × its median over the 30 min before entry, while the price moved toward the level by ≤ 1 bp | a resting buyer absorbs the sellers who should break the level; when the sellers stop, the buyer's demand lifts the price into our stop | 2× flow, ≤ 1 bp |
| 2 | real wall between price and level | L2: bid size between the price and the level ≥ 5 × the median bid level size of the coin (book, last 30 min), and it is refilled after a hit (TK-978 labels if ready; else: size back ≥ 80 % within 5 s after a print at its price) | a defended bid blocks the break; sellers give up and cover above | 5× median, refill ≥ 80 % in 5 s |
| 3 | exhaustion of the approach flow | taker-sell volume in the last 30 s < ⅓ of the 30 s before entry | the move to the level was driven by a burst; with the burst gone, nobody pushes through | ⅓ |
| 4 | liquidation flow stops | long liquidations (they sell, our way) > 0 in the 60 s before entry and = 0 over the last 30 s | the forced sellers who carried the approach are done; no fuel left for the break | > 0 then 0 |
| 5 | leader against | BTC 1-min return against our side (up) > 1 × its 1-min σ over the last 60 min | the market lifts all coins; a short below a level fights the tide | 1 σ |
| 6 | stall | still in P at t = entry + 530 s (the 90 % lot-2 fill time, description above) | 90 % of the approaches that work reach d within 530 s; a stalled approach is a failed one | 530 s |
| 7 | trap after the break (after-break state only) | a return through the level with taker-buy volume in the 30 s after the return > the taker-sell volume of the 30 s that made the break | shorts who sold the break are trapped and cover | volume ratio > 1 |
| 8 | sweep (after-break state only) | the break went ≤ 3 ticks beyond the level on a thin book (bid depth within 10 bp < the coin's 30-min median) and spent < 5 s beyond | stops below the level were taken, no real sellers | 3 ticks, < 5 s |

Per pattern: how often it fires in stop / win / small-loss trades (counts), «из 100 срабатываний N перед стопом» + the base rate of stops in P; the vessels if the trigger exits at once or tightens the stop to each A2 value. **Prior to beat:** the generic «stop is coming» model after entry had AUC 0,68 vs price alone 0,72 (TK-968) — a pattern counts only if it adds over «price alone at the same moment» (the same logistic of the excursion since entry and the time in P, with vs without the pattern flag; ΔAUC and the hit rate at the same firing count). 8 patterns × 1 threshold tried; 7–8 are description (≤ 4 / 2 after-break stops a period). Patterns 1–4 need the L2 / tape reader at the trade times (≈ 1 700 trades), not an engine run; the code and the exact column list go into the next amendment before any count.

## 3. Engine key for A2 (coordinator GO 10.12)

`ExitCfg` new key (name `s1`, thousandths of a percent; 0 = off): while lot 1 is open and lot 2 has not filled, lot 1's hard stop stands at s1 from its own entry instead of s; from the lot-2 fill moment both lots stand at s (lot 1's stop moves back out — the one place a stop loosens). The lot-2 decision uses lot 1's exit under s1 (a lot 1 stopped at s1 cancels lot 2, as now). Lot 1 is re-simulated from the fill with s (the `l2s` path, run.rs:1026). Tests in the module tests file: key off = unchanged; a P-trade stopped at s1; a trade whose lot 2 fills keeps s for both lots; a dip beyond s1 after the fill does not stop. Checks only by `tools/vps-check.sh` (Sofia); binary built on srv from this branch; no merge of engine code before the critic and green checks.
