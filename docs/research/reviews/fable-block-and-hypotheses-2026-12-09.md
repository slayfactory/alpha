# Fable critic (one-time) — the TK-968 pressure block and all hypotheses on two axes — 09.12.2026

Critic thread `thr_zfck3ed62m` (Fable 5.2 high, read-only on srv; light units `tk-fab-*`, nice 15, 1 core). Owner 09.12 (verbatim): «запусти фейбла хай для валидации вот этого блока» · «также дай ему вообще все гипотезы перевалидировать по двум осям». Axis 1 = claim × truth → the 4 cells of В-264 (true+ / false+ / true− / false−). Axis 2 = speed (slow, recomputed, not on the shortest path). Own findings were written before the other critics' files were read; the diff is stated per item.

Sources: executor branch `bb/tk-968-pressure-park-full-windows-v1-thr_hygf2255ba` @ 8d8a34b55, live critic branch `bb/tk-965-pump-snowflake-v1-thr_54iehchbse` @ e04fb5b91, srv `/data/tk968` (read 09.12 16:45–17:30 UTC). My scripts and outputs: srv `/data/tk-fab/{boost,surv,grid,fmt}.py`, `/data/tk-fab/grid.out`.

## Part 1 — the current pressure block of TK-968

### Summary

| item | claimed | cell after this pass | the check that decided | next step |
|---|---|---|---|---|
| a) P-2 «2025 book format has no effect» | true− | **true−, stands** (narrower title) | 2025 stream = 2026-H1 stream in quality; bad frames not stop-enriched | none; rename the claim |
| b) boost ×1,5 `boost5` | кандидат | **false+** (leverage + 4 trades) | neighbours, family P in 2026, score ↔ $ rank correlation, − 2 best trades | no engine amendment |
| b) skip | не работает | true− for these cross-year scores | scores carry no rank information (AUC 0,42–0,54) | none |
| b) exit at the stop-coming fire | мало сделок, $ < 0 | **true− for the book signal** | at the same adverse bps the plain price rule has the same precision and 3 × the stops | no further cells on this fire |
| b) cut lot 2 | мало сделок | мало сделок (8 / 12) — stands | acting 18 / 37 → affected 8 / 12 | none |
| b) add-on at the fire | мало сделок | stands; it is an add into an adverse move | fire = price 18–55 bps against | none |
| c) tighter stop 100 / 150 + BE on return | true− | **true−, stands** | 2026 negative in 12 of 12 cells for all three rules; break-even precision 73 % vs 56–70 % | none (no engine) |
| d) amendment 14 / 14a (path before) | prereg PASS | 4 FIX below (false− side) | power, redundant format gate, no single-feature table | apply before the run |
| d) amendment 14b (path after) | being written | 4 FIX below | survivors counted; chance lines already on disk | apply before the run |
| new (on disk) exit by time | not asked | **true−** | grid cells `vxx101…190`: Δ < 0 at every delay 5–1 500 s, both years | none |

### a) P-2 — «the 2025 book format has no effect»

What was measured: the 2026 streams of the 366 snapshot-anchored windows replayed without the provider snapshots (empty book 90 min before the signal). Result: wall at L missed 0 of 91, phantom 0, upper line 5 % (all from 16 missing frames); every family ρ ≥ 0,967, ratio 1,000; extractor control bit-equal. I agree with the reading.

The gap in the claim: the test removes snapshots from 2026 streams; it does not compare the 2025 streams themselves. Light check from the existing window meta (`/data/tk955/win/meta.jsonl`, unit `tk-fab-fmt`):

| windows | n | status ok | with a chain gap | with an unverified span | bytes / s p50 | trades |
|---|---|---|---|---|---|---|
| 2025 warm | 880 | 88 % | 7,2 % | 11,9 % | 877 | 269 |
| 2026 Jan–Jun warm | 601 | 90 % | 4,5 % | 9,8 % | 805 | 177 |
| 2026 Jan–Jun exact | 40 | 100 % | 0 % | 0 % | 568 | 18 |
| 2026 Jul–Dec exact | 326 | 100 % | 0 % | 0 % | 866 | 99 |
| 2026 Jul–Dec warm | 165 | 100 % | 0 % | 0 % | 786 | 43 |

