# Repo structure — one home per kind of knowledge, 11.12.2026 (TK-1007, phase 1: plan only)

Owner 11.12: «окей давай структуризируем то что есть в проекте тк он очень разрознен». Phase 1 = target structure + move plan; **nothing is moved or deleted here**. Base: master @ 35196cbea (after TK-1006). Starts from [docs-inventory-2026-12-10.md](docs-inventory-2026-12-10.md) (TK-982) and [repo-cut-2026-12-10.md](repo-cut-2026-12-10.md) (TK-980); their cuts, the dead trees (`tools/compute|registry|analyze`, L2) and the owner-decision list (L1–L14) are not recounted. All numbers below are **measured** on this tree unless marked model / guess; the Chronicle numbers were read from the srv DB on 11.12 (`chron.py stats`, `links_all`, `metrics_sources`).

## 0. Delta since 10.12 20:30 (TK-982 tip 25f6bb812)

| what | 10.12 | 11.12 | why |
|---|---|---|---|
| tracked files / MB | 6 922 / 154.5 | 7 427 / 165.8 | +505 files: `tools/p42` +243 (TK-985…1003), kb attachments +137, `docs/findings` +50, `docs/research` +26 (reviews), kb cards +26 |
| kb cards (`kb.py check`) | — | 902 with TK-1007, 0 errors | decision 477 (В 248) · task 372 · protocol 35 · runbook 10 · finding 3 · machine 3 · rule 2 |
| Chronicle (DB on srv) | — | 937 entries · 73 protocols · 1 371 sections (1 103 prereg) · 373 hypotheses · 16 663 metrics · 7 620 links (1 099 `file:`) | 9.5 GB, mostly 2.1 M backtest cells |
| `chron.py check` | 124 | **22 errors** (TK-975 / 979 cards not merged) + 95 «removed by a recorded cut» | baseline for every batch below |
| rules | 4 homes | **10 homes** (§1) | TK-1005 / 1006 added agent files, 2 skill `owner-rules.md`, one hook, a 12-rule digest; `preferences.md` stayed |
| entry text | — | AGENTS 7.3 KB, `coord-handoff.md` 2.3 KB (was 1 069 lines), digest `MEMORY.md` 5.7 KB | AGENTS now says Orca, not bb |

## 1. Now — kind of thing → every home today

Authoritative = where a reader must look first and where a conflict is settled (measured by who writes there: 143 task cards TK-858…1006).

