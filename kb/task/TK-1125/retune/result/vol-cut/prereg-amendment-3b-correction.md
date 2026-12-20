# TK-1125 vol-cut: correction to PS-1435 (the label of the cumulative lines), registered 20.12.2026 AFTER the cumulative lines were first seen

**The error.** PS-1435 says the cumulative line gives the positions and the net $ of ALL positions with NATR3 > X as «what a cut «> X» would throw (a positive net = the cut loses that money)». In this study's notation (PS-1433, README Headline item 2) the form «> X» KEEPS NATR3 above X and THROWS NATR3 <= X. So the registered number is the KEPT book of «> X», not the thrown part. The computation is unchanged; only its label was wrong.

**What had been read when this was noticed.** The 18 cumulative lines (kept book) and the per-bin medians of run-H best, class i (3 months) and the whole open set (October). Not read: the per-bin tables of run-H rank 7 and `ctrl:1`, the bands, the coin-day columns beyond what is quoted above.

**The fix.** For each threshold the output now prints both parts: KEPT (positions and net $ with NATR3 > X, as registered, median over the 4 phases [min - max]) and THROWN (the total minus the kept, per phase: a complement, no new information, added after the error was noticed). A thrown net > 0 means the form loses that money. Everything else in PS-1435 (bins, cells, statistics, reading rule) is unchanged.

## Drop basis: none
This correction removes 0 positions, 0 cells, 0 rules; label only.
