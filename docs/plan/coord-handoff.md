# Coordinator handoff — READ FIRST

Runtime: Orca (since 11.12.2026, В-279, TK-1005). Children = native agents (`.claude/agents/`), long ones = Orca workers; procedure — `.claude/skills/poteto-mode/references/orca-runtime.md`. English; the owner's words verbatim in Russian; answers to the owner in Russian. Clock — `date`, GMT+4 (the PC clock is GMT+4). Re-read the alpha-research skill before any trading conclusion. Keep this file short: one current block; a replaced block goes to `docs/archive/plan/`.

Older blocks (02.12 – 11.12, the bb era, thread tables, every UPDATE of 11.12) — [docs/archive/plan/coord-handoff-2026-12-11.md](../archive/plan/coord-handoff-2026-12-11.md) and [coord-handoff-2026-12-02-to-12-10.md](../archive/plan/coord-handoff-2026-12-02-to-12-10.md).

## State 11.12 ~24:00 (coordinator context 268k — handoff)

- Merged 11.12 evening: TK-1005 (bb → Orca: native agents `.claude/agents/`, one hook `alpha_hooks.py`), В-281 (verifier + critic = Opus 5.5 high; turbo-critic Fable 5.2 high ONLY on the owner's request), TK-1006 (rules rebuild: memory MEMORY.md = digest of 27 core rules loaded whole, 12 rules in the hook, handoff at 265k = В-280), token-spend findings (`docs/findings/token-spend-2026-12-11.md`, 516 M effective tokens / 7 days).
- Running children (native agents of this session; their completion notifications arrive here; SendMessage by id to continue):
  - DONE research-rules: branch `worktree-agent-a98d3bcdf4a2d8780` @ 30cd9dcfe — 115 rows, 16 conflicts, rulebook draft 68 lines; owner conflicts C4 (headline money unit), C14 (spot fee).
  - Critic DONE (FIX, record `docs/research/reviews/tk1008-critic-2026-12-12.md`): rulebook lost 8 rules; 8 of 27 sampled superseded wrong → no bulk flip; 10 of 13 gaps real. RUNNING `исп · TK-1008 · rules-and-decisions · v2` → `docs/research/RULEBOOK.md` + checked status fixes + gaps; then verifier → merge. Owner asked (12.12 ~00:30): C4 headline unit, C14 spot fee.
  - (old) critic (Opus) on both TK-1008 audits → record `docs/research/reviews/tk1008-critic-2026-12-12.md`; then: implement the rulebook + 281 decision status fixes + 13 gaps; ask the owner C4 / C14 in one line each.
  - DONE `aa1a46ba08670e971` decisions-in-force: branch `worktree-agent-aa1a46ba08670e971` @ 5d48f4d97, `docs/findings/decisions-in-force-2026-12-11.md` — 74 conduct rules (13 not in the rule system), 14 P-42 strategy rules, 123 standing facts, 266 superseded; 281 status fixes proposed. Next (needs a slot): critic (Opus) → status fixes + the 13 gaps into the digest/hook.
  - `a831f86c58525e91c` исп · TK-1007 · repo-structure v2 — the critic-cut «Do» list of `docs/findings/repo-structure-2026-12-11.md` (AGENTS map + «new results → task card», B1 w/o BUSINESS-TASK, B3, B5b, stray critic files). Next: verifier (Opus) → merge.
- TK-1009 children panel BUILT: branch `worktree-agent-adb87ba7d481a284d` @ 894b3a130 (hooks 61 tests OK, plugin `tools/orca-children-panel`, id `children-panel`); verifier (Opus) running. After LAND + merge: the OWNER approves the install — `orca plugin install "C:\visual projects\alpha\tools\orca-children-panel"` prints a fingerprint, then `--approve <fingerprint>`; then `orca plugin shot local.children-panel --scenario demo`. Panel — owner 11.12: «если токены уйдут на постройку и больше не будут тратиться мне нравится!». An Orca sidebar panel (plugin) fed by SubagentStart / SubagentStop hooks writing a JSON file: rows role · task · model · minutes; «закончили сегодня: N». 0 tokens in operation. Same task: the Stop length hook counts code-block lines as prose — count a code block like a table.
- Owner file outside the repo: `C:/Users/Георгий/Documents/alpha-workflow.md` (how the workflow is run, Russian, for a friend; models per В-281).
- Owner asked twice, no answer: remove bb leftovers (14 `bb` processes, 37 old bb worktrees).
- MAIN ORDERS: В-277 (numbers first, never agree because it was said), В-278 (critical thinking = checking). Frame В-276 `docs/research/VESSELS.md`. Never ask the owner for /clear.

## Open

1. Owner decisions asked, no answer: size 1,5× on wide coins = leverage (В-274); В-273 rewrite (asked 3×); docs inventory (kb attachments → Storage Box, old Bybit plan → archive); a new `!forceOrder@arr` recorder for a second source of liquidation prints.
2. Next candidates (owner direction = entry filter / pools): pools by the setup's own stats known at entry (level age, touches, approach) — untried; forward read of the leads H-372 / H-373.
3. Untested, named only: «do not buy back while a liquidation cluster runs»; time exit (cell inert twice); far take alone.
4. Rules review with the owner, group by group; open question — the coordinator model (Opus in `coordinator` line of the rules; the 11.12 order does not name it).
