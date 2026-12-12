# П-42 research inventory — 12.12.2026 (TK-1021)

Owner 12.12 (verbatim): «Мне кажется, что для того, чтобы с чего-то начать, нужно провести ревизию того, что у нас вообще есть.»
Rules of this page: one item = one count + one source of truth; every number is quoted from the source named (nothing re-run or recomputed; arithmetic over stored numbers is marked «arith»); labels: measured = read from the source on 12.12, stored = a number in a Chronicle entry / card as written there. Chronicle read live (`python tools/chron.py`), srv read with `ls` / `df` only (no `find` / `du`).

## 0. Totals

| asset | count | source of truth |
|---|---|---|
| Engine keys (`Params::set`) | 250 in 6 sections: exit 103 · signal and filters 60 · entry 51 · level 20 · portfolio 15 · costs 1 | `src/breakout/keys.tsv`, `alpha breakout keys --json` |
| Engine code | `src/breakout/tick/` 22 files, 9 723 lines; `src/breakout/` two levels 59 766 lines (incl. tests) | `src/breakout/tick/`, `docs/ARCHITECTURE.md` |
| Key presets | 6 (anchors L-334 long / short, V0nt, v1-own x2, funnel) — the current base is NOT among them | `src/breakout/presets.json` |
| Chronicle | 939 entries (775 П-42 in 222 tasks; ≥ 100 flagged «исправлена»), 73 protocols, 1 372 sections (1 104 pre-registered), 16 664 metric rows, 2 115 338 stored backtest cells, 7 634 links | `chron.py stats` / `list --project П-42` |
| П-42 entries by verdict | works 25 · does not work 103 · unclear 86 · descriptive 191 · unrated 369 (prereg, amendments) — the counts include entries a later entry corrected | `chron.py list --project П-42 -n 2000` |
| Hypothesis bank | 373 rows (P-42 era 168; pre-P-42 205) | `chron.py hyp list` |
| Feature map (the «121-sign map») | 121 rows / 178 items | §2.6, `kb/task/TK-974/` |
| Owner decisions / task cards | 477 / 383 | `kb/decision/`, `kb/task/` (`kb.py find`) |
| Critic / verifier records · frozen findings | 68 · 130 | `docs/research/reviews/`, `docs/findings/` |
| Reusable-or-one-off scripts | tools/p42 356 entries (73 top-level, 283 `tk*`); 18 test files + 39 in `tests/` | §5 |
| srv data for П-42 | §4; disk 394 G, 337 G used, 42 G free (90 %), measured 12.12 | `kb/machine/srv.md`, `df` |

## 1. Strategy

### 1.1 The engine (`alpha breakout tick`, `src/breakout/tick/`)

One entry: the hourly level of a coin (pivots) is broken → short (long side exists in the engine, the research line is SHORT) → two lots, take ladder, trail, return exit, hard stop → portfolio gates. Run = key line `key=value …` per variant; the frozen block graph decides which blocks exist. 250 keys by family (state in the base = key line + graph 0221, read 12.12):

