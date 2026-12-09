# TK-968 PS-1268 + sanity — critic re-check (09.12.2026)

Verdict: **FIX (3)**. The feature pass tk968-feat may keep running. Q1 reading and the engine/money step wait for the 3 items.

Checked by me:
- PS-1268 matches the 7 FIX items one for one, written as required. Closed.
- c5n gate: `cmp` of `short-trades.csv` gave equal files for 17/17 windows (y07–y12, m01–m06, n1, wa, wb, wc, fwd). Closed.
- Park vs TK-954 (`code/cmp954.py smoke`, re-run): 0,845 of 277 479 cells are within 2 %. The diffs are not small or random:
  - BEATUSDT 1766605517945: sell60 is ×32, buy60 is ×29, blink_bids is ×3. This is a different trade stream, not the ±1 % normals.
  - blink_bids is high in every smoke setup (×1,02…×1,41, median ≈ ×1,09). That is a systematic bias, not noise. The top differing features are ladder_b30/b10/a30/a10, rate1_ratio, park_wall_blink, blink_*.
  - The executor's explanation (normals ±1 %, view-only row stream) is asserted, not shown.
- Uncommitted change `tools/p42/tk954/park.py`: refactors `_one` → `compute` and adds EXTRA columns. Prereg says «definitions unchanged». This must be proven on the same input.

FIX:
1. Code vs data split: run the new `park.compute` on the OLD TK-954 window input for the same smoke setups. It must be 100 % equal (exact, or float-eps). If not, it is a code bug: fix it before reading anything.
2. Show the data causes:
   - BEATUSDT ×32 trades: count trades in that minute in TK-955 vs TK-954 vs binance.vision aggTrades, and say which is right.
   - Systematic blink/ladder shift: one example frame, row by row, with the mechanism.
   - Report the per-year equal share (the smoke set has both years). A year-dependent shift would bias the cross-year models.
3. The 45 «no normal» drops: give a table by year · month · coin · class (trade stop / small / win, touch, no-fill), with the reason normals are missing. Check whether this links to В-266 (history now starts 28.06.2025, which hits early y07). Check that dropped trades get the base action in Q3 (no fire), and say so in the report. If more than 10 % of one year's stops are dropped → «не ясно» for that year's stop cells.

## Addendum — the moment deviation and q2.py (coordinator request)

**Moments vs the owner's words** («за 3 минуты до сетапа сам сетап и после 3 минуты»):
- Merging «signal» and «base entry» into one moment is correct: entry − signal is milliseconds. It cuts trials, so it is not a loss.
- The «+ 60 s» moment is not new. PS-1267 already listed it, so the deviation note is wrong and should be removed.
- GAP: «после 3 минуты» means the whole 3 minutes after the setup. q1.py `moments` reads only the snapshots at +60 s and +180 s. The before-side has `pre` = max over [t − 3 min, t), but the after-side has no summary.
- FIX 4: add `post` = max AND min over (t, t + 3 min], only for trades still open at +3 min. Those are the e180 trades, and this way no stop move leaks in by construction. Also add `pre_min` next to `pre`. Both are descriptive, and the trial counter is updated. File it as a PS amendment before Q1 runs.

**q2.py (read, not run):**
- FIX 5: the training rows are all positives plus 1/4 of the negatives (`trn = tr[yv[tr] | (tr % 4 == 0)]`). This is not in the prereg («no tuning»). It shifts the θ_q for q 2 % that the engine entry-timing cells use. Either train on all rows, or declare it in the amendment and report the realised test-year fire share per cell (PS-1268 item 7).
- FIX 6: family sets use a 200-draw bootstrap (`draws=... else 200`), but PS-1268 says 2 000 draws on every AUC. Use 2 000, or amend.
- FIX 7: `pick[tr_y]` is None when no SR cell reaches 5 fires, and then the script crashes. Handle it with «SR n/a», no verdict.
- FIX 8: q2.py and q1.py are untested. Before the full run, add a synthetic test on a tiny frame set:
  - a planted feature equal to the label gives AUC ≈ 1 and precision ≈ 1;
  - a shuffled one gives AUC ≈ 0,5;
  - SR(k, s) first fires match a hand count on 2 setups;
  - adverse-move fires match a hand count, with the short direction (mid up);
  - θ matching gives the same number of firing setups as SR on the hold-out.
