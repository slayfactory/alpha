# P-42 plan (from 07.12.2026)

Owner 07.12 (verbatim): «да сделай план вообще а не просто список задач. много накидалось. нельзя что то забыть или проебать». Rules in force: В-263 (critic on every owner proposal; no «не работает: story»; stops and small losses are two separate cost lines, both reduced; every result per year AND month: stops n · $, small losses n · $, wins n · $, new highs n, longest days without a new high). Inventory source: coordinator sweep 07.12 (kb cards, В-259, TK-945, coord-handoff from 04.12).

Base today: K5N = В-254 + В-255 + night skip + overheated skip; 500 $ margin, lev 5. 2025: 450 trades, stops 44 · −1 643 $, small losses 167 · −489 $, wins 239 · +2 479 $, Σ +347 $, longest gap 100 d. 2026: 334 trades, stops 20 · −765 $, small losses 113 · −307 $, wins 201 · +2 087 $, Σ +1 015 $, gap 39 d.

## Goal

More money with fewer and shorter drawdowns: cut stops (line 1) and small losses (line 2) without cutting wins (line 3); every change confirmed on the other year, then on forward trades, before it goes into the bot.

## Pipeline of a change (every idea goes through it)

1. Prereg (Chronicle) → 2. run on 2025 and 2026, pick on one year, check on the other → 3. critic (В-263) → 4. forward tracking (frozen rule, daily srv job) → 5. owner decision → bot.

## Stream 1 — stops (cost line 1)

| # | step | state | done = |
|---|---|---|---|
| 1.1 | Book combo filter «bid wall right under the price + blinking bids + no sell burst» (TK-938 flag = TK-940 A, one signal) | forward running (p42-fwdcombo939) | ≥ 8 forward hits; stops + small losses cut per month |
| 1.2 | Small-loss pause — why 2025 cuts 10 / 62 stops and 2026 cuts 0 | TK-946 running | version holding both years, or the cause in counts |
| 1.3 | OI-down skip — regime flag separating 2025 / 2026 | TK-946 running | same |
| 1.4 | LightGBM: meta-label filter on base trades (stop / not stop), López normalisation | TK-943 running | train one year → test the other, per-month counts |
| 1.5 | ML: «price reaches L within G min of the signal» (43 of 50 stops stall above L) | not started | prereg + run |
| 1.6 | ML: in-trade stop hazard (still ≥ 2,5 % against at +20 min: 5 / 12 losers vs 1 / 23 survivors, TK-858) as an exit | not started | prereg + run |
| 1.7 | Coin character (wicks, false breaks, re-pierces, past break outcomes) as skip | TK-944 running | per-month counts, both years |
| 1.8 | Overheated skip shadow (В-262) | forward running (p42-shadow926) | ≥ 60 shadow trades |
| 1.9 | H18 previous-day low break (rests on 3 + 1 stops) | idea | prereg + critic |

## Stream 2 — small losses (cost line 2)

| # | step | state | done = |
|---|---|---|---|
| 2.1 | Dissection of small losses: by exit type (return exit rf 0,2, trail, time), entry distance, lot 2 fill, hold time, month — what they are | not started — FIRST in queue | table per year / month |
| 2.2 | Every stream-1 result re-read for its small-loss count (В-263) | rule in every brief | each card shows both lines |
| 2.3 | Pause after a stop — its small-loss effect (critic showed stops only) | add to TK-946 | counts per month |
| 2.4 | Entry: lot 2 at 0,10–0,20 instead of 0,05 (rungs that earn most per $, TK-936) | candidate, not run | prereg, both years |
| 2.5 | LightGBM entry at density-eating (label 2 s before the wall at L is eaten) — entry at the level without the «sell cheaper» small losses | TK-943 running | trades simulated, both years |
| 2.6 | Early exit in the first 10–30 s (buyers ≥ sellers) | idea (weak) | prereg |

## Stream 3 — wins and size (levers, В-259)

