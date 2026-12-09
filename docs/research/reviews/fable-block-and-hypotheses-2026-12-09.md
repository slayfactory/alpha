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

## Part 2 — all P-42 hypotheses on both axes

Method and limit, stated first: the rows come from the hypotheses plan (`docs/plan/p42-hypotheses-plan-2026-12-05.md`), the lever bank (В-259), the framing audit (TK-920 / TK-925), the coin-management review (TK-945 / TK-946) and the verdict lines of the task cards TK-849…TK-968. **Read from the cards, not re-measured**, except the rows marked «measured here» (Part 1 units). `docs/plan/HYPOTHESES.md` is the September bank of the wall strategy on Bybit (Г-01…Г-26, Г-149 / Г-150) — not P-42, not classified here. Not read: the long side (TK-617), TK-956 (running), cards before TK-617.

Three facts that change how every row is read:

1. **Data border (В-266).** History now starts 28.06.2025, so «2025» in every new check = Aug–Dec 2025 (5 months, 28 stops, the flat with the 11,9 % stop rate). A rule must cut ≈ 8 of 28 stops to be seen at all. Verdicts made on the full 2025 (TK-904…TK-964) keep their Jan–Jun evidence on cards only.
2. **Forward is off.** The collector and the paper bot were stopped on 09.12. Four verdicts end in «forward decides» (e 0,25 shadow, book skip filters, coin character, overheated shadow): none of them can close now.
3. **One reading rule for all (В-267)** exists in code (`tools/p42/affected.py`, master). Most rows below were read on Σ $ / dd / Sharpe; a re-read on the affected trades with a same-count month-stratified null costs minutes where the trade rows are on disk.

### A. Closed directions («не работает» / «не ясно») — attacked for false−

