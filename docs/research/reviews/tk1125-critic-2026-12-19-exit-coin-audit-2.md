# TK-1125 critic, second reading: exit and coin SPEC rev 2 (В-345) — 19.12.2026

Read: `t3/tk1125-exit-target-coin-audit` @ db22e2a35. Files: `kb/task/TK-1125/exit-and-coin/SPEC.md` rev 2, `t1-return.csv`, `t23-lots.csv`, `wall.txt`, `src/wickwalk/exitarith.rs`, `exitaudit.rs` (the T2 trigger call) and the `position.rs` header. Rev 1 at 1cf8a3c97 was read for the grids. First record: `tk1125-critic-2026-12-19-exit-coin-audit.md` (f80c37571, FIX F1 – F6). Nothing was run except one awk recount over `t23-lots.csv`: 26 rows, 0 with removed `$` ≤ 0, minimum +74.21 $.

**Verdict: FIX.** F1 – F6 are closed in the text. Two new items change the compute: N1 (most of the spec is arithmetic, not walker cells) and N2 (T1 has no honest end under В-333). The other four are text-only.

Scope vs owner words: his five points are each covered. T2 / T3 as add-guards are answered by arithmetic: they lose. His «за пару минут» and «отрыв от калмана» can still only reach the one-fill losers through an entry gate (item 2). «На истории» stays unmeasured, and the spec says so. The take levels of «вот тебе тейки на тесты» are still for the coordinator to check.
Speed first: the audit took 14.9 s (measured). With the fills file fixed, every lot-removal rule is exact arithmetic on the stored lot rows: T2, T3, «rest of the window», T4 and their R1 / R4 draws. Only T1 changes the exit, so only T1 needs a walker cell.
False positive: T1's «without forced closes» arm removes exactly the positions that T1 makes worse. It is conditioned on the outcome, so it can only flag «not decided». The T1 return count assumes a fill at the floor, but the order rests at max(centre, floor).
False negative: dropping T2 / T3 says nothing about the one-fill losers (A 94 / −667 $, B 95 / −530 $). An entry gate is the only rule inside В-333 that can reach them.

Owner words: «а почему достижение тейков ниже входа любого? а тейк тут достижение калмана чтоли?» · «видишь в сделке конкретный провал. и не за час два, а за пару минут!» · «также отрыв от калмана значительный. ужно проверять» · «+характер монеты надо смотреть» · «вот тебе тейки на тесты».

## 1. F1 – F6

