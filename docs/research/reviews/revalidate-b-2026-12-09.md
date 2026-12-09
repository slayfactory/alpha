# Re-validation B — walls model, forward / bot, data / infra, translation (one-time Fable critic, 09.12.2026)

Owner 09.12 (verbatim): «пусть фейбл критик проверит и перевалидирует все задачи поставленные что остались». Earlier: «дай пройтись критику фейблу по задачам и разъебать».

Thread `thr_vna5vjtqxs` (Steam Deck), branch `bb/fable-v1-thr_vna5vjtqxs`. srv looked at 14:26–15:10 UTC 09.12 (18:26–19:10 GMT+4), read-only, nice 15, no unit touched. Claim marks: **code** = read in the repo / on srv; **measured** = counted on srv by me; **card only** = taken from a card or another review, not re-checked.

Counts: 20 items (row 16 = 5 cards) — keep 4, fix 2, drop 2, pause 2, close 10 (close = no work left; the card status is wrong or becomes final after one check).

## Top 5

1. **`refit950` is a recompute (В-213) — drop it.** The step-1 fit already trained the tk950-family model for every month and logged its AUC (`auc_950` in `pipe.log` / `fitm.log`, 13 of 13 fitted months). `read_s1.py refit950` retrains the same ≈ 16 models (2 threads) only to get per-frame scores for a confidence interval on a diagnostic; its own check T7 compares the retrain with the logged value. It would run on 2 cores exactly while ext2 → apply → batch (the only money path) need them.
2. **The forward feed is broken, not only the bot.** Bot stopped 13:37:51 UTC, collector 13:37:52 UTC. The archive zips the bot needs are downloaded only by the R2 forward-day automation, which the owner paused on 08.12 → last archive day is 07.12 (measured). A bot restart after more than one day gives days with klines and no trades (code: `follow()` reads the collector only for yesterday and today). The unit is still `enabled` with `Restart=always` → a srv reboot restarts it against the owner's stop.
3. **Two forward timers still fire on a frozen bot tree:** `p42-shadow926` (02:40 UTC, 6,4 GB RAM peak, 1 min CPU) and `p42-fwdcombo939` (02:10 UTC). From 10.12 the half day 09.12 (csv ends 13:37) counts as a closed day in the shadow. Pause both; one later pass recomputes the whole window, nothing is lost.
4. **11 task cards carry a wrong status** (list in the table): TK-855 «open, phase 1» (built, merged, stopped), TK-962 «running, timer enabled» (timer disabled 08.12), TK-926 «timer not enabled» (enabled, runs daily), TK-966 «running, futures part deferred» (done 09.12 03:53 UTC), TK-628 «open» (merged 20.11), G-022 «collectors run» (all 5 stopped), TK-836 / 837 / 839 / 840 / 841 «open» (stopped by В-250).
5. **`docs/plan/coord-handoff.md` is 250 KB, 886 lines, 16 «READ THIS BLOCK FIRST» marks, the current block at the end** — `AGENTS.md` tells every thread to read it first. This is the first item of the rule cleanup (below).

## Table

Columns: (1) still needed for the owner's goal · (2) which verdict cell the question / rule can produce · (3) shortest path, waste, missing step · (4) card status true? · (5) verdict + ONE next step + ETA (оценка, GMT+4).

### 1. Walls model (TK-956; card on branch `bb/tk-956-lgbm-all-walls-v1-thr_3i49ytxphb` @ c5d4fc52c)