- The 2025 stream is the same as the 2026 Jan–Jun stream in density and break rate. The format border is mid-2026, not the year: 94 % of the 2026 Jan–Jun windows are warm. So «2025 format vs 2026 format» was never a pure year confound.
- Trades with bad frames are not stop-enriched: 2025 stops 1 of 31, others 11 of 229; 2026 stops 2 of 20, others 10 of 313.
- Verdict: **true− stands.** FIX (wording, `kb/task/TK-968.md` Result): «no provider snapshot (2025 and 2026 Jan–Jun) does not change the park features at the signal»; limits as in PS-1289 § 7.
- Axis 2: the «warm → warm» gate of amendment 14 repeats this check and halves the 2026 stops (20 → 14); see d) FIX 2.

Diff with the live critic (`tk968-snapwarm-full2-critic-2026-12-09.md`): same verdict; the stream-quality table and the mid-2026 border are new.

### b) Batch A at the fire (`/data/tk968/b267b/q3b.md`, nulls read 16:43 UTC)

**Boost `boost5` (×1,5 on score ≤ the causal 10 % quantile of the year's past P(stop), set A) — false+.** By the letter of В-267 it is «кандидат» (2025 +102 > null p95 +74; 2026 +84 between p50 +38 and p95 +102). Four checks the rule does not ask for (unit `tk-fab-boost`, `tools/p42/tk968/q3b.py:192–214` cells, verdict `tools/p42/affected.py:319`):

| check | 2025 | 2026 |
|---|---|---|
| score vs outcome on all trades: AUC stop / Spearman(score, $) | 0,499 / +0,045 | 0,420 / +0,024 |
| stops in the boosted set (expected at the base rate) | 1 of 22 (2,4) | 1 of 28 (1,7) |
| Δ $ · chance · P(null ≥ Δ), own month-stratified null 2 000 draws | +102 · +7 · 0,009 | +84 · +43 · 0,118 |
| the two largest wins in the set → their share of Δ | EVAA +91, GIGGLE +64 → +78 of +102 | HEMI +62, XAN +34 → +48 of +84 |
| Δ without those two (chance) | +24 (+6) | +36 (+40) |
| neighbours on the same model: q 5 % / q 20 % excess over chance | +21 / +63 | −3 / −25 |
| the other 11 cells of the family: P(null ≥ Δ) | 0,04–0,68 | 0,29–0,96 |

- The score has no rank relation to the trade's $ in either year; the set does not hold fewer stops than chance. The gain is 2 fat-tail wins per year.
- 2026: `boost5` is the only cell of 12 with P < 0,25; Šidák over 12 cells: 1 − (1 − 0,118)^12 = 0,78. The neighbours q 5 % and q 20 % of the same model are below chance.
- 2025: every set-A cell is positive; the two November wins (EVAA, GIGGLE) sit in the low-score tail (shared by the nested q cells; the other cells not checked trade by trade).
- Win rate of the boosted set: 55 % vs 54 % base (2025), 68 % vs 60 % (2026); small-minus rate 41 % vs 34 % and 29 % vs 34 %.
- **FIX 1 → executor:** card Result line for boost: «не работает сверх плеча: +102 / +84 = случайное ×1,5 (+7 / +43) + 4 крупных плюса; соседи q 5 / 20 % в 2026 ниже случайного». No engine amendment for boost (saves an engine build and a batch, оценка 2–4 h).
- **FIX 2 → rule (coordinator):** «кандидат» also needs (i) the neighbouring cells of the same model (q ÷ 2 and q × 2) with excess > 0 in both years; (ii) the family P in the weaker year (Šidák over the family's cells) < 0,20; (iii) Δ > chance without the 2 best trades per year.

Diff with the live critic (`tk968-batchA-read-critic-2026-12-09.md`): it keeps «кандидат, без движка» and proposes an engine amendment; «same cell in both directions: no selection drift» does not cover the neighbours and the 2-trade concentration.

**Skip — true− for these scores.** The four cross-year scores carry no information: AUC stop-vs-rest 0,42–0,52, loss-vs-win 0,42–0,56 (unit `tk-fab-boost`, last block). `vxk6` gives +235 on its pick year 2025 and −252 on 2026: sign flips. Not tested here and not claimed: a model refit as the bot would (rolling months inside the year); TK-949 / TK-954 hold the earlier walk-forward reads.

**Exit at the stop-coming fire — true− for the book signal.** `adv_eq.md` (matched comparator columns): at the adverse bps where the book fires, the plain price rule has the same precision and 3 × the stops:

| cell | year | book fire: stops of fired | price rule at the same adverse bps: stops of fired | median lead to the stop, s |
|---|---|---|---|---|
| W · N · 2 % | 2025 | 7 of 25 (28 %) | 22 of 79 (28 %) | 857 vs 645 |
| W · N · 2 % | 2026 | 6 of 27 (22 %) | 16 of 70 (23 %) | 1 044 vs 705 |
| WW · N · 2 % | 2025 | 11 of 21 (52 %) | 25 of 43 (58 %) | 166 vs 330 |
| WW · N · 2 % | 2026 | 8 of 19 (42 %) | 19 of 52 (37 %) | 538 vs 507 |

- The «stop coming» fire is «the price is already 18–55 bps (W) or 64–123 bps (W ∪ W+) against the trade». Exit, cut, tighter stop, BE and add-on at this fire are all actions on an adverse price move.
- Exit money: each exit costs 13,6 $ (2025) / 16,2 $ (2026) against a 36–39 $ stop; break-even stop precision ≈ 46 % (оценка from the class means); measured 30 % (11 of 37) and 42 % (8 of 19).
- **FIX 3 → executor:** card line: «книжный сигнал «стоп близко» = цена уже ушла против; при том же уходе цены простое правило ловит в 3 раза больше стопов с той же точностью». No new cell family on this fire.

Diff with the live critic: it reads «an EARLIER warning, not a better one» and says the same-lead comparison is not printed. The matched-bps columns are printed and give equal precision; the lead gain is 25–30 % in W and none in W ∪ W+.

**Exit by time (not asked, already on disk) — true−.** The chance grid `vxx101…190` (every trade closed at signal + d) is an unconditional time exit (unit `tk-fab-grid`, `/data/tk-fab/grid.out`):

| exit at | year | affected | Δ $ | stops n · $ | small n · $ | wins n · $ | months Δ ≥ 0 |
|---|---|---|---|---|---|---|---|
| + 60 s | 2025 | 132 | −223 | 26 · −929 → 0 | 37 · −79 → 105 · −669 | 69 · +770 → 27 · +208 | 2 of 5 |
| + 60 s | 2026 | 152 | −746 | 20 · −765 → 0 | 52 · −110 → 131 · −857 | 80 · +994 → 21 · +230 | 1 of 12 |
| + 180 s | 2025 | 97 | −128 | 25 · −896 → 0 | 27 · −64 → 83 · −711 | 45 · +563 → 14 · +187 | 2 of 5 |
| + 180 s | 2026 | 105 | −408 | 19 · −733 → 0 | 35 · −78 → 88 · −770 | 51 · +701 → 17 · +252 | 4 of 12 |
| + 600 s | 2025 | 53 | −122 | 18 · −640 → 0 | 14 · −34 → 49 · −691 | 21 · +188 → 4 · +83 | 2 of 5 |
| + 600 s | 2026 | 50 | −54 | 15 · −601 → 0 | 19 · −39 → 45 · −582 | 16 · +215 → 5 · +104 | 5 of 12 |

- Stops go to 0 but each becomes a mid loss of 8–14 $; the trades still open are on average already 60–95 bps against. Δ < 0 at every one of the 90 delays except + 1 800 s in 2025 (+49, 18 trades).
- These rows are the chance line of amendment 14b stage 2 (exit all at + 3 min: −128 / −408): no new engine run.

### c) Tighter stop 100 / 150 bps and BE on return (`tight-preD9.md`) — true− stands

- 2026: negative in 12 of 12 cells for X 100, X 150 and return. 2025: positive only in the three q 2 % cells with ≤ 11 hits (+33, +36, +22) = «мало сделок», to be said beside.
- Mechanism in counts (Σ over the 12 cells, X 150): hit trades are stops 132 : small 23 : wins 33 in 2025 (70 % stops) and 89 : 51 : 18 in 2026 (56 %). A hit saves 9,5 $ on a stop and costs 22–31 $ on the others → break-even precision 73 %.
- Owner count: every hit is a stop, so stops n rises (the non-stop hits become stops).
- BE on return closes every trade that recovers: wins cut 6–31 per cell (−77…−441 $), stops saved 0 in the 2026 W cells.
- Pre-D9 inputs: the sign cannot change with 116 re-featured setups; no recompute (В-213).

### d) Amendments 14 / 14a (path over the 3 min before) and 14b (path after)

Survivor counts (unit `tk-fab-surv`, base `c5n` in `/data/tk968/eng2`):

| open at | 2025: trades · stops · small · wins | 2026: trades · stops · small · wins | share of the stop $ / small-minus $ still open (2025 · 2026) |
|---|---|---|---|
| + 10 s | 188 · 27 · 57 · 104 | 227 · 20 · 81 · 126 | 97 % / 58 % · 100 % / 63 % |
| + 60 s | 133 · 26 · 37 · 70 | 154 · 20 · 54 · 80 | 94 % / 33 % · 100 % / 37 % |
| + 180 s | 97 · 25 · 27 · 45 | 105 · 19 · 35 · 51 | 90 % / 27 % · 96 % / 25 % |
| + 600 s | 53 · 18 · 14 · 21 | 50 · 15 · 19 · 16 | 65 % / 14 % · 79 % / 13 % |

FIX for 14 / 14a (`kb/task/TK-968/amend14.md` § 4–6, `tools/p42/tk968/q1path.py`):

1. **Power line (false−).** Rule 6 needs the CI low > 0,5 in both years. With 20–28 stops the AUC must be ≈ 0,63 in each year; a true 0,60 passes both years < 15 % of the time (Hanley–McNeil, оценка). Print the smallest AUC the rule can see per (label, year); a stop «no pass» reads «стопы: проверка слепа», as the critic's wording note says, in the rule text itself.
2. **Format gate (false− and speed).** After P-2 the «warm → warm» pass is a repeat; as a gate it cuts the 2026 stops to 14 (blind) and demands 4 CI passes. Make it a printed line, not a condition.
3. **Add a pooled month-blocked read** (both years, leave one month out) beside the cross-year fits: the cross-year split is the split by stop-rate regime (11,9 % vs 6,0 %), the hardest one, and the only one printed.
4. **Search table (В-263, find what works).** 564 path features on ≈ 300 trades in one model hide a single strong feature. Print per path feature the AUC in each year, the features with the same sign and |AUC − 0,5| ≥ 0,07 in both years, and the count of such features under 200 label shuffles. One pass over the same matrix, оценка 1–2 min.
5. Minor: the 14a reference «pooled median of the same year» uses the test year's later trades; an engine cell needs the training-year median. State it in 14a.

FIX for 14b (before it is registered):

1. **Stops are not blind at + 3 min** (25 and 19); the stop rate among the trades still open is 26 % / 18 % against 11,6 % / 6,0 % at the entry. Print this base rate; the model must beat it.
2. **Label.** By + 3 min part of the stop loss is already in the price. Add the label «remaining P&L after + 3 min < 0» (final $ − $ marked at + 3 min) beside the final class; the money is in the remaining part only.
3. **Bars known before the run.** Exit all at + 3 min has chance −128 / −408 (on disk); break-even stop precision of an exit ≈ 36–40 % against the base 26 % / 18 %. Cancel lot 2 at + 3 min touches only 32 / 45 trades (grid `vx2c136`): any model subset is «мало сделок» — drop this action from stage 2.
4. **Reach.** The + 3 min moment reaches 90–96 % of the stop $ but 25–27 % of the small-minus $; the small-minus line can be cut only at ≤ + 10–30 s. Say it in § 1 so that «after 3 min does not cut small minuses» is not read as a verdict on the small-minus line.

Diff with the live critic (`tk968-amend14-critic-2026-12-09.md` + its 3 notes on 14b): FIX 1 (share degenerate) and FIX 2 (path vs current) and the price baseline are its own; the power line in the rule, the format gate, the pooled read, the single-feature table, the remaining-P&L label, the on-disk chance lines and the reach table are new.

### Axis 2 (speed) on this block

| what | gain (оценка unless a counter) |
|---|---|
| no engine amendment for boost | one engine build + batch, 2–4 h |
| 14b stage-2 chance lines from the on-disk grids `vxx` / `vx2c` (180 cells) | one null engine batch, 1–2 h |
| drop «cancel lot 2» from 14b stage 2 (32 / 45 trades) | one cell family + its null |
| «warm → warm» as a print, not a gate | 16 of 48 fits; minutes |
| no new cell family on the stop-coming fire (it is the price) | every later P-3-like batch |
