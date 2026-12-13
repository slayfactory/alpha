# TK-1048 — coin keep-list in plain market terms (NATR, big-move size, listing age): protocol DRAFT v1 (no run, no preregistration; the critic reads it first)

**Status.** DRAFT 13.12.2026. Nothing was run and nothing is registered in the Chronicle: after a critic PASS the text becomes a `--prereg` section of P-42 (`chron.py psec add --prereg`, hypothesis row linked to H-409). Everything below is **seen data** (the 615 base trades were read by TK-1024 / 1026 / 1028 / 1036 / 1040). Counts come from `kb/task/TK-1048/data/precount48.md` (`precount48.py`: stored rows and the printed TK-1040 tables only; no engine run, no coin ranking built, no look at days ≥ 11.12.2026). Report form: В-299 (monthly table, robustness block, averages secondary). Money: % of the deposit, position = deposit, no leverage, $500 deposit ($ = % × 5); fee Bybit VIP 3 futures maker 1.4 / taker 3.5 bps per leg through the engine (10 % rebate where the engine applies it); delay 4 ms; engine fills (book replay is not run). Split: none — 1 part, one protocol draft.

**Owner words (verbatim).** 13.12: «я хотел протестить в плане стоп листы монет и динамический объём» · «у нас многовато монет» · «очевидно не везде пробои в целом работают» · «также очевидно где то характер самой монеты такой что скорее разъебёт чем заработаем». 13.12 (this task): «Не понимаю, что значит рискованный там, где что много натра, большой ход за какой период?» · «какой смысл доволять рискованность как часто уходит против нас?». Report form В-299: «меня слабо интересуют метрики авг меня интересуют устойчивость стратегии и помесячные метрики».

