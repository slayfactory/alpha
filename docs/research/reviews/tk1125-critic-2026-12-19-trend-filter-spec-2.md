# TK-1125 critic, second reading: trend filter spec v2 (`kb/task/TK-1125/trend-filter/SPEC.md`, branch `t3/tk1125-trend-filter-rust` @ 3211b656d, decision В-343) — 19.12.2026

Owner words: «как закончишь начни считать варианты с отменой торговли на трендах, разного рода. надо несколько концепций придумать и их протитровать» · «типа сильный тренд / умеренный / просто тренд / хуенд / какой то еще тренд / флет» · «как накидаешь пусть критик посмотрит на то как выглядит спека и на новые все штуки проверит» · «я вроде говорил что если идёт ровно и даёт пики это наше».

Read: SPEC.md v2 (176 lines, `git show 3211b656d`), the В-343 diff, my first record (`t3/tk1125-trend-skip-spec-critic` @ 2402fc5c2), `src/wickwalk/blocknull.rs` at 3211b656d (`coin_fills` :228, `coin_dd` :271: the per-draw MTM drawdown from additive per-fill marks, so the measured 2 050 part-draws/s already includes a drawdown per draw).

**Verdict: FIX** (text, no-walk re-reads of the existing draws, ≤ 64 added walks ≈ 1 min). The ten items of the first record are in the text; two of them are closed only in part (F4 matches the level of volatility but not its burst; F5 / F6 size-match the per-part bar but not `z`, `b_M` and the chance count). No blocker to the design; nothing ran; a label, not a closure.

Scope vs owner words: all six example names present; «флет» now in both directions (C7 keep, C7c cancel, В-343 summary 3); «ровно и даёт пики» measured twice (C8 low Y × ER, C8q quiet bar + spikes). 94 cells remain a titration of his list, not a fan-out: in scope.
Speed first: n/a for this review (nothing ran). Cost re-done: walks 1 504 + 16 + 48 = 1 568 / 1.207 = 1 299 s = 21.7 min; nulls 2 × 94 × 16 × 500 = 1 504 000 part-draws / 2 050 = 734 s, / 881 = 1 707 s; E4 160 × 3.1 = 496 s; R3 160 / 1.207 = 133 s; total 46.4 – 62.7 min (модель on measured rates) — believable; the new per-draw statistics (§ 8) need the drawdown blocknull already computes per draw, so the measured rate holds; FIX 2 adds ≤ 64 walks ≈ 53 s.
False positive: n/a — no result yet. Protocol-level: (a) `z`, the best-of-94 bar and the selection split standardise on R2 draws only, and R2 is not size-matched there (FIX 1); (b) a C1 – C4 cell can beat R3 by being a volatility-BURST filter (`Y_W = ER_W · P_W / (N · √W)`), not a trend filter (FIX 2); (c) the p95 of the by-chance label count from independent per-cell draws is narrower than for 94 dependent cells (FIX 3).
False negative: n/a — no variants run. Protocol-level: R3 ranks a coin-part's fills by `natf` over the whole month (not causal), a stronger rival than any tradable vol rule, so «vol-proxy» can hit a real trend effect (FIX 4: name it); the «size unmatched» exclusion can leave a cell with < 6 countable parts and no chance of H1 (shown, acceptable).

## 1. The ten items of the first record

| F | item | v2 | state |
|---|---|---|---|
| 1 | «флет» as a cancel regime | C7c «flat AND `S_W = 0`», 6 cells, В-343 summary 3, E7 prints the share | closed |
| 2 | quietness for «ровно» | `Qt_W` = median TR / `N_{m−W}`, C8q 8 cells, sorted sliding window | closed; § 2 unknown rule still names only C7, C8, and what `Qt_W` measures is unstated (FIX 5) |
| 3 | overlap of the Y × ER concepts | E8: Jaccard of refused sets, every pair; Spearman Y vs ER per coin, per W; ≥ 70 % pairs named one measure | closed; «best cells» of E8 must be the month-B picks (FIX 6) |
| 4 | vol-matched comparator | R3: the `n_c` highest-`natf` fills per coin-part, 160 walks, «vol-proxy» suffix | partly: level, not burst (FIX 2); the 6-of-8 rule ambiguous, non-causal rank unstated (FIX 4) |
| 5 | R2 refused count matched | p5 / p50 / p95 printed, «size unmatched» excludes the part from `a_M`, `b_M` | partly: «half» still lets R2 refuse 50 % of the cell's fills in a counted part; `z` and `b_M` read R2 only (FIX 1) |
| 6 | chance label count over the grid | `regimelabels` on 500 R2 draw-grids, mean and p95 beside the observed; «grid-wide» for a best-cell sentence | partly: R2 only, independent cells, no registered reading (FIX 1, FIX 3) |
| 7 | pick on B, read on A | best cell per concept by `z^B`, month A read with a best-of-10 bar and the sign of B | closed (B is the earlier month, so the read is forward in time); inherits FIX 1 through `z` |
| 8 | statistics named, C6 deque, gate wall | `m_p`, `dd_p`, `m̃`, `z` defined on the observed `K_p`; deque; `wall.txt` | closed |
| 9 | 8 parts = 2 bases × 4 phases | stated in § 2, § 7, § 12; `common.csv`; C2 «diagnostic band of C1» | closed |
| 10 | edge count, queue loss | `edge_ref` / `edge_all`, E9; queue loss named | closed; «flips» overstates: these fills COULD flip (FIX 6) |

## 2. Look-ahead of the new items