| family (keys) | ON in the base | OFF in the base (built, available) |
|---|---|---|
| Level (20) | pivots tf 30 min, k 2, d 0,8 %, 2 bounces, tau 0,2 %; nearest-pivot price `lm`, stab `lz`, pierce `pp`, integrity `li`, `lr` (graph) | other level sources `lx` (week / sloped line), dead pivot `kd`, pierce kill `pk` |
| Signal and filters (60) | NATR ≥ 0,4 %, 1 h turnover ≥ 0,6 M$, 24 h ≥ 20 M$, `nc24` ≥ 190 000 prints, freshness `fw` 30 / `fx` 240 min, false-break ban, feature filter `fa=h3n fo=hi fv=0,5 fu=1` (night skip + hot coin) | consolidation / touch `fm fc ft fq`, sharp approach `ra`, weak-break cascade `kc…wm`, squeeze `nq`, re-break `sw*`, RV cap `vx`, hour window `hr hw` |
| Entry (51) | zone `e` 0,30 % (0,25 % in the «+e» lines), second lot `e2` 0,05 % × `w2` 50 %, tape entry `ew 5`, delay `lat` 4 ms | entry ladders `gk lq`, limit entry `mk e1t`, confirmation `ek`, `xb`, external times `xe x2*`, sloped line `j*`, first-lot place `pl` |
| Exit (103) | hard stop `s` 2,5 %, 8 takes 1,0…5,0 (50 % of the lot), breakeven after take, trail `a 2 rr 2`, return exit `rf 0,2 rk 1`, exit delay `latx` 4 ms, slip 1 bp | time exit `tt`, far part of the lot `fp fz*` (far take), stuck exit `sk` (TK-999), `nx`, `s1`, `l2s`, volatility stops `v*`, situational stop `sx`, round-number targets `rnt rns` |
| Portfolio (15) | `p` 3 per side, busy flag, coin pause `c` 5 min, `m 3 mm 60`, common pause `s_glob 4 w 10 ww 60` | re-entries `reentry zn sre srm`, candidate priority `pr pw` |
| Costs (1) | `slip` 1 bp; the fee is constants in `src/breakout/costs.rs`: maker 1,4 / taker 3,5 bps per leg minus a 10 % rebate (= VIP 3, В-63 / В-269) | — |

Engine vs the owner's cards (TK-1011 read, TK-1014 verdicts): В-195 / В-196 «near-level / touch» keys exist, base runs them off (engine right); В-233 base has `c 5`, common pause on, `p 3` — `c 3` + pause off was run on the count by TK-1016 and changes 0 of 422 trades (L-939); `fx` 240 vs card 300 (engine right, В-254 freeze); В-262 forward switch gate is no engine rule.

### 1.2 The current base (chain В-254 → В-255 → В-256 → В-257, registry В-259)

