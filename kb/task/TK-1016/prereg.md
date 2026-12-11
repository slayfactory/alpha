# TK-1016 — the owner's portfolio orders (В-233: c = 3, common pause off) against the В-254 base: rules written BEFORE any engine run of the cells (12.12.2026)

Owner 29.11.2026 (В-233, verbatim): «c - паузу можно поменьше поставить если сетап сохраняется, типа 3 минуты» · «s glob - выключаем пока что» · «p- сколько угодно пока делаем». Owner 02.12 (В-243): «я думаю что пока не важно сколько держать максимум». Owner 03.12 (В-254): «окончательно замораживаем эту щтуку делаем ее базой». Owner 12.12: «Тебе нужно все починить и структурировать и донаписать.»

Thesis under test (coordinator, TK-1014 Next): the base frozen by В-254 (graph 0221 + R2 keys of L-567 + `nc24 = 190000`) runs the engine defaults `c = 5` and the common pause `s_glob 4 / w 10 / ww 60` against the owner's explicit order; the common pause cuts trades inside market-wide cascades of stops; with it off those trades return and their sign is the question.

## Row of VESSELS § 2

| field | content |
|---|---|
| vessel | trade count (wins n, small minuses n) and stops n, through the two gates of the portfolio that refuse a signal: the coin cooldown `c` and the common pause `s_glob` |
| reason | the common pause refuses every signal for 60 min after 4 hard stops inside 10 min (a market-wide move); payer = the short taken inside that cascade: if those trades are net positive the pause costs money, if negative it saves stops — the sign is the question. The cooldown refuses a coin's next signal for `c` min after its last trade |
| size of the move | counted below: 0 refused signals → 0 trades → 0 pp a month in every stored run; the cells measure it again on the engine |
| ceiling (COUNTED before this text, `kb/task/TK-1016/data/ceiling.txt`, `tools/p42/tk1016/ceiling.py`, no run) | never-errs ceiling = every refused signal becomes a winning trade: refused by `c` / coin pause 0, by the common pause 0, in 30 cell-windows of the TK-847 base (10 windows, 01.01–24.11.2026, stop 4 %) and 897 cell-windows of TK-918 (K0 / K0N / K5N + 36 far-take cells, 22 history windows + forward, stop 2,5 %); the deepest cluster of hard stops inside any 10 minutes: 1 (TK-847 base, 22 stops), 2 (K0 / K0N / K5N, 115 / 98 / 76 stops), 3 (far-take cells) — the pause needs 4. Ceiling 0 pp a month, below the 0,2 pp line of RULEBOOK §1 |
| opposite direction | the same gates pushed the other way (stricter): control cells `ctl_c120` (`c = 120`) and `ctl_sg1` (`s_glob = 1 ww = 240`), counted in the same pass |
| data | the engine's own signal stream and fills on Binance aggTrades ticks (the refusal counters `rej` of `meta.json` and the exit times of hard stops see the object); no proxy |

Why the run is made although the ceiling is below the line: the order is the owner's explicit word, a byte comparison on the engine is the proof (a count of stored refusals cannot show that the keys act), it costs ≈ 8 min of engine time (below), and the two control cells show the keys are live. The critic may rule the count sufficient (RULEBOOK §1) — then cells 2–4 are not run and the card closes on the count; this text stays.

What was seen before this text: the counts above (stored `meta.json` / `short-trades.csv` of TK-847 and TK-918: refusals by gate, deepest stop cluster), the published base numbers of В-254 recomputed from the stored TK-847 files (422 trades, +229,15 $ at ×1, 17 stops −183,75 $, 01.01–24.11.2026). NOT seen: any trade of any cell below, any cell's refusal counter.

## His words in two columns

| his word (verbatim) | our definition | decides? |
|---|---|---|
| «c - паузу можно поменьше поставить если сетап сохраняется, типа 3 минуты» | key `c` = 3 (minutes the coin refuses a new signal after its last trade; base 5). «если сетап сохраняется» has no test in the engine and is NOT coded; a level a trade used is spent (`reentry = 0`), so `c` only touches OTHER levels of the same coin | the cell value |
| «s glob - выключаем пока что» | `s_glob = 1000000` (the common pause never starts; engine `tick/run.rs:433`, TK-761 verifier) | the cell value |
| «p- сколько угодно пока делаем» (В-233), later «я думаю что пока не важно сколько держать максимум» (В-243) | `p = 3` stays in every cell (he is indifferent); `p = 1` is the reference column. Not a lever here: on the base `p = 3` refuses 0 signals (cap 0) | no |
| «окончательно замораживаем эту щтуку делаем ее базой» (В-254) | the base object: graph `/data/p42-review/fx300rk-jw33-0221/graph.json` + `tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000`, engine defaults for the rest (stop 4 %, `c=5 m=3 mm=60 s_glob=4 w=10 ww=60 p=3 busy=1`). A freeze covers what he did not order otherwise (TK-1014) | the base cell |