| # | hypothesis (plain words) | source | claimed | cell | the missing check that could flip it | cheapest re-check (rows on disk?) | revised | one next step |
|---|---|---|---|---|---|---|---|---|
| A1 | exit by time / no-touch timer / no-progress exit | TK-871, 882, 914 | не работает | true− | none: both years, both cost lines, 90 delays | on disk, **measured here** (`vxx101…190`) | true− | none |
| A2 | tighter stop: flat 2,0 / 1,5 %, after a fire 100 / 150 bps | TK-857, 888, 968 | не работает | true− | none: every hit is a stop, stops n rises | on disk | true− | none |
| A3 | breakeven stop after the move is confirmed | TK-873 | «label only, no effect» | **blind** | the tested key acts after take 1; 0 of 39 stop lots took first. Not tested: breakeven after a favourable move of X bps before take 1 | tick path of the 576 trades (no engine): stops that were ≥ X bps in profit first vs wins that came back to the entry after it | не проверено | one static path table, both years |
| A4 | structure stops S1–S8, 30 stop protections, floating NATR stop, pre-touch stop for lot 1 | TK-854, 858, 893 | dead | **true− on 2026 only**, old data | 2025 is the stop year (11,9 % vs 6–8 %); a stop remedy was never read there | no 2025 rows | не ясно: старые данные | one engine batch: the 3 best structure stops + NATR stop on the current base, Aug–Dec 2025 + 2026, read by В-267 |
| A5 | pause / stop list after a **stop** on the coin | TK-871, 917, 945 | не работает | true− | none: 3 bases, 2 years, counts (next trade a stop 0 of 64, 1 of 37) | on disk | true− | none |
| A6 | pause 7 d after a **small loss** on the coin | TK-945, 946, 957 | не ясно (year flip) | «мало данных» | 2025: 10 of 62 stops cut with 8 % of trades; 2026 has almost no young coins — power 0,0–0,25 | on disk (`/data/tk917/out/rows-*.csv`) | не ясно: 2026 слепо | none now (needs a flow of young coins) |
| A7 | short list of coins by their past result | TK-945 | не работает | true− for «past Σ»; other lists untested | coin character lists (fine tick, steady volatility) are «forward decides» (TK-944) | on disk | true− / не проверено | В-267 re-read of the 3 best TK-944 lists |
| A8 | quiet-coin skip (+ consume the setup) | TK-866, 867, 874, 925 | fails 2025 (−341 $) | true− | — | on disk | true− | none |
| A9 | $ turnover instead of trade count; activity burst before the entry; compression | TK-872, 874 | не работает | true− for burst and turnover (tape family of TK-968, both years); compression = blind | compression range was read on 2026 tertiles only | features on disk (`full2`) | true− / не проверено | none (compression is inside the 14 path features) |
| A10 | cascade compactness (gap between the lows) | TK-863 | не ясно | blind | the engine clusters within 0,2 %; gaps of several % never formed | static on TK-863 features | не проверено | one static table, both years |
| A11 | wall at the level, spoof, blinking, iceberg (one shape at a time) | TK-875, 927, 930, 935 | не отделяет | true− | — (real L2, all 50 stops looked at) | on disk | true− | none |
| A12 | liquidations as a filter and as an exit | TK-931, 934 | не работает | true− | — (36 of 36 fail; the exit equals a price-only exit) | on disk | true− | none |
| A13 | premium / funding skips (P1–P4) | TK-905 | dead | true− on 2026; 2025 not read for skips | 2025 line of the skips | TK-917 rows carry the P5 flag only | не ясно: один год | fold into the lever re-read (B-rows) |
| A14 | nested big setup below | TK-908, 925 | blind on the owner's group | «мало сделок» (8 / 5) | — | on disk | мало сделок | none |
| A15 | overheated skip only in a calm market | TK-909 | fails 2026 | true− | — | on disk | true− | none |
| A16 | leverage coin: skip spot-heavy | TK-912 | не ясно (1–3 stops) | open | passes its rule in both years on both bases (+7…+70 $) and was closed on the stop count alone | TK-912 trade files | не ясно | В-267 re-read (small minuses and wins lines) |
| A17 | level present on spot; spot leads; spot закол | TK-911, 932, 933 | flips / framing / не работает | true− for закол; SP3, SP4, SP8–SP11, SP13, SP15 never run | 8 tick-based spot rows have no outcome claim | spot ticks before 28.06.2025 deleted | не проверено (8 rows) | none before a mechanism is chosen |
| A18 | entry ladder; eat-timed entry; add-on at the fire; lot 2 at the fire | TK-936, 950, 951, 953 | 0 of 48 / 0 of 96 / 0 of 48 | true− | — (causal nulls, both years) | on disk | true− | none |
| A19 | small-loss cutters (8 rules) | TK-948, 963 | не работает | true− on what was tested | cancel lot 2 by time, **measured here**: at + 5…+ 60 s the small-minus $ falls 80–85 % (2025 39 · −119 → 21 · −18) but wins fall more (57 · +791 → 75 · +483) | on disk (`vx2c101…190`) | true− | none |
| A20 | far take 10 NATR | TK-914, 918, 924, 925, 929 | не ясно | open | ≈ +1 000 $ a year on both bases and years, but new stops 301 and dd × 2–4 in 2026; never read on the owner counts (stops n, minuses in a row, перехай) | TK-914 rows | не ясно | В-267 re-read + the counts table from TK-914 rows |
| A21 | ≈ 40 verdicts on the old universe h775 (01.07–13.11.2026), old engine: kill zones, BTC regime, toxic flow, volatility stop, take grid, confirmation entry, trail by limit, CatBoost | TK-643…TK-680, L-677 / 678 | dead | **old data, one period** | by В-264 «old data» is not a true−; the stop-side ones matter because 2025 is a stop-rate problem | none | не ясно: старые данные | pick the stop-side four (volatility stop, kill zones, BTC regime, toxic flow) into the A4 batch |

### B. Candidates and base elements («работает» / «кандидат») — attacked for false+

