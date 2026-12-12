### Perf issue

**You own the measurement story. Plan, review, verify the numbers.** Tie every fix to a measurement; do not read source instead of measuring.

1. Capture a baseline on the production path with real data, before / after on the real runtime, never a micro-bench alone. Vet the baseline and each later number: explain it, name its noise.
2. Ground hypotheses in the profile; do not claim a ceiling without running it. Try the performance mantras in order, cheapest first, and stop when an earlier one meets the target: 1 don't do it · 2 do it, but don't do it again · 3 do it less · 4 do it later · 5 do it when they're not looking · 6 do it concurrently · 7 do it cheaper.
3. Plan the fix from the trace. Delegate implementation to an `executor` (brief per `SKILL.md`), one fix per attempt, each verified before the next. Review the diff; capture a post-fix trace.
4. Compare the two artifacts mechanically (outputs byte for byte, or a diff). «Inconclusive» or wrong-surface is not a pass; flag it.
5. Put the numbers in the task card / notes file the project uses.
6. Run **Landing**.

**Reply:** baseline number, post-fix number, delta, artifact path.
