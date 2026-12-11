# Coordinator handoff — READ FIRST

Runtime: Orca (since 11.12.2026, В-279, TK-1005). Children = native agents (`.claude/agents/`), long ones = Orca workers; procedure — `.claude/skills/poteto-mode/references/orca-runtime.md`. English; the owner's words verbatim in Russian; answers to the owner in Russian. Clock — `date`, GMT+4 (the PC clock is GMT+4). Re-read the alpha-research skill before any trading conclusion. Keep this file short: one current block; a replaced block goes to `docs/archive/plan/`.

Older blocks (02.12 – 11.12, the bb era, thread tables, every UPDATE of 11.12) — [docs/archive/plan/coord-handoff-2026-12-11.md](../archive/plan/coord-handoff-2026-12-11.md) and [coord-handoff-2026-12-02-to-12-10.md](../archive/plan/coord-handoff-2026-12-02-to-12-10.md).

## State 11.12 ~24:00 (coordinator context 268k — handoff)

- Merged 11.12 evening: TK-1005 (bb → Orca: native agents `.claude/agents/`, one hook `alpha_hooks.py`), В-281 (verifier + critic = Opus 5.5 high; turbo-critic Fable 5.2 high ONLY on the owner's request), TK-1006 (rules rebuild: memory MEMORY.md = digest of 27 core rules loaded whole, 12 rules in the hook, handoff at 265k = В-280), token-spend findings (`docs/findings/token-spend-2026-12-11.md`, 516 M effective tokens / 7 days).
- Running children (native agents of this session; their completion notifications arrive here; SendMessage by id to continue):
  - DONE research-rules: branch `worktree-agent-a98d3bcdf4a2d8780` @ 30cd9dcfe — 115 rows, 16 conflicts, rulebook draft 68 lines; owner conflicts C4 (headline money unit), C14 (spot fee).
  - TK-1008 MERGED 12.12 225210d1a (tag archive/tk-1008): `docs/research/RULEBOOK.md` (77 lines; C4 headline unit and C14 spot fee = owner decision pending), 25 decision statuses, 10 gaps; audits in `kb/task/TK-1008/`. Leftover: 245 superseded rows unflipped (critic: no bulk flip), В-32 / S-200 conflicts.
  - DONE `aa1a46ba08670e971` decisions-in-force: branch `worktree-agent-aa1a46ba08670e971` @ 5d48f4d97, `kb/task/TK-1008/decisions-in-force-2026-12-11.md` — 74 conduct rules (13 not in the rule system), 14 P-42 strategy rules, 123 standing facts, 266 superseded; 281 status fixes proposed. Next (needs a slot): critic (Opus) → status fixes + the 13 gaps into the digest/hook.
  - MERGED 12.12 3215ee2ca (tag archive/tk-1007), Chronicle relink RUN (54 pairs, 13 links); the first relink wrote nothing; v3 recorded the 11 pairs / 13 links, `chron.py check` back to 22 (baseline), merged.
- TK-1009 children panel MERGED a04f3a2d6 and INSTALLED 12.12 (owner «да»; `orca plugin enable local.children-panel --approve …`, running, right sidebar «Дети»). Children started before the hook registration are not listed. Small fix pending: skip SubagentStop rows with empty agent_type (one junk row «да» seen in ~/.alpha/children.json); the `.tmp` leftover on a failed write.
- 12.12 ~01:40 (owner «а че не доделал то?»; ETA told 02:00): TK-1010 decisions-full DONE `worktree-agent-a1e38a30e1ad615ec` @ d2ea0ceb7 (477 bodies, 239 flips, 4 rules, C18 page leverage 3 vs 5 pending) — critic running; TK-1011 rules-one-home DONE `worktree-agent-a6d4e64ae1640d6ca` @ 0bc16a77b (P-42 rules 10/14 in engine, 3 differ; duplicates 57 → 1) — critic running; then merge both. TK-1009 panel hang fix (executor) running — the panel renders empty / suspended; data file correct. Owner asked whether to disable the panel (no answer); he wants to see executors in it.
- Owner file outside the repo: `C:/Users/Георгий/Documents/alpha-workflow.md` (how the workflow is run, Russian, for a friend; models per В-281).
- Owner asked 3× (last 12.12 with the sidebar explanation): remove 37 bb worktrees, stop 14 bb processes, hide the «~» project. Waits for «да».
- MAIN ORDERS: В-277 (numbers first, never agree because it was said), В-278 (critical thinking = checking). Frame В-276 `docs/research/VESSELS.md`. Never ask the owner for /clear.

## Open

1. Owner decisions asked, no answer: size 1,5× on wide coins = leverage (В-274); В-273 rewrite (asked 3×); docs inventory (kb attachments → Storage Box, old Bybit plan → archive); a new `!forceOrder@arr` recorder for a second source of liquidation prints.
2. Next candidates (owner direction = entry filter / pools): pools by the setup's own stats known at entry (level age, touches, approach) — untried; forward read of the leads H-372 / H-373.
3. Untested, named only: «do not buy back while a liquidation cluster runs»; time exit (cell inert twice); far take alone.
4. Rules review with the owner, group by group; open question — the coordinator model (Opus in `coordinator` line of the rules; the 11.12 order does not name it).