| # | hypothesis | source | claimed | cell | the missing check | cheapest re-check | revised | one next step |
|---|---|---|---|---|---|---|---|---|
| B1 | night skip 00–04 | TK-886, 920, 925 | in the base | true+ | holds on unseen 2025 (8 of 62 stops for 8,5 % of trades) and in both 2026 halves | on disk | true+ | none |
| B2 | trade-count floor nc24 = 190 000 | TK-921 | in the base | true+ on money (+758 $ [+31; +1 442]), not on stops | removes thin wins, not stops — say so | on disk | true+ ($ only) | none |
| B3 | **overheated-coin skip (in the base and in the bot)** | TK-878, 920, 921, 923, 926 | in the base | **false+ (2026 only)** | found on 2026 after ≈ 376 cells; 2025: no stop enrichment, −397,6 $; pooled −107,5 $ | on disk | false+ | owner decision: base with or without it (TK-923 kept it on «не ясно») |
| B4 | entry zone e 0,25 | TK-928, 960, 961, 962 | кандидат (stops) | true+ for the stop cut (plateau 0,22–0,28, both years); $ = November | forward shadow stopped with the bot | on disk | true+ (stops n), $ не ясно | none while forward is off |
| B5 | 3-day rise → ×1,5 (S1) | TK-881, 922, 945 | кандидат | open | never adds stops, but the 2025 excess over a random ×1,5 is P 0,20–0,47 | `/data/tk917/out/rows-*.csv` | не ясно (leverage in 2025) | lever re-read (below) |
| B6 | stop on the coin in the last 90 d → ×1,5 (L9) | TK-945, 946 | кандидат | **best-supported lever** | excess over a random ×1,5 > 0 on both bases in both years (P 0,03–0,16); missing: month-stratified null, − 2 best trades, neighbours 60 / 120 d (the three checks that sank `boost5`) | same rows | кандидат | lever re-read (below) |
| B7 | repeat coin → ×1,5 (R30); S1 ∪ R30 | TK-893, 922, 945 | dropped / не ясно | true− (R30 enriches 2025 stops) | — | on disk | true− | none |
| B8 | open interest: skip on falling OI, ×1,5 on rising | TK-894, 903, 904, 945 | кандидат | **false+ (2026 only)** | 2025: no enrichment, ΔΣ −480 / −300 | on disk | false+ | none |
| B9 | premium lever P5 (×1,5 crowded short, ×0,5 neutral) | TK-905, 945 | кандидат | false+ on $, open on costs | cuts stop $ and small-minus $ in both years, loses 2025 wins | on disk | не ясно | lever re-read |
| B10 | lot 2 share 30 / 40 %, lot-2 stop 2 %, size score | TK-853, 893, 896, 904 | кандидат / label | false+ (flip in 2025) | — | on disk | false+ | none |
| B11 | break of the previous-day low → ×1,5; skip on ETH −1 % in 60 min | TK-908, 920 | lead | false+ (3 + 1 and 4 stops) | — | — | false+ | none |
| B12 | **book skip filter: bid wall right under the price + blinking bids + no sell burst** | TK-938, 940, 939 | holds both ways (skip 32 of 575: 8 stops, +188 / +120 $) | open, false+ risk | best of 15 226 combos; built on the ± 60 s book before the tick fix D9 (116 setups re-featured) and before the continuous windows; never recomputed on them | `full2` shape flags + `eng2` base are on disk | не ясно | recompute the frozen flag on `full2`, read by В-267 (no engine if skip = list removal, as TK-957 found) |
| B13 | LightGBM meta-label skip | TK-943, 949 | +67 / +55 $ | false+ (needs future months; honest walk-forward −20 $) | — | on disk | false+ | none |
| B14 | boost ×1,5 on low P(stop) of the park model | TK-968 | кандидат | false+ | **measured here** (Part 1 b) | on disk | false+ | none |
| B15 | coin character: skip fine-tick coins; steady volatility → ×1,5 | TK-944 | forward decides | open | 84 measures × 2 actions; «none beats chance across the search» | on disk | не ясно | lever re-read for the ×1,5 one |

### The lever re-read (one step that serves B5, B6, B9, B15, A13, A16)

