# TK-1053 — protocol DRAFT v1 (13.12.2026): H-383 as a SLEEVE — hold only a small far part of the position (a take at +kR, market or resting maker), the rest exits as in the base

Status: **DRAFT v1, 13.12.2026.** Nothing is registered (no Chronicle `psec`, no prereg id), no engine cell has run. Counts only, on stored rows (srv read-only units `tk1053-mfe`, `tk1053-disp2`; producers `tools/p42/tk1053/mfe_mae53.py`, `disp53.py`, `far_vessels53.py`, `blend_model.py`; tables `kb/task/TK-1053/data/`). The critic reads this before anything is registered; the coordinator registers (`chron.py protocol new` + `psec add --prereg`) only after PASS.
Split: none — 1 part, one protocol draft. Every label below is **seen only**: seen window 01.08.2025–13.11.2026, 615 first-come base trades, 14 windows y08–y12, m01–m06, wa, wb, wc (as TK-1045); days 14.11–10.12.2026 are used up (TK-1036), days 11–12.12.2026 are reserved for PS-1384 and are NOT opened; forward cells start at D0 (§12).
Money units: % of the deposit a month (pp), position = the whole deposit, no leverage, $500 deposit ($ = pp × 5), VIP 3 fee (maker 1,4 / taker 3,5 bps, the engine applies the rebate), slip 1 bp, delay 4 ms, engine funding stamps; pooled = 16 months (2025: 5, 2026: 11). First number everywhere = перехай.

## 0. His words, our definitions (RULEBOOK §2; his / ours; decides?)