| # | step | state | done = |
|---|---|---|---|
| 3.1 | Stop on the coin ≤ 90 d → ×1,5 (new, + in 6 / 6 base-years) | TK-946 running (В-261 stages + dd check) | stages pass + critic |
| 3.2 | S1 3-day rise ×1,5 | candidate | forward months + owner word |
| 3.3 | S1 ∪ R30, OI ×1,5, premium P5 | «не ясно» (2026 only) | regime flag (1.3) or forward |
| 3.4 | Premium P5 ×0,5 neutral band alone, by year | not started | per-month counts |
| 3.5 | Short list by coin attributes (coins not traded in 2025: K5N 2026 180 tr, 7 stops vs 10,8 exp.) | not started | listing dates + counts |
| 3.6 | Coin character as size lever | TK-944 running | per-month counts |
| 3.7 | Far take (+1 000 $/yr, dd ×2–4, 0 / 10 remedies) | parked | new remedy idea only |

## Stream 4 — ML map (trader's tip: «разбери стратегию на части и придумай, где можно воткнуть ML»)

Done before (all on older engines, none beat the base): TK-592/594/598/600/644/653/671/672/685, TK-845/846, TK-938 models. Not tried: universe (coin next 7 d), level quality (break vs закол), approach (1.5), lot-1 timing, size score (continuous P(win)), in-trade stop (1.6), exit triple barrier. Order: 1.4 + 2.5 (running) → 1.5 → 1.6 → lot-1 timing → size score.

## Stream 5 — forward (the judge)

| job | waits for |
|---|---|
| p42-fwdbot (K5N, no levers) | 60 forward trades (≈ late Jan 2027) |
| p42-shadow926 (overheated skip) | ≥ 60 shadow trades; nits open: shadow.py:232, :134, :270 |
| p42-fwdcombo939 (book filters TK-938 / A / C) | ≥ 8 hits per filter |
| tk891-c5n, tk861-b25 (site tabs) | display only; check b25 still needed |
| levers / candidates 3.1–3.3 | not tracked forward yet → add a shadow-size job once 3.1 passes |

## Stream 6 — infrastructure and data

- srv after reboot: alpha-restore.service re-creates collect-binance + pages 8088–8090 at boot (8091 removed, TK-1019) (test on next reboot). Not restored: perf lanewatch / stallwatch, ml-page-stage :8095, perftest-tick (G-022 on hold).
- Binance trades gap 07.12 ≈ 10:20–12:00 UTC.
- CI master: watch after every merge (green after TK-941).
- Nits batch (one small task): TK-914 stats.py:54 / run.sh:46; shadow926 nits; funding.csv BLESS end 16.11; stale kb statuses (TK-855 open, translation tasks TK-836…841, old В-190…248 «open»).

## Owner decisions pending

1. ~~Depth@500ms recorder~~ — owner 07.12: NO («хватает крипто хфт дата»).
2. /data/spot 43 GB — owner «сам мне скажи» → coordinator: move to Storage Box (queue).
3. Levers into the bot — only after critic + forward (owner «естественно»).
4. Base K5N vs K0N switch rule (В-262) — default keep K5N.
5. Old offers: stacked levels with a wider band; old process items (autopilot skill, start-of-session hook).


## Deferred task — re-check ALL P-42 verdicts (owner 07.12: «возьми всю эту табличку и отложенной задачей поставь - перебрать вообще все и актуализировать»)

Chronicle P-42 (approx., 07.12): работает 21 = confirmed 1 (L-779) · false positive 13 (L-717, 720, 723, 729, 733, 737, 738, 742, 745, 746, 747, 752, 759) · unchecked 7 (L-753, 719, 565, 566, 581, 466, 268); не работает 56 = false negative 4 (L-771, 773, 710, 761) · not contradicted 52 (29 on old engine, never re-checked); не ясно ≈ 58 (1 → работает night skip, 2 → не работает, ≈ 55 open, ≈ 18 old engine). Task: every verdict re-run or re-read on the current engine, both years, В-263 metrics (stops n·$, small losses n·$ separate, per month), new status per verdict in the Chronicle. Start after the current queue.

## Queue (when a slot frees; max 4 children, +1 by PC resources, В-302)

2.1 small-loss dissection → 1.5 approach model → 3.4 + 3.5 (one task) → 2.4 lot 2 depth → 1.6 stop hazard → nits batch.