- Definition: R2 keys (L-567, graph 0221 `/data/p42-review/fx300rk-jw33-0221/graph.json`, srv only) + `nc24 190000` (В-254, 03.12) + stop 2,5 % per lot (В-255, 04.12) + night skip 00:00–03:59 GMT+4 (В-256, 05.12) + hot-coin skip (В-257, 05.12). Key line (= cell `c5n` / `f190c`): `tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5 fa=h3n fo=hi fv=0.5 fu=1` (`tools/p42/tk885/variants-f190c.txt`). K0 = without night and hot skips, K0N = + night skip, K5 = + hot skip, K5N = both.
- **L-757 (TK-903, fixed data, stored): K5N, 01.01–04.12.2026, 500 $ margin, lev 5, p = 3 — перехай 39 d (12.06–21.07 per TK-903), DD 120,8 $ (24,2 % of 500 $), 334 trades, Σ +1 014,5 $ (arith +202,9 % of 500 $), Sharpe 3,45; A1 +568,0 / A2 +446,5.** Same line K0N 406 trades, +724,4 $, DD 129,4, gap 68 d (L-736 re-run, in L-757). L-757 states no WR, no stops / small-minuses / wins split and no fee line (the engine's constants apply: maker 1,4 / taker 3,5 bps − 10 % rebate; net = gross − fees + funding, TK-903).
- Later form used since 10.12 (В-274 position = deposit, no leverage; cells `x_e25_cn` = K0N + e 0,25, `k5n_e25` = K5N + e 0,25; 16 windows y08…y12, m01…m06, wa wb wc n1, fwd = 16 months; store `/data/tk985/p3/run`): month % 3,15 / 3,85 (K0N + e / K5N + e), 42 / 32 stops, DD 8,0 / 5,5 %, перехай 49 / 41 d (TK-999 / VESSELS §5). Two base tables exist (L-757 in $ at lev 5, VESSELS lines in % of deposit); no single table carries both.
- Unseen 27 days 14.11–10.12.2026 (used up once read, TK-1000): base K0N + e −5,36 % of deposit (24 trades: 4 stops −6,35 · 12 small minuses −1,36 · 8 wins +2,35).

## 2. Levers and variants tried (verdict · measured · source)

Chronicle: 222 tasks; the entries below are the ones that carry a lever verdict. Labels: works / partial (net > 0 but a check fails or one year) / does not / untested.

### 2.1 In the base (adopted)

| lever | verdict | measured (stored) | source |
|---|---|---|---|
| R2 level rules (H-207) | works | unseen 01.01–24.09.2026 Σ +164,89 $, 9 of 9 months (L-565); R1 only at the edge, +38,10 $ (L-566) | L-565, TK-793 |
| nc24 ≥ 190 000 (H-208) | works | K0N ΔΣ 2025 +620,6 / 2026 +137,4 $ (L-779); map +621 / +106 $ on 380 / 121 trades, 10 of 12 / 6 of 11 months + | L-779, TK-921, В-254 |
| Night skip (H-210) | works | K0 +205 / +57 $ on 52 / 36 trades (map ИП); 2025 out of sample | L-733, L-734, TK-884 |
| Stop 2,5 % vs 4 % (H-209) | partial (safety, not money) | lev-3 model +519 $ vs +689 $; worst stop −7,7 % vs −12,2 % of margin | В-255, TK-860 |
| Hot-coin skip `fu` (H-212) | partial | K5 on K0N ΔΣ A1 / A2 +113,3 / +176,7 $ (L-757); map: 2025 −464 $ (106 trades, 4 of 12 months +), 2026 +179 $ = false plus; bank «не ясно»; В-262 forward gate open | L-719, L-737, TK-974 |
| e 0,25 (H-214, in the «+e» lines) | partial | 17 of 54 stops cut for 7,8 % of trades, plateau e 0,22–0,28, both years; 2025 $ = November +312 $, without it −16 $ (L-843) | L-720, L-842, L-843 |

### 2.2 Ledger of measured levers with net > 0 in both years (VESSELS §5; seen data, sizes not proofs)

| lever | pp a month, 4 periods (K0N + e 2025 / 2026 · K5N + e 2025 / 2026) | paid by | verdict |
|---|---|---|---|
| far take (stored cells, all trades; engine keys `fp fz*`) | +1,38 / +0,16 / +0,64 / +0,39 | fewer wins taken | partial (plus, not a verdict) |
| insurance stop 4 % / 10 % instead of 2,5 % | +0,7 … +1,1 in 4 of 4 | tail: 3–5 trades a period at −5 … −10 % | partial |
| both | +2,30 / +1,34 / +1,36 / +1,39 | both prices | partial; engine run TK-999: with far take +2,43 · +0,42 · +1,33 · +0,16 pp over the base |

### 2.3 Size levers (В-259 registry; K5N 334 trades +1 014,5 $; ΔΣ A1 / A2 in $ at lev 5; matrix `kb/task/TK-903/data/matrix-new.md`)

| lever | ΔΣ A1 / A2 | verdict | note |
|---|---|---|---|
| S1 3-day rise ×1,5 (H-295) | +152,1 / +98,0 | partial | by construction in 2025 (excess over random +5,2 / +67,1 $, P 0,47 / 0,20); map ЛП; real in 2026 only |
| w2 30 (lot-2 share 30 %, H-220) | +47,0 / +65,7 | partial | A1 DD rule fails on one restored stop; flips in 2025; map ЛП |
| R30 repeat coin ×1,5 (H-296) | +85,2 / +145,1 | does not (as standalone) | dropped by TK-922; map ЛП |
| L3 = S1 + w2 30 + R30 | +210,7 / +317,1 | does not («фрейминг») | A1 DD 233,1 |
| S1 ∪ R30 (H-298) | PS-1196 pooled pass | partial (unclear) | 2025 not separable from random (P 0,21 / 0,12); map ИО |
| OI skip O1 (H-299) · ×1,5 O2 (H-300) · both O3 | +11,1 / +99,5 · +188,8 / +230,2 · +199,9 / +329,7 | partial | map ЛП (H-299 2025 −382 $, H-300 2025 −23 $); O3 pass seen at prereg time |
| size score (H-301) | +103,6 / +196,1 (neutral) | does not | ladder broken; map ЛП |
| repeat coin after a stop ×1,5 (H-306) | K5N +116 / +68 $ (90 d) | untested (candidate) | 2026 n 14–19; forward only |

### 2.4 Counted since 10.12 (event-driven / exit / book lines; seen data unless stated; numbers in the Chronicle entry)

| thesis (task, entry) | verdict | measured |
|---|---|---|
| Wall money labels (TK-977, L-885 / L-886) | does not (true−) | eaters / bounce by market lose at every hold, both years |
| Wall eat model as K5N skip (TK-956, L-865 / L-878) | partial: ranks eats (AUC 0,95–0,97), skip does not | step 2 «не работает» |
| Taker / limit entry on the burst or approach (TK-979, L-887…L-897) | does not / unclear | lead limit 4 ms +11,0 bps best of 95; not decidable |
| Liquidations as a lever of our trade (TK-985, L-900 / L-909; also L-796) | does not | touches 11 of 616 trades, ≤ 0,3 pp; exit at cluster end −0,71 / −0,42 pp always-fires |
| Capitulation stop + 1 re-entry (TK-991, L-912) | does not | −0,47 … −0,87 pp a month; 42 of 42 stops never touched the level |
| Re-entry after the return exit (TK-992, L-916 / L-917) | does not | 5 eligible of 454 / 382, bound 0,14 pp; second-break entry −3,1 pp |
| Book in the seconds after our fill (TK-996, L-921 / L-925) | does not | Def A −0,41, Def B −0,23 pp a month; price alone −1,90 |
| Stalled-trade exit under a wide stop (TK-998, L-919) | does not | 0 of 18 cells in 4 of 4; tail insurance costs |
| Stuck-short exit on a busy coin (TK-999, L-927 / L-928) | partial | money ≈ 0 against the same stop (0 of 24 cells); shape: DD 8,0 → 4,2 %, перехай 49 → 34 d |
| Chatter clause of the stuck exit (TK-1002, L-932 / L-934) | does not | 24 of 24 cells negative before RIVERUSDT; insurance not decidable |
| «Short breakouts earn when the market falls» (TK-1001, L-931) | does not | not supported; month spread luck-sized |
| Coin pools at the entry (TK-1003, L-936 / L-937) | does not (5 pre-registered pools lose against trading everything; «no pool works» withdrawn) | numbers `kb/task/TK-1003/data/summary.md`; three leads left (H-371 / 372 / 373, §3) |
| Portfolio gates c 3, common pause off (TK-1016, L-939) | does not (changes nothing) | 0 of 422 trades differ |
| Approach to 14 / 30-day extremes (TK-975, L-866 / L-876) | separate line, not an engine lever: a fixed cell holds on untouched 2025 bars (L-876); the I-01 approach leg, 7 200 cells, net < 0 at VIP 0 (L-866) | unclear |

### 2.5 The 121-sign map — where it lives and what is in it

- Lives in: Chronicle DB tables `fmap` (121 rows → 178 items) and `fmap_month` (4 004 rows), CLI `python tools/chron.py map list | show H-NNN | runs`; flat files `kb/task/TK-974/map.md`, `map.jsonl`, `payload.json`; card `kb/task/TK-974.md` (load 3 after the Fable critic, 09.12 23:20). The site `/chron/f/` is gone (TK-1019). The map is NOT refreshed for TK-975 … TK-1016.
- Cells (main rows): true plus 3 · false plus 13 · true minus 22 · false minus 0 · untested 83 (arith 121). Cell rule: source verdict first (critic) then bank status read against stored trades.
- True plus 3: nc24 (H-208, +621 / +106 $ K0N; above random both years), night skip (H-210, +205 / +57 $), e 0,25 (H-214, stops line only).
- False plus 13: overheated skip H-212, lot-2 40–80 % H-219, lot-2 30 % H-220, lot-2 stop H-227, ETH skip H-250, previous-day low H-283, meta-label skip H-287, S1 H-295, repeat coin H-296, OI skip H-299, OI ×1,5 H-300, size score H-301, premium H-302.
- True minus 22: H-213 calm-market overheated, H-216 entry ladder, H-230 no-progress exit, H-231 level-not-touched exit (−216 / −52 $), H-233 wider take on futures-only (+54 / −25), H-240 cut small losses (+81 / +88), H-243 taker-sell burst entry, H-244 quiet coin, H-245 turnover pool, H-248 quiet coin N1 (−341 $), H-259 young coins (+92 / −144), H-288 outcome model, H-289 wall block, H-291 enter 2 s before the eat (+214 / −190), H-292 eat-model lot 2 (+115 / +368), H-293 park robot, H-294 stop-coming exit (−293 / −36), H-298 S1 ∪ R30, H-307 stop-list, H-309 liquidation cascade, H-310 short-liquidation exit, H-328 spot pierce.
- Untested 83: 68 «no stored trades» (old engine / old universe / static tape / list-level / never run / the base itself), 15 one-year or old-data rows; bank status of the 83 — 53 «не работает», 26 «не ясно», 3 «работает», 1 кандидат; by class: exit 19, coin pool 12, entry 9, signal 9, lever 9, wall 7, filter 6, approach 3, regime 3, method 2, portfolio 2, ML 1, sizing 1.
- Above a same-size random null in both years: nc24 (+669 / +261 $), night skip (+250 / +116 $); only far take lifts weak months (stops +189 / +164 a year).

## 3. Hypothesis bank (`chron.py hyp list`)

P-42 era 168 rows by status: works 5 (H-207…H-211 = the base parts) · candidate 2 (H-214, H-306) · unclear 41 · does not 76 · new 6 · postponed 34 · dropped 2 · superseded 2. By class: exit 27, lever 23, filter 18, signal 18, coin pool 18, entry 15, wall 11, ML 8, regime 7, method 5, sizing 5, none 5, approach 4, portfolio 3, labels 1. Pre-P-42 (Bybit densities 167, pumps 23, DEX→CEX 14, 1 unlabeled): 205 rows, 20 of them «кандидат» never run on half B.
- Untested = new 6 + postponed 34 = 40 (P-42). **The bank has no «ceiling» field** (1 row mentions the word, H-372); the VESSELS § 2 counted ceiling lives only in a task's pre-registration (e.g. PS-1372), so «highest ceiling» cannot be read from the bank. Stored sizes: H-373 hourly fall > 3,3 % skip +0,42 / +0,34 pp (best of 78 kinds, scan luck 16–47 of 100); H-372 level below skip +1,41 / −0,13 pp (money only in 2025); H-371 coins that moved ≥ 35 % in 24 h: as a pool −1,03 / −0,50 pp (TK-1003) yet still status «new»; H-206, H-365, H-366: no number.
- Postponed 34 by class: ML 5, lever 5, filter 5, signal 5, regime 4, coin pool 2, wall 2, method 2, exit 1, entry 1, sizing 1, none 1 (H-329…H-362: LambdaRank ranking, squeeze thermometer, funding clock, weekend, volume shelf, listing waves, OI built over the level life, positioning ratios, SOL shorts H-370 postponed by the owner).

## 4. Data on srv (read 12.12 by `ls` / `df`; sizes from the TK-986 audit)

| what | period | path | size / count |
|---|---|---|---|
| Tick store 2026 (Binance USD-M aggTrades, `.tk` v2, ms) | 12.12.2025 → 10.12.2026 (BTC 364 day files); tape from D-1 files | `/data/p42-tk599/tick-store/<SYM>/<SYM>-<day>.tk` (proven: no re-verify) | 592 entries; whole store 83,0 GB, 28,55 G rows, 262 137 coin-days, c539 244 698 = 99,984 % of own span, 1 hole (39 d) |
| Tick store 2025 (`$P42_TICKS25`) | 28.06.2025 → 31.12.2025 (BTC 187 files) | `/data/tk904/w/ticks/<SYM>/` | 571 coin dirs; 10 664 coin-days are reachable from both roots |
| Raw aggTrades zips (download roots) | 2026-07/09 → 11 | `/data/aggtrades/binance`, `/data/p42-past/aggtrades` | 460 / 458 coin dirs (partly stubs, `kb/runbook/srv-offload.md`) |
| Spot tape | 28.06.2025 → 05.12.2026 (BTC) | `/data/spot/tick-store/<SYM>/` | 418 coin dirs, 19,74 GB, 6,318 G rows; 377 of 539 coins have a pair |
| Minute bars + funding (engine cache) | 06.12 build | `/data/bars/m42/<SYM>.m42` (+ `/data/bars/ref`) | 639 files (TK-899); `breakout convert` |
| Public 1-m klines / premium index | to 11.2026 (partial) | `/data/klines/binance` (458 dirs), `/data/p42-premium/<SYM>` | stale; premium zips seen for 2026-09-30 |
| Liquidation prints (CryptoHFTData vendor, hour parquet) | 28.06.2025 05h → 10.12.2026 19h | `/data/liq-vendor/all` (copies `/data/tk931/liq/all`, `/data/tk985/s1b/liq/all`) | 10 047 entries on disk (`ls`); vendor listing has objects in 12 618 of 12 641 hours, 23 zero + 49 dead hours (TK-986); ≈ 2,6 k hours not under this path (arith 12 618 − 10 047, not checked); compact print table NOT built |
| Open interest 5-min (vendor / public) | period not listed (TK-894 table) | `/data/tk894/oi` | 397 entries; vendor / public OI is «in no store» (TK-986 §0.2) |
| Order book L2 | vendor replay only (full book 4,1–12,9 TB, not stored) | per-event extractors; paper-bot best bid / ask ±60 s: `/data/book-keep/<day>` | 8 entries 05–10.12 (stopped with the collector) |
| Stored engine runs (trades per cell) | 16 windows y08…y12, m01…m06, wa wb wc n1, fwd | `/data/tk985/p3/run`, `/data/tk918`, `/data/tk847`, `/data/p42-review` (140 dirs) | the cell store in the Chronicle DB: 2 115 338 cells (`chron.py cells-count`, old window 01.07–13.11) |
| Chronicle DB | 14.11 → 12.12 | `/data/chron/chron.sqlite` | 9,5 GB (`db_bytes` 9 534 230 528) |
| Collectors | `collect-binance` inactive (stopped 09.12); `/data/collect` 15 dirs = other exchanges, G-022 on hold | `kb/runbook/collectors-rust.md` | not a P-42 input now |

History starts 28.06.2025 (В-266, no book before). Universe c539 lacks 85 delisted coins (12–16 % of coin-days 07–11.2025). Funding rides in `.m42` (and `/data/tk946/fund` per H-349, not listed). Regime keys in every table: liquidation print regime 14.04.2026 03:32 UTC, L2 window 100 → 50 → 25 ms. Fit of each feed for event rules: `docs/findings/event-data-fitness-2026-12-11.md` §0.

## 5. Tools

| kind | what | where |
|---|---|---|
| Run | `alpha breakout tick --cache … --trades … --variants <cells> --out … --symbols … --tick-store /data/p42-tk599/tick-store` with `P42_T0 P42_SIDES=short`; one engine at a time (`/data/p42-engine.lock`); unit `systemd-run -p MemoryMax=40G`; gate = byte-equal `off` cells against the stored run | templates `tools/p42/tk999/run.sh` (latest), `tk918/run.sh`, `tk847/run.sh`; loop `tools/p42/review_loop.sh`; `docs/COMMANDS.md` |
| Reusable P-42 modules | `lib.py` (day series, block bootstrap, Holm; 10 task dirs import it), `affected.py` (affected-setup null, RULEBOOK §3), `bars42.py` (8), `cells.py`, `cellset.py`, `fill_px.py`, `position.py`, `engine_keys.py`, `funnel_keys.py`, `report.py` / `report_tick.py`, `eq_block.py` / `eq_config.py` (page :8090) | `tools/p42/*.py` (73 top-level entries) |
| Event layer | `ev_tape.py`, `ev_read.py`, `ev_cf.py`, `ev_rules.py`, `ev_twin.py` (per-trade 1-s tape + liquidations + BTC; imported by 10 task dirs) | `tools/p42/tk985/` |
| Chronicle / cards | `chron.py` (add, psec, hyp, map, cells-lookup, metrics, check), `kb.py` (find, show, check) | `tools/` |
| One-off | `tk*` 283 entries (123 dirs with 959 files + 160 files): per-task cells, run.sh, report, critic reads; examples `tk847`, `tk918`, `tk985` (32 files), `tk986` (42), `tk999`, `tk1003`, `tk1016` | `tools/p42/tkNNN/` |
| Not П-42 | `tools/analyze` (P-12 / P-17 era), `tools/compute` (calc era, PGO build `build-pgo.sh` is calc-era), `arb_stats`, `collector*`, `p40*` | `tools/` |

## 6. Gaps (named, never run or never closed)

| gap | state | source |
|---|---|---|
| Owner decisions asked, no answer: size 1,5× on wide coins (= leverage, В-274); В-273 rewrite; docs inventory; new `!forceOrder@arr` recorder (second source of prints) | open | `docs/plan/coord-handoff.md` Open 1 |
| Pools by the setup's own stats at entry (level age, touches, approach) | untried | handoff Open 2 |
| Forward read of the leads H-372 / H-373 (and H-371) | not started; leads found on these data | handoff Open 2, bank |
| «Do not buy back while a liquidation cluster runs»; time exit (cell inert twice); far take alone | named, untested | handoff Open 3, VESSELS §5 |
| Wall against no wall with an interval; wall at our own fill; far take on busy-coin trades; buy-wall skip (+0,40 pp, cut chosen after the look) | VESSELS «not counted yet / lead»; TK-997 later counted the wall at the fill as a lead, the list is not updated | VESSELS §5, L-918 / L-922 |
| 83 untested rows of the map (68 with no stored trades) need engine cells on K5N + e both years; TK-974 «Дальше» question never answered; map not refreshed after TK-975 … TK-1016 | open | `kb/task/TK-974.md` |
| Bank rows without a counted ceiling: 40 untested (6 new + 34 postponed); no ceiling field | open | §3 |
| Forward tracking: paper bot / timer paused (TK-962 note), collector stopped 09.12, the 27 unseen days are used up (TK-1000); H-214, H-306 wait on forward days | open | `kb/task/TK-1000.md`, bank |
| The frozen base is not in the repo as a preset (graph 0221 lives on srv only; offer in TK-1014 not done) | open | `kb/task/TK-1014.md` |
| Two base tables, no fee line in L-757, no WR / stops split there; hot-coin skip in the base is a false plus on 2025 in the map and В-262 forward gate has no engine rule | open | L-757, TK-974, TK-1011 |
| Data: compact print table, OI table with `known_at`, 1-m mark / index tables (≈ 3–4 GB) not built; second source for prints is the owner's decision; L2 in stress hours is lost for good; disk 90 % | open | TK-986 §0.3 |
| Registry drift: H-371 «new» though counted as a pool (TK-1003); ≥ 100 Chronicle entries corrected by later entries (verdict counts include them); `chron.py check` baseline 22 problems (handoff) | open | bank, Chronicle |