| his word | our definition | his / ours | decides? |
|---|---|---|---|
| «остальное в целом делай прикольное» (В-301, 13.12) | run the H-383 line again as protocol → critic → run, in the form the TK-1045 result critic named first | his | yes (scope) |
| H-383 (В-301 list): «hold the last part on the 1-hour SMA20» | **NOT the object of the headline cells.** TK-1045: the SMA20 rule is not separable from the structure (stage M H1 − H2 negative 6 of 6; F1n «not better than H0 / H2»); the best-working neighbour is the take at +6R (F3n). The headline is therefore the **sleeve with a take**; his rule stays in the grid as the control cell C1 (SMA20 hold, k 6, share 10) and the trail as C2 | his word / **ours** (the re-framing to the take is our reading of TK-1045; it moves the object away from his rule: flagged for the critic, §13 Q2) | yes |
| «the last part» | the far part = `fp` % of EVERY lot (lot = 50 % of the deposit: `e1` 500 pm + `e2` 500 pm), a separate lot with its own exit | ours | yes |
| «hold only a SMALL far part» (the coordinator's brief) | sleeve share `fp` ∈ {10, 20, 33} % of the lot = ≈ 5 / 10 / 16,5 % of the deposit per filled lot (model from the lot table; measured at G0-f); `fp 50` (TK-1045) is the full-size reference | ours | yes |
| «the rest exits as in the base» | the main part keeps the base's ladder in the same absolute sizes (`q` / (100 − fp), TK-918) and the base's return / trail / stop decisions | ours (by the engine) | yes |
| report form (В-299): «меня слабо интересуют метрики авг меня интересуют устойчивость стратегии и помесячные метрики» | monthly table + robustness block first (§6), averages secondary | his | yes |

## 1. VESSELS row and what was counted first (measured unless marked; stored rows, seen data, no engine run)

**Row (guidance, В-282):** vessel «long profit» (long wins up) of the П-42 breakout; reason money comes: the breakouts that turn into multi-hour dumps exist all year on 94 coins and the base closes them in seconds (TK-1045 critic §4.3); counted ceiling: F3n (full far part, fp 50) Δ +4.67 pp a month (reading A), the critic's linear blend for a small share +0,5…0,9; opposite direction: the far stop line (54 % of far parts stop at 6 %, §1.1); data that sees the object: raw coin prints from the lot-0 fill (tick store, as TK-1045) + the engine's lot table.

### 1.1 MFE / MAE of the far part first (В-293; `data/mfe_mae.md`, `data/far_vessels.md`)

The far part under the TK-1045 F-structure (`fzf -1`, own stop 6 % above the fill, 24 h cap, no take), 614 of 615 base trades with complete 24 h prints (247 · 367). Percent of the fill = of the far part's notional.
- **Asymmetry (the tail read):** raw 24 h (VESSELS §6, TK-1026): MAE ≥ 10 % 38 % of trades against MFE ≥ 10 % 44 %, but ≥ 20 % 21 · 12 % and ≥ 30 % 11 · 3 % (minus tail overtakes at ≈ 13 %). Under the structure MAE is cut by the stop: **334 of 614 far parts (54 %; 2025 60 %, 2026 51 %) end at the 6 % stop, 280 at the cap**; the stop print crosses 6 % by ≤ 0,1 pp (p90 0,02 pp: the raw-print gap is tiny; the engine's market-exit slip is not in this count). MFE of the far part: p50 6,6 %, p90 19,6 %, p95 24,9 %.
- **Reach of the take under the structure (touch before the stop and the cap), n · 2025 · 2026:** +4R (10 %) **216** · 74 · 142; +5R (12,5 %) **156** · 57 · 99; +6R (15 %) **105** · 37 · 68; +8R (20 %) **57** · 19 · 38 (per year ×12/16: 162 / 117 / 79 / 43; the k 4 and k 6 counts replicate TK-1045 `reach_f.md` exactly). Every touch has a print strictly through the level (216 / 156 / 105 / 57 of the same n: a resting take has a fill). Median touch 389 / 419 / 550 / 606 min after the fill.
- **Far part's own return, raw, before fees and funding (model; sum % of far notional · n):** H0 (no take) stops −2007 (334) + cap-ended +2396 (280: 255 up · 25 down) → mean **+0,63 %** a far part (2025 +0,20 · 2026 +0,93); with a take: +4R **+1,33** (2025 +0,49 · 2026 +1,89), +5R +1,21 (+0,46 · +1,71), +6R +0,98 (+0,18 · +1,52), +8R +0,93 (+0,06 · +1,51). The mean falls as the take moves out and at +6R / +8R in 2025 it is at or under H0 (+0,18 / +0,06 against +0,20): **the F3n point (k 6) is not a maximum; the edge of the grid is k 4 (guess: the optimum is at or beyond it)**.
- **After the touch (k 6, 105 touches):** further fall beyond the touch p50 5,5 % / p90 18,0 %, rebound from the touch print p50 8,4 % / p90 24,7 %; hold-to-end minus take at the touch (sum % of far notional): 2025 **+2,4** (20 up · 17 down), 2026 **−217,0** (30 up · 38 down): in 2026 the take beats holding by ≈ 3,2 % a touched far part, in 2025 they are equal; 16 of 105 touched far parts end at the stop if held. This is the rule-free reason the take, not the SMA20 hold, is the headline.
- **NATR (the engine's take unit for `fz`):** fill − first ladder take (`t_low 1`) per setup: p5 / p25 / p50 / p75 / p90 / p95 = 0,40 / 0,44 / **0,51** / 0,64 / 0,84 / 1,07 % of the fill (n 614). `fz` = N NATR below the fill gives a level of N × NATR %: N 20 → p10 / p50 / p90 8,2 / **10,2** / 16,8 %; N 25 → 10,3 / **12,8** / 21,0; N 30 → 12,3 / **15,3** / 25,2; N 40 → 16,5 / **20,5** / 33,6 (reach 189 / 134 / 96 / 42). The medians match k 4 / 5 / 6 / 8 (10 / 12,5 / 15 / 20 %) at **N = 5 k**, but the level is volatility-scaled (p10–p90 spread ×2), so a maker cell is a different take than the fixed-% market cell: the exit-type contrast is read against a **twin at the same NATR level** (§5).

### 1.2 The one-place fork (measured on stored TK-1045 cells; `data/disp.md`, `tools/p42/tk1053/disp53.py`)

The engine runs every setup alone; the reader applies the one-place rule afterwards (first-come: the next trade starts at or after the exit of the taken one). A far part held for hours therefore blocks the only place: F-cells have 349–364 trades against 615 (**reading A**, TK-1045). A sleeve that is a separate small position and does not hold the place (the owner's portfolio words В-233 «p — сколько угодно», positions without a limit) is **reading B**: the place is released at the BASE trade's exit (same key in the base cell), the same 615 first-come trades, the cell's net = main part + far part; setups the engine itself refused (coin busy while a far part was open) are lost. The reader reproduces the card: base A +3,15 (615 trades), F3n A +7,82 (card +7,83), F2n +7,49 (+7,50), F1n +5,99 (+6,00), F0n +4,77 (+4,78).

| F3n (take at +6R), reading | what holds the place | n 2025 · 2026 | pp a month 2025 / 2026 / pooled | Δ vs base | monthly Sharpe | worst month | months ≥ 0 | far parts open at once max / p99 / mean |
|---|---|---|---|---|---|---|---|---|
| base | the base trade | 247 · 368 | +3,05 / +3,20 / +3,15 | — | 3,12 | −2,1 | 12 | — |
| A (TK-1045) fp 50 | the far part | 134 · 230 | +7,82 / +7,82 / +7,82 | +4,67 | 1,98 | −14,7 | 11 | — |
| B fp 50 | the base trade | 231 · 353 | +1,94 / +16,80 / +12,16 | **+9,01** (2025 −1,11 · 2026 +13,61) | 2,80 | −12,6 | 12 | **3 / 3 / 0,65** |

- **Occupancy price (reading A, share-independent): the one-place rule displaces 251 base setups with base net +1,10 pp a month** (F2n 253 · +1,01, F1n 266 · +1,28, F0n 267 · +1,31): a far part of ANY size pays it, because the place is held by the life, not by the size.
- **Share model (exact per trade: net_i(s) = base_i + s/50 × (cell50_i − base_i): the main part keeps the base's decisions, the far part's net is linear in its notional; the first-come set and the engine-refused rows do not depend on the share; MODEL until the engine confirms it, G0-f):**

| F3n cell | fp | A: Δ 2025 / 2026 / pooled | A Sharpe · worst month | B: Δ 2025 / 2026 / pooled | B Sharpe · worst month · months ≥ 0 |
|---|---|---|---|---|---|
| fp 10 (≈ 5 % of the deposit per lot) | 10 | +0,64 / −0,21 / **+0,05** | 3,18 · −3,1 | −0,29 / +2,37 / **+1,54** | **3,79** · −4,2 · 15 |
| fp 20 | 20 | +1,67 / +1,00 / +1,21 | 2,62 · −6,0 | −0,49 / +5,18 / +3,41 | 3,56 · −6,3 · 15 |
| fp 33 | 33 | +3,01 / +2,57 / +2,71 | 2,23 · −9,7 | −0,76 / +8,83 / +5,83 | 3,12 · −9,0 · 13 |
| fp 50 (stored) | 50 | +4,77 / +4,62 / +4,67 | 1,98 · −14,7 | −1,11 / +13,61 / +9,01 | 2,80 · −12,6 · 12 |

  (F2n trail and F0n no-take rows in `data/disp.md`: B fp 10 F2n +1,47 / Sharpe 3,49, F0n +0,53 / 2,73.) The critic's blend (TK-1045 critic §4.3: +0,93 at Sharpe 3,65 for w 0,2 = fp 10) scaled the A reading linearly; the stored cells say that under A the displacement does not scale (break-even share ≈ fp 9,5), under B it is absent and the sleeve is worth ≈ +1,5 pp at Sharpe 3,8 — **but 2025 is ≤ 0 at every share under B (−0,29 at fp 10) and the money is 2026 (+2,37): a year split, the second observation of the same regime split as TK-1045 stage M.** Both readings are looked at before the draft (8 stored-cell readings, counted in §8); the choice of the headline share and k below was made on the thesis («small», the registered control k 6), not on this table.
- **Exposure under B:** at most 3 far parts open at once (mean 0,65 of the F3n cells at fp 50) → at fp 10 ≤ 3 × ≈ 10 % of the deposit extra exposure (≈ 5 % per lot, both lots filled); at fp 33 ≤ 99 %. The cap on total exposure is the owner's number (RULEBOOK §3 live-contour line), not named: it is an information column here, never a label bar.

## 2. Question, thesis, refutation

Question asked (the brief): does a SMALL far part held beyond the base's exit and taken at +kR add money per unit of risk to the base, month by month, when the rest of the position exits as in the base? The comparison answers exactly that: cell − base on the same setups, both place readings (A, B), paired day-block intervals, the profile bars (§10), nulls and controls beside; it does not answer «is the SMA20 rule his source uses good» (that stays C1).

**Thesis (one line):** we see the coin's price after our short fill, which in 9–35 % of setups falls 10–20 % within 24 h before the 6 % stop while the base has long exited → we keep a small part of each lot (fp 10–33 %) out of the base's return exit with a 6 % stop and take it at +kR (market at the touch, or a resting take) → money comes from the dumps that continue after the base has closed (far part raw +0,63 % a part held, +0,93…+1,33 % with a take, §1.1), paid for by the 54 % of far parts that stop at 6 %.

**Refutation at THIS definition (labels, never closures; every cell «seen only»):** headline H1 (fp 10, k 6, market take): «no money at this definition» if Δ < 0 in both years with the pooled 90 % interval below 0, or Δ ≤ the null p50 in both years (§11); «profile not held» if the monthly Sharpe is below the base's 3,12 (reading B) at fp 10. The falsifier of the exact-linear share model (G0-f): |Δ(fp 20) − 2 × Δ(fp 10)| > 0,15 pp a month or |Δ(fp 33) − 3,3 × Δ(fp 10)| > 0,25 pp a month in the engine cells → the model is wrong at this definition, printed, and the engine cells are read as they are.

## 3. Data (data sheet; measured)

- Base: 615 first-come `x_e25_cn` trades (2025 247 · 2026 368; entries 01.08.2025–13.11.2026), key line `tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.25 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=s0004 fo=hi fv=0.5 fu=1` on graph `fx300rk-jw33-0221` (`ew 5 lat 4 latx 4 slip 1`, `e2 0.05 w2 50`, `rf 0.2 rs 0 rk 1`, `n_tp 8 t_low 1 t_high 5 q 50`, `a 2 rr 2`, `be 1 bm 1`); stored cell roots `/data/tk1024/run`; c539 universe; pool rows 626.
- Ticks: the proven tick store `/data/p42-tk599/tick-store` (2025 via `/data/tk904/w/ticks`), no store verify, no zip check; 1-h bars from prints for C1. **Isolation:** `ev_tape.Store` cuts at 14.11.2026; the engine runs only the 14 windows that own seen entries; n1 / fwd and days 11–12.12.2026 are never run or read.
- Binary: **`/data/tk1051/alpha-new`, md5 `f880d024`** (the TK-1051 build, source commit `66c1d4abf` of master; sidecar default, `--sig-cache` in the run script; the far-part keys used here exist since TK-865 / TK-918, so the build date does not change a key; the base-equality gates G0-a / G0-b are what ties it to TK-1045); copied to `/data/tk1053/bin/alpha-tk1051.f880d024`; a plain binary gated byte for byte against stored cells (G0-a, G0-b), not a PGO build — the RULEBOOK §3 PGO line is breached as in TK-1045 (`breakout tick` has no PGO builder).
- Checks done on stored rows (this draft): pre-count readers reproduce the card (§1.2); the k 4 / k 6 reach equals `reach_f.md`; NATR joined for 614 / 614; raw series were looked at through the counts, not plotted.

## 4. Revision: what the engine supports (exists / param / code / cost)

| need | status | where |
|---|---|---|
| far part as a separate lot with its own stop, cap, no return exit, share of the lot | **EXISTS (params)** `fp fz fza fzr fzf fzt fzs` (+ `fzb fzbl fzy fzm fpl`) | `params.rs:472-491, 2278-2312`; `sim.rs:177-296` (`far_split`: main `q_den = 100 − fp`, TK-918 «exact for any fp ≤ 100 − q»); `keys.tsv:222-233`; precedent TK-1045 (`fp 50 fzf -1 fzs 6 fzt 1440`) |
| resting far take (maker), `fz` NATR × 1000 below the lot's fill, filled by a trade strictly through, one step | **EXISTS (param `fz`)** | `sim.rs:274-326` (`far_split`: `n_tp 2`, `t_low = t_high = fz`, `q 100`); level unit = NATR (the base's first take distance), NOT % of the fill |
| market take at the +kR touch (fixed % of the fill) | **EXISTS (param `xx` + env `P42_XE`)** + producer | `xe.rs`, `run.rs:698-704`; producer `tools/p42/tk1045/sma_xx.py` (arm H3 = touch moment), k 4 / 6 rows exist (`result/h383/xe_h383.csv` cell 21 = k 6) |
| market take at a NATR level (twin of `fz`) | **param + NEW producer** `tools/p42/tk1053/xx_rows53.py` (NATR from the base cell's `short-orders.csv` lot 0 `take1` − `e1` fill; reuse `common45.post_touch`-style first print) | no engine code |
| SMA20 hold / trail rows (C1, C2) | **EXISTS** rows of TK-1045 cells 18 / 20 (`fzf -1`, k 6) | `sma_xx.py` |
| reading B (the place released at the base exit) | **NEW python, no Rust**: `first_come` + `load` of `disp53.py`, metrics through `robust36.py` / `monthly45.py` / `affected.py` | `tools/p42/tk1053/` |
| the faithful in-engine SMA switch, a far take in % of the fill, a far-share cap on concurrency | **NEEDS CODE**, not in this protocol | development paths §14 |

Delta (compute only what is new, RULEBOOK §2): the stored fp 50 cells (F0n, F1n, F2n, F3n, k 4 / 6) and the base are NOT re-run except the replay gate G0-b; everything with `fp` 10 / 20 / 33, k 5 / 8, `fz` and the NATR twin is new (no stored cell).

## 5. Frozen set and variants (columns in trade order; values = run arguments)

Frozen: the base key line (§3), the far-part structure **`fza=-1 fzf=-1 fzs=6 fzt=1440`** (no trail, no return exit, own stop 6 %, 24 h cap = TK-1045 F-structure), R = 2,5 % of the lot-0 fill, the 14 windows, the binary. `FAR(s)` = `fp=<s> fza=-1 fzf=-1 fzs=6 fzt=1440`. `xx=<id>` rows of one id serve all shares.

| family | cells (share fp ∈ {10, 20, 33}) | far exit | level | key line tail | rows id | n |
|---|---|---|---|---|---|---|
| **H0** control (structure price at the share) | h0_10, h0_20, h0_33 | none (stop / cap) | — | `FAR(s) fz=0` | — | 3 |
| **S** (market take, fixed %, = F3n scaled) | s<fp>k4, k5, k6, k8 | market at the first print ≥ touch + 4 ms | +kR = 10 / 12,5 / 15 / 20 % of the fill | `FAR(s) fz=0 xx=<31..34>` | 31 k4, 32 k5, 33 k6, 34 k8 | 12 |
| **K** (maker take, NATR level) | k<fp>n20, n25, n30, n40 | resting limit, filled strictly through | N NATR (N = 5 k: median level 10,2 / 12,8 / 15,3 / 20,5 %) | `FAR(s) fz=<N×1000>` | — | 12 |
| **T** twin of K (market at the SAME NATR level), share 10 only | t10n20, n25, n30, n40 | market at the first print ≥ touch + 4 ms | N NATR | `FAR(10) fz=0 xx=<35..38>` | 35–38 | 4 |
| **C** rule controls at the headline share, k 6 | c1 = SMA20 hold (his rule; F1n arm), c2 = trail 3,75 % (F2n arm) | market | after the +6R touch | `FAR(10) fz=0 xx=<39,40>` | 39, 40 (rows of TK-1045 cells 18 / 20) | 2 |
| gates (not trials) | g0_empty (`xx=900`, no rows), g0_f3n (fp 50 `fz=0` + TK-1045 rows of cell 21: replay of stored F3n) | — | — | as above | 900, 21 | 2 |

**Trials: 33 engine cells.** Effective independent information is smaller (the share is an exact scale axis if G0-f holds: 3 shares = 1 information + 2 checks; k × exit = 11 distinct rules + H0 + C): the family counter (§8) counts 33.
**Headline cells (pre-designated before the run, from the thesis «small» and the registered control k 6, not from §1.2): H1 = s10k6 (fp 10, market take +6R) and H2 = k10n30 (fp 10, maker take at 30 NATR, median level 15,3 %).** Both read in readings A and B. Everything else is the surface / dose axis.

## 6. Reading definitions and metrics (RULEBOOK §5; per cell, per reading A and B, per year, per month; В-299)

- **Reading A** = the one-place rule by the cell's own exits (TK-1045, the ledger of В-274). **Reading B** = the place released at the base trade's exit, the base's 615 trades with the cell's net, engine-refused rows counted as lost with their base net (a MODEL of a parallel sleeve, not a ledger number). Printed side by side for every cell; the label is read on each reading separately (§10).
- **Headline form (В-299): the monthly table first** — per month P&L %, Δ vs base, WR, n, far stops n, small minuses n, max DD in the month — then the **robustness block**: months ≥ 0 and months beating the base; worst month and worst 3 months; перехай and the recovery after the max DD; monthly Sharpe and std; the sum without the top 5 / top 10 trades and without the top 5 coins; **like-for-like cut without each cell's OWN 2 / 3 best months** (base +2,66 / +2,26 / +1,87 without its own best 1 / 2 / 3); each quarter (2025-Q3 Aug–Sep, 2025-Q4, 2026-Q1…Q3, 2026-Q4 Oct–13 Nov); the parameter neighbourhood on the share, k and N axes; by-coin concentration. Averages only as a secondary line.
- **First number = перехай** (days without a new equity high, exit-day axis named), then DD $ and %, WR, monthly Sharpe, max stops / small minuses in a row, n of each, R:R; always beside the base (перехай 49, DD 8,0 %, WR 40 / 49, Sharpe 3,12, max stops in a row 2).
- **Vessel lines by exit kind with n** (stops and small minuses as separate lines; wins n · $; NET). The merged trade row carries the far part's kind, so a sleeve trade whose far part stopped is a «stop» row even when the main part won: the lines are therefore split by the **sign of the paired net** (cell − base on the same key) and by the far part's kind: far take wins (n · Σ), far stops (n · Σ), far cap exits (n · Σ), no far effect (n), plus the lost / displaced rows (n · Σ) — nothing is forced into a vessel unseen. `max stops in a row` is printed on the merged kind AND on far stops with a negative net.
- Paired differences against the base per day block (90 %, 7-day block bootstrap, q = 5 / 95, one level everywhere = `affected.boot_ci`); no t-statistic over trades; the equal-risk line (`affected.equal_risk`: the cell scaled to the base's daily SD and to the base's max DD).
- **Exit-type contrast (K vs T, same level, same share), read per touch:** paired difference of the trade net on the same key in pp of far notional → mean and 90 % interval, n = touches; this contrast sees what the pooled money cannot (§9).
- Tail read for the far part (VESSELS §6 item 2): saved vs crossed at the far stop, the worst far-part losses by name, without the top 3.

## 7. Nulls and twins

- **N3t-S (the gate for «the level matters»; headline H1 only, engine draws):** 400 `xx` cells (ids 1001–1400) in which each touched setup's exit time is replaced by another touched setup's time-since-fill (shuffled across the touched set, cut at the setup's own window end; the 6 % stop and the 24 h cap stay), same share 10; statistic Δ_A and Δ_B per draw, per year; p5 / p50 / p95. If the timing of the 400-draw batch (G0-g) makes < 400 possible, the label is «нулевая неполная», never «candidate» / «works». H2 (maker) is read against the same null and against its own twin T (per-touch contrast), not against a separate null.
- **Affected-Δ null (RULEBOOK §3):** `affected.py`, 400 month-stratified same-count draws of setups, for H1 / H2 in both readings, as TK-1045 §11 label 4.
- **Twins / controls beside every cell:** the base; **H0 at the same share** (the structure price: what the held far part costs without a take); the exit-type twin T at the same NATR level for K; C1 / C2 for the rule family; stored F3n / F2n / F1n / F0n at fp 50 (the full-size reference and the dose-response end point).
- Holm and DSR are information columns (§8), never the reason to drop a cell.

## 8. Trial budget (counted now; the counter lives in the journal, a later cell is amended in, never slipped in)

- Planned engine cells: **33** (H0 3 · S 12 · K 12 · T 4 · C 2). Gates g0_empty, g0_f3n and the null draws are not trials. **Family counter H-383 / TK-1045: PS-1385 counted 51 trials (33 engine cells + 18 stage-M readings) → this protocol continues it: trials 52–84; cumulative 84.**
- **Looked at before this draft, counted:** the critic's blend model (1) + descriptive tables of §1.1 (MFE / MAE, reach k 4 / 5 / 6 / 8, NATR levels, far-part raw return: 4) + the A / B readings of the four stored F-cells (4 cells × 2 readings = 8 money reads on stored cells). **13 looks; DSR deflation N = 84 + 13 = 97.** The headline cells were fixed from the thesis and the registered control, but the A / B year split (2025 ≤ 0 under B) is known before the run: reading B is «found after the look» in its 2025-vs-2026 shape.
- Holm / DSR info families: **sleeve K / S** (24 cells), **controls** (H0, T, C: 9), the protocol-wide N beside; correlated cells (share = a scale of one cell; k nested; K / T pairs) make the effective count lower.

## 9. What the bar can see (written before the run; guesses unless marked)

- Measured: day noise of the base σ_day 0,74 % pooled (TK-1036); TK-1045 F3n paired interval (reading A, fp 50): [−1,86; +9,80] → half-width ≈ 5,8 pp a month; monthly std of the F3n A line 13,7 against the base 3,5.
- **Money axis (guess, scaled):** the sleeve's contribution scales with the share: at fp 10 SD of the monthly Δ ≈ 0,2 × 13,7 ≈ 2,7 pp (guess), SE over 16 months ≈ 0,7, 90 % half-width ≈ 1,1, **bar «sees ≥ ≈ 1,9 pp a month»** (2,8 / 1,645 × 1,1); at fp 33: SD ≈ 9 → half-width ≈ 3,7, bar ≈ 6,3. Model expectations at fp 10: B +1,54, A +0,05 → both at or under the bar: **«expected unclear (sees ≥ X)» on money for both readings before the run; a cell that shows a label from the money axis alone would be a surprise.** A narrower paired interval (the sleeve is negatively correlated with the base month, ρ −0,27 for F3n) may help; X is taken after the run, never relabelled.
- **Profile axis:** Sharpe, worst month, months ≥ 0 are read as counts with their intervals (day-block bootstrap of the paired monthly difference); at 16 months a Sharpe difference of 0,5 is inside the noise (guess): the profile counts are labels, never proofs.
- **Exit-type contrast (K − T, per touch):** n ≈ 100 touches at k 6 (96 NATR-level at N 30), per-touch paired SD ≈ 40–60 bps of far notional (guess), SE ≈ 5 bps → the bar sees ≈ 14 bps; the expected effect (fee 3,5 → 1,4 bps + 1 bp slip + the 20–45 bps first-print gap after a 15 % dump, stage-M note of the TK-1045 critic) ≈ 25–50 bps is above it: the one contrast of this protocol the data can see. In pp a month it is ≈ +0,1…0,2 at fp 10 (model: 6,6 touches a month × 7 % of the deposit × 0,25–0,5 %), invisible on the money axis.
- Dumb rules and nulls beside every cell: §7.

## 10. Reading ladder (written before the run; labels apply as written, none closes or crowns a variant, В-282)

Counted per cell and reading: Δ pooled and by year with the pooled 90 % interval, the profile bars below, the vessel lines with n, months, quarters.

**Money axis M** (precedence 1 → 5, one label per cell and reading):
1. **«мало сделок»**: far parts whose take fired < 20 a year (rate = n × 12 / months of the window, pooled AND each year; 2025 = 5, 2026 = 11 months).
2. **«candidate»** (RULEBOOK §4): Δ > 0 in both years, Δ above the null p95 in one year and above p50 in the other (N3t-S for H1; `affected.py` for H1 / H2), and the H0 control and the twin beaten; for a cell without a null (surface): «lead — null not evaluated», never «candidate». Next: forward days on the owner's word.
3. **«no money at this definition»**: Δ < 0 in both years with the pooled interval below 0, or Δ ≤ the null p50 in both years. Says nothing about the idea or the neighbours.
4. **«unclear (year split)»**: Δ > 0 in one year and ≤ 0 in the other.
5. **«unclear (sees ≥ X)»**: everything else; X = the cell's measured paired half-width × 2,8 / 1,645, taken after the run.

**Profile axis P** — eight bars, each against the base's measured value, count held of 8 (B-267-style thresholds, set now): P1 monthly Sharpe ≥ 3,12; P2 перехай ≤ 61 days (49 × 1,25, В-267); P3 DD ≤ 12,0 % of the deposit (8,0 × 1,5; the strict 10,0 % = ×1,25 printed beside); P4 worst month ≥ −4,2 (2 × the base's −2,1); P5 months ≥ 0 ≥ 12 and months beating the base ≥ 9 of 16; P6 the cell without its OWN 2 best months ≥ +2,26 (the base's own); P7 Δ > 0 in ≥ 5 of 6 quarters; P8 the cut without the top 5 coins ≥ +2,19 and without the top 10 trades ≥ +1,66 (the base's own). Label: **«profile held 8 / 8»**, **«profile 6–7 / 8»**, **«profile ≤ 5 / 8»**. Model at fp 10 (reading B, F3n): P1 ✓ 3,79, P4 at the edge (−4,2), P5 ✓ 15 (the rest unknown): expected 6–8 of 8 on B; reading A at fp 10: P1 ✓ 3,18 marginal, money ≈ 0.

**A cell's label = M label + P count + reading, e.g. «unclear (year split) · profile 7 / 8 · B».** «Safe to adopt» (RULEBOOK §3: lower bound of the day-difference ≥ −$X each month, X = $5 = 1 pp a month, set now) applies only to a cell that cuts DD / worst month at a flat NET; none is expected here.
**Exposure and place (a fork, not a bar):** reading B is not a ledger number; a sleeve enters the ledger sum only under reading A or on the owner's word on a parallel-place accounting and a cap on the total exposure (money / risk: digest 18). The critic is asked for the label of record (§13 Q1).
**By vessel, independent of the labels:** «long profit up» = the far take wins line (n · Σ) against the far stops line (n · Σ) of the same cells; the price = the H0 − base line and the displacement (A).
Ranking for development: affected Δ − null p50, then the profile count; it orders the next work and cuts nothing. A part found after the look (a better share, k at the grid edge, N, the year split) is labelled «found after the look» and developed on its own prereg on days not yet seen.

## 11. Gates and analysis plan (srv, one engine at a time, lock `/data/p42-engine.lock`, `MemoryMax 40G`; PC: no compute)

| step | what | cost |
|---|---|---|
| G0-a | base `x_e25_cn` = the stored TK-1024 cell **byte for byte in all 14 windows** on the new binary; `g0_empty` (`xx=900`, no rows) ≡ base | 2 cells × 14 windows ≈ 20 s |
| G0-b | replay: `g0_f3n` (fp 50, `fz=0`, TK-1045 rows of cell 21) ≡ the stored TK-1045 `f3n` trades **byte for byte on 14 windows** (the TK-1051 binary vs `alpha-tk999.65dcbf12` on the far-part path); a diff stops the run | 14 windows ≈ 2 min |
| G0-c | readers: base A = 615 trades +3,15; F3n A +7,82 (done on stored cells, §1.2); reading B base = base | done / minutes |
| G0-d | producers: k 6 rows byte-equal to `xe_h383.csv` cell 21; k 4 touch moments = `paths_h383.json`; NATR vs the engine's own take distance on 20 setups; BTC not used | minutes |
| G0-e | maker: 20 `fz` takes on window m02 (`--keep-orders`): fill price = the limit level, fill moment = the producer's strict-through touch (± 1 print); lot-1 level offset (the e2 fill ≈ 0,2 % away) printed | minutes |
| G0-f | share: lot table on m02: far notional = fp % of each lot for both lots; ladder sizes of the main part = the base's absolute sizes; main part's last exit = the base exit on kept trades (the rare main part still open at a market take is listed: the `xx` row exits EVERY lot); **linearity: the falsifier of §2** on the engine cells of the three shares | m02 ≈ 20 s + read |
| G0-g | timing of one batch → null draws 400 or «нулевая неполная» | 1 batch |
| R1 | producers: `xx_rows53.py` (k 4 / 5 / 6 / 8 touch rows; N 20 / 25 / 30 / 40 NATR-level rows; C1 / C2 rows from TK-1045) | ≈ 15–25 min, one python process (guess from `sma_xx.py` ≈ 10 min) |
| R2 | engine: 33 cells + 2 gate cells ≈ 35 cells → 3 batches of ≤ 16 cells × 14 windows; measured TK-1045: 16 cells × 14 windows = 126 s (7–14 s per window) on the old binary | ≈ 8 min (measured scale; far-part cells slower than base: guess ×1–2) |
| R3 | N3t-S null: 400 cells = 25 batches × ≈ 126 s | ≈ 55 min (guess from R2's measured scale) |
| R4 | reading: reader A / B, `affected.py` null, `monthly45.py` / `robust36.py`, equal-risk, vessel lines, exit-type contrast per touch | minutes |
| R5 | Chronicle result entry, card, critic of the result, verifier | — |

Unit cost × count: **33 engine cells + 2 gate cells + 400 null draws ≈ 1,2–2 h of srv time, memory ≈ 0,5 GB per batch, one process at a time (queued on the lock); python ≤ 2 on the PC (reads only). Code to write ≈ 250 lines of python (`xx_rows53.py`, `readb53.py` from `disp53.py`, the null-draw producer); engine code: none.** Three stages of a rule (RULEBOOK §3): alone on the base (this grid) · + each lever (the sleeve on the L2 line `cn_s6p0_m2`, the entry levers of TK-1044 / TK-1048: NOT here, combinations are trials counted when opened) · × combinations.

## 12. Forward cells (frozen now, run on the owner's word, В-185)

D0 = the day after the registration of the prereg, and never before **14.12.2026**; days 11–12.12.2026 stay reserved for PS-1384 and are not read; days 14.11–10.12.2026 are used up. Forward = the same frozen 33 cells + the base, same binary, same producers (`xx_rows53.py` on the days ≥ D0, ticks from the daily timer `p42-daily-day` TK-1047, funding rows of TK-1049) on a window starting at D0. Reading rule written now: no money label before **≥ 20 take-fired far parts of the headline H1** (k 6: ≈ 6,6 a month → ≈ 3 months; k 4 ≈ 13,5 a month → ≈ 1,5 months); until then the forward line is counts and signs only (far parts opened, taken, stopped, Δ by month in readings A and B) and carries the label «forward: n touches». A forward month is one observation; the forward never cancels or crowns a seen-only label.

## 13. Weak points of this protocol; questions for the critic

1. **Seen only, two years, one regime split.** The model says B is positive in 2026 (+2,37 at fp 10) and ≤ 0 in 2025 (−0,29): the same shape as TK-1045 stage M (S 6: +1,72 / +3,43 in 2025, −7,99 / −8,63 in 2026 for H1 − H2). Two observations of one regime; nothing here can be forward.
2. **The place accounting decides the money (§1.2): A ≈ 0 at fp 10 (occupancy price +1,10 pp a month, share-independent), B ≈ +1,5.** B is a model of a parallel sleeve with extra exposure (≤ 3 far parts at once), not the ledger of В-274; the cap on total exposure is the owner's number, not named. The protocol prints both and decides neither.
3. **The headline k 6 is not the maximum of the far-part's raw return (§1.1: monotone falling in k, 2025 at or under H0 at k ≥ 6); the grid edge k 4 may not be the optimum.** The best cell of the grid is a direction, never the winner; the edge cell goes to «found after the look» development (k 3 / 2).
4. **Maker fills are a model:** a resting limit filled «strictly through» has no queue position and no adverse-selection cost beyond the fill itself; lot 1's level differs from lot 0's by the e2 offset; the K family's level is NATR-scaled (a different take from the fixed-% S cell, hence the twin T, at share 10 only: the exit-type contrast at the other shares is assumed linear).
5. **Share is a scale, not an axis of information** (model, tested at G0-f): the grid's 33 cells carry ≈ 15 distinct pieces of information; Holm / DSR use 33 / 97 conservatively.
6. **The far stop and the structure are frozen from TK-1045** (6 %, no return exit, 24 h cap); 54 % of far parts stop at 6 %; far stop 3–4 %, a partial take, the 24 h cap and the engine's market-exit slip are development steps, not here. Raw MFE / MAE counts are before fees, funding and engine fills.
7. **Vessel lines on merged rows:** the trade row carries the far part's exit kind; the lines are therefore split by the paired net and by the far kind (§6); `max stops in a row` on the merged kind overstates stops.
8. **Which setups the engine refuses:** the far part holds its COIN inside the engine (31–43 rows lost in the stored cells, base net +0,31…+0,63 pp a month, share-independent): printed as `lost`, part of both readings.
9. The profile bars are the base's measured values × the standard factors (В-267 ×1,25 for перехай, ×1,5 DD, ×2 worst month): the factors for DD and worst month are ours (guess), set before the run, not tuned; a sleeve adds variance by construction.
10. Hot path untouched (no `src/` change); the PGO line of RULEBOOK §3 is breached as in TK-1045.

**Questions for the critic (open forks, answer in the record):**
- **Q1 (place):** is the label of record reading A (ledger, В-274) or B (a sleeve beside the main trades, В-233 «p — сколько угодно»)? Draft: both printed, labels read on each, a sleeve enters the ledger only under A or on the owner's word.
- **Q2 (object):** the headline is the take, not his SMA20 rule (kept as C1): is that a fair reading of «hold the last part on the SMA20» after TK-1045, or does it replace his idea by ours and must be said to the owner?
- **Q3 (K vs S):** N = 5 k with a twin at share 10 only — enough to isolate the exit type, or the twin at every share?
- **Q4 (null):** N3t-S for H1 only + `affected.py` for H1 / H2; are the 400 draws at fp 10 the right null for a take (random exit time of the same touched set), given the bar sees ≥ ≈ 1,9 pp?
- **Q5 (bars):** the P1–P8 thresholds (×1,25 / ×1,5 / ×2) — acceptable as written?

## 14. Development paths (before any result; what the first table can open)

- **What part works already (stored cells, TK-1045):** the held far part with a take: F3n / F2n positive in both years under A on every like-for-like cut, 5 of 6 quarters, 94 coins; the sleeve model under B: Sharpe 3,8 at fp 10. The measurement path costs no engine code (`fp fz fzf fzs fzt`, `xx`).
- **Next, in this order:** (a) k 3 / 2 at the grid edge if the monotone raw return of §1.1 holds in the engine; (b) far stop 3–4 % (the stop is 54 % of far parts: the MAE tail is capped at 6 % but pays the most often); (c) partial take at the touch + trail on the rest (F2n-like at the share); (d) the sleeve only inside a market-wide dump (many coins at once; also where H-407 lives); (e) a cap on concurrent far parts (max 3 seen) as the exposure control of reading B; (f) `fpl 2` (far part on lot 2 only) as another sleeve construction; (g) the faithful in-engine SMA switch only if C1 − C2 turns positive at the share; (h) the 24 h cap → 72 h; (i) the sleeve on the L2 line and under the entry levers (TK-1044 / TK-1048): combinations counted when opened; (j) the maker take in % of the fill (a new key, ≈ 50 lines of Rust) if K ≥ S on the per-touch contrast.
- **Outsiders kept alive:** F2n / F3n / F1n at fp 50 (stored), H0 at every share, C1 / C2, the surface cells; no reading here closes any of them.

## 15. Deviations

None yet (draft). Deviations from the brief, written now: (1) the headline object is the take (F3n) with his SMA20 rule as a control, §0; (2) a reading B (place not held) is added beside the TK-1045 reading A — the brief's «base = TK-1045 control» is kept (A is the TK-1045 reading), B is new and is a model; (3) trials 33, not the 24 of the bare share × k × exit grid (+ H0 3, twin 4, C 2).