All the lever trade rows are on disk with the flags per trade (`/data/tk917/out/rows-{2025,2026}.csv`: K0 / K0N / K5N; flags S1 / R30 / OI / P5). A ×1,5 is a post-multiplication, so the null needs no engine. One script with `tools/p42/affected.py`: per lever and year — affected Δ, the month-stratified same-count null (p50 / p95), stops n · $ and small minuses n · $ on separate lines per month, Δ without the 2 best trades, the two neighbouring thresholds. Оценка: 10–20 min of one core. It replaces the mixed PS-1175 / PS-1196 / В-261 readings with one table and names at most one or two levers that survive.

### Axis 2 (speed) across the project

| what is slow or repeated | fix | gain |
|---|---|---|
| verdicts end in «forward decides» while forward is off (4 rows) | either restart the collector + paper bot or relabel the rows «не ясно: вперёд не идёт» | removes 4 open ends |
| each task reads levers by its own rule (PS-1175, PS-1196, В-261, В-267) | the lever re-read above, once | minutes instead of a task per lever |
| stop-side ideas were killed on 2026 only (A4, A21) and never met the stop year | one engine batch of ≤ 8 cells on the current base, both periods | one batch instead of re-opening ≈ 40 cards |
| chance grids of TK-968 (`vxx`, `vx2c`, 180 cells) are read only as nulls | read them as the unconditional rules they are (done here) | 0 engine time for «exit / cancel by time» |
| power is found after the run («blind», «мало сделок») | a power line in every prereg: stops in the affected set per year, the smallest effect the rule can see | no run for a blind check (H7, H9, H16, 14-stop labels) |

### The lever re-read — done here (unit `tk-fab-lev`, `/data/tk-fab/lev.py`, output `/data/tk-fab/lev.out`)

Rows `/data/tk917/out/rows-{2025,2026}.csv`, bases K5N and K0N without levers, ×1,5 on the flagged trades; null = the same count drawn at random inside each month, 2 000 draws. 2025 here is the full year (the rows predate В-266); «Aug–Dec» = the part that still has data.

| lever | base | 2025: n · stops (expected) · Δ $ · null p50 / p95 · P | 2025 Aug–Dec: Δ $ · P | 2026: n · stops (expected) · Δ $ · null p50 / p95 · P | Δ without the 2 best trades (chance), 2025 · 2026 | cell |
|---|---|---|---|---|---|---|
| **stop on the coin ≤ 90 d → ×1,5** | K5N | 38 · 1 (3,7) · +116 · +23 / +103 · 0,025 | +100 · 0,013 | 19 · 0 (1,1) · +68 · +26 / +86 · 0,121 | +52 (+14) · +9 (+26) | кандидат |
| | K0N | 48 · 2 (4,6) · +121 · +32 / +122 · 0,051 | +88 · 0,036 | 28 · 0 (2,1) · +111 · +15 / +86 · 0,013 | +57 (+30) · +50 (+23) | кандидат |
| same, 60 d / 120 d (neighbours) | K5N | +117 (P 0,019) / +148 (P 0,011) | +100 / +123 | +27 (P 0,37) / +70 (P 0,14) | — | same sign |
| | K0N | +121 (P 0,034) / +140 (P 0,048) | +86 / +111 | +47 (P 0,17) / +114 (P 0,011) | — | same sign |
| 3-day rise → ×1,5 (S1) | K5N | 94 · 7 (9,2) · +104 · +38 / +158 · 0,185 | −35 · 0,85 | 69 · 1 (4,1) · +250 · +117 / +219 · 0,013 | +60 (+35) · +200 (+102) | false+ (2026 only) |
| | K0N | 109 · 10 (10,5) · +77 · +63 / +200 · 0,44 | −45 · 0,87 | 84 · 3 (6,2) · +238 · +86 / +199 · 0,011 | +33 (+71) · +187 (+73) | false+ (2026 only) |
| repeat coin → ×1,5 (R30) | K5N | 144 · 19 (14,1) · +87 · +77 / +217 · 0,45 | +85 · 0,23 | 85 · 5 (5,1) · +230 · +130 / +229 · 0,047 | +2 (+55) · +160 (+126) | false+ (2026 only) |
| OI rising → ×1,5 | K5N | 232 · 26 (22,7) · −102 · +90 / +243 · 0,98 | −83 · 0,95 | 180 · 7 (10,8) · +419 · +277 / +394 · 0,024 | — | false+ (2026 only) |
| premium P5, the ×1,5 part | K5N | 43 · 6 (4,2) · −23 · +22 / +112 · 0,80 | −35 · 0,87 | 66 · 3 (4,0) · +148 · +100 / +195 · 0,19 | — | false+ |