| # | kind | homes today (n files · MB) | authoritative now |
|---|---|---|---|
| 1 | owner decisions | `kb/decision` 477 cards (В 248 + S 229, 0.9 MB) · `docs/archive/{decisions,SETTLED}-2026-11-20.md` (frozen) · `docs/plan/BUSINESS-TASK.md` (413 l, 37 KB, «do not edit») | kb/decision |
| 2 | standing rules | `AGENTS.md` 7.3 KB · `.claude/preferences.md` 55 l 21 KB + `docs/plan/preferences-why.md` 7 KB · memory digest 5.7 KB + 12 memory files (77 archived) outside the repo · `alpha_hooks.py` 30.6 KB (12 rules) · `.claude/agents` 6 files 8.4 KB · 2 × `owner-rules.md` 5.5 KB · `kb/decision` S-cards · `kb/rule` 2 · `docs/research/{CRITICAL-THINKING,VESSELS}.md` 21 KB · `rules-audit-2026-12-11.md` 53 KB (the map) | the enforcing place per rule (audit map): hook > agent file > skill reference > digest |
| 3 | task state, next, plans | `kb/task` 372 cards (4.9 MB; of 143 cards ≥ TK-858: 73 are > 10 KB) · `coord-handoff.md` · AGENTS «Now» · `docs/plan` 3 live plans (p42-plan, event-driven, p42-base-rebuild 59 KB) + 6 old (BUSINESS-TASK, PLAN 70 KB, G-022 ×2, candidates, runs csv) · VESSELS rows · `docs/archive/plan` handoffs | task card (task) · coord-handoff (coordinator) |
| 4 | result reports (prose + tables) | `docs/findings` 105 md (3.4 MB: Sep 5 · Oct 1 · Nov 51 · Dec 48) + README index 31 KB · verdict text inside task cards (60 of 143 recent cards have a Verdict/Result heading) · `kb/task/TK-N/` 521 md attachments · `kb/finding` 3 cards | **conflict**: AGENTS says `docs/findings`; kb README rule 1 says «a result = a card, not a new dump file» |
| 5 | result data (csv, json, png, logs) | `docs/findings` 23 dirs / 187 files / 9.9 MB + 10 loose files 2.6 MB · `kb/task/TK-N/` 107 dirs / 1 285 files / 52.3 MB (50 files > 200 KB = 22 MB) · `docs/research/freeze` 47 files (run inputs) · srv `/data` and Storage Box (outside git) | split by date: findings dirs = Nov and before; kb attachments = TK-858 and after |
| 6 | verdicts, numbers | Chronicle 937 entries · verdict section of the card · findings text · VESSELS § 5 ledger · hypothesis rows | Chronicle (L-NNN) |
| 7 | protocols, pre-registrations | Chronicle 73 protocols (1 103 prereg sections, immutable) · `kb/protocol` 35 index cards · `kb/task/TK-N/prereg*.md` 83 files · `docs/research/P-42-level-breakout.md` pointer + `CHRONICLE.md` 29 KB · `docs/archive/chronicle-2026-11-20` 68 files | Chronicle PS-sections |
| 8 | critic / verifier reviews | `docs/research/reviews` 59 md 1.2 MB (36 `tkNNN-…`, 16 other, 7 P-0x of Sept) · 20 stray critic / verifier files inside `kb/task/TK-N/data` (TK-863, 945, 961, 996, 998, 1000–1003) · Chronicle correction entries · card sections | `docs/research/reviews/tkNNN-<role>-<date>.md` — the rule exists: `critic.md:17`, `turbo-critic.md:13`, `verifier.md:16`, `AGENTS.md:18` (critic TK-1007: this row said «none (no rule)», wrong) |
| 9 | hypotheses | Chronicle bank 373 rows · `kb/finding/p42-hypotheses-bank.md` · VESSELS §§ 2, 5 · coord-handoff «Open» · frozen banks in `docs/archive` | Chronicle `hyp` |
| 10 | runbooks, how-to, machines | `kb/runbook` 10 + `kb/machine` 3 · `docs/COMMANDS.md` 28 KB · AGENTS «Machines», «Pitfalls» · `G-022-handoff` 14.6 KB | kb/runbook (COMMANDS by habit) |
| 11 | scripts | `tools/p42/tkNNN` 122 dirs + 228 root files 3.3 MB (97 of 143 recent cards) · 36 py/sh inside `docs/findings` · 2 in `docs/research` · srv copies `/data/tkNNN/code` | tools/p42 |
| 12 | indexes, maps | `docs/findings/README.md` 131 l (hand-kept) · kb README + site `:8091` + `kb.py list/find` · Chronicle site · `CHRONICLE.md` · `ARCHITECTURE.md` · AGENTS | kb (generated) |
| 13 | raw sources, mockups | `docs/transcripts` 10 md 1.1 MB · `docs/research/sources` 6 · `docs/mockups` 16 files 5.2 MB (TK-855) · kb attachments | none |

Single-home already, left alone: run inputs (`docs/research/freeze`, read by 2 scripts + tests), reference specs (`ARCHITECTURE.md`, `collector-ws-format.md`, `glossary-ru-en.md`, `efficiency-register.md`), code (`src`, `tools`), frozen history (`docs/archive` 2 207 files 56.4 MB + 967 `archive/*` tags). **13 kinds have 2+ homes.**

### What the counts say

- **A result sits in up to 6 files.** Of 143 cards ≥ TK-858: card 143 · kb attachment dir 107 · `tools/p42/tkNNN` 97 · Chronicle entry 80 · finding md 30 · review md 28; homes per task 1:15 · 2:21 · 3:30 · 4:58 · 5:8 · 6:11. The fragmentation is of *places*, not of text: only 6 of 11 416 long finding lines appear verbatim in the linked card, so there is no dedupe pass to do.
- **Two rules about where a result goes contradict** (AGENTS vs kb README); practice since TK-858 is card + attachments (107) over finding md (30).
- **Data has two homes cut by date:** 23 finding dirs (≤ Nov) against 107 task dirs (≥ TK-858). Tests and the 8090 page read the old ones by path (`test_tk606.py`, `test_tk680_t681.py`, `ml_features.json` 30 refs).
- **Pre-registration is twice:** 83 `prereg*.md` files and 1 103 immutable DB sections; the file is mutable, the DB is the proof.
- **Reviews have no home rule:** 59 md in `docs/research/reviews`, while the executor's own outputs go to `kb/task/TK-N`.
- **Orphans (measured):** 3 findings with no inbound reference at all (`btc-break-0-3-tk973`, `hot-hour-quiet-coin-tk874`, `verify-gate-v177`); 12 of 23 finding dirs have no same-name md (8 can be hosted by the card that links them, 4 cannot: `g022-prep-3-tools`, `h368-tk979-4ms-read`, `p42-per-coin-month`, `p42-speed-2026-11-18`); 31 of 104 findings are not named by any kb card; 22 broken Chronicle links; `kb.py check` finds 0 orphan cards.
- **Entry text a newcomer meets:** 5 files / 36.4 KB are loaded or «read first» (AGENTS, CLAUDE, coord-handoff, preferences, digest) and AGENTS and the skills send a thread to 12 more (alpha-research + poteto skills and their references, CRITICAL-THINKING, VESSELS, kb README, ARCHITECTURE, COMMANDS, CHRONICLE, findings README): **17 files / 182.8 KB**.