* `Qt_W`: TR of bars `m−W … m−1` (each reads `c_{k−1}`), denominator `N_{m−W}` from the 180 bars before the window: causal. Its threshold: fit period before the month, as the other features. No leak.
* C7c: flat state and `S_W` from bars `≤ m − 1`: causal. With / against split: sign of `R_W` at the print: causal.
* R3: each fill's `natf` is causal, but the choice of WHICH `n_c` fills is a rank over the whole coin-part month. It is a control, not a rule, so no leak enters the cell; it only makes the rival stronger (FIX 4).
* Selection split: pick on month B (14.09 – 13.10), read month A (14.10 – 13.11); A's thresholds fit 15.08 – 13.10 on features only. No result enters the read month's choice.
* E8 Spearman on the fit period only: no month data.
* Nothing new looks ahead.

## 3. Reading rule and multiple testing for 94 cells

* Per-part bar `max(R1 p95, R2 p95)`: R1 is exactly size-matched, so `a_M` is safe. `b_M` (`dd_p` below the R2 p5) and `z` (mean, sd of R2 only) are not: an R2 draw that refuses fewer fills has a narrower `m̃` spread, so `|z|` grows, and a higher `dd_p` p5, so `b_M` is easier. The «size unmatched» cut at half the count does not reach `z` at all. → FIX 1.
* Best-of-94 with independent per-cell draws: strict side, as the spec says (the max of independent draws exceeds that of dependent ones). Kept.
* By-chance label count: the MEAN over draw-grids is right whatever the dependence; the p95 of a COUNT over independent cells is smaller than over 94 strongly dependent cells (dependence widens the count's tail), so «observed above chance p95» is too easy. The spec prints it with no registered sentence. → FIX 3.
* H1 = `a_M ≥ 6` OR `b_M ≥ 6` with `r > f` in ONE month remains a loose tier; with the chance count (FIX 3) and the selection split beside it, acceptable as a titration map.

## 4. New things: reuse, cost

* `regime.rs` features by prefix sums, deque, sorted window: no duplicate (first record § 4). R3 and the edge count come from the same gate pass: no new module.
* blocknull per-draw `dd_p`: `coin_dd` (:271) already marks per draw from additive per-fill marks; E3 checks the draws' money against a re-walk but not their drawdown, which feeds `b_M` → FIX 6.
* Cost: § Speed first; believable.

## FIX (numbered; `file:line → change`)

1. `SPEC.md:69–70, 93, 98` → compute `z`, the best-of-94 bar and the selection-split bar under R1 draws as well as R2 (the R1 draws exist, no walk); a cell is «grid-wide» / passes the split only under BOTH; `b_M` counts a part when `dd_p` is below the base AND below `min(R1 p5, R2 p5)`; the by-chance count is run on R1 draw-grids too and the larger count is printed as the chance count.
2. `SPEC.md:78` → add R3b for the best cell of C1, C2, C3, C4 (the Y-based concepts): per coin-part refuse the same `n_c` fills with the highest `V_W = P_W / (N_{m−W} · √W)` at the cell's `W` at the print (from the gate, causal), walk it (≤ 4 × 16 = 64 walks ≈ 53 s at 1.207/s, модель); «vol-proxy» if the cell does not beat R3 OR R3b.
3. `SPEC.md:69 (5), 102` → R1 draws seeded by (draw, coin, part) only, the cell taking the first `n_c` fills of that permutation (nested across cells, so the draw-grid keeps some of the real grid's dependence); register the sentence: «observed label count ≤ chance mean → the labels are what chance gives; above the chance p95 → more than chance; between → not decided», and say the p95 from per-cell draws is a lower bound of the true spread.
4. `SPEC.md:78, 101` → «beats R3 on ≥ 6 of 8 parts» = parts where the cell beats R3 in `m_p` AND in `dd_p` at the same part; name that R3's month-wide `natf` rank is not causal (a stronger rival than a tradable rule), so a «vol-proxy» suffix reads «not separated from volatility», not «no trend effect».
5. `SPEC.md:29, 43` → the unknown rule names the three keep sets C7, C8, C8q: a keep set refuses when ANY conjunct is KNOWN false, never on an unknown; state that `Qt_W` is the ordinary bar against the 3-h mean bar BEFORE the window (spikes included in the denominator), so a steadily quiet coin is not «quiet» by `Qt_W`; the coin-absolute variant (median TR / price, quantile over the 60 fit days) is named as the next variant, not added.
6. Text: `SPEC.md:115` E8's «best cells» = the month-B picks of § 5; `SPEC.md:110` E3 also compares each draw's per-coin MTM drawdown with the re-walk (it feeds `b_M`); `SPEC.md:111–112` E4 / E5 «≤ 8» → «≤ 10» (ten concepts); `SPEC.md:28, 116` «verdict flips» → «could flip», or E9 recomputes those fills with bars `≤ m − 2` and prints the actual flips.

Cell count unchanged (94); walks + 64 (R3b); all ≈ 47 – 64 min on srv (модель).

## Development (relay uncut)

* Works as designed: the ten first-record items are in the text with homes; causality holds for every new feature; the pick-on-B / read-on-A split is a real forward check inside the seen data; the cost is measured-rate × count.
* Next, by chance × cost: (1) FIX 1 – 6, then register; (2) if «vol-proxy» dominates, the burst / level split of R3 / R3b already says which part of volatility the cell rides — a vol-burst cancel rule is then the cheaper concept to titrate; (3) the coin-absolute quietness (FIX 5) as C8a, 8 cells, if C8q and C8 disagree; (4) the direction-aware C1 / C3 and the BTC concept as in the first record.