| # | item | (1) needed | (2) cells | (3) path / waste / missing | (4) status | (5) verdict · next · ETA | mark |
|---|---|---|---|---|---|---|---|
| 1 | step-1 fit (`tk956-pipe` forward, `tk956-fitm` backward) | yes — step 2 needs the w2 models of 2026-07 … 09 | no verdict | forward at 2026-07 (w2 model 14:27 UTC), backward at 2026-09 (started 14:07); 2026-08 is the last. Month times 2,5–3,1 h backward, 1,3–1,8 h forward. 2 of 3 labels per month (pt2, w2b) feed only secondary step-1 lines — sunk, 2 months left, not worth a restart | running — true | **keep** · nothing to do · fits meet ≈ 21:30–22:00 (17:30–18:00 UTC) | measured |
| 2 | step-1 read (`read_s1.py`, waits flag GO1 = fix U1) | only as a gate «the model predicts the eat at all»; no money | true+ on prediction vs the touch rule **by construction** (rule has no partial-eat term). The honest lines are model − tk950 family and model − best single feature (U1) | answer already in the fit logs (table below): model 0,942–0,969, tk950 family 0,929–0,964, Δ +0,004 … +0,013 in 13 of 13 months, rule 0,47–0,79. U1 (wider set of one-feature baselines) is right and cheap. Missing vs the owner's words «учиться на всем»: nothing compares the all-walls model with the old our-setups-only model AT OUR LEVELS — the read compares feature families on the all-walls pool. Ask for that only if step 2 gives ≥ «кандидат» | blocked on U1 — true | **keep**, off the money path, must not delay step 2 (it does not: `tk956-s2` starts on its own) · next: U1 in `read_s1.py` → GO1 · read ≈ 22:30 | measured (AUC rows) + code |
| 3 | `refit950` (after the first read, 2 threads, ≈ 16 retrainings) | no | none — a CI on a diagnostic that already has 13 of 13 months one-sided | **recompute of what the fit logged** (`auc_950`); circular check T7; competes for 2 of 8 cores with ext2 / apply / batch. Zero-cost replacement: paired monthly Δ from `fit.json` (sign 13 / 13). Lost: the tk950 line on the gap-clean subset — no decision reads it | queued in `after_fit.sh` | **drop** (or run after the step-2 batch on idle cores) · next: one-line amendment + critic ruling, remove from `after_fit.sh` before GO1 · 10 min | code + measured |
| 4 | ext2 (setup coin-days, stopped at RAM 58 / 62, armed by `coord-ext2-resume`) | yes | — | 177 coin-days left (card), **almost all in Jun–Nov 2026** (unscored candidates: 290 of 310 in Jun–Nov, 17 of 785 in 2025-09 … 2026-05). Jun–Nov is the block with 0 % gap exposure → the cleanest half of 2026 depends on it. The RAM guard was set with the bot up; the bot's 12 GB cap is free since 13:37 UTC (30 GB available at 14:26). Starting ext2 now with 2 workers / 14G saves ≈ 1 h; CPU is saturated, so the gain is only the idle hour after the fits | stopped, armed — true | **keep** · optional (coordinator): start now at 2 workers; else it starts by itself at ≈ 22:00 and takes ≈ 1–1,5 h (53 s per coin-day measured by the executor, 300 %) | measured (counts, RAM) · card only (53 s) |
| 5 | step 2 — skip on K5N by the step-1 score at the signal, low / high tail × q 20 / 30 %, 4 lines, В-267 null (PS-1286 / 1288 / 1294; GO2 waits amendment U3 + U6 and reader fixes U4 / U5 / U7 / U8) | **yes — the only money read left in the task**, and the only at-the-signal read on a warm full-day book (the windowed books of the pressure park are snapshot-anchored — card only) | true− reachable. «Работает» reachable by counts (K5N trades / stops from the window files `c5n/short-trades.csv`: Oct–Dec 2025 215 / 25, 2026 411 / 23) but 2025 = 3 months (θ needs ≥ 30 earlier candidates) with 47 % of episodes after an unrepaired gap → by U2 / U4 the realistic best is «кандидат» or «full verdict, clean underpowered». False− risk: one score, 2 tails × 2 q; the label is «eaten within 2 s» while the price is 17–30 bps away | order is right. Waste: none after the tie-drop of the rule lines. Wrong order: the U3 + U6 amendment and the 4 reader fixes cost no compute and gate GO2 — file them **now**, not after the step-1 read. Missing: (a) the verdict line must say what «кандидат» means while the forward is stopped (no forward days possible today); (b) the owner's window is «3 min before, the setup, 3 min after» — step 2 covers only «before»; «after» for this model is in no plan (option (a) was left to the pressure park, which uses its own models) | running — true; the card stops at «Handoff 6» 12:45 UTC, reviews 17–19 and amendment 11 are not in it | **fix (order only)** · next: file the U3 + U6 amendment + reader fixes now → critic → GO2 ready before the fits meet · step-2 read ≈ 01:00 10.12 (21:00 UTC): fits 21:30–22:00 → ext2 +1–1,5 h → apply + build + batch ≈ 1 h → read | measured (counts) · card only (U3 / U6 content, 47 %) |
| 6 | after step 2 | — | — | merge, `tk956-arch` moves the setstore to the box (disk: 74 GB free, 81 % used, −25 GB in ≈ 14 h), stop both threads. If step 2 is «не работает», the walls line is closed for the signal moment; do not open new variants on the same score (4 looks are the family) | — | **close after the step-2 critic PASS** | measured (disk) |