## 2. Target — kind of thing → home (critic TK-1007: 5 of 13 kinds become single-home, 8 stay multi-home by design — copies must name the canonical id)

| # | kind | ONE home | what moves there | what must change |
|---|---|---|---|---|
| 1 | owner decisions | `kb/decision` | nothing; `BUSINESS-TASK.md` leaves (owner decision L7) | AGENTS pointer; `docs_archive.py` freeze set |
| 2 | standing rules | `.claude/` (+ `AGENTS.md` as the 5-line summary) | `preferences-why.md` (1 file); AGENTS paragraphs that restate В-277 / В-278 / Permission shrink to pointers | the digest stays outside the repo (a derived load path, TK-1006); `tools/rules-validate.py` unchanged |
| 3 | task state, next | `kb/task/TK-N.md`; the coordinator's state `docs/plan/coord-handoff.md` | 6 old plan files leave `docs/plan` (coord-handoff + 3 live plans stay) | AGENTS «Now» lines for G-022 |
| 4 | result reports | **`kb/finding/<slug>.md`** (front matter, links) | 105 md from `docs/findings` + 16 non-tk reviews | 171 live files that name a live finding path (kb 96, docs 37, tools 20 + 13 in dead trees, src 15, `.claude` 2, `Cargo.toml` 1; critic recount), 125 Chronicle links, AGENTS «Analyses» line, `findings_archive.py` |
| 5 | result data | beside the report or the card: `kb/finding/<slug>/` or `kb/task/TK-N/` | 11 dirs → finding, 8 dirs → the task card, 4 dirs + 9 Sep–Oct loose files → `docs/archive/findings` | 2 tests, `ml_features.json` (page 8090 redeploy), 12 metric-source files; > 200 KB files → Storage Box only by the owner (L1) |
| 6 | verdicts, numbers | Chronicle DB | nothing; card verdict and VESSELS § 5 stay as copies that name the L-id | — |
| 7 | protocols, prereg | Chronicle PS-sections | nothing; `prereg*.md` stay as the card's working draft | one rule line: the DB section is the proof |
| 8 | reviews | `kb/task/TK-N/critic-<date>.md` | 36 tk-named; 16 other → `kb/finding`; 7 P-0x → archive | AGENTS «checks» line, `verifier.md`, `critic.md`, alpha-research SKILL (2 mentions) |
| 9 | hypotheses | Chronicle `hyp` | nothing; `kb/finding/p42-hypotheses-bank.md` becomes a pointer | coord-handoff «Open» names H-ids only |
| 10 | runbooks, how-to | `kb/runbook` + `kb/machine` | `docs/COMMANDS.md` → `kb/runbook/commands.md` (optional) | 45 live refs, hook text in `alpha_hooks.py` («Waiting») |
| 11 | scripts | `tools/p42/tkNNN` (per task) | the 36 py/sh in finding dirs travel with their dir (frozen one-offs) | `tools/p42` root 228 files is a separate task |
| 12 | indexes | generated: `kb.py list --type finding`, site `:8091` | `docs/findings/README.md` retired | 10 refs, `findings_archive.py` |
| 13 | raw sources, mockups | `docs/sources/` (transcripts, research sources) · `kb/task/TK-855/` (mockups) | 32 files, 6.5 MB | 9 refs |

Resulting tree: `AGENTS.md` · `.claude/` (rules) · `kb/` (cards, reports, evidence) · Chronicle (numbers, proofs) · `docs/` (ARCHITECTURE, COMMANDS or not, collector spec, glossary, plan/ with 4 files, research/ = CHRONICLE + CRITICAL-THINKING + VESSELS + pointer + freeze, sources/) · `tools/` · `src/` · `docs/archive/`. `docs/findings`, `docs/mockups`, `docs/transcripts`, `docs/research/reviews` disappear.

## 3. Move plan — batches (each = one commit)