| item | state | line |
|---|---|---|
| F1 T1 hold / never back | **closed (text)**, new N2 | The forced close is declared a hidden time-out, and the window-end close is declared in § 3 and § 5. The counts are per cell: 29 / 27 never come back, with the longest hold and the joins. The label is given with and without the forced closes. The count already gives «not decided»: +411 $ in A against −707 $ in B at m = 0. |
| F2 T1 controls | **closed** | R4 and R1 are dropped for T1. R1′ (the centre exit delayed by T1's own extensions) is a real null. At the return the lagging centre usually sits under the floor, so R1′ does not copy T1. |
| F3 A1 ambiguous, arithmetic | **closed**, new N1 | A1 means «until the position closes». The arithmetic gives 26 of 26 cell-months positive (recounted here). Wrong: § 3 and § 7 say «rest of the window» needs a walker cell (N1). |
| F4 T4 grid | **closed** | Grid 6 → 2 cells, (0.5, 5) and (0.75, 5). The cut is marked post-count. It used the touched counts, not `$`. |
| F5 T4 proxy | **closed (text)** | «Cannot see: the owner's object is not measured». A second proxy from the whole tape is defined and not run. That fix was one of the two options allowed. |
| F6 trials | **closed (text)** | 18 cells. The 8 choices are said to be non-independent, and the month split is the replication (§ 5). |

## 2. T2 / T3 after 26 of 26: drop them as add-guards, reshape as an entry gate

* **Drop A1-until-close.** In `onepos` the exit is the centre for the whole covered size, with no volume model (`position.rs:3-10`). Removing later lots therefore changes neither the exit time nor its price. The money change is the minus of the removed lots' stored `$`, which is negative in every cell and both months. A walker run would print the same number.
* **A «reduce» is no rescue.** Half-size adds are a scaled copy of the same arithmetic: −0.5 × the removed `$`, still negative. A partial exit at the trigger is a stop or a taker exit, which is outside В-333 and needs his word.
* **Aiming at the one-fill losers** is only possible with an entry gate: refuse the first fill after a fast fall, or at a large distance from the centre. A1 has nothing to cancel there. That gate is the trigger family of the trend-filter spec (K2 and the tick gate of v7 / v8). It must join that grid and its best-of-N, not open a new family.
* The 13 T2 / T3 cells have been read (the arithmetic counts as a look), so they stay in N for the bar (N4).

## 3. T1 «never comes back» (29 / 27) under В-333

* **Declared: yes.** The walker closes these positions as a taker at the window's last print (`position.rs:10`, `:316`). The spec calls this a hidden time-out of up to 2.1 h and counts it per cell.
* **Closed honestly: no (N2, compute-affecting).** The window end is an artefact of the walker («two windows of a coin do not join»). The live robot would carry the position. At m = 0 the window end alone turns T1's sign: these positions go −1 231 → −3 338 $ in A and −1 372 → −3 533 $ in B.
* **The «without» arm is not a fix (N3, text).** Dropping those positions from both arms keeps only the positions that T1 helps. It may only show the flip. It may never carry V1.
* **The fix: one end that is not a time rule.** Carry each never position on the coin's continuous tape across windows, until the first print through the floor or the end of the month's data. Report it as open there: mark-to-market, maximum adverse MTM in % of the coin capital, and capital-hours locked. Then label T1 on that.

## 4. The code committed after the run: no look-ahead in the counts

* The grids in `exitarith.rs` match the rev-1 SPEC, committed at 16:55 before the 17:40 counts: T1 m {0, 5, 10}; T2 {1, 2, 5} min × {0.5, 1, 2} %; T3 {100, 200, 400, 800}; T4 Rc {0.25, 0.5, 0.75} × n_min {5, 10}.
* The T2 trigger reads only [t_open, min(t_open + m, t_close)] (`exitaudit.rs:487-488`), which is causal.
* The other code choices are walker conventions, not thresholds tuned on `$`: a print through by more than half a tick, `LAT` = 4 ms with a strict >, the floor at the average entry at the base exit.
* The counts are deterministic and pinned to a binary hash (`wall.txt`). The only gap is provenance, not look-ahead.
* What is approximate is T1, and it is approximate in the arithmetic, not in the timing. The fill is assumed at the floor, but the order rests at max(centre, floor). The joining adds (A 8, B 17) would also lower the floor. Both are walker questions (N5).

## 5. New items

* **N1 (compute-affecting, saves cells).** «Rest of the window» drops every fill of the window after the trigger + `LAT`. The current position exits at the same centre print, and the later positions vanish whole. That is arithmetic on the stored rows. The «a later position loses its first lot» case happens only under a partial removal, which this rule never makes. T4 refuses whole windows, so it is arithmetic too, and so are the R1 / R4 draws of both. Count them before any walker code.
  * The only exception is a lot added within `lat` before the exit (it «stays: the position goes on»). Count those lots per cell.
  * State whether T4's history R uses the would-be fills of refused windows. The fills file holds them, so there is no feedback.
  * Preview from the audit's per-position class at (0.5, 5): +189 $ in A, −56 $ in B. The sign already differs between the months. This is per position, not per window, so it is a preview, not a label.
* **N2 (compute-affecting).** The T1 end, as in § 3.
* **N3 (text).** The «without» arm of T1 is conditioned on the outcome. It may flag «not decided» only.
* **N4 (text).** N stays 18. The T2 / T3 cells are read by arithmetic, and they count in N even if they are never built. Say so in § 4.
* **N5 (text).** The T1 numbers in § 1.1 are first-order. The order rests at max(centre, floor), so the return time is neither an upper nor a lower bound. The joins (8 / 17) are not in the `$`. Say it beside the table.
* **N6 (text).** In § 3 and § 7, replace «rest of the window needs a walker cell» with the arithmetic of N1.

## 6. Order

1. The N1 arithmetic (seconds): rest-of-window per T2 / T3 cell, and T4 per window with its R1 / R4 draws.
2. The T1 walker cell with the N2 end and R1′.
3. The critic reads the numbers and the reworded §§ 3 – 7.
4. Registration, for T1 only and for whatever N1 leaves with a sign that holds in both months.
