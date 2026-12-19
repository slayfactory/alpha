# TK-1125 critic: the exit T1 raw-tape read (README § 6.8, Chronicle L-1037)

Branch `t3/tk1125-exit-t1-tape-2` @ 3f3fdc41a. Read: README § 6.8, `t1/tape/exittape-{rows,sums,z,coincut}.tsv`, `exittape-check.txt`, `t1/exitt1.csv`, PS-1430, L-1037, my earlier record `tk1125-critic-2026-12-19-exit-t1-result.md` (F1 – F8). Owner words: «видишь в сделке конкретный провал… за пару минут!» · «вот тебе тейки на тесты» (В-345). All counts below are recomputed from the committed files (measured). Where an sd comes from the stored p5 / p95, it is a model.

**Verdict: AMEND.** The tape read is sound. 482 of 482 open rows match the cache's price, the 590 control rows reproduce at Σ +0.00 `$`, and the sums tie out (A m0: 15 288.61 = 11 426.04 + 3 862.57). The label V0 follows from PS-1430, and it follows strictly, not just with «VC not computed» (item 1). Five text additions are needed before the result reaches the owner. They cover: what F4 c can and cannot change (2), plain `$` per choice against the base and against the control (3), the worst marks that carry A's carried leg (4), the m-pattern in A (5), and two minor points (6).

## Answers

1. **Does V0 follow from PS-1430?** Yes. V1 needs ≥ 6 of 8 choices above the bar, and the count is 0 of 8 at every margin. VC can also be settled from the stored tables. In all 48 parts `r1p_p5 < r1p_mean`, and `(mean − p5)/(p95 − p5)` is ≥ 0.43, so the draws are close to symmetric. The 5th percentile of the draws' pooled `z` is therefore negative. The low bar is the 5th percentile of the WORST `z` over the 3 margins, so it is lower still. All 24 tape `z` are positive (0.79 – 1.61), so none is below the low bar. VC is impossible, and the label is V0. The caveat is that the numerator is on the tape while R1′ is on the cache (item 2).
2. **Plain `$`, per choice, per month (tape; sum of 8 / 8; one strategy runs one choice; m = 0 / 5 / 10).**
   - Against the base: A +1 911 / +2 003 / +2 079 `$` (the base alone makes +2 299 … +2 344). B +980 / +829 / +918 `$` (the base makes +640 … +794).
   - Against the control (R1′ mean): A +2 985 / +2 936 / +3 007 `$`, because R1′'s mean is −1 074 … −928 in A. B +817 / +714 / +890 `$`.
   - Noise: the R1′ spread is sd ≈ 2 450 – 2 540 `$` per choice in A and 1 450 – 1 630 `$` in B (model, (p95 − p5)/3.29). The gain is about 1.2 – 1.6 sd pooled, which matches the tape `z`.
   - **Is it real?** Partly. In A it is positive in 8 of 8 choices at every margin, and +1 269 … +1 420 `$` per choice even without QUSDT. In B it is one coin: without QUSDT it is −29 … −109 `$` per choice. In neither month is it separable from the delayed-exit control at the bar. A's carried leg rests on positions that ran far beyond their own size (item 4).
3. **Why does A rise with m on the tape and fall on the cache?** It is two single positions, not a margin effect.
   - Cache fall: the AINUSDT short, 6 lots, is touched in the two ph500 parts at m = 10. The cache marks it at −5 861.53 `$` (open), against a base of −124.88. That costs −5 737 per part, −11 473 in total. Without it the cache would also rise from m = 5 to m = 10. On the tape it fills at the floor (+3.24).
   - Tape rise: from m = 0 to m = 10 the tape sum of A rises by +1 342. The carried rows alone rise by +3 454, and +2 967 of that is one coin. The IRYSUSDT short, 4 lots, is touched only at m = 10 (`r0-ph0`, `W10s10-ph0`). Its base is −1 479.47, its tape exit +2.08, so it gains +1 481.55 per part. Its tape worst mark is −17 346 `$` on a 2 000 `$` position. The in-window floor exits of A fall by −2 113 (11 426 → 9 313).
4. **Does the unread F4 c leave the verdict open?** For the label, almost no; for the ranking, yes. The bar is about scale-free, so F4 c moves `z` through R1′'s mean and sd.
   - What V1 would take: 6 of 8 choices above the bar. The 6th-best ratio bar / best tape `z` is 1.64. R1′ on the tape would have to raise `z` by 64 % in 6 choices. That is as large as the whole move T1's own correction made on the phase-750 pair (3.0 → 1.5), in the opposite direction.
   - Direction: unknown. The cache flatters R1′'s gap exits in the same way it flattered T1's. R1′ rests at the centre, not at a floor, so its tape fill can land below the cache price, not about 0. Its open marks are biased the other way, and they likely widen its sd.
   - Closest choices: `r0-ph500` m = 10 needs ×1.08 (1.33 against 1.43), and `r0-ph750` needs ×1.18. So which choice is «nearest» is open; the label is not.
