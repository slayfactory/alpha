# Owner rules for engineering and coordination (rules audit 11.12, TK-1006)

The rules whose ONE operative home is this file (moved here from the memory index). One rule per line; the row is the rule. The last column is the origin only: an archived memory file outside git (not visible to a worktree thread; the rule never depends on it).

Moved to their one home (TK-1011): one plan → one batch, no pointless waiting — Core 22 · the byte-for-byte gate, merge only the verifier's SHA, master CI after a merge — `playbooks/landing.md` · «exists / new / cost» before a 15-minute pass — `docs/research/RULEBOOK.md` §2.

| rule | when | origin |
|---|---|---|
| No infra deploys while a count runs; a flaky-test fix = an A/B on the failing run. | 13.10, 08.10 | research-rules |
| A rule changed mid-run: find and stop every unit still implementing the old rule. | 09.12 | design-vs-owner-words-before-run |
| Owner pages: no test benches (:8097 etc.); build and publish straight to the live page (:8090 etc.), click-test on the live one; do not overwrite others' merged edits: publish from a branch with fresh master. | 29.11: «ваще стенд не нужен это личный проект» | preferences 37 |
| Moving or rewriting: verified behaviour as it was; experiments only if worse by measurement. | — | — |
| The algorithm is optimal, not the first; drop extra old steps before a run; a speedup needs the byte-for-byte gate. | В-170, В-32 | preferences 6 |
| Deadlines: the shortest realistic time for the task, no reserve; one number at once, with the breakdown (step → minutes → ready time) in the same line. | — | preferences 5 |
| Before deleting `/data/X/sub` grep `"/sub"` and the ROOT constants in live tools; check after. | 29.11 | srv-delete-grep-constructed-paths |
| After a rejected production call verify the real state; split the change from the check; keep `.bak`. | — | rejected-call-may-have-run |
| A compute box ≤ ~93 % CPU; 6–7 cores allowed when srv is free. | 03.10 | pipeline-speed-rules |
| Speed goal: plan backward from ×10; a found ceiling is the next task. | 04.10 (В-185) | owner-ambition-order-of-magnitude |
| No «стоит / не стоит» forecasts; token and $ spend only if asked; no repeated totals. | 20.11 (В-163) | preferences 4 |
| «Обнови память» = rewrite AGENTS «Now» and `docs/plan/coord-handoff.md`, not append; the auto-memory index only for facts (13.12: rules never go to memory). | — | — |
| Owner pages: a mockup only for a new page; an existing page straight to live; click-test before «готово». | 28.09–04.12 | owner-pages-design-first |
| Owner pages: React + shadcn/ui front, dark theme by default. | В-193 | — |
| P-42 one-key rule loop (the owner reviews trades live on the page, fixes one rule at a time; 29.11 «а че долго так хочу чтобы в 10 раз быстрее было»): tests once by the executor and only the touched part, `RBUILD_PRIO=0` binrel, byte gate (key off == previous run), publish the run from the branch at once, batch several owner rules into one branch / binary; the verifier reads diff + gate only. Trimming overhead is not ×10; ×10 needs rules as instant filters over a per-setup diagnostics table. «Сделки» default period 25.09–24.11 (`review_loop.sh` default; other periods only by the period switch; 29.11 «мне похуй сколькими бинарями считать остальные периоды главное чтобы быстро»); keep `ra` off, do not ask again. | 29.11 | — |
| Equity charts: 100 % compounding, a second axis in % of the $500 margin, non-reinvested dashed. | 30.11 | equity-compound-percent |
