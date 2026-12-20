# TK-1125 volatility cut-off study: amendment to PS-1433 Part 2 (critic FIX), registered BEFORE any NATR money of the study is read

Tune months only (Oct 1-31, Nov 1-30, Dec 1-18 2026); Feb - Jul not read; no stage 3; no verdict. Branch `t3/tk1125-vol-cut`. What was read before this entry: nothing of the study (no label dump, no profile, no form cell has run; the code is not yet compiled). The critic record `docs/research/reviews/tk1125-critic-2026-12-20-ps1433-part2.md` (20.12.2026) read the executor's choices (i) - (ix) of PS-1433 Part 2 against the mechanism record: (i), (ii), (v) - (viii) PASS; (iii), (iv), (ix) and the window-set count FIX. Owner words behind it: «пр отсечку по волатильности имел в виду какой натр лучше работает … или И меньше И больше, если в диапазоне натра будут лучшие варики» · «нельзя делать процентили» · «не мы пока считаем по месяцам. с обнулением». The replacement text below is the critic's, verbatim.

**Amendment to PS-1433 Part 2, registered before any money of the study is read (critic record `docs/research/reviews/tk1125-critic-2026-12-20-ps1433-part2.md`).**

(iii′) In Z′ and in rule (f) for Z′ the month drawdown of a book is floored at the absolute value of the worst single position of the whole (no-cut) book of the same centre, phase and month (the one loss the strategy can always make), printed beside each month; never below 1 $. The floor depends on money only, not on NATR, so it is the same in every re-deal. It replaces the 1 $ floor.

(iv′) The re-deal is one permutation per (centre, draw), shared by the 4 phases: within each month the blocks (coin × UTC day) of the union of the 4 phases are put in one seeded random order (splitmix64, seed 1125 xor centre / draw; no phase in the seed), and each phase deals its NATR values in that order to its own blocks present in it. The null of a draw = the largest, over the forms, of the median over the 4 phases of Z (and of Z′). It replaces «each phase dealt with its own seeded stream».

(vi′) Rule (e) for the label «cuts drawdown» uses S′ (the month term of Z′) in place of S.

(viii′) The engine-cell column is printed as «engine minus kept, net count» and its net $, not as positions taken because the slot was free.

(ix′) The ruler guard labels, it does not drop (В-350): all 8 edges and the 44 forms run whatever s is; if s > 0.41, the edges 0.18, 0.35, 0.71 and every form that uses them carry «below ruler resolution» in tables 2 – 3, and the re-deal maximum stays over all 44 forms. Drop basis row N5 now reads: removes 0; label only. Cells: 135 a window set always.

(W) Window sets. Label words («cuts a loss», «cuts drawdown», «slot-driven») are given on class i and the open set only, as § 2 / § 4 name them; on each the bar of rule (b) is ≥ 975 of 1 000 (the 950 split over the 2 sets). Classes ii, iii, iv run and print tables 1 – 3 with Z, Z′ and the re-deal count, without a label word. Every label reads «best of 44 forms × 3 centres × 2 window sets, 3 tune months, 0 untuned days». The trial counter is unchanged (distinct base strings).

**What the executor fixes in execution (no new search, no new cell):** the month of a position is the tune block (Oct, Nov, Dec 1 - 18); table rows print «positions kept / thrown», «net $ kept / thrown», win rate, month drawdown with a reset to 0; the guard s and its label are printed with step 0; the form cells file is always 135 rows; the profile run and the label dumps are unchanged by this amendment (they hold no NATR form).

**Drop basis, row N5 (replaces the row of PS-1433 Part 1):** N5 ruler guard | ours | s > 41 % puts «below ruler resolution» on edges 0.18, 0.35, 0.71 and their forms | n/a | removes 0 trades and 0 cells; label only. Drop basis after this amendment: 11 conditions, 0 checked as detectors, 11 only label; nothing is removed by this study.