## Cells (`tools/p42/tk1016/cells.txt`, keys on top of the base line; both runs read the same file)

| id | added keys | role |
|---|---|---|
| `base` | — | the base, the reference of every delta |
| `c3` | `c=3` | his order for `c`, alone |
| `sgoff` | `s_glob=1000000` | his order for the common pause, alone |
| `both` | `c=3 s_glob=1000000` | both orders |
| `base_p1` `c3_p1` `sgoff_p1` `both_p1` | the same + `p=1` | the p = 1 column (RULEBOOK §5), reference, not trials |
| `ctl_c120` | `c=120` | control, stricter: the key acts if its `coin_pause` counter > 0 and trades are refused |
| `ctl_sg1` | `s_glob=1 ww=240` | control, stricter: every hard stop opens a 4 h common pause; acts if `global_pause` > 0 |
| `c0` | `s=2.5` | gate cell only (= TK-918 `c0` line 1 of its cells.txt, byte-checked), not read |

Trial budget: 3 trials (`c3`, `sgoff`, `both`) read on two input sets (replication, not new trials); p = 1 cells, controls and the gate cell are not trials; the earlier probe of the same keys, TK-761 run a (`c=3 s_glob=1000000 p=100000`, D30 / SEL / N1), is the 4th line of the counter. No discarded variant, no chat sketch. No Holm: the comparison is exact equality of trade sets, not a test statistic.

## Data, fee, fill, window, units

- Fee: Bybit VIP 3 futures, maker 1,4 / taker 3,5 bps per leg by order type, the 10 % rebate where the engine applies it (`src/breakout/costs.rs`); Binance data; VIP 0 not run. Fill: the engine's (aggTrades ticks, `lat = latx = 4 ms` default, В-162; taker exit slip 1 bp, `slip_bps: 1` in `meta.json`); the 0–200 ms curve is a side row and is not run (RULEBOOK §0 C17). Short side only (`P42_SIDES=short`, as the base).
- Run A, reconciliation + replication: the aggTrades trees TK-847 read (`/data/p42-tk621/<w>/aggtrades`, tick store `/data/p42-tk599/tick-store`, the same symbol lists and `T0` as `windows.sh`), 10 windows `n1 m01 … wc`, owned entry days 01.01–24.11.2026 (UTC) — the object of the published base. The binary is the SAME as in run B, `/data/tk918/bin/alpha-tk918.15b2d7f0`: the TK-847 binary `alpha-nc24` (md5 6de890dc) cannot read the minute caches any more (since TK-899 the window cache dirs hold `.b42` references into the merged store, byte-equal to the old caches by the TK-899 gate on m06 / wa). Those old trees of wa / wb / wc had 1 420…5 795 dead aggTrades links each (TK-897, `windows.sh` header: ~15 % of the coins without ticks), so the published base carries that defect; run A reproduces the published object, it is not «the truth about the data». Risk written now: the TK-899 stub pass may have changed what the old zips deliver — then G1 fails for input reasons (V3).
- Run B, headline: the CURRENT inputs of `tools/p42/tk903/windows.sh` (fixed trees, minute bars from the merged store), binary `/data/tk918/bin/alpha-tk918.15b2d7f0`: 12 windows of 2025 (`y01…y12`, owned days 01.01–31.12.2025), 10 of 2026 (owned days 01.01–24.11.2026) and the forward window from 25.11.2026 to its last full day (the day is read from the data at run time and written on the card BEFORE any number is read; rows closed «forced» after the last day are dropped, the TK-863 convention of `tools/p42/tk918/stats.py`). Per year, per month, per coin, per side (short only); pooled = an extra column.
- Money (RULEBOOK §0 C4 / C18 pending: every number names its unit): engine net ×1 = position 500 $ = the whole deposit, no leverage, % of 500 $ (В-274; the form of the published В-254 number); engine net ×3 = position 1 500 $ on margin 500 $, % of the 500 $ margin (В-238 / В-243). No ×5 column. Every table opens with its unit.
- Day axes: перехай on the exit day (UTC) of the daily Σ; the entry-day axis is printed beside it (RULEBOOK §5 C10, not settled).

## Gates (before any other number; a failed gate stops the run, nothing else is read, a deviation is written)