5. **Next step for the owner's «тейки».** See item 7. The recommendation is first the worst-mark split of T1 (no run), then F4 c.

## Items

**1 (label line).** In § 6.8 and L-1037, replace «VC not computed: the low bar per choice is not in the stored tables» with: «VC impossible: the low bar < 0, since r1p_p5 < r1p_mean in 48 of 48 parts and the worst of 3 margins is lower still; all 24 tape `z` > 0. Label V0.»

**2 (F4 c, bound).** Add the reach of F4 c: V1 needs `z` ×1.64 in 6 of 8 choices; the nearest single choice needs ×1.08 (`r0-ph500` m10). The label is unlikely to change, and the ranking of choices is open. It is not «may be too high or too low by an amount that is not measured» with no size.

**3 (plain `$`).** Next to the 8-choice sums, add per choice per month against the base and against the R1′ mean with its sd: the numbers of answer 2. The 8-choice sums repeat shared positions up to 8 times, and to the owner they read as a strategy's money. They are not.

**4 (worst marks, the «провал» in the trade; major for the reading).** In A, the carried rows (the three groups) gain +3 863 / +4 234 / +7 317 `$` against the base (8 choices; m = 0 / 5 / 10). Of that, +5 668 / +5 672 / +8 642 comes from 11 / 11 / 13 rows whose tape worst mark exceeds their own notional (lots × 500 `$`). These are three shorts: AGTUSDT (3 – 5 lots), IRYSUSDT (1 – 4 lots, worst −13 326 / −17 346 `$`) and UAIUSDT (2 – 4 lots). Without them the carried leg of A is −1 805 / −1 438 / −1 325 `$`. B has 0 such rows (worst −1 437 `$`). A's solid part is the in-window floor exits: +11 426 / +11 788 / +9 313 `$` (8 choices) = +1 428 / +1 474 / +1 164 per choice. Print this split. Surviving a mark of 1.2 – 8.9× the position is a risk question for the owner (money and margin), not a research fork.

**5 (m-pattern).** Add answer 3 as one line: the cache fall is the AINUSDT open mark, and the tape rise is the IRYSUSDT 4-lot short touched only at m10. Neither is a margin effect.

**6 (minor).** (a) 161 against 160 positions is still untraced. Name the extra position (one line from `exittape-positions.tsv` against the resume list), or state that the list was hand-written. (b) The tape walker filled at the floor in 1 337 of 1 337 rows (`real_at_centre` false everywhere). Say so: on the tape T1 is «exit at entry + fees + m, or hold». The live centre never bound.

**7 (next step).** (a) No run: the item-4 split per month and per choice, plus the per-position list of the carried rows with their worst mark against notional. This is the «конкретный провал» view the owner asked for, and it decides whether the carried leg is worth anything. (b) F4 c: the same `exittape` reader on R1′'s carried positions, with a fixed subset of the 500 draws if all 500 are too many (the base is 177 s for 1 337 rows). It makes the comparison tape against tape and settles the ranking of answer 4. (c) A floor with a cap on the adverse mark or on the hold would keep the in-window part and drop the carried leg. PS-1430 lists «a stop… the exit time-out» as not read, and the base has no exit time-out by В-333. That makes (c) an owner decision (risk), not a step the coordinator launches.

## Summary lines

* **Scope vs owner words:** «вот тебе тейки на тесты»: the read tests the take at the floor on the real ticks, as asked. «конкретный провал» is answered by § 6.8's per-position tables, but only for the open / centre groups. The positions that make A's money and their −13 – −17 k `$` worst marks are not shown (item 4).
* **Speed first:** read only, no run. Item 7 a needs no run (`exittape-rows.tsv` holds `real_mae_usd`, `n_open` and `walker_usd`). Item 7 b is one reader pass, base 177 s, on R1′'s carried positions.
* **False positive:** reading A's +1.9 – 2.1 k `$` per choice as the floor's edge. 0.7 – 1.1 k of it is three shorts that rode marks beyond their own size, and the rest is not separable from the delayed-exit control at the bar (`z` 0.79 – 1.61 against 1.43 – 2.21).
* **False negative:** F4 c is unread. If R1′ loses its own gap flattery on the tape, `z` rises, and `r0-ph500` / `r0-ph750` need only ×1.08 / ×1.18 to clear the bar. The in-window floor exits of A (+1.2 – 1.5 k `$` per choice, broad, 8 of 8 positive) are a working part that V0 does not rule out.
