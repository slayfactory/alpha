# Owner rules for engineering and coordination (rules audit 11.12, TK-1006)

Moved here from the memory index. One rule per line; the full text with the owner's words is in the archived memory file named in the last column (`~/.claude/projects/C--visual-projects-alpha/memory/archive/`).

| rule | when | file |
|---|---|---|
| No infra deploys while a count runs; a flaky-test fix = an A/B on the failing run. | 13.10, 08.10 | research-rules |
| A rule changed mid-run: find and stop every unit still implementing the old rule. | 09.12 | design-vs-owner-words-before-run |
| One plan → one batch run; batch rules into one branch; code in parallel. | 28.09, 29.11 | pipeline-speed-rules, p42-fast-rule-loop |
| No pointless waiting: long work = a background unit; the owner's tasks never wait. | В-147 | pipeline-speed-rules |
| The algorithm is optimal, not the first; drop extra old steps before a run; a speedup needs the byte-for-byte gate. | В-170, В-32 | — (prefs 6) |
| Moving or rewriting: verified behaviour as it was; experiments only if worse by measurement. | prefs 20 | — |
| Before a pass over 15 min list what exists / what is new / cost; cut repeated checks. | 09.10, 19.11 | never-recompute-same, no-redundant-verification |
| Before deleting `/data/X/sub` grep `"/sub"` and the ROOT constants in live tools; check after. | 29.11 | srv-delete-grep-constructed-paths |
| After a rejected production call verify the real state; split the change from the check; keep `.bak`. | — | rejected-call-may-have-run |
| A compute box ≤ ~93 % CPU; 6–7 cores allowed when srv is free. | 03.10 | pipeline-speed-rules |
| Merge only the verifier-reported head SHA; tag `archive/<name>`. | 28.11 | pipeline-speed-rules |
| After each merge check master CI (`gh run list --branch master --limit 2`); red → a fix task before more merges. | 29.11 | ci-after-merge |
| Speed goal: plan backward from ×10; a found ceiling is the next task. | 04.10 (В-185) | owner-ambition-order-of-magnitude |
| No «стоит / не стоит» forecasts; token and $ spend only if asked; no repeated totals. | 20.11 (В-163) | preferences 4 |
| «Обнови память» = rewrite AGENTS «Now», the memory digest and `docs/plan/coord-handoff.md`, not append. | — | alpha-owner-preferences |
| Owner pages: a mockup only for a new page; an existing page straight to live; click-test before «готово». | 28.09–04.12 | owner-pages-design-first |
| Equity charts: 100 % compounding, a second axis in % of the $500 margin, non-reinvested dashed. | 30.11 | equity-compound-percent |
