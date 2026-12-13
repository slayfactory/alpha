### Perf issue

**You own the measurement story. Plan, review, verify the numbers.** Tie every fix to a measurement; do not read source instead of measuring.

0. **Speed is an axiom** (В-305): the fastest existing path (`--sig-cache`, sidecar, PGO, `--jobs`; the queue driver when TK-1054 part 2 lands) is the default of every run; the speedup task itself has srv priority over research compute (owner 25.11: «ускорение не можем сделать потому что идет просчет / такая логика?») — compute pauses at a batch boundary, never run beside a measurement. Heavy measurements (tens of minutes, 4–7 threads) go into HOLD windows, only where a running unit honours a HOLD file: create it right before the run, lift it the moment the run exits, tell the coordinator. The old paths (`/data/p42-tk700/HOLD-a3`, `/data/p42-tk674c/HOLD`, `/data/perf/HOLD`) belonged to the `arb-stats` unit, which is off (srv 13.12, измерено: no arb unit, none of the three files exists) — name the live HOLD path in the brief before relying on one; only for levers estimated ≥ 5 % CPU of the full call; lift between runs if idle > 10 min. Short Nice'd builds and gates need no window.
1. Capture a baseline on the production path with real data, before / after on the real runtime, never a bench (В-20, В-21: `docs/research/RULEBOOK.md` §3; a speedup never skips a tick, В-184). Run it on srv at a batch boundary, not beside production. Vet the baseline, and each later number, with `.claude/skills/benchmark-checklist/SKILL.md`.
2. Ground hypotheses in the profile; do not claim a perf ceiling without running it. Try the performance mantras in order, cheapest first, and stop when an earlier one meets the target:
   1. Don't do it. Stop work whose result nothing uses rather than cheapening it.
   2. Do it, but don't do it again.
   3. Do it less.
   4. Do it later.
   5. Do it when they're not looking.
   6. Do it concurrently.
   7. Do it cheaper.
3. Plan the fix from the trace. Delegate implementation to an `executor` agent (brief per `SKILL.md`), one fix per attempt, each verified before the next. Review the diff; capture a post-fix trace.
4. Compare the two artifacts mechanically (the engine's outputs byte for byte, `landing.md` step 3; JSON to sqlite or a diff for the rest). "Inconclusive" or wrong-surface is not a pass; flag it.
5. Put the numbers in the task card (`kb/task/TK-N.md`, the «Algorithm» line) — alpha has no pull requests.
6. Run **Landing**.

**Reply:** baseline number, post-fix number, delta, artifact path.
