# Coordinator handoff — READ FIRST

Runtime: Orca (since 11.12.2026, В-279, TK-1005). Children = native agents (`.claude/agents/`), long ones = Orca workers; procedure — `.claude/skills/poteto-mode/references/orca-runtime.md`. English; the owner's words verbatim in Russian; answers to the owner in Russian. Clock — `date`, GMT+4 (the PC clock is GMT+4). Re-read the alpha-research skill before any trading conclusion. Keep this file short: one current block; a replaced block goes to `docs/archive/plan/`.

Older blocks (02.12 – 11.12, the bb era, thread tables, every UPDATE of 11.12) — [docs/archive/plan/coord-handoff-2026-12-11.md](../archive/plan/coord-handoff-2026-12-11.md) and [coord-handoff-2026-12-02-to-12-10.md](../archive/plan/coord-handoff-2026-12-02-to-12-10.md).

## State 11.12 ~24:00 (coordinator context 268k — handoff)

- Merged 11.12 evening: TK-1005 (bb → Orca: native agents `.claude/agents/`, one hook `alpha_hooks.py`), В-281 (verifier + critic = Opus 5.5 high; turbo-critic Fable 5.2 high ONLY on the owner's request), TK-1006 (rules rebuild: memory MEMORY.md = digest of 27 core rules loaded whole, 12 rules in the hook, handoff at 265k = В-280), token-spend findings (`docs/findings/token-spend-2026-12-11.md`, 516 M effective tokens / 7 days).
- Running children (native agents of this session; their completion notifications arrive here; SendMessage by id to continue):
  - DONE research-rules: branch `worktree-agent-a98d3bcdf4a2d8780` @ 30cd9dcfe — 115 rows, 16 conflicts, rulebook draft 68 lines; owner conflicts C4 (headline money unit), C14 (spot fee).
  - Critic DONE (FIX, record `docs/research/reviews/tk1008-critic-2026-12-12.md`): rulebook lost 8 rules; 8 of 27 sampled superseded wrong → no bulk flip; 10 of 13 gaps real. LAND 12.12 but merge CONFLICT with TK-1007 (alpha-research SKILL, protocol template, findings README) — executor `ad3630e889e0834d9` resolving + verifier minuses (RULEBOOK:7 vs :4, AGENTS 23→12 GB, Sofia hook FP); then merge without new review unless behavior changed. TK-1008 v2: branch `worktree-agent-ad3630e889e0834d9` @ 4aff35ced (RULEBOOK 77 lines, 25 statuses, 10 gaps; digest lines 29–33 live); verifier (Opus) running; Next in card: AGENTS «23 GB»→«12 GB», В-32 / S-200 conflicts. Was: `docs/research/RULEBOOK.md` + checked status fixes + gaps; then verifier → merge. Owner asked (12.12 ~00:30): C4 headline unit, C14 spot fee.
  - (old) critic (Opus) on both TK-1008 audits → record `docs/research/reviews/tk1008-critic-2026-12-12.md`; then: implement the rulebook + 281 decision status fixes + 13 gaps; ask the owner C4 / C14 in one line each.
  - DONE `aa1a46ba08670e971` decisions-in-force: branch `worktree-agent-aa1a46ba08670e971` @ 5d48f4d97, `kb/task/TK-1008/decisions-in-force-2026-12-11.md` — 74 conduct rules (13 not in the rule system), 14 P-42 strategy rules, 123 standing facts, 266 superseded; 281 status fixes proposed. Next (needs a slot): critic (Opus) → status fixes + the 13 gaps into the digest/hook.
  - MERGED 12.12 3215ee2ca (tag archive/tk-1007), Chronicle relink RUN (54 pairs, 13 links); `chron.py check` after relink — confirm = 22. repo-structure v2: branch `worktree-agent-a831f86c58525e91c` @ 8f31cdc8a, 52 files moved, AGENTS map; verifier (Opus) running; after merge run `python tools/chron.py relink --from kb/task/TK-1007/relink-pairs.tsv --reason TK-1007` (13 links, DB write). Was: — the critic-cut «Do» list of `docs/findings/repo-structure-2026-12-11.md` (AGENTS map + «new results → task card», B1 w/o BUSINESS-TASK, B3, B5b, stray critic files). Next: verifier (Opus) → merge.
- TK-1009 children panel MERGED a04f3a2d6 and INSTALLED 12.12 (owner «да»; `orca plugin enable local.children-panel --approve …`, running, right sidebar «Дети»). Children started before the hook registration are not listed. Small fix pending: skip SubagentStop rows with empty agent_type (one junk row «да» seen in ~/.alpha/children.json); the `.tmp` leftover on a failed write.
- Owner file outside the repo: `C:/Users/Георгий/Documents/alpha-workflow.md` (how the workflow is run, Russian, for a friend; models per В-281).
- Owner asked 3× (last 12.12 with the sidebar explanation): remove 37 bb worktrees, stop 14 bb processes, hide the «~» project. Waits for «да».
- MAIN ORDERS: В-277 (numbers first, never agree because it was said), В-278 (critical thinking = checking). Frame В-276 `docs/research/VESSELS.md`. Never ask the owner for /clear.

## Open

1. Owner decisions asked, no answer: size 1,5× on wide coins = leverage (В-274); В-273 rewrite (asked 3×); docs inventory (kb attachments → Storage Box, old Bybit plan → archive); a new `!forceOrder@arr` recorder for a second source of liquidation prints.
2. Next candidates (owner direction = entry filter / pools): pools by the setup's own stats known at entry (level age, touches, approach) — untried; forward read of the leads H-372 / H-373.
3. Untested, named only: «do not buy back while a liquidation cluster runs»; time exit (cell inert twice); far take alone.
4. Rules review with the owner, group by group; open question — the coordinator model (Opus in `coordinator` line of the rules; the 11.12 order does not name it).