Common tool (B0): `tools/docs_archive.py` already moves with link rewrite and writes the pairs file for `chron.py relink` (`--tsv`; `relink --dry-run` exists); it moves only `docs/X → docs/archive/X` and does not edit `src/`, `tools/`, `data/`. B0 generalises it into `tools/docs_move.py` (destination map, `[[path]]` → `[[id]]`, front matter, redirect table for code comments). Every batch: `chron.py backup` first; `kb.py check` = 0; `chron.py check` = 22 errors / 95 cut (baseline) after `relink`; `git grep` of the old path in `AGENTS.md`, `.claude`, `tools/*.sh|py` (not `p42/tk*` docstrings), `src` = comments only. Revert = `git revert` **plus** `chron.py relink new old` from the same pairs file (the relink is a DB write on srv, not git). srv units run copies in `/data/tkNNN/code` and `chron.py` / `kb.py` from `/data/chron` (TK-980 table; re-checked on srv 11.12 by the critic — measured); none of them reads `docs/` or `kb/` by path, so a move does not stop a unit.

| batch | moves (files · MB) | measured exposure | risk | value if we stop after it |
|---|---|---|---|---|
| **B0** `tools/docs_move.py` + pilot on 3 findings in a throwaway worktree | 0 | — | none | none (prerequisite for B4, B5) |
| **B1** plans: PLAN, BUSINESS-TASK, candidates, runs, G-022 ×2 → `docs/archive/plan`; `preferences-why` → `.claude/` | 7 · 0.86 | 22 live refs (docs 5, kb 8, tools 7, AGENTS 1, .claude 1); Chronicle 1 link; `docs_archive.py plan`: 3 move by themselves, 3 held by frozen files (BUSINESS-TASK, G-022-handoff, runs.csv) → hand edit of AGENTS «Now» | low; BUSINESS-TASK = owner decision L7 | `docs/plan` = 4 live files |
| **B2** raw: mockups → `kb/task/TK-855/`; transcripts + research/sources → `docs/sources/` | 32 · 6.5 | 9 live refs (kb 5, docs 3); Chronicle 1 | low | 3 homes of raw material → 1 |
| **B3** Oct leftovers of `docs/research` root (11) + 7 P-0x reviews → `docs/archive/research` | 18 · 1.5 | Chronicle 11 links (9 files) → 9 relink pairs; 11 live refs; `plan`: 6 of 11 move by themselves, 5 held (P-15 scope, P-17 ×3, spec-m04) | low-medium | `docs/research` = method files only |
| **B4** reviews → `kb/task/TK-N/` (36) and `kb/finding/` (16) | 52 · 1.1 | Chronicle 15 links (12 files); ~100 live files (kb 67, docs 23, tools 11) incl. 4 `p42/tk*` docstrings (stay, redirect table); agent files and AGENTS line | medium | review rule exists |
| **B5a-i** findings md without Chronicle link → `kb/finding/` + front matter | 53 · 1.63 | 0 Chronicle links; kb refs rewritten `[[path]]` → `[[id]]`; src comments 14 files stay | medium: kb check on 53 new cards (orphan = error) | half of the reports in the card system |
| **B5a-ii** findings md with Chronicle links | 52 · 1.77 | **125 Chronicle links (52 pairs) + 8 metric-source files**; `ml_features.json` | **high** | all reports in one home |
| **B5b** loose data: 9 Sep–Oct files → `docs/archive/findings`; `video-batch2-features` → its finding dir | 10 · 2.6 | Chronicle 0; tools 6 refs | low | — |
| **B5c** finding dirs: 11 → `kb/finding/<slug>/`, 8 → `kb/task/TK-N/`, 4 → archive | 187 (+36 py/sh inside) · 9.9 | Chronicle 10 links + **12 metric-source files**; `test_tk606.py`, `tests/test_tk680_t681.py` (need `vps-check.sh … test` on the p42 py gate); `ml_features.json` 30 refs → page 8090 redeploy (`kb/runbook/page-8090-ml.md`) | **high** | data has one rule |
| **B6** `COMMANDS.md` → `kb/runbook/commands.md` (optional) | 1 · 0.03 | 45 live refs (kb 31); Chronicle 5; hook message text | low-medium | one how-to home |
| **B7** retire `docs/findings/README.md`; retarget `findings_archive.py`; rewrite AGENTS as the map (≤ 6 KB); fix «Analyses» line | 1 deleted | 10 refs | low, but it is the entry file — last | ≤ 3 entry points |
| **B8** (owner, not structure) kb attachments > 200 KB → Storage Box + `.where.md` | 50 · 22 | **50 Chronicle links, 7 metric-source files** → relink to the pointer | medium | −22 MB in git |