Logged step-1 rows (w2 label; `pipe.log` + `fitm.log`, read by me as a critic at 14:50 UTC; this is not the filed read — that is the executor's after GO1; no pending amendment depends on these numbers):

| month | base rate % | AUC model | AUC tk950 family | Δ | AUC rule |
|---|---|---|---|---|---|
| 2025-09 | 0,35 | 0,9628 | 0,9578 | +0,0049 | 0,7855 |
| 2025-10 | 1,67 | 0,9563 | 0,9502 | +0,0062 | 0,6323 |
| 2025-11 | 0,65 | 0,9589 | 0,9533 | +0,0057 | 0,7555 |
| 2025-12 | 2,11 | 0,9662 | 0,9604 | +0,0058 | 0,5313 |
| 2026-01 | 1,01 | 0,9587 | 0,9539 | +0,0048 | 0,6728 |
| 2026-02 | 1,53 | 0,9538 | 0,9481 | +0,0057 | 0,6419 |
| 2026-03 | 0,85 | 0,9645 | 0,9604 | +0,0041 | 0,6976 |
| 2026-04 | 2,69 | 0,9688 | 0,9637 | +0,0050 | 0,4738 |
| 2026-05 | 2,17 | 0,9537 | 0,9473 | +0,0064 | 0,5642 |
| 2026-06 | 4,33 | 0,9430 | 0,9341 | +0,0089 | 0,5505 |
| 2026-07 | 2,48 | 0,9468 | 0,9394 | +0,0074 | 0,5797 |
| 2026-10 | 3,70 | 0,9540 | 0,9409 | +0,0130 | 0,5322 |
| 2026-11 | 3,91 | 0,9416 | 0,9294 | +0,0122 | 0,5786 |

Meaning: 31 extra features on top of the 28 old ones add 0,4–1,3 points of AUC, every month. The old eat predictor already failed three money uses (entry at the fire, lot 2 at the fire, add-on); a 1-point better ranking is not a reason to expect a different money answer — that is a prior, step 2 is the measurement.

**Shortest path to a money result on our setups:** rows 1 → 4 → 5 only. Everything else in the task (step-1 read, refit950, the score-vs-distance table) is description.

### 2. Forward / bot

| # | item | (1) needed | (2) cells | (3) path / waste / missing | (4) status | (5) verdict · next · ETA | mark |
|---|---|---|---|---|---|---|---|
| 7 | TK-855 paper bot (`p42-fwdbot`) | forward trades — yes (the only way from «кандидат» to «работает», В-264); the always-on process — no: every cycle recomputes the whole window from 05.11 (`tk855_fwdbot.py:315-340`), so one pass a day gives the same trades | forward count; 18 closed trades since 19.11, 0 with signal ≥ 07.12 | stopped 13:37:51 UTC by the owner (used 0,5 core on average, 11,6 GB peak). Hazards: (a) unit `enabled` + `Restart=always` → reboot restarts it; (b) zips come only from the paused R2 automation → tree has zips to 07.12, csv for 08.12 and 09.12 (09.12 ends 13:37); a restart later than 10.12 without the zip step = days without trades, silently (`follow()` only yesterday + today; engine behaviour on such a day not checked); (c) 08–09.12 trades are provisional until zips replace the csv | card «open», title «phase 1: feasibility, plan, mockup» — **false**: built, live 04.12, merged 568f1ce1d / 501c9b308, closed in the handoff fb86676c4 | **close the card** (done; «stopped by the owner 09.12») · next (coordinator): `systemctl disable p42-fwdbot` + write the restart order into the card: zips to D−1 first, then the bot. One owner question, because the stop was his: forward counted once a day in batch (≈ 4 min CPU, no live page) — yes / no · 10 min | measured + code |
| 8 | TK-939 forward check of the book skip filters (`p42-fwdcombo939`) | weak | rule «≥ 8 hits, V > 0 and hit stop share ≥ 2 × non-hit»: at an 8–11 % stop rate 2 stops among 8 hits pass → chance pass ≈ 13 % per filter, ≈ 1 / 3 over the 3 filters (model: binomial p = 0,08); power ≈ 0,75 only if hits stop 30 % of the time. It cannot give a clean true+; it can give «не работает» / «не ясно» | 0 forward trades, 0 of 8 hits; hit share 5,6 % × ≈ 1 trade a day → 5–8 months. The same detectors are being re-read now on continuous windows with the В-267 null — that read decides first. With the bot off each pass is an empty row (1 s) | «running» — timer fires, nothing can arrive: **dead while the bot is off** | **pause** · next (coordinator): `systemctl disable --now p42-fwdcombo939.timer`; card → «paused 09.12, resumes with the forward batch; verdict source = the continuous-window re-read» · 2 min | measured (status, timer) · model (13 %) |
| 9 | TK-962 forward shadow K5N + e 0,25 (`p42-shadow962`) | the owner said no on 08.12 («нахуй ты теневика включил») | descriptive only, no count rule; 10–12 trades | one pass ever (07.12 21:54 UTC, cut 06.12). The whole window is recomputed per pass (`shadow962.py:187-192`) → one pass later recovers everything; the gate exits 3 on a mismatch | card «running … timer enabled» — **false**: timer `disabled` | **close** (parked by the owner; e 0,25 stop cut stays a true+ on history with no forward) · next: card status + title · 2 min | measured + code |
| 10 | `p42-shadow926` (В-262 shadow of the overheated-coin skip; owner «3 - да») | yes, owner's rule; answer after ≥ 60 shadow trades ≈ 7–8 months | all three outcomes of В-262 reachable | 0 of 60. With the bot off: same frozen tree every night, a new `run_day` row set each time, and from 10.12 the half day 09.12 is linked as closed (`shadow.py:206`). 6,4 GB RAM peak at 02:40 UTC beside the walls / pressure runs | card TK-926 «timer not enabled» — **false**: enabled, ran 08.12 and 09.12 | **pause** with the bot · next (coordinator): `systemctl disable --now p42-shadow926.timer` before 02:40 UTC 10.12 (06:40 GMT+4); re-enable with the forward batch · 2 min | measured + code |

### 3. Data / infra

| # | item | (1) needed | (2) cells | (3) path / waste / missing | (4) status | (5) verdict · next · ETA | mark |
|---|---|---|---|---|---|---|---|
| 11 | TK-966 srv disk cleanup | done | — | the deferred futures part finished 09.12 03:53:49 UTC: 346 869 files, 31,906 GB deleted, 408 296 kept files re-checked, 0 changed or missing, smoke PASS (`/root/tk966/fut.done.json`, `fut.smoke`) | card «running», title «futures part deferred» — **false** | **close** · next: card title + status with the numbers above · 5 min | measured |
| 12 | deferred «collector 2 h 19 min gap refill from CHFT» | no | — | the collector writes bookTicker (best bid / ask), aggTrades and mark price (`src/collector/ladder.rs:107-109`). Trades of a closed day are replaced by the archive zip (bot rule); research books come from CHFT full depth; the only reader of the collector's book rows is `keep_book.py` (book around bot events), and the forward check already pulls CHFT per trade. Refilling one 2 h 19 min hole inside a stream that is now off entirely (gap grows since 13:37:52 UTC on all three streams) buys nothing. What really grows: 11,6 GB of collector days 08–09.12 that the hourly prune cannot delete until the archive day moves past 07.12 | deferred | **drop** · next: remove the line from the handoff «NEXT»; the real item is the zip step of row 7 | code + measured |
| 13 | deferred «rule cleanup» | yes — cheap, and every thread pays for it at start | — | list below; documents only | deferred | **keep, do next after the two running reads** · next: one executor on the list below, coordinator reviews · 40 min | code + measured |
| 14 | G-022 collectors (on hold, В-166) | no (P-42 lives on CHFT + binance.vision) | — | all five collectors are off: Bybit / OKX / Gate / BingX since 06.12 ≈ 01:58 GMT+4 (owner: «останови коллектор для всего кроме бинанса», `/data/collect/stopped-20261206.txt`), Binance since 09.12 13:37:52 UTC. `collect-binance` was a transient unit → it no longer exists; the restart line lives only in the journal (rotates). The upload / offload timers named in the card do not exist on srv | card and `AGENTS.md` «collectors run on srv» — **false**; В-166 «коллекторы не стопаем» is overridden by two later owner orders that have no decision card | **keep on hold, fix the text** · next: copy the Binance restart line from `journalctl -u collect-binance` into the card today; new decision card for the 06.12 + 09.12 stops; `AGENTS.md` line · 10 min | measured |
| 15 | TK-628 collectors code into master | done | — | merged b0360c611 (20.11), CI fixed 0d167d46b | «open» — **false** | **close** · card status · 1 min | measured (git) |

### 4. Translation (В-249, amended by В-250 the same day)

| # | card | status true? | still needed? | verdict | mark |
|---|---|---|---|---|---|
| 16a | TK-836 (umbrella, phase 1) | «open», top section says «не начата» — false: phase 1 done 02.12 15:55 (start-of-thread files, glossary, check script); phases 2–6 stopped by the owner's word (card «Next») | no — the active set is TK-843 (done), the chronicle TK-838 (done) | **close: done** | card only |
| 16b | TK-837 (all kb cards) | «open» — false: stopped 02.12 15:35 after «нахуй мы это переводим? это кто то читает?», 0 cards translated | no (В-250: an old card is translated when a thread takes it into work) | **close: dropped**. Its one commit da229d509 (watchdog restart prompt accepts the English handoff heading) is not in master and not on any fetched branch — check that the watchdog got that fix another way | card only + measured (git) |
| 16c | TK-839 (live docs) | «open», never started | no (В-250) | **close: dropped** | card only |
| 16d | TK-840 (code comments, pages) | «open», never started; 64 code files were done inside TK-843 | no (В-250) | **close: dropped** | card only |
| 16e | TK-841 (archive) | «open», never started | no — В-250 names the archive as «not translated» | **close: dropped** | card only |

Also: В-248 is still «open» (should be done, amended by В-249 / В-250).

## Rule cleanup — the concrete list (row 13)

Contradictions (two rules, one must go):
1. `preferences.md` п. 42 «position $1,500 = $500 × leverage 3» vs В-255 «leverage 5» — every current card and both shadow jobs use 500 $ × 5.
2. `preferences.md` п. 40 «at most 4 threads, never above 4» vs the owner 09.12 «до 8 напиши тредов может теперь» vs the handoff «PC = me + ≤ 3, Deck ≤ 3». One number per machine, one card.
3. `AGENTS.md` «Do not use: … Steam Deck (В-102, В-104)» vs the owner 08.12: the Deck hosts up to 3 alpha threads (this review ran there).
4. `AGENTS.md` «collectors run on srv» / В-166 «коллекторы не стопаем» vs the owner's stops of 06.12 and 09.12.
5. `AGENTS.md` «srv: one run engine at a time (units get MemoryMax 40G)» vs practice: 8 units at once with caps 12–30G. The real limit today is RAM 62 GB and the engine lock; write that.
6. `preferences.md` п. 19 / `context_guard.py` «handoff at 260k, clear by 265k» vs the briefs «watchdog clears at ≈ 261k, handoff before 240k» vs the owner «работаем без клира сам решу когда».
7. `preferences.md` п. 5 «without a breakdown do not name a deadline» vs п. 36 «at once one number». п. 36 is later and verbatim — merge.
8. `preferences.md` п. 35 (drawdown $ / %, re-high «longest, mean, tail» next to Σ $ and Sharpe) vs the owner's key metrics of 08.12 (max days to a new high, win rate, Sharpe, max stops in a row, max minuses in a row, minuses n, stops n, R:R; never lead with $) — the newer list lives only in a hook and in the handoff, not in a decision card.

Rules that cannot be followed together:
9. A result message must be ≤ 5 lines (п. 4) / ≤ 4 lines + one table (hook), and at the same time carry per year AND per month: stops n·$, small minuses n·$, wins, 8 key metrics (В-263, В-264, В-267), the one-position column (п. 44), drawdown (п. 35), compounding % (п. 39). Write the split once: chat = 4 lines + a table by year; months and the rest = the findings file.
10. The child report is ≤ 5 lines × ≤ 20 words (`AGENTS.md`), and «without the line Алгоритм: … the report is returned» (п. 6) — the line goes to the card; say so in п. 6.
11. п. 44 (one-position column beside every number) — absent from every 08–09.12 report I opened; re-affirm or delete.

Duplicates (merge into one page «how a verdict is read»): п. 43, 45, 46, 47, 48 + В-261, В-263, В-264, В-267 + hook `verdict_check.py` — nine texts on the same subject.

Dead while on hold: п. 13 (collector rules) → move into the G-022 card.

Unrecorded owner decisions 06–09.12 (the handoff says «to record as В-cards»): collectors off except Binance (06.12); delayed return exit rejected; Deck as a thread host, not for downloads; CHFT trim ± 1,5 % + compress + box; no cloud rental; Sofia builds / checks only; thread limits; key metrics (item 8); Fable = one-time re-review only; bot + collector stop 09.12; R2 forward report paused.

`docs/plan/coord-handoff.md`: 250 538 bytes, 886 lines, 16 «READ THIS BLOCK FIRST», blocks out of date order (04.12 on top, the current one last). Move everything before the 09.12 ≈ 16:45 block to `docs/archive/` in one commit → the file every thread reads first drops from ≈ 250 KB to < 10 KB.

## My own view vs the other critics (TK-956)

Formed before opening reviews 17–19 and the third Fable pass:
- I expected the step-2 score to be near-flat at 17–30 bps (the label is «eaten within 2 s»). Review 19 withdraws the same expectation on a measurement (AUC 0,935–0,965 inside the bin; not re-run by me) — I drop it; it stays as a false− risk line, not a blocker.
- I expected 2025 to have < 20 affected setups. Measured: K5N Oct–Dec 2025 has 215 trades — wrong, corrected in row 5.
- New here, not in reviews 8–19: refit950 = recompute (row 3; reviews 16–18 order it after the first read but keep it); all remaining ext2 work is Jun–Nov 2026 and the RAM guard is obsolete with the bot off (row 4); amendment U3 + U6 should be filed before the step-1 read, not after (row 5); «кандидат» has no forward path today (rows 5, 7).
- Agree with review 19 on U1–U9 as described there (content of U3 / U6 not re-derived by me).

## Not checked

- Engine behaviour on a day with klines and no trades (row 7b).
- Per-directory disk use on srv (`du` over big directories is forbidden outside a unit).
- The watchdog fix of commit da229d509 (row 16b).
- U3 / U6 / the in-bin AUC measurement — taken from review 19.
- Memory files on the PC (rule cleanup covers the repository only).

## Handoff

Done: this file, pushed. FIX sent to the TK-956 executor `thr_yvrexf6fh3` with a copy to its critic `thr_r8jykevxrf` (rows 3 and 5). Open for the coordinator: timers (rows 8, 10), bot unit disable + restart order + the one owner question (row 7), 9 card statuses, rule cleanup list. Nothing running on srv from this thread.
