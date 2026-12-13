# TK-1045 — protocol DRAFT: two third-party EXIT levers on the П-42 breakout engine (H-383 SMA20 hold of the last part · H-407 cover open shorts on a BTC turn)

Status: **DRAFT v1, 13.12.2026. Nothing is registered (no Chronicle `psec`, no prereg id), no engine cell and no model reading has run.** One descriptive exposure count on stored rows was made (§1.2: `tools/p42/tk1045/ceiling.py`, output `kb/task/TK-1045/data/ceiling.md`); it reads no lever P&L. Next: critic on this draft → `chron.py psec add --prereg` → Gate 0 (§10) → run.
Split: 2 of 2 by kind — this card is the EXIT part (H-383, H-407); TK-1044 does the entry / selection levers H-381, H-382, H-389, H-394 (not touched here). Every label below is **seen only**: the unseen days 14.11–10.12.2026 are used up (TK-1036, PS-1381), data end 10.12.2026, the isolation line 14.11.2026 stays; the checks are year-split both ways and the monthly / quarter robustness block (В-299), never a third look.

## 0. His words, our definitions (RULEBOOK §2; his / ours; decides?)

| his word | our definition | his / ours | decides? |
|---|---|---|---|
| «остальное в целом делай прикольное» (В-301, 13.12) | both levers go to protocol → critic → run, one VESSELS row each, independent parts (В-297) | his | yes (scope) |
| «причём тут биткоин?» (13.12) | BTC is used ONLY as an exit trigger of an open short (H-407), never as a retest filter or an entry skip | his | yes |
| «вытягивание прибыли длинной либо сокращение длинного убытка» | H-383 = vessel «long profit» (long wins up); H-407 = vessel «long loss» (stops down) | his | yes (the two rows) |
| source R24 «after +6R hold while the 1-hour candle closes above SMA20» (mirror: below) | R = the base stop distance, 2,5 % of the lot-0 fill → +6R = price 15,0 % below the fill (neighbour +4R = 10,0 %); 1-h bars = UTC-aligned, close = last print before the hour end, SMA20 = mean of the last 20 closes incl. the current bar, tested at each bar close after the touch; exit = market at the first print ≥ bar end + 4 ms | **ours** (the source's R is its own initial stop; the bar grid is ours) | yes — the unit of R and the cap decide what is touched |
| «hold the last part» | the far part `fp 50` = 50 % of the lot = the base's remainder share (`q 50` goes to the ladder, the other 50 % rides the trail) | **ours** | yes |
| «instead of a distance or pivot trail» (hyp row) | controls: H2 = distance trail 1,5R (3,75 % of the fill) from the running low since the touch (source U1); H3 = take at the touch; pivot trail (`tw 2`) = outsider, not run | **ours** | no (controls) |
| «first buy-back minute of BTC futures», «10-15 s window» (SRC-004 V28) | first BTC 1-min close that is ≥ X bps above the BTC low since our entry, after a BTC drop ≥ D bps (high → low since entry); decision at the minute close, exit +4 ms. The 10–15 s window is NOT used (the BTC minute reader is the proven grid); a 10-s grid is an outsider | **ours** | yes |
| «liquidation low» | D bps drop in BTC PRICE since our entry; the liquidation stream is a descriptive context only (§1.2: 1–2 of 24 fires have a BTC liquidation cascade) | **ours** | yes — thesis-faithful cascade version is blind |
| «cover open alt shorts» | every lot of the open position exits at market (engine key `xx`, kind `tx`) | ours (by the engine key) | yes |

Not his, not tested here: any BTC filter at entry (H-251 label «не работает», old readings, a direction), the long side of the source, the source's adds / structure stops.

## 1. VESSELS rows (guidance, В-282)

| field | H-383 hold on the 1-h SMA20 | H-407 cover on a BTC turn |
|---|---|---|
| vessel | wins (long profit) up; size of the far part is the multiplier | stops (long loss) down; small minuses beside; the price is wins cut |
| reason (a reason, not a condition) | the longest runs of a broken level are slow multi-hour falls (median touch of +6R at 9,8 h); a distance trail armed early cuts them on ordinary pullbacks, an hourly close above its 20-bar mean needs a turn of the whole hour | alt shorts are squeezed together when BTC turns up off a low (liquidity leaves BTC for the alts): covering at the first BTC turn takes the dump before the stop cluster |
| size of the move | не посчитано (stage M / E); hindsight bound only: 131 setups × mean 9,0 % beyond the touch × 0,5 = ≈ 38 pp a month — never an estimate | stops line ceiling 2,21 / 1,11 / 0,40 / 0,00 pp a month for the four cells (§1.2) |
| ceiling | touch counts §1.2 (66 / 105 / 131 of 614 at +6R with stop 2,5 % / 6 % / none) — the base's OWN life reaches +6R in 0 trades, +4R in 0, MFE ≥ 6 % in 2 | n of 42 stops fired: 22 / 11 / 4 / 0 (D0X10, D0X20, D30X10, D30X20); wins touched 56 / 28 / 14 / 8 |
| opposite direction (counted in the same pass) | hold instead of exit = H0 (far part with no rule after the touch, 24 h cap) and H3 (take at the touch) | hold instead of cover: base exits made while BTC still makes lows (≥ 30 bps below its high since entry, within 5 bps of its low): 20 trades, 15 of them rt exits (9 small minuses), 1 stop — a hold / loosen-rt lever there touches ≈ 15 trades (not in the grid; development path) |
| data that SEES the object | the coin's prints (hourly closes, SMA20 from the 20 h before the entry: history ≥ 20 bars for 615 / 615) | BTCUSDT prints: minute closes complete for 615 / 615 trades; liquidations for the cascade version |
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

(Full 16-cell map in the data file; D 0 / X 5 = 174 fires and D 0 / X 30 = 27 are not in the grid: the first is noise-level, the second under the 20-a-year bar.) Twin by price alone (the coin's own minute close ≥ Y bps above its own low since entry): Y 60 → 100 fires, 38 of 42 stops; Y 100 → 69 fires, 37 stops. **What the counts say before any run:** (i) D 0 cells cover 52 % (X 10) of the stops but also 17 % of wins and 15 % of small minuses; stops live 841 s against 30–35 s, so a plain «BTC bounced 10 bps within the life» is a common event for long-lived trades whatever BTC does — the exposure-weighted null (§6.2) is the test, not the enrichment; (ii) the flush cells (D ≥ 30) touch ≤ 24 trades and ≤ 4 stops: «мало сделок» (< 20 a year) and below any ceiling bar; (iii) the thesis-faithful «liquidation low» is blind: at the 24 fires of D 30 / X 10 BTC liquidation notional in the 10 min before the fire is ≥ $1 M in 2, ≥ $5 M in 1, median $240 k (hour files present for 24 / 24). Opposite direction: 20 trades (D 30) / 5 (D 60) exit while BTC still makes lows.

**H-383 — raw 24 h coin path from the lot-0 fill (R 2,5 %), reach +kR before a stop at S above the fill (614 complete windows):**

| S % | +3R (7,5 %) | +4R (10 %) | +6R (15 %) | of which the base's own life |
|---|---|---|---|---|
| 2,5 | 183 (30 %) | 139 (23 %) | 66 (11 %): 24 · 42 | 0 |
| 6 | 278 (45 %) | 216 (35 %) | 105 (17 %): 37 · 68 | 0 |
| 10 | 320 (52 %) | 247 (40 %) | 122 (20 %): 47 · 75 | 0 |
| none | 352 (57 %) | 271 (44 %) | 131 (21 %): 50 · 81 | 0 |

The base never gets there: own-life MFE ≥ 6 % in 2 trades, ≥ 7,5 % in 0 — the ladder and the remainder trail close every lot first (median life 41 s, max 2,7 h), so **U3 acts on nothing unless the far part is held through the pullbacks** (a structure change, §6). SMA20 state at the first bar close after the +6R touch: hold ON in 127 of 131 (97 %), exit at once 2; by the 24 h cap 57 of 131 (43 %) would exit by the SMA, median 10,1 h after the touch; the touch itself comes at median age 9,8 h → **about half of the touched far parts end on the 24 h cap, not on the SMA** (the cap truncates the thing the hypothesis is about; 72 h is a development path). Hindsight: mean 24 h trough 24,0 % on the 131 (all 614: 10,9 %) — a size bound, not an estimate; the plain always-fires number of the rule is stage M.

## 2. Question, thesis, refutation

Question asked (his): do two exits taken from other traders add money — a held last part that lets the longest runs pay (long profit up) and a cover on the first BTC turn (long loss down) — on the engine's own trades? The comparison answers exactly that: arm cell − base cell on the same setups, the vessel lines, paired day-block intervals, nulls and twins beside; it does not answer «is the source system good» (its 20-trade table is an illustration).

- **H-383 thesis (one line):** we see the coin's 1-h closes and its 20-bar mean after a 15 % fall from our fill → we keep the far part (and exit it at market at the first 1-h close ≥ SMA20) instead of a distance trail or a take → money comes from the runs that continue after +6R, which a trail armed early cuts on ordinary pullbacks.
- **H-407 thesis:** we see BTCUSDT prints while our short is open → we cover every lot at market at the first minute close that is ≥ X bps above the BTC low since entry after a BTC drop of ≥ D bps → money comes from alts being re-priced together when BTC stops falling (a reason, not a condition on who is forced).
- **Refutation at THIS definition (labels, never closures; every cell «seen only»):** H-407 — the cell's affected Δ ≤ the exposure-weighted null p50 in either year, or the stops line is not less negative than the null p95 in both years → «no money at this definition»; not above its own-price twin → «plus, not distinguishable from volatility». H-383 — stage M: H1 − H2 ≤ 0 in either year, or H1 inside the null band (random period p, shifted bars) p5–p95 → «SMA20-hour hold not distinguishable from a trail / from a random moving-average hold»; stage E: the far-part structure H0 costs more than H1 − H0 pays → «the hold structure costs more than the hold earns» (the price of the structure printed, §7).

## 3. Data (data sheet; measured)

- Base: 615 first-come K0N trades `x_e25_cn` (2025 247 · 2026 368; entries 01.08.2025–13.11.2026; 16 windows y08…y12, m01…m06, wa, wb, wc, n1; roots `/data/tk1024/run/`); pool 626 rows for the capacity read. Coins: c539 universe.
- **BTCUSDT ticks on srv: yes.** `/data/tk904/w/ticks/BTCUSDT` 187 day files 28.06.2025–31.12.2025 + `/data/p42-tk599/tick-store/BTCUSDT` 364 day files 12.12.2025–10.12.2026 (overlap 12–31.12.2025); minute closes complete for 615 / 615 trades (`ev_tape.btc_minutes`, `tools/p42/tk985/ev_tape.py`). Isolation: no tick day ≥ 14.11.2026 is opened.
- **Liquidations on srv: partly.** Hour parquet files (`sym, side, event_time, notional, …`) in `/data/liq-vendor/all` (10 047 files), `/data/tk931/liq/all` (2 033), `/data/tk1037/liq/all` (76): union 10 629 of 11 280 hours in the window (94,2 %); gaps: 2025-10 119 h, **2025-11 509 of 720 h missing**, 2026-04 23 h. BTCUSDT rows are in the files (1 298 BTC rows in 30 sampled hours). Fetch of the gap from the vendor (CryptoHFTData key on srv) is not priced; no cell needs it (the cascade version is blind).
- Alt ticks: the proven tick store (2025 via `/data/tk904/w/ticks`), no store verify, no zip check; 1-h bars are built from prints, the 20 h before the entry are read.
- Checks done: BTC minute-complete 615 / 615; liquidation hours for the fires 24 / 24 (D 30 X 10) and 13 / 13 (D 60 X 10); coin history ≥ 20 hourly bars before the entry for 615 / 615. The raw series were looked at through the count (not plotted).

## 4. Revision: what `src/breakout/tick/` already supports (exists / param / code)

| need | status | where |
|---|---|---|
| external exit moment of a setup from a file, all lots, market (kind `tx`), engine adds the exit latency | **EXISTS (param `xx` + env `P42_XE`)** | key `xx` params.rs:391-393, 1417; keys.tsv:104; table + lookup xe.rs:1-133 (`at`); run.rs:698-704 (`xd_ms` on the position's LevelCtx), run.rs:1454 (row counter); plan.rs:253-255; pos.rs:339-340 (`tz_due = min(far time, xd_ms)`), pos.rs:938-941 (decision on the first tick ≥ `tz_due`), sim.rs:567-568 (`lat_exit_ms`). Precedent: TK-951 (wall-hold exits, random-time nulls; producer `tools/p42/tk951/export.py`). Never run with BTC |
| BTC bounce exit (H-407) | **param + producer, NO engine code** | new producer `tools/p42/tk1045/btc_xx.py` (reuse `ceiling.py:bounce_fire`, `ev_tape.btc_minutes`; row format and run recipe as `tools/p42/tk1036/xe_rows.py`); one `xx` cell per variant, rows for every pool setup |
| the engine's own cross-market exit `fzy` | exists, **not usable**: alt MEDIAN index (not BTC), far part only, low since entry | alt.rs:70-96 (`bounce_due`), pos.rs:329-335, sim.rs:290-326 (`far_split`), builder `tools/p42/tk929/altidx.py`, `P42_ALT`. A BTC series in ALT1 format would give BTC bounce for far parts only — all lots are needed |
| the last part as its own lot with its own exit | **EXISTS (params)** | `fp fz fza fzr fzf fzt fzs fzb fzbl`: params.rs:470-482, validation 2270-2310 (q ≤ 100 − fp; `fp` incompatible with mk tn tj tpp trp tl), sim.rs:177-253, `far_split` sim.rs:274-326 |
| a 1-h bar, a moving average, a close-based exit | **NONE** | adaptive trail `tw` 1–4 (give-back, pivot, ATR, step per take) pos.rs:949-1000, `AdTrail` stops.rs:67-170 (`tbm` bar length, stops.rs:98); minute series only in the candidate stage (cands.rs:229) |
| SMA20 hold after +6R, H-383 via the external exit | **param + producer (approximation)**: far part (`fp`) + `xx` rows computed outside from prints | new producer `tools/p42/tk1045/sma_xx.py`; exact only for the post-touch rule; the pre-touch structure is the far part's own (§5) |
| SMA20 hold after +6R, faithful (pre-touch = base byte for byte, switch at the touch) | **NEEDS CODE** (not in the first run; counted when opened) | new keys (`hk` touch in R, `hm` SMA bars), a per-coin 1-h close series file read like alt.rs (`P42_H1`), a hold state in `ad_trail` / the exit loop (pos.rs:949-1000 neighbourhood), tests in `stuck_tests.rs`-style file; ≈ 150–250 lines (guess); with the base trail it touches 0 trades (own life never reaches +4R), so it only matters together with a looser pre-touch structure |

## 5. What is frozen and the variants (columns in trade order; values = run arguments)

Base key line `x_e25_cn` (TK-1036 protocol §6.2): `tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.25 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=s0004 fo=hi fv=0.5 fu=1` on graph `fx300rk-jw33-0221` (`ew 5 lat 4 latx 4 slip 1`, `e2 0.05 w2 50`, return `rf 0.2 rs 0 rk 1`, ladder `n_tp 8 t_low 1 t_high 5 q 50`, trail `a 2 rr 2`, `be 1 bm 1`). Fee VIP 3 maker 1,4 / taker 3,5 bps, slip 1 bp, delay 4 ms, funding by the engine stamps, position = the whole deposit, $500, no leverage. Frozen binary `alpha-tk999.65dcbf12` (the TK-1036 run binary).

### 5.1 H-407 — external exit on a BTC turn (engine: base + `xx=<cell>`; the producer writes the rows)

State machine per setup from the reference minute (the last closed BTC minute before the entry minute, as `alt.rs`): M running max close, L running min close, Hb = M when L was set. **Fire** at the first minute close with close ≥ L × (1 + X bps) and (Hb − L) / Hb ≥ D bps; t_ms = that minute's end (decision moment; the engine adds `latx 4`); no row = base exit. Rows for every pool setup, whatever its base exit (the engine ignores a row after the position closed).

| cell | D bps | X bps | trigger | xx cell | fires (615) |
|---|---|---|---|---|---|
| B1 | 0 | 10 | BTC bounce off its low since entry | 1 | 115 |
| B2 | 0 | 20 | same, larger | 2 | 57 |
| B3 | 30 | 10 | BTC flush then bounce (weak flush) | 3 | 24 («мало сделок») |
| B4 | 30 | 20 | flush then larger bounce | 4 | 11 («мало сделок») |
| T1 | — | 60 (coin) | twin by price alone: the coin's own minute close ≥ 60 bps above its own low since entry (the same machine, D 0, on the coin) | 5 | 100 |
| T2 | — | 100 (coin) | twin, larger | 6 | 69 |

Neighbours on the thesis axes: D {0, 30} × X {10, 20}, the next step on each axis is in the counted map (D 60: ≤ 13 fires; X 5: noise-level; X 30: 27). Twins are paired with B1 / B2 by fire count (100 vs 115, 69 vs 57), not by identity of trades.

### 5.2 H-383 — held far part, rule after the +kR touch (engine: base + far-part keys + `xx=<cell>`)

Far-part structure common to all arms (the price of letting runs live; printed as its own line): `fp=50 fz=0 fza=-1 fzf=0 fzs=<0 | 6> fzt=1440` — 50 % of the lot (= the base remainder share, `q 50 ≤ 100 − fp`), no far take, no trail, return exit as the lot (the level is the structure stop), own stop = the lot's 2,5 % (`fzs=0`) or 6 % (`fzs=6`, percent as a run argument; the TK-1024 plateau), 24 h cap. The main part keeps the base ladder and trail. After the touch of +kR (first print ≤ fill × (1 − k × 2,5 %)) the producer writes the arm's exit moment; before the touch no row exists (no rule).

| cell | arm | k | far stop | rule after the touch | xx cell | reach (no rt gate) |
|---|---|---|---|---|---|---|
| F0a | H0 | — | 2,5 % | none (structure + stop + 24 h cap) | none | — |
| F0b | H0 | — | 6 % | none | none | — |
| F1 | H1 | 6 | 2,5 % | **SMA20 hold** (first 1-h close ≥ SMA20) — headline | 11 | 66 |
| F1k | H1 | 4 | 2,5 % | SMA20 hold, neighbour on the threshold | 12 | 139 |
| F1s | H1 | 6 | 6 % | SMA20 hold, neighbour on the insurance stop | 13 | 105 |
| F2 | H2 | 6 | 2,5 % | distance trail 1,5R (3,75 % of the fill) from the running low since the touch — control | 14 | 66 |
| F2s | H2 | 6 | 6 % | same | 15 | 105 |
| F3 | H3 | 6 | 2,5 % | take at the touch (market at the first print ≥ touch + 4 ms) — control, the far-take twin | 16 | 66 |
| F3s | H3 | 6 | 6 % | same | 17 | 105 |

`xx` exits every lot, but at the touch (hours after the entry) the main part is long closed — the row counter (run.rs:1454) and the lot table prove it (Gate 0). The reading windows: **R1 per setup, no capacity limit** (the lever's own effect on the same 626 setups) and **R2 first-come, one position** (the money; a far part held for hours occupies the slot and displaces later setups — knock-on counted by `affected.py`, displaced n printed).

**Stage M (model, before the engine; numpy on the raw path, the post-touch question without the structure's baggage):** for the touched sets of §1.2 (S 2,5 / 6 %, k 4 / 6) the rule's exit from the touch price: H1 (first 1-h close ≥ SMA20, else the 24 h cap), H2 (1,5R trail), H0 (cap), H3 = 0; statistic = the post-touch P&L of the half lot in % of the deposit net of taker 3,5 bps + 1 bp slip, paired H1 − H2, H1 − H0, per year; 12 readings (3 arms × k 2 × S 2). Provisional: raw prints, not the engine fill line; G-model-engine compares the post-touch exit price of the model with the engine's on the touched setups (§10).

### 5.3 Nulls and twins

- **N2 (H-407, the brief's «same-count random exit times», exposure-weighted):** per cell and year the same number of distinct setups as the cell's fires, month-stratified as the fires (`affected.stratified_draw`), accepted with probability ∝ eligible exposure E_i = max(0, base life − 60 s), exit time uniform on [entry + 60 s, base exit); 400 draws per cell (B1–B4 = 1 600 `xx` cells, ids 1001–2600); every draw is an engine cell, compared with the same affected Δ. Uniform-over-setups is NOT used: it under-represents the long-lived stops and would favour BTC.
- **N1 (H-407, info column):** the same rule on BTC prints of the same time of day shifted by a random 1–30 days, 100 draws per cell — tests «a BTC bounce inside the life is common» head-on; counted as info, not a gate.
- **N3 (H-383, stage M, 400 draws):** SMA period p uniform in 5…60 and a random bar offset o ∈ 0…59 min (shifted bars), the same hold rule on the same touched setups; H1's Δ against the null's p5 / p50 / p95. Engine stage: the same draws as `xx` cells for the headline F1 only; draws per cell after the Gate-0 timing: ≥ 400 or the label is «нулевая неполная» (never «работает» / «кандидат»), as `affected.py`.
- Dumb rule beside every cell: the base itself; for H-383 the control arms H0 / H2 / H3 on the same far part; for H-407 the price-alone twins T1 / T2.

## 6. Metrics (RULEBOOK §5; per cell, per year, per month; form of В-299)

Money: month % of the whole deposit, position = deposit, no leverage, $500 (= % × 5); **first number = перехай** (max days to a new P&L high, exit-day axis named), then DD $ and %, WR, Sharpe by day, max stops / small minuses in a row, n of each, R:R, always beside the base `x_e25_cn`. **Four vessel lines by exit kind, with n, plus the new kind on its own line:** long wins n × avg = Σ pp a month (trail / ladder, P&L > 0; **for H-383 cells also `tx` with P&L > 0**, the far-part profit) · small wins (rt, BE, P&L > 0; **for H-407 cells also `tx` with P&L > 0**, a cover that realised early) · small minuses (any non-stop exit with P&L ≤ 0, incl. `tx`) · stops (+ tails) · NET; separately the `tx` line (n, Σ, split by sign) so no exit is forced into a vessel unseen. g = cell − base per line, 90 % day-block (7 d) intervals; no median, no mixed per-trade mean. «Long profit up» is read on the long-wins line only; «long loss down» on the stops line only.
**Headline form (В-299, owner 13.12: «меня слабо интересуют метрики авг / меня интересуют устойчивость стратегии и помесячные метрики»):** the monthly table (each month: P&L %, Δ vs base, WR, n, stops n, small minuses n, max DD in the month) and the robustness block (months ≥ 0 and months beating the base; worst month and worst 3-month window; перехай and the longest recovery after the max DD; monthly Sharpe / std; the sum without the top 5 / top 10 trades and without the top 5 coins; the parameter neighbourhood on the grid axes; each quarter: 2025-Q3 Aug–Sep, 2025-Q4, 2026-Q1…Q3, 2026-Q4 Oct–13 Nov) — tool `tools/p42/tk1036/monthly36.py` / `robust36.py` reused. Averages (avg win, avg pp a month) only as a secondary line. The trade-by-trade paired list by group and the sum without its top 3 and without the best month and coin (parabolic coins carry: HIPPO, BSB, ALPINE in TK-1026). **Equal-risk line** (`affected.equal_risk`): the far part's own stop changes the per-trade risk (F-cells), so every F-cell prints the net at the base's daily SD and at the base's max DD beside the as-run number. Tail read for F-cells: saved vs crossed at the far stop (VESSELS §6 item 2), the worst far-part losses by name. Every label ends «(seen only)».

## 7. Trial budget (counted now; the counter lives in the journal, a later cell is amended in, never slipped in)

- **Planned engine cells: 15** — H-407 6 (B1–B4, T1, T2) · H-383 9 (F0a, F0b, F1, F1k, F1s, F2, F2s, F3, F3s). **Stage M readings: 12.** **Planned trials = 27.** Controls and gates (base byte-equal, `xx` empty = base) are not trials. Null draws (N2 1 600, N1 400, N3 400 + engine nulls of F1) are references, not trials.
- **Looked at before this draft, counted as descriptive reads on stored rows, not as grid cells:** the 16-cell BTC fire map (D 0 / 30 / 60 / 100 × X 5 / 10 / 20 / 30), 3 twin rows, 2 opposite-direction rows, 1 liquidation context, the 12-cell reach table (S × k), 3 SMA-state rows, the hindsight trough — **40 reads of exposure by the base's own class; no lever P&L was read.** The grid cells were chosen from them (D {0, 30} × X {10, 20}; k {4, 6}, S {2,5; 6}) — after seeing fire counts and class shares: a «found after the look» element of the DESIGN, flagged in §9.
- Hypotheses in the Holm / DSR info columns: 2 (H-383, H-407); correlated cells (B1 ⊃ B2, B3 ⊃ B4; F1 / F1k / F1s share setups) make the effective count lower than 27. Methods and arms are not hypotheses.

## 8. What the bar can see (written before the run; model unless marked)

- Day noise of the base (measured, TK-1036 `counts.txt`): σ_day 0,81 % (2025) / 0,71 % (2026), pooled 0,74 %: an UNPAIRED full-line effect needs ≈ 5,6 / 3,4 / 2,9 pp a month (2025 / 2026 / pooled). Everything is read as a paired day-difference vs the base cell (the same setups), the interval a 7-day-block interval; TK-1024's «both S 6 × M 2» paired interval (Δ +2,08, [+0,78; +3,39]) is the only measured paired width: ± 1,3 pp, X ≈ 2,2 pp (borrowed, model).
- H-407 (model: per-affected-setup Δ SD ≈ 0,6 % of the deposit, guess): 2,8 × 0,6 × √n / 15,46 months → **≈ 1,2 pp a month (B1, n 115), ≈ 0,8 (B2, n 57), ≈ 0,5 (B3, n 24), ≈ 0,4 (B4, n 11)** against the ceilings 2,21 / 1,11 / 0,40 / 0,00 → the smallest visible effect is ≈ 54 % of the B1 ceiling and ≈ 74 % of the B2 ceiling; **B3 / B4 see more than their whole ceiling: blind, «expected unclear» before the run.**
- H-383 (model: per-touched-setup Δ SD ≈ 2 % of the deposit between two post-touch rules, the pre-touch path shared; guess): 2,8 × 2 × √66 / 15,46 → **≈ 2,9 pp a month (F1 vs F2, n 66), ≈ 3,7 (S 6, n 105)**; the arm-vs-base comparison carries the structure's noise (the far part's stop count) and is wider (unpaired figures above). The ledger levers are 0,2–2,3 pp: a single cell below ≈ 3 pp reads «unclear» unless pairing narrows it; fewer cells would not narrow any bar, only the trial count.
- Dumb rules and nulls beside every cell: §5.3.

## 9. Weak points of this protocol

1. **Seen only.** The unseen days are used up; both years are the same data the base and the levels were fitted on (in-sample base); 2025 (5 months) and 2026 (11 months) are two observations, K0N / K5N nested; nothing here can be «forward».
2. The cells were chosen after reading fire counts and the class shares of the fired trades (§7): the design is «found after the look»; the cells below the 20-a-year bar (B3, B4) stay in the grid as descriptive, blind before the run.
3. **«Liquidation low» is our price definition, not his**: with a BTC liquidation cascade (≥ $5 M in 10 min) 1 of 24 fires qualifies; the cascade version is blind and a data gap (2025-11 509 h missing) sits under it.
4. D 0 cells have no flush: a BTC bounce of 10 bps inside a 14-min stop life is common by exposure, so B1 / B2 can look strong by enrichment alone — the exposure-weighted null N2, the shifted-clock N1 and the twins T1 / T2 are the reading, not the stop share.
5. BTC minute closes are the proven grid; his 10–15 s window is not tested (finer BTC grid = outsider). The exit on a decision at a minute close lags a sub-minute turn by up to 60 s.
6. H-383 **needs a looser pre-touch structure than the base** (the base never reaches +4R): F-cells carry baggage (far part held to the stop, the return exit or 24 h; TK-1036 A4: small minuses → stops) that dwarfs the post-touch rule; H0 prints the price of the structure, H1 − H0 / H1 − H2 isolate the rule, F1 vs base is the money — three different questions, never one number.
7. **The 24 h cap truncates the hypothesis**: touch median 9,8 h, SMA exit median 10,1 h after it → ≈ 43 % of touched far parts exit by the SMA, the rest on the cap; a 72 h cap and `fzt` > 1440 change the slot occupation (R2) and are development paths, not in the grid.
8. **Slot:** a held far part occupies the one position for hours and displaces later setups (R2); R1 (per setup) hides that cost, R2 shows it — both are printed, the headline is R2 in money and R1 in the rule's own effect.
9. `xx` exits all lots: at the touch the main part is closed (to be proved by the lot table, Gate 0); for H-407 a lot-2 limit order still resting at the fire — whether the engine cancels it is a Gate 0 check (G0-b lot table), not assumed.
10. R = the base stop (our unit; the source's R is its own stop), SMA20 from prints not from a chart's candles, bars UTC-aligned: the 20 / 1 h pair is the source's; N3 asks whether it is special.
11. Stage M is a raw-print model, provisional; G-model-engine must hold before M is read next to E. Hot path is untouched (no `src/` change in this draft).
12. Per-affected-setup SDs in §8 are guesses; the measured ones come with the first table (X taken after the run, the label amended, never relabelled).

## 10. Analysis plan, gates, unit cost × count (srv, one engine at a time, lock `/data/p42-engine.lock`, `MemoryMax 40G`; PC: no compute)

| step | what | cost |
|---|---|---|
| G0-a | `xx` with no rows ≡ base byte for byte (TK-951 gate; counter run.rs:1454 = [0, n]); `fp=0` ≡ base | 1 cell × 16 windows ≈ 3 s |
| G0-b | `xx` row at a known time → exit at the first print ≥ t + 4 ms at that print's price, 20 setups, vs the producer's expectation (G-model-engine); the lot table of a fire with lot 2 still resting | minutes |
| G0-c | far-part smoke (`fp=50 fz=0 fza=-1 fzf=0 fzs=0 fzt=1440`) on window `m02` (48 base trades): runs; far-part lot-0 fill = the base lot-0 fill (ms, price) on all setups; the lot table at the touch shows only the far part open | ≈ 13 s |
| G0-d | producers: BTC minute closes vs an independent one-pass integer scan (5 days); hourly closes / SMA20 vs a minute-based recomputation (20 setups); `ceiling.py` counts reproduced (131 / 105 / 66; 271 / 216 / 139; 115 / 57 / 24 / 11) | minutes |
| G0-e | timing: engine cell time for H-407 (short lives) and F-cells (24 h far parts) → fixes the null draws of F1 (400 or «нулевая неполная») | 1 batch |
| R1 | H-407: `btc_xx.py` rows (B1–B4, T1, T2) → 6 engine cells → read (R1 / R2, vessels, monthly + robustness, equal-risk n/a: no new risk) | ≈ 6 × 3 s = 20 s engine + producer ≈ 15 min (guess; BTC 470 day files ≈ 1,4 GB read; the ceiling count read the same files in ≈ 4 min with the twin and the 24 h paths) |
| R2 | H-407 nulls: N2 4 × 400 = 1 600 `xx` cells ≈ 1 600 × 3 s ≈ 80 min engine (guess from TK-1024: 96 cells × 16 windows in 270 s); N1 400 cells ≈ 20 min | one lock, nice |
| R3 | H-383 stage M: 12 readings + N3 400 draws, numpy, 24 h tick path per touched setup | ≈ 6–10 min (TK-1026 collect ≈ 6 min; TK-1028 289 cells 544 s) |
| R4 | H-383 stage E: 9 cells (producer `sma_xx.py` ≈ 10 min incl. 45 h of prints per setup) → engine, far parts ≈ 5–10× a base cell (guess) ≈ 9 × 15–30 s; then F1 nulls per G0-e | ≈ 5 min engine; nulls ≤ 3,3 h at 30 s a cell for 400 draws (guess) |
| R5 | reading: `affected.py` (null 400, p50 / p95, 2 years, months ≥ 3 affected, best month / coin), `monthly36.py` / `robust36.py`, equal-risk, saved vs crossed, top-3 | minutes |
| R6 | Chronicle result entries (`chron.py add --kind result`), card, critic of the result, verifier | — |

Unit cost × count: **engine cells 15 + nulls ≈ 2 000–2 400, ≈ 2–5 h of srv time in total, memory ≈ 0,5 GB (TK-1024: 0,45 GB for 96 cells), one process at a time**; python ≤ 2 on the PC (reads only). Code to write: two producers + `ceiling.py` (done) = ≈ 250 lines of python in `tools/p42/tk1045/`; **engine code: none** for the grid; the faithful H-383 switch (§4) ≈ 150–250 lines of Rust (guess) only after the reading, own prereg.
Three stages of a rule (RULEBOOK §3): alone on K0N and on the current base (the grid) · + each lever (F1 on the L2 line `cn_s6p0_m2` and H-407 on top of F1 are NOT in this grid: combinations are trials counted when opened) · × combinations (H-407 × H-383).

## 11. Reading rule (written before the run; labels apply as written, none closes or crowns a variant, В-282)

Counted per cell and year: paired ΔNET pp a month vs the base cell on the same setups, the vessel lines with n, **affected Δ** (setups whose outcome differs, incl. knock-on of freed / taken slots) vs the null p50 / p95 (400 draws), the pooled 90 % day-block interval, months with ≥ 3 affected setups, without the best month and best coin, перехай, max stops in a row.
1. **«works at this definition»** (В-267, the bar for adopting): both years affected Δ > 0 and > null p95; CI > 0 in one year; Δ ≥ 0 in ≥ 50 % of months with ≥ 3 affected setups; holds without the best month and best coin; перехай ≤ base × 1,25 and max stops in a row ≤ base + 1. Next: forward days on the owner's word (none seen are left).
2. **«candidate»**: Δ > 0 in both years, > p95 in one and > p50 in the other.
3. **«мало сделок»**: < 20 affected setups in a year (expected B3 / B4: 11 / 13 and 6 / 5 fires).
4. **«plus, not distinguishable from volatility»**: net > 0 in both years and the twin (T1 / T2 for B-cells; H0 / H2 for F1) not beaten.
5. **«unclear (sees ≥ X)»**: interval contains 0; X = the cell's own measured paired half-width × 2,8 / 1,645, taken after the run; relabelled only by amendment.
6. **«no money at this definition»**: ΔNET < 0 in both years with the pooled interval below 0, or the falsifier of §2; says nothing about the idea or the neighbours; the nearest cell on the thesis axes is next.
**By vessel, independent of the net label:** H-407 «long loss down» = the stops line (n, Σ pp a month) less negative in both years beyond N2 p95, the price (wins and small wins cut, n and Σ) printed beside; H-383 «long profit up» = the long-wins line up in both years beyond the null, the price (stops / small minuses added by the structure, H0 − base) printed beside. H-383 is read on THREE questions apart: post-touch rule (stage M: H1 − H2, H1 − H0, vs N3), the structure (H0 − base), the money (F1 − base, with the equal-risk line).
Ranking for development: affected Δ − null p50 (orders the work, cuts none). Each reading sits in a cell TP / FP / TN / FN with its checks; a part found after the look (a better step, a split by coin age or hour) is labelled and developed on its own prereg, not discarded. Months ≥ 3 % and the monthly Sharpe are info.

## 12. Development paths (before any result; what the first table can open)

- H-407: (a) the stops line is the whole upside — if B1 pays on stops and the null does not, the next step is the thesis axes (D 15 / 45, X 15 / 25) and the same cover as a stop tighten (`s2` / a move of the stop to entry) instead of a market exit; (b) a 10-s BTC grid (10–15 s window of the source) on the same ticks; (c) the cascade version once the 509 missing 2025-11 liquidation hours are fetched and a BTC cascade has ≥ 20 fires; (d) the opposite: hold / loosen the return exit while BTC still makes lows (≈ 15 rt exits touched; links TK-1037 T6 reversed); (e) BTC-first ENTRY timing is another line (H-251 label), not this one.
- H-383: (a) the faithful in-engine switch (§4, code) once H1 − H2 shows a post-touch edge; (b) a 72 h cap and k 3 / 8; (c) the pivot trail `tw 2` and the base trail `a 2 rr 2` as the controls of the same touch; (d) SMA periods 10 / 40 as a titration around 20 (N3 already reads the family); (e) the L2 line (stop 6 %, ladder ×2) as the base of the far part; (f) the far-part share 25 % / 100 % (size lever, multiplies all lines).
- Outsiders kept alive: B3 / B4, T1 / T2, F1k, F1s, F3 — none is cut by the first reading.

## 13. Open items for the critic

1. R = 2,5 % (the base stop) as the unit of «+6R» vs an ATR unit; k {4, 6}.
2. The far-part structure (`fp 50`, return exit as the lot, stop 2,5 / 6 %, cap 24 h): is it the least invasive structure that lets +6R be reached? Is stage M enough as the clean post-touch test?
3. D 0 as a grid row although it is not a flush (the thesis axis starts at D 30, which is «мало сделок»).
4. N2's exposure weighting by acceptance ∝ exposure (an approximation of drawing ∝ seconds): an exact alternative is sampling (setup, second) pairs.
5. R1 vs R2 as the headline for F-cells.
6. The 24 h cap as the horizon (the raw window of TK-1026 / TK-1028).

## 14. Deviations

None yet (draft). Any change after the prereg is an amendment (`--amends`), never an edit.