Total in B1–B7: ~413 files moved, 8 batches, 11 commits. **Riskiest: B5a-ii and B5c** (findings with Chronicle links and the data dirs). The safe stopping points are after B3 and after B5a-i.

## 4. Entry points after (≤ 3)

| file | size | role |
|---|---|---|
| `AGENTS.md` | ≤ 6 KB (7.3 now) | the map: 13 kinds → home → command to find; main orders as pointers; «Now» 3 lines |
| `docs/plan/coord-handoff.md` | ≤ 3 KB (2.3 now) | state and open items; replaced, not appended |
| memory digest `MEMORY.md` (auto-loaded, outside the repo) | 5.7 KB | the 12 core rules |

≈ 15 KB against 36.4 KB loaded today (and 182.8 KB with the 12 named procedures). Everything else is reached by the task: children read their agent file (≤ 3.4 KB), research reads the alpha-research skill, `preferences.md` is looked up by item number.

## Algorithm: variants — measurement — chosen — because

variants — (V0) add a map to AGENTS and move nothing; (V1) reports and their data go to `kb/`, reviews beside their task, small raw and plan moves to archive; (V2) everything for humans back to `docs/findings` and out of kb. measurement — counts of homes, Chronicle links and metric sources per path (`links_all`, `metrics_sources`), live text files naming a path, authorship of 143 recent cards, `docs_archive.py plan` dry-runs for B1 / B2 / B3, `kb.py check`, `chron.py check`. chosen — V1 in the order B0…B7, with V0 (B7 map) as the finish. because (1) the data already goes to kb (107 dirs against 30 finding md), so V2 would move the 52 MB of attachments against V1's ~26 MB; (2) kb is the only home with a link check, an orphan check and a generated index, while `docs/findings` keeps a hand index of 31 KB; (3) the move machinery exists (`docs_archive.py`, `chron.py relink` with 466 earlier moves in the DB), so V1 costs ~410 files, not a rewrite; (4) V0 alone leaves the AGENTS / kb-README contradiction (critic: V1 also leaves 8 of 13 kinds multi-home, so «13 kinds with 2+ homes» is no reason against V0; the cheap part of V0 — the map and the forward rule — goes first, phase 2 batch 1).

## Weak points

- Exposure counts are substring matches over tracked text files; a path built in a shell variable (`ROOT + "/sub"`, memory «srv delete») is not found. Path-joined reads a substring grep misses: `tools/p42/test_tk606.py:54-55`, `tests/test_tk680_t681.py:11`, `tools/p42/tk682_audit.py:17` (writes `docs/findings/p42-features-audit-…`), `tools/p42/archive/tk616_forward.py:80`, `tools/p42/archive/tk680_coverage.py:15` — grep `"docs", "findings"` tokens too. (Critic, srv checked 11.12 ~19:50 UTC, measured) no running unit or timer reads `docs/` or `kb/` by path; the deployed `/data/chron/chron.py` and `chron_metrics` do carry path rules (`REPORT_DIRS`, `rel_for`), so a move of reports out of `docs/` needs a code change plus `chron_deploy.sh`; `ml_features.json` is documentation text, no 8090 redeploy.
- kb front-matter rules for 105 moved reports (id = file name, ≥ 1 link, title from the first heading) are **not tested**; B0 pilot must show `kb.py check` = 0 and `sync-kb` before B5 starts.
- `relink` writes the DB on srv, outside git; the nightly backup is the only undo besides the reverse pairs.
- 125 + 10 Chronicle links is today's live count; the other ~180 links to old `docs/findings` paths already resolve through the 466-row move table to `docs/archive/findings` and are not touched.
- Code comments in `src/` and `tools/` keep the old path (the tool's own `NO_REWRITE` policy); the redirect table answers lookups but a grep for the new path will not find them.
- The digest outside the repo cannot be versioned here; the «ONE home» of rules is `.claude/`, but the digest is a hand-kept copy (no generator).
- Entry-point count is by files named in AGENTS (model); nobody measured what a new thread actually opens. Owner decisions not asked here: L1 (attachments), L7 (BUSINESS-TASK), the translation project (glossary 22 KB, 5 `translate_*` tools, 124 + 569 lines of exceptions), `tools/p42` root 228 files.

## Checks

`kb.py check` — 902 cards (with TK-1007), 0 errors; `chron.py check` — 22 errors, 95 removed by recorded cuts (baseline, before any move); `docs_archive.py plan` dry-runs for B1 / B2 / B3 changed nothing (`git status` clean before and after).
