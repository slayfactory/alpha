# Owner rules for engineering and coordination (rules audit 11.12, TK-1006)

The rules whose ONE operative home is this file (moved here from the memory index). One rule per line; the full text with the owner's words is in the archived memory file named in the last column (`~/.claude/projects/C--visual-projects-alpha/memory/archive/`).

Moved to their one home (TK-1011): one plan → one batch, no pointless waiting — digest 22 · the byte-for-byte gate, merge only the verifier's SHA, master CI after a merge — `playbooks/landing.md` · «exists / new / cost» before a 15-minute pass — `docs/research/RULEBOOK.md` §2.

| rule | when | file |
|---|---|---|
| No infra deploys while a count runs; a flaky-test fix = an A/B on the failing run. | 13.10, 08.10 | research-rules |
| A rule changed mid-run: find and stop every unit still implementing the old rule. | 09.12 | design-vs-owner-words-before-run |
| Moving or rewriting: verified behaviour as it was; experiments only if worse by measurement. | prefs 20 | — |
| The algorithm is optimal, not the first; drop extra old steps before a run; a speedup needs the byte-for-byte gate. | В-170, В-32 | preferences 6 |
| Deadlines: the shortest realistic time for the task, no reserve; without a breakdown (step → minutes → ready time) no deadline is named. | — | preferences 5 |
| Before deleting `/data/X/sub` grep `"/sub"` and the ROOT constants in live tools; check after. | 29.11 | srv-delete-grep-constructed-paths |
| After a rejected production call verify the real state; split the change from the check; keep `.bak`. | — | rejected-call-may-have-run |
| A compute box ≤ ~93 % CPU; 6–7 cores allowed when srv is free. | 03.10 | pipeline-speed-rules |
| Speed goal: plan backward from ×10; a found ceiling is the next task. | 04.10 (В-185) | owner-ambition-order-of-magnitude |
| No «стоит / не стоит» forecasts; token and $ spend only if asked; no repeated totals. | 20.11 (В-163) | preferences 4 |
| «Обнови память» = rewrite AGENTS «Now», the memory digest and `docs/plan/coord-handoff.md`, not append. | — | alpha-owner-preferences |
| Owner pages: a mockup only for a new page; an existing page straight to live; click-test before «готово». | 28.09–04.12 | owner-pages-design-first |
| Equity charts: 100 % compounding, a second axis in % of the $500 margin, non-reinvested dashed. | 30.11 | equity-compound-percent |