- G0 (done, stored files): `/data/p42-tk847/batch/<w>/x4_t190_p3` over the owned days of the 10 windows = 422 trades, Σ +229,15 $ (×1), 17 stops −183,75 $; `x4_t0_p3` (R2) = 547 trades, +189,81 $; `x4_t190_p1` = 419 trades, +219,76 $. The published В-254 base is these files.
- G1 (run A, after every window, smoke slice `n1` first; ties the current binary and the old trees to the published object): `base` and `base_p1` byte-equal to `/data/p42-tk847/batch/<w>/x4_t190_p3` and `x4_t190_p1` (`short-trades.csv`). The cell `base` of run A IS the published object; its n / Σ / stops are printed first and must equal G0.
- G2 (run B, after every window, smoke slice `y06` first): `c0` byte-equal to `/data/tk912/g25|g26/hist/<w>/c0` (forward: the reference is a prefix; the window grew). It ties the binary and the current inputs to the lineage of TK-912 / TK-914 / TK-918.
- Run B `base` is NOT the published object (other inputs and binary): its n / Σ against 422 / +229,15 is printed with the difference and the cause (windows, trees), never as a reconciliation.
- Keys live (after run B): `ctl_c120` has `coin_pause` > 0 and `ctl_sg1` has `global_pause` > 0 in `meta.json`, and each removes or changes at least 1 trade against `base`; otherwise the key is not wired and every «identical» below is void (deviation, engine check before reading).

## Prediction P0 (written now, from the counts above)

All three treatment cells (`c3`, `sgoff`, `both`) are byte-identical to `base` in every window of both runs, at `p = 3` and at `p = 1`; their `coin_pause` and `global_pause` counters are 0; no trade is added, removed or changed. The thesis is predicted false: the common pause never started on the base (deepest cluster 1–3 stops in 10 min against the 4 it needs) and `c = 5` never refused a signal that `c = 3` would admit.

Falsifier with a number: the thesis is falsified if `sgoff` and `both` add 0 trades in all 33 windows of run A + B (10 + 23); P0 is falsified by one differing trade in any treatment cell (it is then reported by the mechanism rule below).

## Report (RULEBOOK §5; line 1 = its line in trading words with the number, Да / Нет / Частично / Не посчитано)

1. Data sheet: source, binaries (md5), trees, symbols per window, bounds, `missing_days`, the gates G0 / G1 / G2 and keys-live results, the last forward day.
2. Reconciliation block first (G0, G1, run A `base` = 422 / +229,15 $ / 17 stops; run B `base` and its difference).
3. Per cell, p = 3 with the p = 1 column beside, against `base`: first number перехай (days, exit-day axis; entry-day beside); then DD $ and % (both units), WR, Sharpe (annual from daily), max stops in a row and max minuses in a row (n of each), R:R; wins n·$, small minuses n·$ (non-stop losses) and stops n·$ as separate lines, NET; avg win and avg loss each with its count; by year (2025, 2026 to 24.11, forward) and by month (the monthly table with WR, Sharpe, %, months ≥ 3 %; a year total is never a benchmark). Printed once for `base`; for every other cell as Δ against `base` (all zero under P0).
4. Trade-by-trade lists: added / removed / changed trades of each treatment cell against `base` (key window · sym · sig_ms) with the cascade context — hard stops in the 10 and 60 min before the signal (n, coins), whether the base's common pause was running (its 4th stop and the 60 min after), the coin's last exit and the gap in minutes to the signal (cooldown state), slots in use at the entry. Empty under P0; the control cells' lists are printed as the picture of a binding gate and their price in the four vessels (opposite direction).
5. Only if a treatment cell differs: the group result = the list + the sum without its top 3 trades, without the best month and the best coin; the 7-day-block bootstrap interval of Δ Σ (info, not the rule).
6. Last line: the count that decides it and its cost.

## Verdict rule (fixed now, applied unchanged)

The test is exact (deterministic engine, byte comparison); the smallest effect it sees is one trade; no sampling noise to hide behind; a dumb rule beside it is the control cells.