- **One lever survives: «a stop on the coin in the last 90 days → ×1,5».** Above the random ×1,5 in both years on both bases, the neighbours 60 / 120 d keep the sign, fewer stops than expected in every cell (1 of 38, 0 of 19, 2 of 48, 0 of 28), months Δ ≥ 0: 7 of 9 · 6 of 8 · 8 of 11 · 8 of 10. Weak cell: K5N 2026 has 19 trades and rests on 2 of them (+9 without them, chance +26). By the В-267 letter it is «кандидат» (above p95 in one year, above p50 in the other), not «работает».
- S1, R30, OI and P5 are positive above chance only in 2026, the year they were found; in Aug–Dec 2025 S1 and P5 are negative.
- Not checked here: the current base `c5n` with the overheated skip on the post-D9 data, the engine fill of a ×1,5 lot, the bootstrap CI.

### The owner's question: «а мы добавляли лайту историю с оптимизацией пулов?»

**No.** No LightGBM or CatBoost model was ever given a coin-pool rule as a feature (reader pass over the cards and `tools/p42/**`; TK-956 not checked, TK-968 checked by me: 188 book / tape features only).

| model | what it knew about the coin | coin-pool features |
|---|---|---|
| CatBoost on the full set (TK-671 / 672, Jul–Nov 2026) | class, age, turnover, volatility, the coin's name, count of the coin's past market breakouts (`tools/p42/archive/tk671_coin.py:8`, `tk671_hist.py:2`) | none of our own trade history |
| LightGBM meta-label (TK-943 B) | `coin_heat` = events on the coin in the last 24 h (`tools/p42/tk938/combos.py:119`) | none |
| LightGBM eat / park models (TK-950, 954, 968) | nothing | none |

Never a feature: the coin's past P&L with us, past stops / wins on the coin, days since the last stop, repeat-coin flag, stop-list / pause state, short-list membership, the current size state, volume moved from bad coins to good ones (the transfer itself was never tested as a rule either; only budget-neutral twins in TK-917 and P5). The plain rules were tested (TK-917, 945, 946, 957): one of them is the surviving lever above.

One next step: add 6 causal coin-state columns (days since the last stop on the coin, days since the last small minus, trades and Σ $ on the coin in the last 30 / 90 d, coin age, repeat flag) to the trade-level model of TK-968 Q1c and read the with / without difference by the same paired CI; the rows are on disk, оценка 10 min.

## Handoff (written at the context limit, 09.12 ≈ 18:10 UTC)

- **State:** Part 1 and Part 2 are complete in this file; branch `bb/tk-968-fable-v1-thr_zfck3ed62m`. Part 1 findings were sent to `thr_hygf2255ba`, `thr_54iehchbse` and the coordinator. The Part 2 results (lever re-read, LightGBM answer) were NOT sent to anyone except through the final report.
- **Open items:** (1) B12 — the book skip filter of TK-938 / 940 recomputed on `full2` (D9) flags, not done; (2) A3 breakeven path table, A4 stop-side engine batch, A20 far-take counts — proposed, not run; (3) TK-956 feature list not checked for coin-pool features; (4) the surviving lever on the current base `c5n` post-D9 with a bootstrap CI; (5) nobody verified this file: a verifier should re-run `/data/tk-fab/{boost,lev,grid,surv,fmt}.py`.
- **Next step:** coordinator rules on Part 1 FIX 1–2 (boost → no engine amendment; the «кандидат» rule gets the neighbours / family P / − 2 best trades checks) and on the 9 FIX of amendments 14 / 14b before they run.
- srv: units `tk-fab-*` are finished (`--collect`), files in `/data/tk-fab` (≈ 100 KB); nothing else touched.