| his word | our definition | decides? |
|---|---|---|
| «рискованный» / «много натра» / «большой ход за какой период» | **risky = a high NATR: mean true range of the coin's 1-hour bars over the 30 UTC days before the month, as % of the price (§3.1); and a big-move size: the 90th percentile of the coin's daily range over the 60 UTC days before the month (§3.2).** Both periods are stated, both are the coin's own tape, known before the month starts | yes: the definition of the keep-list's score |
| «какой смысл доволять рискованность как часто уходит против нас» | agreed: no score is built from our own trades (own P&L, own stops, the engine's candidate record, the MAE of a random-time short = TK-1040 S1 / S1b / S3 / S6 / S2 are out). The TK-1040 composite C stays as ONE comparison row (cell 16) | yes: scope |
| «у нас многовато монет» | fewer coins = the keep-list is the set of coins traded; kept coins per month against the pool are printed | frame |
| «стоп листы монет» | a list of coins whose every signal is skipped for the month; the keep-list is the same list written as its complement (skip = everything outside the keep set) | yes: the action |
| «динамический объём» | NOT in this protocol: a size cell is post-hoc linear, its 1.5 part is leverage (В-274); stays an outsider (§14) | no |
| «не везде пробои в целом работают» | NOT measured here either (TK-1040 S6 was blind); a per-coin breakout follow-through score from the tape is the next definition (§14) | no: carried |
| «характер … скорее разъебёт чем заработаем» | «разъебёт» read as the loss tail of the kept set: stops, the worst trades and stops past −4 % (stop 2.5 % + slip), kept against dropped (§8 tail line); the sign of the thesis is the OPPOSITE of his guess: the stored rows put the money in the volatile and young coins | yes: read, not assumed |

## 1. VESSELS row

| field | content |
|---|---|
| vessel | stops (n, L) and small minuses (n, S) by choosing coins (fewer coins); the price is long wins and the dropped coins' small wins. Idle capital is free here (one position, position = deposit) |
| reason | the cost of a trade is the same on a quiet coin and a wild one (≈ 7 bps a taker round trip, a 2.5 % stop), a long win grows with how far the coin moves; so on quiet coins small wins ≈ small minuses and the wild and the young coins pay. A reason, label **guess**: the stop link is not shown (stops cut ÷ trades cut = 0.99 for C, 0.78 for the V30 proxy, §7) |
| size of the move | not claimed. Stored-row proxy (§7): keep-list Δ −0.16 (C, found after the look) … −0.66 pp a month (V30, a plain cousin of NATR) against the base +3.15 (+$15.8 a month on $500), with 37–38 % fewer trades. **This is a count / attention lever, not a money lever**: it can only hold the month %, it cannot add (knock-on ≤ 11 stored rows) |
| ceiling (counted, §7) | keep-list can add nothing beyond the knock-on; hold = losing ≤ 0.5 pp a month (set now, §12). The dropped part's value: C +2.6 % / V30 +10.6 % over 16 months on 236 / 225 trades |
| rung | the gap of the base to the 4 % rung is +0.85 pp a month; this task closes none of it (a keep-list that holds frees nothing); its use is fewer coins to run and, if the stability block says so, a lower перехай |
| opposite direction | cell 15: trade the coins the headline DROPS (the calm coins), counted; the reverse action on the same list |
| data | stored engine rows `x_e25_cn` (L1) and `a8_l1` (A8 side line); 1-minute bar store `/data/bars/m42` (since 12.12.2024) for NATR / BIG / age; no book needed (the object is a coin trait on the tape: the data SEE it at the decision moment) |
| tail read (В-293) | TK-1026 raw 24 h MAE: ≥ 30 % in 11 % of entries; stops share is flat above MAE 2.5 % (TK-1040 §1.3). The kept set concentrates the wild coins: its tail is read in §8 before any money line |

## 2. Question, thesis, decision

**Question.** Does trading only the coins that are volatile by plain market numbers (NATR30h, daily-range p90 over 60 d) or listed < 60 days hold the month % of the base on the 16 seen months, with fewer coins and trades, and does it beat random lists of the same size and the look that found the idea?
**Thesis (one line).** We see, before each month, each coin's NATR (mean hourly range over 30 d), its big-move size (daily range p90 over 60 d) and its listing age; we trade only the top fifth by NATR (or by big-move size) plus coins listed < 60 d and skip every signal of the other coins; money comes (guess) because costs per trade are flat while a long win grows with the coin's range, so the quiet coins earn ≈ 0.
**Decision it feeds.** Whether a keep-list enters the ledger as a count lever (fewer coins at the same month %) and whether its forward cells (§5) are opened. A label with development paths (В-282), never a closure.
**Why the TK-1040 sentence is not enough.** The critic's keep-list (C-riskiest fifth + unscored) was found by opening the sum on the same data: calm scored quintiles +2.6 % on 236 trades against 19.4 % expected (≈ −1.7 σ, model), picked after 9 scores × 5 quintiles. The same print for the plain V30 score gives +10.6 % on 225 trades against 18.5 % expected (§7): the calm part earns less than average, not ≈ 0. The size of the effect depends on which score was looked at — that is selection, and §6 prices it.

## 3. Frozen definitions (all windows end strictly before 00:00 UTC of the month; the list is refit on the 1st and constant inside the month)

### 3.1 NATR30h (his «натр»)
For each coin, the 1-minute bars of the 30 UTC days before the month are cut into UTC hours (H = max minute high, L = min minute low, C = last close). TR_h = max(H − L, |H − C_prev|, |L − C_prev|). **NATR30h = 100 × mean(TR_h over the hours of the 30 days) ÷ mean(C_h over the same hours)** — a plain mean over ≈ 720 hourly bars, not Wilder smoothing; in words: «on an average hour the coin moves X % of its price». Valid: ≥ 14 of the 30 days with ≥ 20 hourly bars; else the coin is **unscored** (it is a new listing). Rank = percentile among the valid pool coins of the month, higher = riskier.

### 3.2 BIG60 (his «большой ход за какой период»)
Daily range = (day high − day low) ÷ day open over each UTC day. **BIG60 = the 90th percentile (nearest rank, up) of the daily range over the 60 UTC days before the month** — in words: «on the 6 biggest of the last 60 days the coin moved at least BIG60 % from low to high». Direction-free (the strategy is short-only, but a plain big-move size is not tuned to our side). Valid: ≥ 30 valid days (a valid day ≥ 1 200 minute bars). Unscored otherwise.

### 3.3 Listing age Y (his «новые листинги»; public, no refit)
Age at the SIGNAL = days from the coin's first 1-minute bar in the store to the signal day. Y_a = age < a days, a ∈ {30, 60, 90}; **60 is the TK-1040 bucket fixed before that run**, 30 / 90 are neighbours. Per-signal, not per-month (a coin leaves Y60 on its 60th day). Stored rows carry `age` (`kb/task/TK-1003/data/rows.csv`); the TK-1040 bucket «< 60 d» (176 trades, +22.2 %) was by MONTH-START age; at the signal it is **164 trades, Σ +23.1 %** (precount §A). Gate G6 checks the first-bar date against exchangeInfo.

### 3.4 Pool, cuts, lists
Pool of month m = union of the symbol lists (`P42_SYMS`) of the engine windows owning entry days of that month (482–549 coins in TK-1040 G5). **N_q** = valid coins in the top q % by NATR30h; **B_q** = top q % by BIG60; q = round(q × n_valid) coins; q ∈ {20, 40, 60} (the quintile cut: top 1, 2, 3 quintiles; 20 % is the TK-1040 level fixed before that run). **Keep set of a cell** = the listed rule (e.g. N20 ∪ Y60 = coin in N20 of the signal month OR age < 60 at the signal). **Action = skip** of every signal of a coin outside the keep set; no size change, no tilt, no leverage row. Unscored coins are in the keep set only through Y. The composite **C20** (TK-1040: mean percentile of S2, S3, S4, S5, vol30) is rebuilt unchanged for cell 16 only.

## 4. Cells and trial counter (written before the run; all L1 = `x_e25_cn` unless noted)

| # | cell | keep set | role |
|---|---|---|---|
| 1 | N20 | NATR30h top 20 % | score alone |
| 2 | N40 | top 40 % | cut neighbour |
| 3 | N60 | top 60 % | cut neighbour |
| 4 | **N20 ∪ Y60 (H1, headline)** | top 20 % NATR or age < 60 | his «натр» + new listings |
| 5 | N40 ∪ Y60 | top 40 % or age < 60 | neighbour |
| 6 | N60 ∪ Y60 | top 60 % or age < 60 | neighbour |
| 7 | Y30 | age < 30 | age alone |
| 8 | Y60 | age < 60 | age alone |
| 9 | Y90 | age < 90 | age alone |
| 10 | N20 ∪ Y30 | | age neighbour of the headline |
| 11 | N20 ∪ Y90 | | age neighbour of the headline |
| 12 | B20 | BIG60 top 20 % | score alone |
| 13 | **B20 ∪ Y60 (H2, headline)** | BIG60 top 20 % or age < 60 | his «большой ход» + new listings |
| 14 | B40 ∪ Y60 | | neighbour of H2 |
| 15 | calm only | the complement of cell 4 (the coins H1 drops) | opposite direction |
| 16 | C20 ∪ Y60 | TK-1040 composite top 20 % or age < 60 | **comparison row** (the critic's keep-list; not a headline) |
| 17 | N20 ∪ Y60 on A8 (`a8_l1`) | as cell 4 | side line (A8 is regime-dependent, TK-1036) |

**Trial counter: 17 cells in this protocol; 40 cumulative on the coin-list line (TK-1040's 23 + 17) on the same 16 months; TK-1040's quintile print was 9 scores × 5 quintiles (45 groups) + the age bucket.** Not trials: the V30 twin (§6), descriptive stage-0 persistence, the proxy table. Headline per score fixed now: **cell 4 and cell 13**; the best cell of the grid is a direction, never the winner (В-282). Not opened here and counted when opened: size cells, S6-type records, ML, weekly refit, absolute-threshold lists, leave-one-out of C.

## 5. Data, out of sample, forward cells

- Window 2025-08-01 … 2026-11-13 (16 months; 2025: 5 months, 247 trades, 20 stops; 2026: 11 months, 368 trades, 22 stops); short side; inherited window (RULEBOOK §3 asks 28.06.2025: no reason on top, the warm-up of TK-1040 R0 stands). Funding rows exist for ≈ 8 of 16 months (the same for both lines; cancels in Δ of a skip by the same row).
- **No unseen window.** 14.11–10.12.2026 (27 days) was read once by TK-1036 (PS-1381); **days ≥ 11.12.2026 (tick store extended by TK-1046) are reserved for the PS-1384 gauge read and are NOT read by this protocol.** Every label below carries «seen only, found after the look».
- No parameter is fitted on outcomes: lists are ranks of the past and ages of the public listing date; q, windows (30 d / 720 h, 60 d, p90), min data and the cells are fixed here. What is NOT out of sample: the choice of the keep-list form (found by opening the TK-1040 sum), the 9-score look, the 17 cells.
- **Forward cells (frozen now, run on days ≥ D0 only after the owner restarts data and only on his word, В-185):** cells 4, 13, 16 and 15 on L1, same engine, same code. One read, printed at ≥ 120 calendar days of new entries AND ≥ 150 base setups (≈ 4 months at 38 setups a month; guess), the reader prints nothing before. Condition: this text is registered BEFORE D0 data exist; otherwise the forward stage is void (in-sample). It reads the same days as PS-1384 but a different object (which coins, not the exit); order: PS-1384 reads first, and neither read changes any cell of the other. **Question to the critic:** is a second pre-registered read of the same new days acceptable under RULEBOOK §3 («a second rule checked on them is in-sample») when both rules are frozen before the days exist and touch different levers? The forward bar blind-spot: on 4 months the paired interval is ≈ ±2 pp a month, so the forward read is a sign check + a stability record, not a money test (§9).

## 6. Twins and nulls (beside EVERY cell; the cell label uses its own bars, the family null prices the look)

- **T-match:** random coin lists from the cell's own pool, coins added in random order until that month's kept trades equal the cell's; 400 draws, seed 1048. **T-persist:** one random coin order kept for all 16 months (pooled kept trades matched), plus a ρ-matched version (membership kept from the previous month with probability ρ, ρ = the stage-0 rank correlation of the cell's own score). Pre-run bars, 2000 draws, ρ = 1 (precount §D): random lists of 390 kept trades → pooled Δ p5 / p50 / p95 = −1.90 / −1.18 / −0.44, 2025 −2.63 / −1.11 / +0.30, 2026 −2.12 / −1.19 / −0.31 pp a month; of 164 → −2.97 / −2.30 / −1.63; of 497 → −1.18 / −0.59 / +0.02.
- **T-count:** month-stratified same-count random trades (`tools/p42/affected.py`, 400 draws) — the pure «which trades» null. **T-state:** the same number of trades kept by the highest `rng24` at entry (the setup's own 24 h range, TK-1003 column) — separates a coin trait from the setup's own state. **V30 twin:** the same cuts by the 30-day median daily range (TK-1003 vol30): if NATR30h ≈ V30 in result, «NATR» adds nothing to «a volatile coin»; printed, not a cell.
- **T-persist∪ (the score part given the age part):** a random persistent coin list of the same score-part size, united with the REAL Y60. The cell's score margin = Δ(cell) − median Δ(T-persist∪).
- **Look-null (family null, selection-aware; the answer to «found after the look»):** replace the score by random persistent coin ranks and run the same family. Per draw, K = 9 random scores (the 9 scores of the TK-1040 quintile print; the number of looks), ρ_k = TK-1040 stage-0 persistence of each (S6 .98, S5 .08, C .66, S3 .75, S4 .85, S1 .97, S2 .79, V30 .72, AGE → the ρ of NATR30h measured in G7), each with the REAL validity mask of the score it replaces (so the unscored are the same coins); for each random score the three cuts {20, 40, 60} ∪ real Y60 → 27 keep-lists per draw; statistic = the best (Δ − median Δ of T-persist∪ of the same size). 200 draws, seed 10480. Real counterpart = the best of the real cells {N, B, C} × 3 cuts ∪ Y60 on the same statistic. **K = 9 against 3 real scores is the conservative direction; it is printed with K = 3 beside it.** A cell label never uses the look-null; the ladder (§12) uses it for the last step only.

## 7. Pre-run counts (measured on stored rows; `precount48.md`; no ranking of coins built)

| item | count |
|---|---|
| base L1 | 615 trades, 42 stops, +50.47 % = +3.15 pp a month; 2025 247 trades +15.3 %, 2026 368 trades +35.2 %; 290 coins |
| Y30 / Y60 / Y90 at the signal | 119 / 164 / 189 trades (19 / 27 / 31 %); stops 10 / 15 / 18; coins 76 / 87 / 91. Y60: Σ +23.1 % (2025 +17.3, 2026 +5.8), long wins 47 |
| **young trades by period** | age < 60: **2025 121 of 247 trades, 2026 43 of 368; entry months 2026-06 … 11: 7 of 183 (0 in 2026-10 and 11).** The age part is nearly empty in the last half-year |
| C20 (TK-1040 composite, exact) | 231 trades (38 %), 14 stops, 52 long wins, 124 coins, Σ +25.2 % (2025 +3.7, 2026 +21.5); C20 ∪ Y60: 383 trades (62 %), 28 stops, 94 long wins, 179 coins; cut 232 trades / 14 stops; young trades outside C20: 152 |
| **V30 proxy of N** (TK-1040 print, quintile 5 + no valid score) | N20 + unscored: kept 390 trades / 30 stops / +39.8 %; cut 225 / 12 stops / +10.6 % (2025 −1.5, 2026 +12.0): **Δ −0.66 pp a month (2025 +0.30, 2026 −1.09)** before knock-on. N40: 497 kept, Δ −0.56; N60: 543 kept, Δ −0.36. Without the unscored: N20 alone 278 kept, Δ −1.42 |
| C (the TK-1040 form) | C20 + unscored: kept 379 / 26 stops / +48.0 %; cut 236 / 16 stops / +2.6 %: Δ −0.16 (2025 +0.80, 2026 −0.59) |
| position in the random band (2000 lists, ρ = 1) | V30 proxy −0.66 = 87th percentile of random lists of 390 kept trades; C −0.16 = **99th**; Y60 alone −1.71 = 92nd; C20 alone 81st; N20 alone 73rd; N40 + unscored 54th |
| stops cut ÷ trades cut | C: 16/42 = 38 % ÷ 236/615 = 38 % = **0.99**; V30: 12/42 = 29 % ÷ 225/615 = 37 % = **0.78**; random cuts of 225–236 trades cut 10–21 stops (p5–p95) |
| knock-on bound | ≤ 11 non-first-come owned rows on L1 (TK-1040: C skip added 3 trades) |

**What the counts say before any run.** (1) The C result was the best of the looks: the plain score lands at the 87th percentile of random lists, not the 99th. (2) The expected label of H1 on stored rows is «mixed» (2025 +, 2026 −) or «unclear», not «holds»; the run still adds the exact NATR / BIG membership, the engine knock-on, the В-299 stability block (перехай, DD, months ≥ 0), the twins and the look-null. (3) The age lever is a 2025 fact (+17.3 of +23.1 %); forward it is ≈ 1 trade a month; so in 2026-H2 every «∪ Y60» cell is the score cell. (4) No stop mechanism: stops are cut in proportion to the trades (0.78–0.99); the only possible gain is fewer coins at the same money.

## 8. Metrics (RULEBOOK §5 + В-299)

Per cell: first number **перехай** (max days to a new P&L high, exit-day axis named), then DD % and $, WR, Sharpe by day, max stops / minuses in a row, n of each, R:R, against the base of the same line; vessel split with counts (long wins = trail wins, small wins, small minuses, stops) and stops cut % ÷ trades cut % against long wins cut % ÷ trades cut %, per year. **Headline = the monthly table of В-299** for the base, cells 4, 13, 15, 16 and every cell labelled «holds»: per month P&L %, Δ vs base, WR, n, stops n, small minuses n, max DD inside the month, kept coins / pool coins and trades cut that month. **Robustness block (В-299):** months ≥ 0 and months beating the base; worst month and worst 3-month window; перехай and the longest recovery after the max DD; monthly Sharpe and std; the result without the top 5 / top 10 trades and without the top 5 coins; the parameter neighbourhood (cuts 20 / 40 / 60 and ages 30 / 60 / 90: plateau or spike); each quarter; the same block for the dropped part (cell 15). **Coin line (his «многовато монет»):** kept coins in the pool by month (G5) and coins traded in 16 months, kept against the base's 290. **Tail line (his «разъебёт»):** kept against dropped: n stops, avg stop %, stops past −4 %, the 5 worst trades with coin, age and NATR rank, the largest single month loss; **avg long win and avg stop by NATR quintile** (descriptive: does a long win grow with the coin's range). Group result = the trade-by-trade list of the affected trades by coin + the sum without its top 3 (headline cells). Intervals: 90 % paired day-block (7 d) on the daily difference (TK-1024 reader). Labels measured / model / guess; trials counted (17).

## 9. What the bar can see (stored rows)

The random band of the pooled Δ for a 390-trade keep-list is p5 / p95 = −1.90 / −0.44 (median −1.18): a list must stand above the random median by ≈ 0.74 pp a month to pass its p95; per year the band is ≈ 2.9 pp wide in 2025 (5 months) and ≈ 1.8 pp in 2026. The paired 90 % interval of a 37 % cut was ±1.0 pp a month in TK-1040 (C skip [−2.58, −0.60]). So «held within 0.5 pp» cannot be proven at 90 % on 16 months: the money axis is expected «unclear (sees ≥ ≈ 1.0)» unless Δ is clearly negative; the readable parts are the position in the random band, the sign by year and the stability block. On 4 forward months the paired interval is ≈ ±2 pp: a forward sign check only. Dumb rule beside it: T-persist∪ (random score ∪ real age) and T-count.

## 10. Gates (before any number)

- **G0 reader:** `x_e25_cn` through the TK-1024 reader = 615 trades, 42 stops, +50.47 %, monthly n 30 41 76 60 40 33 38 30 38 46 44 31 36 31 31 10; A8 +2.98 pp a month (`read40.py` G0; reuse the module, no copy).
- **G1 no look-ahead:** the NATR30h / BIG60 table rebuilt with every bar from the month start on masked equals the normal one (0 differing rows, as TK-1040 G1); age uses only the first-bar date ≤ the signal day.
- **G2 byte gate (engine):** `xk` with an empty row set = the stored cell byte for byte in 16 / 16 windows, L1 and A8 (binary `alpha-tk999.65dcbf12`; a different binary is a written deviation).
- **G3 independence:** for cells 4 (L1 and A8) the engine trades after the fixed point = the post-hoc reading per trade (sym, sig, entry, exit, net); the kept coins' knock-on trades are counted; on failure the engine rows are the primary reading for skip cells.
- **G4 smoke slice:** window `m02` first.
- **G5 counts and pools:** per month: pool coins, valid NATR, valid BIG, k per cut, young coins in the pool, kept coins, base trades kept / cut, no empty list; the §9 bar re-printed from the real pools; the overlap of N20 / B20 / C20 / Y60 in coins and trades.
- **G6 age check:** first-bar age against exchangeInfo `onboardDate` for ≥ 20 coins with age < 90; a gap > 2 days is a written deviation (the store start 12.12.2024 censors only coins older than 600 days).
- **G7 stage 0 (descriptive, a gate for nothing but the look-null's ρ):** mean month-to-month Spearman ρ of NATR30h and BIG60, and the share of N20(m−1) in N20(m); the ρ of NATR30h and BIG60 is printed BEFORE the look-null is drawn; it is the ρ of the AGE slot of the look-null.

## 11. Analysis plan and unit cost × count on srv

| step | what | cost (unit × count) |
|---|---|---|
| R0 | G0, G6, G7, feature table for one month (smoke), `m02` | minutes; one python process, srv |
| R1 | NATR30h and BIG60 for ≈ 539 pool coins × 16 month starts from `/data/bars/m42` (hourly and daily aggregation on top of the TK-1040 loader `coinfeat.py`); the 5 TK-1040 scores rebuilt for cell 16 | new code ≈ 80 lines in `tools/p42/tk1048/` (guess); run minutes (guess; the TK-1040 table was not timed) |
| R2 | 17 cells post-hoc on stored rows by `read40.py` extended with the keep form (list = pool minus keep set; no copy of the reader); twins 400 draws; look-null 200 draws × 27 lists; В-299 tables by `robust40.py` | numpy, seconds per cell, minutes in all (guess) |
| R3 | engine confirm of cell 4 on L1 and A8 only: `xk` + `P42_XE` rows (`tools/p42/tk1040/xk40.py`, no Rust); fixed point of rows for every signal of every dropped coin | **measured unit: one batch pass of 10 cells × 16 windows took 2 min 15 s – 2 min 35 s (TK-1040 R3 run directories, srv timestamps); count: ≤ 15 passes (TK-1040 needed 13) → ≈ 40 min, one engine, lock `/data/p42-engine.lock`.** The keep-list drops ≈ 62 % of the coin-months, so more rows per pass than TK-1040's lists; if pass 1 adds > 300 rows or the fixed point is not reached in 20 passes, that is a written deviation and a coin-month range key (≈ 60 lines Rust in `xe.rs`, not built here) |
| R4 | the reading by §12; critic of the result; verifier (another model) | — |

Engine confirm for the other cells is not run: their post-hoc reading is bounded by the knock-on of the headline (≤ 11 stored rows, 3 measured for C skip); declared. Nothing heavy on the PC; Python ≤ 2 processes.

## 12. Reading ladder (written before the run; labels, none kills or crowns a variant, В-282)

Applied per cell and per line, first match from the top; the label stands for seen data only and always carries «seen only, found after the look». Intervals = 90 % paired 7-day-block; X = 0.5 pp a month (≈ $2.5 on $500) is set now, with the stored-row proxy Δ −0.16 … −0.66 known: it is a check that the knock-on and the engine do not break the stored-row reading, not a test of the idea.

| # | label | rule |
|---|---|---|
| 0 | no reading | any of G0–G5 fails |
| 1 | few trades | < 20 kept or < 20 cut trades in a year (the Y-cells in 2026-H2 are expected here) |
| 2 | costs money at this definition | pooled Δ < −X and the interval's upper bound < 0 |
| 3 | mixed: Δ 2025 ±, 2026 ± | both year deltas have \|Δ\| ≥ 0.5 pp a month and opposite signs |
| 4 | holds, above random lists and above the look | pooled Δ ≥ −X and each year Δ ≥ −1.0; Δ − T-match p50 pooled above the T-match p95 AND above the T-persist p95; the score margin (Δ − T-persist∪ p50) above the look-null p95 (K = 9); stability: перехай ≤ 1.25 × base (≤ 61 days), months ≥ 0 at least 11 of 16, max stops in a row ≤ base + 1, holds without its top 5 trades and the best coin |
| 5 | holds, above random lists, not distinguishable from the look | as 4 but the look-null p95 is not exceeded |
| 6 | holds, not distinguishable from a random list | pooled Δ ≥ −X, years and stability as 4, Δ − T-match p50 not above p95 (the keep-list holds by size: it keeps most of the trades) |
| 7 | unclear (sees ≥ X′) | otherwise; X′ = the cell's own half-width × 2.8 ÷ 1.645, filled by amendment after the run, never relabelled «holds» |

Rules: the stability block applies to 4–6 only; cell 15 (calm only) is read by the same ladder as a keep-list; cell 16 is read as a comparison, its label does not move the headline; «holds» labels never say «works» or «candidate» (no unseen days: forward cells §5 decide); a reading of cells 4 / 13 beside cell 16 is printed as one line: **if the plain cells read 2, 3 or 7 while cell 16 reads 4–6, the reading is that the C result was the look.** Each reading is placed in TP / FP / TN / FN by the critic with its checks. Falsifier with a number (at THIS definition): H1 is wrong when label 2 or 3 applies or its pooled Δ ≤ the T-persist p95 (≈ −0.44 for a 390-trade list); the idea «a keep-list holds the month % with fewer coins» stays open for another definition (§14). The 17 cells are ranked by (Δ − T-match p50) to order the work; the rank cuts none.

## 13. Weak points of this protocol

- All seen data; the keep-list form was found by opening the sum on the same 16 months; the look-null prices it and K = 9 is a counted guess about how many looks there were. NATR30h and BIG60 are new definitions of mine (windows 30 d / 60 d, p90, top 20 / 40 / 60 %, valid-day minima), partly steered by the V30 print; 17 cells against a bar of ≈ 0.7 pp.
- **The age part is a 2025 fact:** 121 of 164 young trades and +17.3 of +23.1 % are in 2025; 7 young trades in the last six months. Forward, «∪ Y60» ≈ the score cell; the 2025 sign of the dropped part (C −4.0 / V30 −1.5) and the 2026 sign (+6.5 / +12.0) flip: expected «mixed».
- The proxy is V30 from the TK-1040 print (month-start quintiles, 10-day minimum for validity), not NATR30h; the real membership differs at the boundary. «Unscored» in the proxy = no valid V30 (112 trades), in N-cells without Y = dropped.
- The keep-list concentrates the wild and the new coins: the engine fills model stops at tick level (the gap through the stop is in), but no book replay: a live fill on a parabolic young coin can be worse (unmeasured; the tail line is the only read). **RULEBOOK §3 live-contour list says «wick-history and thin-book coins out»**: if a keep-list ever works, that line collides with it — a risk question for the owner (digest 18), not decided here.
- Knock-on of a keep-list is bounded by the stored rows (≤ 11) and measured only for the headline pair; a skipped signal of a dropped coin can free its per-coin slot only for that coin (it is skipped too), so a large positive knock-on is not expected (guess).
- Funding missing for ≈ 8 of 16 months; A8 rows are the A8 regime (+2.98 on seen, −4.79 on 27 days: TK-1036); the forward read is blind to the money question (§9).
- 42 stops sit on 42 coins: no coin-identity list can enrich stops; the keep-list is a class cut and the stored rows show no stop mechanism (0.78–0.99). Sizes (his «динамический объём»), his breakout-efficacy word, and any stop-side entry state are not in the cells.

## 14. Development paths (none is a closure)

- **What works now:** the machinery — one reader on stored rows, the `xk` key reproduces a post-hoc skip list per trade at a fixed point (TK-1040), one engine pass costs ≈ 2.4 min; the look-null makes «found after the look» a number; the plain definitions are what the owner asked.
- **Nearest to working (direction, seen data):** the plain keep-list at 40–60 % of the coins (V30 proxy Δ −0.56 / −0.36, 54th percentile of random lists at the 497-trade size, 2025 and 2026 both slightly negative: a «hold» with 10–20 % fewer trades) and the volatile-fifth keep-list (the money side); the C keep-list is the same idea at its best look.
- **Next, in order of cost:** (1) the run of this protocol after critic PASS; (2) forward cells 4 / 13 / 16 / 15 on days ≥ D0 (owner's data decision, one read, §5); (3) per-coin breakout follow-through from the tape (his «пробои не везде работают», every coin sees it, not the engine's candidates); (4) NATR / BIG with other windows only as a counted grid on forward days; (5) the money side: size-up on volatile / young coins (leverage rows, an owner question, В-274).
- **Outsiders kept alive:** regime-conditional lists (the risky list helped in 3 of the 5 base months ≤ 0 in TK-1040), absolute-threshold lists fixed on pre-window tape, sector lists, the owner's hand list, an entry-time state splitting «through the stop» from «after our exit», the post-small-loss pause, ML on all candidate events.

## 15. Notes for the critic (attack first)

1. Is NATR30h (720 hourly bars, plain mean) and BIG60 (p90 of the daily range, 60 d) the plain-market answer to «много натра, большой ход за какой период», or does a period need another stated reason?
2. Is the look-null (K = 9 random scores, conservative against 3 real ones) the right price of the look, and is T-persist∪ the right bar for the score part given the age part?
3. Forward cells on the same days as PS-1384 (§5): acceptable, or must the keep-list wait for days after PS-1384's read?
4. X = 0.5 pp set with the proxy known: acceptable as a consistency check, or move it to a share of the base?
5. Counted: 17 cells + 23 of TK-1040 = 40 cumulative; is the Holm / DSR info column over 3 hypotheses (N, B, age) enough, as in TK-1040?
