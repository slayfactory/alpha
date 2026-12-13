# TK-1045 — protocol DRAFT v2: two third-party EXIT levers on the П-42 breakout engine (H-383 SMA20 hold of the last part · H-407 cover open shorts on a BTC turn, with our price-only variant H-418 beside)

Status: **DRAFT v2, 13.12.2026 (v1 = SHA 45fca17a8; the critic's FIX list of 13.12, 10 items, is applied: table in §14).** Nothing is registered (no Chronicle `psec`, no prereg id), no engine cell and no model reading has run. Counts on stored rows only, no lever P&L: v1 §1.2 (`tools/p42/tk1045/ceiling.py`, `data/ceiling.md`) and the v2 pre-run counts §1.3 (`liq_cascade.py` → `data/liq_cascade.md`, `reach_f.py` → `data/reach_f.md`). **The class shares of the fired trades were read (stops / small minuses / wins): for an exit lever that is a sign proxy of its P&L (a cover fired on a stop-bound trade almost always saves money, on a win almost always costs), so a partial outcome read WAS made before the grid; the grid is therefore the whole map (§5.1) and every look is counted (§7).** Next: critic re-reads this draft → `chron.py psec add --prereg` → Gate 0 (§10) → run.
Split: 2 of 2 by kind — this card is the EXIT part (H-383, H-407); TK-1044 does the entry / selection levers H-381, H-382, H-389, H-394 (not touched here). Every label below is **seen only**: the unseen days 14.11–10.12.2026 are used up (TK-1036, PS-1381), data end 10.12.2026, the isolation line 14.11.2026 stays; the checks are year-split both ways and the monthly / quarter robustness block (В-299), never a third look.

## 0. His words, our definitions (RULEBOOK §2; his / ours; decides?)

| his word | our definition | his / ours | decides? |
|---|---|---|---|
| «остальное в целом делай прикольное» (В-301, 13.12) | both levers go to protocol → critic → run, one VESSELS row each, independent parts (В-297) | his | yes (scope) |
| «причём тут биткоин?» (13.12) | BTC is used ONLY as an exit trigger of an open short (H-407, H-418), never as a retest filter or an entry skip | **ours** (the coordinator's reading of his question, said about the retest BTC sensor, `docs/plan/PLAN.md:41`, `:56`; his approval of H-407 is the В-301 list item, not this sentence) | yes |
| «вытягивание прибыли длинной либо сокращение длинного убытка» | H-383 = vessel «long profit» (long wins up); H-407 = vessel «long loss» (stops down) | his | yes (the two rows) |
| source R24 «after +6R hold while the 1-hour candle closes above SMA20» (mirror: below) | R = the base stop distance, 2,5 % of the lot-0 fill → +6R = price 15,0 % below the fill (neighbour +4R = 10,0 %); 1-h bars = UTC-aligned, close = last print before the hour end, SMA20 = mean of the last 20 closes incl. the current bar, tested at each bar close after the touch; exit = market at the first print ≥ bar end + 4 ms | **ours** (the source's R is its own initial stop; the bar grid is ours) | yes — the unit of R and the cap decide what is touched |
| «hold the last part» | the far part `fp 50` = 50 % of the lot = the base's remainder share (`q 50` goes to the ladder, the other 50 % rides the trail) | **ours** | yes |
| «instead of a distance or pivot trail» (hyp row) | controls: H2 = distance trail 1,5R (3,75 % of the fill) from the running low since the touch (source U1); H3 = take at the touch; pivot trail (`tw 2`) = outsider, not run | **ours** | no (controls) |
| «first buy-back minute of BTC futures», «10-15 s window» (SRC-004 V28) | first BTC 1-min close that is ≥ X bps above the BTC low since our entry, after a BTC drop ≥ D bps (high → low since entry); decision at the minute close, exit +4 ms. The 10–15 s window is NOT used (the BTC minute reader is the proven grid); a 10-s grid is an outsider | **ours** | yes |
| «liquidation low» | **his object: a BTC long-liquidation cascade (≥ L $M in 10 min, side SELL), then the first BTC minute closing up, while our short is open** — counted directly (§1.3 A: 10 fires in 16 months at L $1 M, blind on our trades). The D bps price drop since entry is OUR price proxy of a flush; D 0 («BTC bounced off its low, no flush») is our own event and has its own hypothesis row **H-418** | his (cascade) / **ours** (D proxy, D 0) | yes — his object is blind on our trades; the cells run here are ours |
| «cover open alt shorts» | every lot of the open position exits at market (engine key `xx`, kind `tx`) | ours (by the engine key) | yes |

Not his, not tested here: any BTC filter at entry (H-251 label «не работает», old readings, a direction), the long side of the source, the source's adds / structure stops.

## 1. VESSELS rows (guidance, В-282)

| field | H-383 hold on the 1-h SMA20 | H-407 cover on a BTC turn (his cascade object: counted, blind §1.3 A; the cells run are ours, row H-418) |
|---|---|---|
| vessel | wins (long profit) up; size of the far part is the multiplier | stops (long loss) down; small minuses beside; the price is wins cut |
| reason (a reason, not a condition) | the longest runs of a broken level are slow multi-hour falls (median touch of +6R at 9,8 h); a distance trail armed early cuts them on ordinary pullbacks, an hourly close above its 20-bar mean needs a turn of the whole hour | alt shorts are squeezed together when BTC turns up off a low (liquidity leaves BTC for the alts): covering at the first BTC turn takes the dump before the stop cluster |
| size of the move | не посчитано (stage M / E); hindsight bound only: 131 setups × mean 9,0 % beyond the touch × 0,5 = ≈ 38 pp a month — never an estimate | stops line ceiling 2,21 / 1,11 / 0,40 / 0,00 pp a month for the four cells (§1.2) |
| ceiling | touch counts §1.2 (66 / 105 / 131 of 614 at +6R with stop 2,5 % / 6 % / none) — the base's OWN life reaches +6R in 0 trades, +4R in 0, MFE ≥ 6 % in 2 | n of 42 stops fired: 22 / 11 / 4 / 0 (D0X10, D0X20, D30X10, D30X20); wins touched 56 / 28 / 14 / 8 |
| opposite direction (counted in the same pass) | hold instead of exit = H0 (far part with no rule after the touch, 24 h cap) and H3 (take at the touch) | hold instead of cover: base exits made while BTC still makes lows (≥ 30 bps below its high since entry, within 5 bps of its low): 20 trades, 15 of them rt exits (9 small minuses), 1 stop — a hold / loosen-rt lever there touches ≈ 15 trades (not in the grid; development path) |
| data that SEES the object | the coin's prints (hourly closes, SMA20 from the 20 h before the entry: history ≥ 20 bars for 615 / 615) | BTCUSDT prints: minute closes complete for 615 / 615 trades; liquidations for the cascade count (covered for 611 of 615 trades, §1.3 A) |
| tail read (VESSELS §6, before the run) | raw 24 h: MFE ≥ 15 % in 21 % of trades (2025 20 · 2026 22), MFE ≥ 10 % 39 · 47; MAE ≥ 15 % 28 %, ≥ 6 % 54 %, ≥ 2,5 % 79 % (TK-1026): the plus tail at +6R is thinner than the minus tail at the same distance and a far part's stop (2,5 / 6 %) is crossed in 79 / 54 % → the lever buys a rare long run at the price of the stop tail; saved vs crossed is read in stage E | the lever has no distance; the read is «saved vs crossed» per fired setup (price move from the fire to the base exit) |

### 1.1 What was read first (old rows: directions, not closures)

H-383 (new, SRC-001 R24, TK-1030); neighbours: H-235 (adaptive trail of R2, label «не работает»: a direction; candidates were selection-only), H-374 (far take beyond 2 with a wide insurance stop), VESSELS § 5 ledger (far take +1,38 / +0,16 / +0,64 / +0,39 pp a month) and TK-1024 (far take alone ×2 +1,38 · +0,28 · +0,65 · +0,50, critic label «unclear, leaning false plus as a standalone lever»; insurance stop 4–25 %), TK-1028 (single-lot bracket S 6 × T 10: E +1,82 % per trade in 2026, +0,35 [−0,34; +1,02] in 2025 — chance-sized), TK-1036 A4 (far half never returns: small minuses → stops 72 / 91 on L1). H-407 (new, SRC-004 V26–V31); neighbours: H-251 («не работает» as an entry filter; «base trades day ρ ≈ 0 with BTC / ETH»; Fable 09.12: stop-side → next), H-203 (BTC flush then bounce, alts ahead, pre-P-42, «не работает»), TK-929 Y1 / Y2 (far part exits on a bounce of the alt MEDIAN index, 2 % best; 0 of 10 pass the drawdown bar; bounce exits 29 · +177 $ K5N 2026 — another trigger, another object, an older engine line), TK-1037 stage A (T6 «BTC down 300 s» read REVERSED, 13 of 88 failed vs 7,9 expected; T5 mirror 2 vs 4,9) — context, not a prior.

### 1.2 Counted ceiling (stored rows, measured, seen data; `tools/p42/tk1045/ceiling.py` on srv, 4 min, one process; `kb/task/TK-1045/data/ceiling.md`)

Base `x_e25_cn` 615 trades: stops 42 (avg −1,555 %), small minuses 239 (−0,123 %), wins 334 (+0,435 %), 15,46 months. Life: wins median 35 s, small minuses 30 s, stops 841 s (69 % > 600 s); only 40–43 % of small minuses / wins live longer than the first BTC minute close, 93 % of stops do — the BTC trigger can only ever act on stops and on the minority of longer trades.

**H-407 — fires while the position is open (D = BTC drop since entry, X = bounce off the low; minute closes, decision at the minute close):**

| D bps | X bps | fires | stops / 42 | small minuses / 239 | wins / 334 | median age s | stops ceiling pp a month | wins touched (price) pp a month | 2025 · 2026 |
|---|---|---|---|---|---|---|---|---|---|
| 0 | 10 | 115 | 22 | 37 | 56 | 213 | 2,21 | 1,58 | 52 · 63 |
| 0 | 20 | 57 | 11 | 18 | 28 | 440 | 1,11 | 0,79 | 31 · 26 |
| 30 | 10 | 24 | 4 | 6 | 14 | 1097 | 0,40 | 0,39 | 11 · 13 |
| 30 | 20 | 11 | 0 | 3 | 8 | 1560 | 0,00 | 0,23 | 6 · 5 |
| 60 | 10 | 13 | 1 | 2 | 10 | 1424 | 0,10 | 0,28 | 8 · 5 |
| 100 | 10 | 4 | 0 | 0 | 4 | 1331 | 0,00 | 0,11 | 3 · 1 |

(Full 16-cell map in the data file; in v2 all 16 cells run as engine cells, §5.1 — D 0 / X 5 = 174 fires and D 0 / X 30 = 27 are surface cells, not headline: the first is noise-level, the second under the 20-a-year bar.) Twin by price alone (the coin's own minute close ≥ Y bps above its own low since entry): Y 60 → 100 fires, 38 of 42 stops; Y 100 → 69 fires, 37 stops. **What the counts say before any run:** (i) D 0 cells cover 52 % (X 10) of the stops but also 17 % of wins and 15 % of small minuses; stops live 841 s against 30–35 s, so a plain «BTC bounced 10 bps within the life» is a common event for long-lived trades whatever BTC does — the exposure-weighted null (§6.2) is the test, not the enrichment; (ii) the flush cells (D ≥ 30) touch ≤ 24 trades and ≤ 4 stops: «мало сделок» (< 20 a year) and below any ceiling bar; (iii) the thesis-faithful «liquidation low» was first counted only inside the D 30 fires (2 of 24 with ≥ $1 M of BTC liquidations); counted directly in v2 (§1.3 A) it is blind too: 10 fires in 16 months. Opposite direction: 20 trades (D 30) / 5 (D 60) exit while BTC still makes lows.

**H-383 — raw 24 h coin path from the lot-0 fill (R 2,5 %), reach +kR before a stop at S above the fill (614 complete windows):**

| S % | +3R (7,5 %) | +4R (10 %) | +6R (15 %) | of which the base's own life |
|---|---|---|---|---|
| 2,5 | 183 (30 %) | 139 (23 %) | 66 (11 %): 24 · 42 | 0 |
| 6 | 278 (45 %) | 216 (35 %) | 105 (17 %): 37 · 68 | 0 |
| 10 | 320 (52 %) | 247 (40 %) | 122 (20 %): 47 · 75 | 0 |
| none | 352 (57 %) | 271 (44 %) | 131 (21 %): 50 · 81 | 0 |

The base never gets there: own-life MFE ≥ 6 % in 2 trades, ≥ 7,5 % in 0 — the ladder and the remainder trail close every lot first (median life 41 s, max 2,7 h), so **U3 acts on nothing unless the far part is held through the pullbacks** (a structure change, §6). SMA20 state at the first bar close after the +6R touch: hold ON in 127 of 131 (97 %), exit at once 2; by the 24 h cap 57 of 131 (43 %) would exit by the SMA, median 10,1 h after the touch; the touch itself comes at median age 9,8 h → **about half of the touched far parts end on the 24 h cap, not on the SMA** (the cap truncates the thing the hypothesis is about; 72 h is a development path). Hindsight: mean 24 h trough 24,0 % on the 131 (all 614: 10,9 %) — a size bound, not an estimate; the plain always-fires number of the rule is stage M.

### 1.3 Pre-run counts v2 (critic FIX 1 and FIX 5; stored rows, measured, seen data, no lever P&L; srv `systemd-run` units `tk1045-prerun` / `tk1045-reach`, one python process each, tick days ≤ 14.11.2026 only)

**A. His H-407 object counted directly** (`tools/p42/tk1045/liq_cascade.py`, `data/liq_cascade.md`; the coordinator ruled this a research fork, not the owner's). Definition: the cascade is ARMED at the first BTC minute close while our short is open with the BTCUSDT long-liquidation notional (side SELL; checked on 10.10.2025 21:00 UTC: SELL $129 M vs BUY $34 M) in the last 10 min ≥ L; the FIRE is the first minute close strictly after the arming minute that closes up (close > the previous close) while the position is still open (decision at the minute close, exit +4 ms, as `bounce_fire`). Reading A: the 10-min window may reach back before our entry; reading B: only liquidations after our entry count. Coverage: every hour of [entry − 10 min, exit] present for 611 of 615 trades (2025 246 / 247, uncovered 2025-11 1; 2026 365 / 368, uncovered 2026-04 3 — the hours of our trades were fetched by TK-931 / TK-1037, so the trade coverage is far above the hour coverage of the window); BTC minutes 615 / 615. Per year = fires × 12 / 16 months (TK-1024 reader 5 + 11), scaled by the covered share of the period.

| L | reading | armed trades | fires | stops / small minuses / wins | 2025 · 2026 | per year (scaled, модель) |
|---|---|---|---|---|---|---|
| $1 M | A | 20 | 10 | 2 / 4 / 4 | 3 · 7 | 7,6 |
| $1 M | B | 11 | 7 | 1 / 3 / 3 | 3 · 4 | 5,3 |
| $3 M | A | 12 | 4 | 0 / 2 / 2 | 1 · 3 | 3,0 |
| $3 M | B | 6 | 3 | 0 / 1 / 2 | 1 · 2 | 2,3 |
| $10 M | A | 4 | 2 | 0 / 1 / 1 | 0 · 2 | 1,5 |
| $10 M | B | 1 | 0 | — | 0 · 0 | 0,0 |

Gate written before the count (coordinator): ≥ 20 fires a year → his object is an H-407 cell; fewer → «his object blind on our trades, n = …». **Result: «his object blind on our trades, n = 10 fires in 16 months (L $1 M, reading A; 4 at $3 M, 2 at $10 M)». No H-407 engine cell, no null, no trial; the counts stay as the description of the object.** The class split of these 10 fires (2 stops, 4 small minuses, 4 wins) is a sign proxy and is counted among the looks (§7). Why so few: 93 % of the stops but only 40–43 % of the small minuses and wins live past the first BTC minute close (§1.2), and a $1 M BTC long-liquidation burst inside the life of a 35 s – 14 min short is rare.

**B. Reach of +kR under the REAL F-structure** (`tools/p42/tk1045/reach_f.py`, `data/reach_f.md`). The far part (`fp=50 fz=0 fza=-1 fzf=<x> fzs=<S> fzt=1440`) ends at the first of: its return exit (after the first print ≤ the level, the first print ≥ level × (1 + d); `fzf=0` = as the lot = d 0,2 %, `fzf=2000` d 2 %, `fzf=-1` none; pos.rs:1005, :1046, sim.rs:311-313), its own stop (fill × (1 + S)), the 24 h cap. The level price is the `role=level` row of the cell's `short-setup.csv` (entry above the level in 606 of 614 setups, the level touched inside 24 h in 608). Replication of the engine's own return exit on 98 base trades (kind rt, 0 takes, no lot 2): 90 within 1 s, 7 more within 1,1–3,2 s (the engine exit comes after the trigger print), 1 outlier (wb 我踏马来了USDT: the engine exit 6,4 h after the replicated return time, unexplained, effect on the counts ≤ 1 setup). The `none` rows reproduce §1.2 exactly (66 / 105 / 139 / 216): an internal check.

| structure | far stop S % | +4R (10 %): n · per year (2025 · 2026) | +6R (15 %): n · per year (2025 · 2026) |
|---|---|---|---|
| return 0,2 % (`fzf 0`, the F-structure of v1) | 2,5 | 26 · 19,5 (13 · 13) | 13 · 9,8 (9 · 4) |
| return 0,2 % | 6 | 27 · 20,2 (13 · 14) | 14 · 10,5 (9 · 5) |
| return 2 % (`fzf 2000`) | 2,5 | 114 · 85,5 (38 · 76) | 56 · 42,0 (20 · 36) |
| return 2 % | 6 | 119 · 89,2 (38 · 81) | 58 · 43,5 (20 · 38) |
| none (`fzf -1`) | 2,5 | 139 · 104,2 (49 · 90) | 66 · 49,5 (24 · 42) |
| none | 6 | 216 · 162,0 (74 · 142) | 105 · 78,8 (37 · 68) |

**Result:** v1's reach 66 / 105 was counted without the return exit. Under the F-structure of v1 the +6R touch exists in 13 / 14 setups (9,8 / 10,5 a year) and +4R in 26 / 27 (19,5 / 20,2 a year): F1 and F1s are «мало сделок», F1k is on the bar. The return exit ends the far part at the first return to the level (median 86 s after the fill, 52 % inside 120 s; it fires inside 24 h in 587 of 614 windows). Rule written before the count: reach < 20 a year → the structure `fzf=-1` is added beside (§5.2, cells F0n–F3n); the `fzf 0` cells stay as the structure of the base, labelled by their n.

## 2. Question, thesis, refutation

Question asked (his): do two exits taken from other traders add money — a held last part that lets the longest runs pay (long profit up) and a cover on the first BTC turn (long loss down) — on the engine's own trades? The comparison answers exactly that: arm cell − base cell on the same setups, the vessel lines, paired day-block intervals, nulls and twins beside; it does not answer «is the source system good» (its 20-trade table is an illustration).

- **H-383 thesis (one line):** we see the coin's 1-h closes and its 20-bar mean after a 15 % fall from our fill → we keep the far part (and exit it at market at the first 1-h close ≥ SMA20) instead of a distance trail or a take → money comes from the runs that continue after +6R, which a trail armed early cuts on ordinary pullbacks.
- **H-418 thesis (ours; its parent H-407 is the liquidation-cascade object, blind on our trades, §1.3 A):** we see BTCUSDT prints while our short is open → we cover every lot at market at the first minute close that is ≥ X bps above the BTC low since entry after a BTC drop of ≥ D bps → money comes from alts being re-priced together when BTC stops falling (a reason, not a condition on who is forced).
- **Refutation at THIS definition (labels, never closures; every cell «seen only»; one label per cell by the precedence of §11):** H-418 — «no money at this definition» = ΔNET < 0 in BOTH years with the pooled 90 % interval below 0, or ΔNET ≤ the exposure-weighted null N2 p50 in BOTH years; one year below → «unclear (year split)»; not above its own-price twin → «not better than an own-price bounce cover»; not above the shifted-BTC-clock null N1 → read as «a plain bounce inside the life, not BTC». H-383 — stage M: H1 − H2 ≤ 0 in both years, or H1 inside the timing-null band N3t p5–p95 → «SMA20-hour hold not distinguishable from a trail / from a random-length hold»; stage E: the far-part structure H0 costs more than H1 − H0 pays → «the hold structure costs more than the hold earns» (the price of the structure printed, §7).

## 3. Data (data sheet; measured)

- Base: 615 first-come K0N trades `x_e25_cn` (2025 247 · 2026 368; entries 01.08.2025–13.11.2026; 16 windows y08…y12, m01…m06, wa, wb, wc, n1; roots `/data/tk1024/run/`); pool 626 rows for the capacity read. Coins: c539 universe.
- **BTCUSDT ticks on srv: yes.** `/data/tk904/w/ticks/BTCUSDT` 187 day files 28.06.2025–31.12.2025 + `/data/p42-tk599/tick-store/BTCUSDT` 364 day files 12.12.2025–10.12.2026 (overlap 12–31.12.2025); minute closes complete for 615 / 615 trades (`ev_tape.btc_minutes`, `tools/p42/tk985/ev_tape.py`). Isolation: no tick day ≥ 14.11.2026 is opened.
- **Liquidations on srv: partly.** Hour parquet files (`sym, side, event_time, notional, …`) in `/data/liq-vendor/all` (10 047 files), `/data/tk931/liq/all` (2 033), `/data/tk1037/liq/all` (76): union 10 629 of 11 280 hours in the window (94,2 %); gaps: 2025-10 119 h, **2025-11 509 of 720 h missing**, 2026-04 23 h. BTCUSDT rows are in the files (1 298 BTC rows in 30 sampled hours). Fetch of the gap from the vendor (CryptoHFTData key on srv) is not priced; no cell needs it: the cascade count (§1.3 A) is covered for 611 of 615 trades (the hours of our trades were fetched earlier, TK-931 / TK-1037).
- Alt ticks: the proven tick store (2025 via `/data/tk904/w/ticks`), no store verify, no zip check; 1-h bars are built from prints, the 20 h before the entry are read.
- Checks done: BTC minute-complete 615 / 615; liquidation hours for the fires 24 / 24 (D 30 X 10) and 13 / 13 (D 60 X 10); coin history ≥ 20 hourly bars before the entry for 615 / 615. The raw series were looked at through the count (not plotted).

## 4. Revision: what `src/breakout/tick/` already supports (exists / param / code)

| need | status | where |
|---|---|---|
| external exit moment of a setup from a file, all lots, market (kind `tx`), engine adds the exit latency | **EXISTS (param `xx` + env `P42_XE`)** | key `xx` params.rs:391-393, 1417; keys.tsv:104; table + lookup xe.rs:1-133 (`at`); run.rs:698-704 (`xd_ms` on the position's LevelCtx), run.rs:1454 (row counter); plan.rs:253-255; pos.rs:339-340 (`tz_due = min(far time, xd_ms)`), pos.rs:938-941 (decision on the first tick ≥ `tz_due`), sim.rs:567-568 (`lat_exit_ms`). Precedent: TK-951 (wall-hold exits, random-time nulls; producer `tools/p42/tk951/export.py`). Never run with BTC |
| BTC bounce exit (H-418; his cascade object H-407 is blind, §1.3 A) | **param + producer, NO engine code** | new producer `tools/p42/tk1045/btc_xx.py` (reuse `ceiling.py:bounce_fire`, `ev_tape.btc_minutes`; row format and run recipe as `tools/p42/tk1036/xe_rows.py`); one `xx` cell per variant, rows for every pool setup |
| the engine's own cross-market exit `fzy` | exists, **not usable**: alt MEDIAN index (not BTC), far part only, low since entry | alt.rs:70-96 (`bounce_due`), pos.rs:329-335, sim.rs:290-326 (`far_split`), builder `tools/p42/tk929/altidx.py`, `P42_ALT`. A BTC series in ALT1 format would give BTC bounce for far parts only — all lots are needed |
| the last part as its own lot with its own exit | **EXISTS (params)** | `fp fz fza fzr fzf fzt fzs fzb fzbl`: params.rs:470-482, validation 2270-2310 (q ≤ 100 − fp; `fp` incompatible with mk tn tj tpp trp tl), sim.rs:177-253, `far_split` sim.rs:274-326 |
| a 1-h bar, a moving average, a close-based exit | **NONE** | adaptive trail `tw` 1–4 (give-back, pivot, ATR, step per take) pos.rs:949-1000, `AdTrail` stops.rs:67-170 (`tbm` bar length, stops.rs:98); minute series only in the candidate stage (cands.rs:229) |
| SMA20 hold after +6R, H-383 via the external exit | **param + producer (approximation)**: far part (`fp`) + `xx` rows computed outside from prints | new producer `tools/p42/tk1045/sma_xx.py`; exact only for the post-touch rule; the pre-touch structure is the far part's own (§5) |
| SMA20 hold after +6R, faithful (pre-touch = base byte for byte, switch at the touch) | **NEEDS CODE** (not in the first run; counted when opened) | new keys (`hk` touch in R, `hm` SMA bars), a per-coin 1-h close series file read like alt.rs (`P42_H1`), a hold state in `ad_trail` / the exit loop (pos.rs:949-1000 neighbourhood), tests in `stuck_tests.rs`-style file; ≈ 150–250 lines (guess); with the base trail it touches 0 trades (own life never reaches +4R), so it only matters together with a looser pre-touch structure |

## 5. What is frozen and the variants (columns in trade order; values = run arguments)

Base key line `x_e25_cn` (TK-1036 protocol §6.2): `tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.25 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=s0004 fo=hi fv=0.5 fu=1` on graph `fx300rk-jw33-0221` (`ew 5 lat 4 latx 4 slip 1`, `e2 0.05 w2 50`, return `rf 0.2 rs 0 rk 1`, ladder `n_tp 8 t_low 1 t_high 5 q 50`, trail `a 2 rr 2`, `be 1 bm 1`). Fee VIP 3 maker 1,4 / taker 3,5 bps, slip 1 bp, delay 4 ms, funding by the engine stamps, position = the whole deposit, $500, no leverage. Frozen binary `alpha-tk999.65dcbf12` (the TK-1036 run binary).

### 5.1 H-418 (ours; the price-only BTC bounce) — external exit on a BTC turn, the full D × X map (engine: base + `xx=<cell>`; the producer writes the rows)

State machine per setup from the reference minute (the last closed BTC minute before the entry minute, as `alt.rs`): M running max close, L running min close, Hb = M when L was set. **Fire** at the first minute close with close ≥ L × (1 + X bps) and (Hb − L) / Hb ≥ D bps; t_ms = that minute's end (decision moment; the engine adds `latx 4`); no row = base exit. Rows for every pool setup, whatever its base exit (the engine ignores a row after the position closed).

**All 16 cells D {0, 30, 60, 100} × X {5, 10, 20, 30} run as engine cells (xx cells 1–16, row-major) + the 3 own-price twins Y {30, 60, 100} bps (cells 17–19): 19 cells ≈ 19 × 3 s ≈ 1 min (critic FIX 3).** **Pre-designated headline: B1–B4** (D {0, 30} × X {10, 20}; chosen in v1 after the fire counts and the class shares of the fired trades were read — a «found after the look» element, §9); the other 12 cells and the twins are printed as the parameter surface (the В-299 neighbourhood). No cell is dropped or promoted by its result; the trial counter counts all 19 (§7). **No H-407 verdict is written from any of these cells** (they are ours, row H-418; H-407's own object is blind, §1.3 A).

| cell | D bps | X bps | trigger | xx cell | fires (615) | stops / 42 |
|---|---|---|---|---|---|---|
| B1 | 0 | 10 | BTC bounce off its low since entry | 2 | 115 | 22 |
| B2 | 0 | 20 | same, larger | 3 | 57 | 11 |
| B3 | 30 | 10 | BTC drop then bounce (weak flush) | 6 | 24 («мало сделок») | 4 |
| B4 | 30 | 20 | drop then larger bounce | 7 | 11 («мало сделок») | 0 |
| T0 / T1 / T2 | — | Y 30 / 60 / 100 (coin) | twins by price alone: the coin's own minute close ≥ Y bps above its own low since entry (the same machine on the coin) | 17 / 18 / 19 | 146 / 100 / 69 | 38 / 38 / 37 |

Surface (fires, stops fired of 42 in brackets; the map of `data/ceiling.md`):

| D \ X bps | 5 | 10 | 20 | 30 |
|---|---|---|---|---|
| 0 | 174 (33) | 115 (22) | 57 (11) | 27 (4) |
| 30 | 28 (4) | 24 (4) | 11 (0) | 9 (0) |
| 60 | 14 (1) | 13 (1) | 5 (0) | 3 (0) |
| 100 | 5 (0) | 4 (0) | 1 (0) | 0 (0) |

The twins are paired with B1 / B2 by fire count (100 vs 115, 69 vs 57), not by identity of trades; they are not an exposure-matched volatility twin: they fire on 37–38 of the 42 stops (B1 / B2: 22 / 11), so they are a tighter-stop dumb rule and are read as such (§11 label 3). Cell numbers are per `P42_XE` file (one file per hypothesis row).

### 5.2 H-383 — held far part, rule after the +kR touch (engine: base + far-part keys + `xx=<cell>`)

Far-part structure common to all arms (the price of letting runs live; printed as its own line): `fp=50 fz=0 fza=-1 fzf=<0 | -1> fzs=<0 | 6> fzt=1440` — 50 % of the lot (= the base remainder share, `q 50 ≤ 100 − fp`), no far take, no trail, own stop = the lot's 2,5 % (`fzs=0`) or 6 % (`fzs=6`, percent as a run argument; the TK-1024 plateau), 24 h cap. **Return exit (critic FIX 5, counted in §1.3 B):** with `fzf=0` the far part keeps the lot's return exit at level + 0,2 %: the first return to the level ends it (median 86 s after the fill), so +6R is reached in 13 / 14 setups (9,8 / 10,5 a year) — the `fzf 0` cells are «мало сделок» by construction and show the structure of the base, not the rule. With `fzf=-1` (no return exit, far stop 6 %) +6R is reached in 105 setups (78,8 a year), +4R in 216: the `fzf -1` cells F0n–F3n are the cells that can see the rule; their price (far parts that return to the level and go on to the stop, TK-1036 A4) is printed by H0n − base. After the touch of +kR (first print ≤ fill × (1 − k × 2,5 %)) the producer writes the arm's exit moment; before the touch no row exists (no rule).

| cell | arm | k | far stop | return exit | rule after the touch | xx cell | reach, real structure (§1.3 B): n · per year |
|---|---|---|---|---|---|---|---|
| F0a | H0 | — | 2,5 % | `fzf 0` | none (structure + stop + 24 h cap) | none | — |
| F0b | H0 | — | 6 % | `fzf 0` | none | none | — |
| F1 | H1 | 6 | 2,5 % | `fzf 0` | **SMA20 hold** (first 1-h close ≥ SMA20) | 11 | 13 · 9,8 «мало сделок» |
| F1k | H1 | 4 | 2,5 % | `fzf 0` | SMA20 hold, neighbour on the threshold | 12 | 26 · 19,5 |
| F1s | H1 | 6 | 6 % | `fzf 0` | SMA20 hold, neighbour on the insurance stop | 13 | 14 · 10,5 «мало сделок» |
| F2 | H2 | 6 | 2,5 % | `fzf 0` | distance trail 1,5R (3,75 % of the fill) from the running low since the touch — control | 14 | 13 |
| F2s | H2 | 6 | 6 % | `fzf 0` | same | 15 | 14 |
| F3 | H3 | 6 | 2,5 % | `fzf 0` | take at the touch (market at the first print ≥ touch + 4 ms) — control | 16 | 13 |
| F3s | H3 | 6 | 6 % | `fzf 0` | same | 17 | 14 |
| F0n | H0 | — | 6 % | `fzf -1` | none | none | — |
| **F1n** | H1 | 6 | 6 % | `fzf -1` | **SMA20 hold — headline of stage E** | 18 | 105 · 78,8 |
| F1kn | H1 | 4 | 6 % | `fzf -1` | SMA20 hold, neighbour on the threshold | 19 | 216 · 162,0 |
| F2n | H2 | 6 | 6 % | `fzf -1` | distance trail 1,5R — control | 20 | 105 |
| F3n | H3 | 6 | 6 % | `fzf -1` | take at the touch — control | 21 | 105 |

`xx` exits every lot, but at the touch (hours after the entry) the main part is long closed — the row counter (run.rs:1454) and the lot table prove it (Gate 0). The reading windows: **R1 per setup, no capacity limit** (the lever's own effect on the same 626 setups) and **R2 first-come, one position** (the money; a far part held for hours occupies the slot and displaces later setups — knock-on counted by `affected.py`, displaced n printed).

**Stage M (model, before the engine; numpy on the raw path, the post-touch question without the structure's baggage and without the return exit):** for the touched sets of §1.2 (S 2,5 / 6 %, k 4 / 6) the rule's exit from the touch price: H1 (first 1-h close ≥ SMA20, else the cap), H2 (1,5R trail), H0 (cap), H3 = 0; statistic = the post-touch P&L of the half lot in % of the deposit net of taker 3,5 bps + 1 bp slip, paired H1 − H2, H1 − H3, H1 − H0, per year. **24 h horizon: 12 readings (3 arms × k 2 × S 2). 72 h horizon beside (critic FIX 7: his rule has no cap): H0 / H1 / H2 × k 6 × S 2,5 / 6 = 6 readings; 72 h windows are complete for 613 of 615 setups (the isolation line 14.11.2026 cuts the 2 latest entries, which are excluded, never read through the used-up days); the 72 h reach counts are «не посчитано» until the producer runs.** The engine F1n at `fzt 4320` stays a development step after M. Provisional: raw prints, not the engine fill line; G-model-engine compares the post-touch exit price of the model with the engine's on the touched setups (§10).

### 5.3 Nulls and twins

- **N2 (H-418, the brief's «same-count random exit times», exposure-weighted, exact — critic FIX 10):** per cell and year the same number of distinct setups as the cell's fires, month-stratified as the fires (`affected.stratified_draw` for the stratum counts); inside a stratum the draw is over (setup, second) PAIRS: every second of [entry + 60 s, base exit) of every eligible setup is one pool element, pairs are drawn uniformly, a pair whose setup is already drawn is redrawn — equal to drawing ∝ eligible seconds, with no acceptance ∝ exposure approximation (v1 §13.4). New small function `pair_draw` in `tools/p42/tk1045/`; 400 draws per cell for B1–B4 = 1 600 `xx` cells (ids 1001–2600); every draw is an engine cell, compared with the same affected Δ. Uniform-over-setups is NOT used: it under-represents the long-lived stops and would favour BTC.
- **N1 (H-418, the timing-matched null of «BTC matters» — a CO-GATE with N2, critic FIX 10):** the same rule on BTC prints of the same time of day shifted by a random 1–30 days; it keeps the bounce process and its fire ages (fires come at a median 213 s; N2's uniform times land later on an 841 s stop life). **400 draws for B1 and B2** (800 `xx` cells, ids 3001–3800), 100 each for B3 / B4 (blind cells, info; ids 3801–4000). «BTC matters» needs the cell's affected Δ above N1 p95 AND N2 p95.
- **N3 (H-383 stage M; info column, 400 draws; critic FIX 6):** SMA period p uniform in 5…60 and a random bar offset o ∈ 0…59 min (shifted bars), the same hold rule on the same touched sets. N3 is the rule's OWN family — H1 (p 20, o 0) sits inside it by construction — so it answers only «is 20 / 1 h special»: an information column, not a gate.
- **N3t (H-383 stage M; the gate for the value of the hold, 400 draws):** the post-touch exit after a hold time drawn from H1's own hold-duration distribution (touch → SMA exit, cap-ended ones included), shuffled across the touched setups (each setup gets another setup's hold time, cut at its own window end); the statistic H1 − H(shuffled) per year, beside the paired H1 − H2, H1 − H3, H1 − H0. Engine stage: the same draws as `xx` cells for the headline F1n only; draws per cell after the Gate-0 timing: ≥ 400 or the label is «нулевая неполная» (never «работает» / «кандидат»), as `affected.py`.
- Dumb rule beside every cell: the base itself; for H-383 the control arms H0 / H2 / H3 on the same far part; for H-418 the price-alone twins T0 / T1 / T2.

## 6. Metrics (RULEBOOK §5; per cell, per year, per month; form of В-299)

Money: month % of the whole deposit, position = deposit, no leverage, $500 (= % × 5); **first number = перехай** (max days to a new P&L high, exit-day axis named), then DD $ and %, WR, Sharpe by day, max stops / small minuses in a row, n of each, R:R, always beside the base `x_e25_cn`. **Four vessel lines by exit kind, with n, plus the new kind on its own line:** long wins n × avg = Σ pp a month (trail / ladder, P&L > 0; **for H-383 cells also `tx` with P&L > 0**, the far-part profit) · small wins (rt, BE, P&L > 0; **for H-407 cells also `tx` with P&L > 0**, a cover that realised early) · small minuses (any non-stop exit with P&L ≤ 0, incl. `tx`) · stops (+ tails) · NET; separately the `tx` line (n, Σ, split by sign) so no exit is forced into a vessel unseen. g = cell − base per line, 90 % day-block (7 d) intervals (**one level everywhere, critic FIX 9: 90 % = `affected.boot_ci(..., q=(5, 95))`, as TK-1024 `lib.Q`; the function's own default is 95 % and is NOT used; the same interval feeds the labels of §11 and the robustness block**); no median, no mixed per-trade mean. «Long profit up» is read on the long-wins line only; «long loss down» on the stops line only.
**Headline form (В-299, owner 13.12: «меня слабо интересуют метрики авг / меня интересуют устойчивость стратегии и помесячные метрики»):** the monthly table (each month: P&L %, Δ vs base, WR, n, stops n, small minuses n, max DD in the month) and the robustness block (months ≥ 0 and months beating the base; worst month and worst 3-month window; перехай and the longest recovery after the max DD; monthly Sharpe / std; the sum without the top 5 / top 10 trades and without the top 5 coins; the parameter neighbourhood on the grid axes; each quarter: 2025-Q3 Aug–Sep, 2025-Q4, 2026-Q1…Q3, 2026-Q4 Oct–13 Nov) — tool `tools/p42/tk1036/monthly36.py` / `robust36.py` reused. Averages (avg win, avg pp a month) only as a secondary line. The trade-by-trade paired list by group and the sum without its top 3 and without the best month and coin (parabolic coins carry: HIPPO, BSB, ALPINE in TK-1026). **Equal-risk line** (`affected.equal_risk`): the far part's own stop changes the per-trade risk (F-cells), so every F-cell prints the net at the base's daily SD and at the base's max DD beside the as-run number. Tail read for F-cells: saved vs crossed at the far stop (VESSELS §6 item 2), the worst far-part losses by name. Every label ends «(seen only)».

## 7. Trial budget (counted now; the counter lives in the journal, a later cell is amended in, never slipped in)

- **Planned engine cells: 33** — H-418 19 (the 16-cell D × X map, B1–B4 headline + 12 surface cells, + 3 twins Y 30 / 60 / 100) · H-383 14 (F0a, F0b, F1, F1k, F1s, F2, F2s, F3, F3s with `fzf 0`; F0n, F1n, F1kn, F2n, F3n with `fzf -1`) · H-407 (his cascade object) 0 (blind, §1.3 A). **Stage M readings: 18** (12 at 24 h + 6 at 72 h). **Planned trials = 51** (v1: 27). Controls and gates (base byte-equal, `xx` empty = base) are not trials. Null draws (N2 1 600, N1 1 000, N3 400, N3t 400, engine nulls of F1n) are references, not trials.
- **Looked at before this draft, counted as descriptive reads of exposure by the base's own class — a SIGN PROXY of an exit lever, not a P&L read (critic FIX 3):** v1 — the 16-cell BTC fire map, 3 twin rows, 2 opposite-direction rows, 1 liquidation context, the 12-cell reach table, 3 SMA-state rows, the hindsight trough = 40 reads; v2 — the cascade count 6 cells (3 L × 2 readings, with the class split) + the F-structure reach 12 cells + 1 replication = 19 reads; **59 looks in all**. The v1 headline cells (B1–B4: D {0, 30} × X {10, 20}; k {4, 6}, S {2,5; 6}) were chosen after seeing fire counts and class shares: a «found after the look» element of the DESIGN, flagged in §9; the v2 map runs every cell, so the surface shows what the choice cut.
- **Holm / DSR info families** (information columns, not gates; one family per hypothesis row, the protocol-wide N beside): **H-418** — headline 4 (B1–B4), family 19 trials; **H-383** — headline = the post-touch rule at k 6 (stage M H1 − H2: 24 h and 72 h × S 2,5 / 6 = 4 readings) and F1n (the money), family 14 engine cells + 18 readings = 32 trials; **H-407 (his object)** — family 0 (blind). The DSR deflation uses N = 51 (protocol-wide, conservative) with the row's N as a second line. Correlated cells (the map is nested in D and X, B1 ⊃ B2, B3 ⊃ B4; F1 / F1k / F1s share setups) make the effective count lower than 51. Methods and arms are not hypotheses.

## 8. What the bar can see (written before the run; model unless marked)

- Day noise of the base (measured, TK-1036 `counts.txt`): σ_day 0,81 % (2025) / 0,71 % (2026), pooled 0,74 %: an UNPAIRED full-line effect needs ≈ 5,6 / 3,4 / 2,9 pp a month (2025 / 2026 / pooled). Everything is read as a paired day-difference vs the base cell (the same setups), the interval a 7-day-block interval; TK-1024's «both S 6 × M 2» paired interval (Δ +2,08, [+0,78; +3,39]) is the only measured paired width: ± 1,3 pp, X ≈ 2,2 pp (borrowed, model).
- H-407 (model: per-affected-setup Δ SD ≈ 0,6 % of the deposit, guess): 2,8 × 0,6 × √n / 15,46 months → **≈ 1,2 pp a month (B1, n 115), ≈ 0,8 (B2, n 57), ≈ 0,5 (B3, n 24), ≈ 0,4 (B4, n 11)** against the ceilings 2,21 / 1,11 / 0,40 / 0,00 → the smallest visible effect is ≈ 54 % of the B1 ceiling and ≈ 74 % of the B2 ceiling; **B3 / B4 see more than their whole ceiling: blind, «expected unclear» before the run. B1 / B2 NET is «expected unclear» too (critic FIX 8): the bar is 1,2 / 0,8 pp a month against a stops ceiling of 2,21 / 1,11, while 56 / 28 wins and 37 / 18 small minuses are touched in the same fires; the read that CAN be seen is the stops line against N2 / N1.**
- H-383 (model: per-touched-setup Δ SD ≈ 2 % of the deposit between two post-touch rules, the pre-touch path shared; guess): 2,8 × 2 × √66 / 15,46 → **≈ 2,9 pp a month (F1 vs F2, n 66), ≈ 3,7 (S 6, n 105)**; the arm-vs-base comparison carries the structure's noise (the far part's stop count) and is wider (unpaired figures above). The ledger levers are 0,2–2,3 pp: a single cell below ≈ 3 pp reads «unclear» unless pairing narrows it; fewer cells would not narrow any bar, only the trial count. **F-cells with `fzf 0` are blind by n** (13 / 14 setups at +6R, 26 / 27 at +4R, §1.3 B); the cells that can see the rule are the `fzf -1` cells (n 105 / 216) and stage M. (Bars above use 15,46 months; the TK-1024 reader's pp a month uses 16: a 3 % difference.)
- Dumb rules and nulls beside every cell: §5.3.

## 9. Weak points of this protocol

1. **Seen only.** The unseen days are used up; both years are the same data the base and the levels were fitted on (in-sample base); 2025 (5 months) and 2026 (11 months) are two observations, K0N / K5N nested; nothing here can be «forward».
2. The cells were chosen after reading fire counts and the class shares of the fired trades (§7), which is a sign proxy of the lever: the v1 design is «found after the look». v2 runs the whole 16-cell map + 3 twins so the choice is visible; B3 / B4 stay as descriptive («мало сделок», blind before the run).
3. **«Liquidation low» is our price definition, not his**: counted directly (§1.3 A) his object — a BTC long-liquidation cascade ≥ $1 M in 10 min while our short is open, then the first up-minute — has 10 fires in 16 months on our 615 trades (reading A; 4 at $3 M, 2 at $10 M): blind on our trades. H-418 is our price-only variant; no H-407 verdict is written from it. The vendor gap (2025-11, 509 of 720 hours missing) sits under the window but covers only 4 of our 615 trades.
4. D 0 cells have no flush: a BTC bounce of 10 bps inside a 14-min stop life is common by exposure, so B1 / B2 can look strong by enrichment alone — the exact exposure-weighted null N2, the shifted-clock null N1 (a co-gate) and the twins T0 / T1 / T2 are the reading, not the stop share; the twins are a tighter-stop dumb rule (they fire on 37–38 of the 42 stops), not an exposure-matched volatility twin.
5. BTC minute closes are the proven grid; his 10–15 s window is not tested (finer BTC grid = outsider). The exit on a decision at a minute close lags a sub-minute turn by up to 60 s.
6. H-383 **needs a looser pre-touch structure than the base** (the base never reaches +4R): F-cells carry baggage (far part held to the stop, the return exit or 24 h; TK-1036 A4: small minuses → stops) that dwarfs the post-touch rule; **with the return exit of the base (`fzf 0`) +6R is reached in 13 / 14 setups only (§1.3 B), so those cells are blind and the rule is read in the `fzf -1` cells (n 105) and stage M**. H0 prints the price of the structure, H1 − H0 / H1 − H2 isolate the rule, F1n vs base is the money — three different questions, never one number.
7. **The 24 h cap truncates the hypothesis** (his rule has no cap): touch median 9,8 h, SMA exit median 10,1 h after it → ≈ 43 % of touched far parts exit by the SMA, the rest on the cap; stage M reads a 72 h horizon beside (6 readings, 613 of 615 windows); the engine `fzt 4320` and its slot occupation (R2) stay development steps, not in the grid.
8. **Slot:** a held far part occupies the one position for hours and displaces later setups (R2); R1 (per setup) hides that cost, R2 shows it — both are printed, the headline is R2 in money and R1 in the rule's own effect.
9. `xx` exits all lots: at the touch the main part is closed (to be proved by the lot table, Gate 0); for H-407 a lot-2 limit order still resting at the fire — whether the engine cancels it is a Gate 0 check (G0-b lot table), not assumed.
10. R = the base stop (our unit; the source's R is its own stop), SMA20 from prints not from a chart's candles, bars UTC-aligned: the 20 / 1 h pair is the source's; N3 asks whether it is special.
11. Stage M is a raw-print model, provisional; G-model-engine must hold before M is read next to E. Hot path is untouched (no `src/` change in this draft).
12. Per-affected-setup SDs in §8 are guesses; the measured ones come with the first table (X taken after the run, the label amended, never relabelled).
13. The F-structure reach (§1.3 B) is a replication of the return exit on raw prints: 90 of 98 base return exits within 1 s, 7 more within 3,2 s, 1 unexplained outlier; the far part of lot 2 is not counted separately (the reach is per setup, lot-0 fill).
14. The cascade count (§1.3 A) fixes L at $1 / 3 / 10 M and a 10-min window by the coordinator's definition, not by a source number; the grid of BTC minute closes (not his 10–15 s window) lags a sub-minute turn by up to 60 s; the count covers the 615 first-come base trades, not all pool setups (a held far part, living hours, would meet far more cascades — a combination counted when opened).

## 10. Analysis plan, gates, unit cost × count (srv, one engine at a time, lock `/data/p42-engine.lock`, `MemoryMax 40G`; PC: no compute)

| step | what | cost |
|---|---|---|
| G0-a | `xx` with no rows ≡ base byte for byte (TK-951 gate; counter run.rs:1454 = [0, n]); `fp=0` ≡ base | 1 cell × 16 windows ≈ 3 s |
| G0-b | `xx` row at a known time → exit at the first print ≥ t + 4 ms at that print's price, 20 setups, vs the producer's expectation (G-model-engine); the lot table of a fire with lot 2 still resting | minutes |
| G0-c | far-part smoke (`fp=50 fz=0 fza=-1 fzf=0 fzs=0 fzt=1440`) on window `m02` (48 base trades): runs; far-part lot-0 fill = the base lot-0 fill (ms, price) on all setups; the lot table at the touch shows only the far part open | ≈ 13 s |
| G0-d | producers: BTC minute closes vs an independent one-pass integer scan (5 days); hourly closes / SMA20 vs a minute-based recomputation (20 setups); `ceiling.py` counts reproduced (131 / 105 / 66; 271 / 216 / 139; 115 / 57 / 24 / 11) and the v2 counts (`liq_cascade.py` 10 / 4 / 2 fires; `reach_f.py` 13 / 14 / 26 / 27 under `fzf 0`, 66 / 105 / 139 / 216 under `fzf -1`) | minutes |
| G0-e | timing: engine cell time for H-407 (short lives) and F-cells (24 h far parts) → fixes the null draws of F1 (400 or «нулевая неполная») | 1 batch |
| R1 | H-418: `btc_xx.py` rows (the 16-cell map + 3 twins) → 19 engine cells → read (R1 / R2, vessels, monthly + robustness, equal-risk n/a: no new risk) | ≈ 19 × 3 s ≈ 1 min engine + producer ≈ 15 min (guess; BTC 470 day files ≈ 1,4 GB read; the ceiling count read the same files in ≈ 4 min with the twin and the 24 h paths) |
| R2 | H-418 nulls: N2 4 × 400 = 1 600 `xx` cells (exact pairs), N1 2 × 400 + 2 × 100 = 1 000 → 2 600 cells × 3 s ≈ 2,2 h engine (guess from TK-1024: 96 cells × 16 windows in 270 s) | one lock, nice |
| R3 | H-383 stage M: 18 readings (12 at 24 h + 6 at 72 h) + N3 400 + N3t 400 draws, numpy, 24 h / 72 h tick path per touched setup | ≈ 15–25 min (TK-1026 collect ≈ 6 min; 72 h paths read 3 × more) |
| R4 | H-383 stage E: 14 cells (producer `sma_xx.py` ≈ 10 min incl. 45 h of prints per setup) → engine, far parts ≈ 5–10× a base cell (guess) ≈ 14 × 15–30 s; then F1n nulls per G0-e | ≈ 7 min engine; nulls ≤ 3,3 h at 30 s a cell for 400 draws (guess) |
| R5 | reading: `affected.py` (null 400, p50 / p95, 2 years, months ≥ 3 affected, best month / coin), `monthly36.py` / `robust36.py`, equal-risk, saved vs crossed, top-3 | minutes |
| R6 | Chronicle result entries (`chron.py add --kind result`), card, critic of the result, verifier | — |

Unit cost × count: **engine cells 33 + nulls ≈ 2 600 (+ the F1n nulls), ≈ 3–6 h of srv time in total, memory ≈ 0,5 GB (TK-1024: 0,45 GB for 96 cells), one process at a time, queued behind a running engine run on the lock**; python ≤ 2 on the PC (reads only). Code to write: three producers / helpers (`btc_xx.py`, `sma_xx.py`, `pair_draw`) ≈ 350 lines of python in `tools/p42/tk1045/` (the three counts `ceiling.py`, `liq_cascade.py`, `reach_f.py` are done); **engine code: none** for the grid; the faithful H-383 switch (§4) ≈ 150–250 lines of Rust (guess) only after the reading, own prereg.
Three stages of a rule (RULEBOOK §3): alone on K0N and on the current base (the grid) · + each lever (F1 on the L2 line `cn_s6p0_m2` and H-407 on top of F1 are NOT in this grid: combinations are trials counted when opened) · × combinations (H-407 × H-383).

## 11. Reading rule (written before the run; labels apply as written, none closes or crowns a variant, В-282)

Counted per cell and year: paired ΔNET pp a month vs the base cell on the same setups, the vessel lines with n, **affected Δ** (setups whose outcome differs, incl. knock-on of freed / taken slots) vs the null p50 / p95 (400 draws; for B1 / B2 both N2 and N1), the pooled **90 %** day-block interval (q = 5, 95: one level, §6), months with ≥ 3 affected setups, without the best month and best coin, перехай, max stops in a row.
**Precedence 1 → 6: a cell gets exactly one label, the first whose condition holds** (critic FIX 4).
1. **«мало сделок»**: < 20 affected setups in a year (counted per year: B3 / B4 11 / 13 and 6 / 5 fires; the `fzf 0` F-cells at k 6: 13 / 14 setups in 16 months).
2. **«works at this definition»** (В-267, the bar for adopting): both years affected Δ > 0 and > null p95 (N2, and N1 for B1 / B2); CI > 0 in one year; Δ ≥ 0 in ≥ 50 % of months with ≥ 3 affected setups; holds without the best month and best coin; перехай ≤ base × 1,25 and max stops in a row ≤ base + 1; the own-price twin (T0 / T1 / T2 for the B-cells; H0 / H2 for F1n) is beaten. Next: forward days on the owner's word (none seen are left).
3. **«not better than an own-price bounce cover»** (B-cells; for F-cells «not better than H0 / H2»): net > 0 in both years and the twin is not beaten. The twins fire on 37–38 of the 42 stops against 22 / 11 for B1 / B2, so they are a tighter-stop dumb rule, not a volatility twin: the label says «a plain own-price cover does as well», nothing about BTC.
4. **«candidate»**: Δ > 0 in both years, > p95 in one and > p50 in the other, the twin beaten.
5. **«no money at this definition»**: ΔNET < 0 in BOTH years with the pooled interval below 0, or ΔNET ≤ the null p50 in BOTH years. One year only → label 6. Says nothing about the idea or the neighbours; the nearest cell on the thesis axes is next.
6. **«unclear»**: everything else — the interval contains 0 → «unclear (sees ≥ X)», X = the cell's own measured paired half-width × 2,8 / 1,645, taken after the run, relabelled only by amendment; one year below the null / below zero and the other above → «unclear (year split)».
**By vessel, independent of the net label:** H-418 «long loss down» = the stops line (n, Σ pp a month) less negative in both years beyond N2 p95 and N1 p95, the price (wins and small wins cut, n and Σ) printed beside; H-383 «long profit up» = the long-wins line up in both years beyond the null, the price (stops / small minuses added by the structure, H0 − base) printed beside. H-383 is read on THREE questions apart: post-touch rule (stage M: H1 − H2, H1 − H3, H1 − H0, vs the timing null N3t; N3 info), the structure (H0 − base), the money (F1n − base, with the equal-risk line).
Ranking for development: affected Δ − null p50 (orders the work, cuts none). Each reading sits in a cell TP / FP / TN / FN with its checks; a part found after the look (a better step, a split by coin age or hour) is labelled and developed on its own prereg, not discarded. Months ≥ 3 % and the monthly Sharpe are info.

## 12. Development paths (before any result; what the first table can open)

- **What part works already (critic §7):** the measurement path is cheap and has no engine code (`xx` + producers, TK-951 precedent); the reach table shows the source's +6R runs exist on 11–21 % of setups in the raw 24 h path (66 / 131 of 614) — the object of H-383 is real in the data, only our base (and its return exit, §1.3 B) never holds long enough to see it; the BTC map shows the stop-life asymmetry (stops 841 s vs 30–35 s) that any cover lever lives on.
- **H-407 / H-418:** (a) the stops line is the whole upside — if B1 pays on stops and the nulls do not, the next step is the thesis axes (D 15 / 45, X 15 / 25) and the same cover as a stop tighten (`s2` / the stop moved to entry) instead of a market exit; (b) a 10-s BTC grid (the 10–15 s window of the source) on the same ticks; (c) his cascade object on a base where it fires: a held far part (hours of life) meets cascades far more often than the 615 base trades (35 s – 14 min) — H-407 on top of F1n is a combination counted when opened — and the 509 missing 2025-11 liquidation hours from the vendor; (d) the opposite of V26: hold / loosen the return exit while BTC still makes lows (≈ 15 rt exits touched; TK-1037 T6 reversed); (e) BTC-first ENTRY timing is another line (H-251 label), not this one.
- **H-383:** (a) the faithful in-engine switch (§4, code) once H1 − H2 shows a post-touch edge; (b) the engine at `fzt 4320` after the 72 h stage M, k 3 / 8 and an ATR unit of R; (c) the pivot trail `tw 2` and the base trail `a 2 rr 2` as controls of the same touch; (d) SMA periods 10 / 40 as a titration around 20 (N3 already reads the family); (e) the L2 line (`cn_s6p0_m2`, stop 6 %, ladder ×2) as the base of the far part; (f) the far-part share 25 % / 100 % (size lever); (g) the `fzf 2000` structure (return at 2 %: reach 56 / 58 at +6R, 42–43 a year) between the two counted structures.
- **Outsiders kept alive:** B3 / B4, T0 / T1 / T2 themselves — an own-price 60 / 100 bps bounce cover touches 38 / 37 of 42 stops: read as its own stop-tightening lever (VESSELS «long loss down»), not only as a twin —, F1, F1k, F1s, F3; none is cut by the first reading, and a «no money» on B1 / B2 says nothing about his cascade object.

## 13. The critic's v1 record: where each item is applied (`docs/research/reviews/tk1045-critic-2026-12-13.md`, verdict FIX; v1 open items §13 answered)

| FIX | change | where |
|---|---|---|
| 1 | his object counted directly (cascade L $1 / 3 / 10 M × A / B): 10 fires in 16 months → «his object blind on our trades»; B1 / B2 become a separate row H-418 «ours»; no H-407 verdict; the coordinator ruled it a research fork — no owner question | §0, §1.3 A, §5.1, §9.3 |
| 2 | «BTC only as an exit» marked «ours» (the coordinator's reading), his approval is the В-301 list item | §0 |
| 3 | «no lever P&L read» → class shares read = a sign proxy; the whole 16-cell map + 3 twins as engine cells, B1–B4 pre-designated headline, Holm / DSR info families, trials recounted 27 → 51, 59 looks | header, §5.1, §7 |
| 4 | one label per cell, precedence 1 → 6; «no money» needs both years; label 3 renamed «not better than an own-price bounce cover» | §2, §11 |
| 5 | reach counted under the real F-structure: 13 / 14 at +6R (9,8 / 10,5 a year) < 20 → the `fzf -1` cells F0n–F3n added beside; `fzf 0` cells labelled by n | §1.3 B, §5.2 |
| 6 | N3 = the rule's own family → info; the gate = paired H1 − H2 / H3 / H0 + the timing null N3t (hold drawn from H1's own distribution, shuffled, 400) | §5.3, §11 |
| 7 | 72 h reading beside in stage M (6 readings; 613 of 615 windows, the isolation line cuts 2) | §5.2 |
| 8 | B1 / B2 NET «expected unclear» before the run; the visible read = the stops line vs N2 / N1 | §8 |
| 9 | one interval level: 90 % (q = 5, 95), written, used by the labels and the robustness block | §6 |
| 10 | N1 raised to 400 draws for B1 / B2 as a co-gate with N2; N2 drawn exactly by (setup, second) pairs | §5.3 |

Open items of v1 §13 and the critic's answers: (1) R = 2,5 % accepted, an ATR unit is a development path; (2) stage M is the clean post-touch test once G-model-engine holds, the F-structure was not the least invasive until counted (§1.3 B); (3) D 0 = ours, run as our variant only (H-418); (4) exact (setup, second) sampling — done; (5) R2 is the money headline, R1 the rule's own effect — as drafted; (6) 24 h is ours and decisive — 72 h beside in stage M.

## 14. Deviations

v1 → v2 (13.12.2026, before any registration): the table of §13. Further deviations from the critic's wording: (a) FIX 7 — the critic wrote «the tick store reaches 10.12»; the isolation line 14.11.2026 stays (days after it are used up and never opened), so the 72 h windows of the 2 latest entries are excluded, not read through; (b) FIX 1 — the owner question the critic proposed is not asked: the coordinator ruled it a research fork and counted his object directly; (c) the xx cell numbers of the B-cells changed (map row-major, §5.1). Any change after the prereg is an amendment (`--amends`), never an edit.