- V1 «no change» — P0 holds (all treatment cells byte-equal to `base` in all windows of both runs, p = 3 and p = 1), gates and keys-live pass. Verdict stored «не работает» for the thesis, text «no effect: the order costs nothing on the base»; no trade changes, so no TP / FP / TN / FN cell is filled. The base numbers stay as published (В-254 422 / +229,15 $ and every number built on it do not move); the owner's keys `c = 3`, `s_glob` off can be written into the base line with no number changing — the re-freeze is his word, he gets «приказ В-233 в базу не попал; с ним те же сделки, 0 разницы, потому что …» with the count.
- V2 «differs» — any treatment cell differs from `base` in any window. Read by the mechanism (the lists of item 4), each lever alone then both (interaction = `both` − `c3` − `sgoff`). The owner's line REPLACES the base as the default line (a recommendation; the re-freeze is his) only if, on run B at p = 3, in BOTH 2025 and 2026 (to 24.11): Σ $ of `both` ≥ Σ $ of `base`, and перехай of `both` ≤ перехай of `base` × 1,25 over the whole window, and max stops in a row of `both` ≤ base + 1. Otherwise the owner's line STAYS A SIDE ROW printed beside the base with its price in stops n·$, small minuses n·$, wins n·$; the owner decides with the number. Run A is read as the replication on the frozen inputs: if its Σ Δ has the opposite sign to run B's in either period, the word is «не ясно».
- V3 «gate failed» — G1, G2 or keys-live fails: no cell number is read; deviation written; run A failing G1 means the published base cannot be reproduced on its own inputs — reported as such, run B read with G0 only and the base difference stated.
- Whatever the result, the words are the Chronicle's (works / does not work / unclear / descriptive), «найдено на этих данных» and «by construction» at first mention (the windows are seen data; the equality is by construction of the engine when no gate fires), n vs the expected count: trades per window, drawdown = one realization.

## Algorithm and exact commands (srv `5.231.25.224`, one engine at a time)

Algorithm: variants — (a) the count of stored refusals alone (done, above: 0), (b) the 11 engine cells on two input sets, (c) a Python replay of the portfolio over stored trades; measurement — engine batch, one pass per window; chosen — (b) because the engine gives the exact refusal and the exact trades for each key in one pass, (a) cannot show the keys act, (c) would be a second portfolio implementation.

Unit cost × count (measured from the base runs' own logs): TK-847 batch, 24 variants × 10 windows = 184 s (13–28 s a window, `/data/p42-tk847/batch/run.txt`); TK-918, 39 cells × 23 windows = 234 s (6–15 s a window, `/data/tk918/run.log`), peak memory 4,5 GB. Run A ≈ 3 min, run B ≈ 4 min + the dead-link check of the trees, analysis ≈ 1 min: ≈ 10 min of engine time, far below 1 h; the variant count changes the time by seconds (reading ticks dominates). Memory limit 40 G, 6 threads, `Nice=15`.

```
# srv was free on 12.12.2026 (load 0,00, no engine unit, no `breakout tick` process); check again before the start
ssh srv 'systemctl list-units --state=running --no-legend | grep -E "tk|rv-run|coord|p42|eng"; pgrep -af "breakout tick" | grep -v /data/tk855/bot/'
# the tree at the commit of the protocol
git archive <sha> tools/p42/tk1016 tools/p42/tk903/windows.sh | ssh srv 'mkdir -p /data/tk1016/repo && tar -x -C /data/tk1016/repo'
# run A, then run B (the second waits on /data/p42-engine.lock)
ssh srv 'systemd-run --unit=tk1016-a --collect -p MemoryMax=40G -p CPUQuota=600% -p Nice=15 env BIN=/data/tk918/bin/alpha-tk918.15b2d7f0 bash /data/tk1016/repo/tools/p42/tk1016/run.sh a'
ssh srv 'systemd-run --unit=tk1016-b --collect -p MemoryMax=40G -p CPUQuota=600% -p Nice=15 env BIN=/data/tk918/bin/alpha-tk918.15b2d7f0 bash /data/tk1016/repo/tools/p42/tk1016/run.sh b'
# progress: tail /data/tk1016/run.log ; waiting: bash tools/srv-wait.sh unit:tk1016-b 20
# counters of the cells after the runs
ssh srv 'python3 - "/data/tk1016/a/*/*" "/data/tk1016/b/hist/*/*" "/data/tk1016/b/fwd/*"' < tools/p42/tk1016/ceiling.py   # per-cell glob, e.g. ".../b/hist/*/ctl_sg1"
```
Output: `/data/tk1016/{a/<w>, b/hist/<w>, b/fwd}/<cell>/` (engine files), `/data/tk1016/run.log`. The analysis script `tools/p42/tk1016/stats.py` (written after the critic PASS) imports the window tables and the loader / class / curve functions of `tools/p42/tk918/stats.py`, no copies; the tables go to the srv DB and the card, the verdict to the Chronicle (`chron.py add --metric … --link`).

## Not checked (stated now)

The stop-2,5 lines (K0 / K0N / K5N, В-255) as cells — only their stored counters (0 / 0); `p` unlimited as a cell (`p = 3` refuses 0 signals on the base, so it is the same); the «setup persists» clause of the owner's `c` word; the live paper bot's meta; 2024 data.
