# Coordinator handoff — READ FIRST

Runtime: Orca (since 11.12.2026, В-279, TK-1005). Children = native agents (`.claude/agents/`), long ones = Orca workers; procedure — `.claude/skills/poteto-mode/references/orca-runtime.md`. English; the owner's words verbatim in Russian; answers to the owner in Russian. Clock — `date`, GMT+4 (the PC clock is GMT+4). Re-read the alpha-research skill before any trading conclusion. Keep this file short: one current block; a replaced block goes to `docs/archive/plan/`.

Older blocks (02.12 – 11.12, the bb era, thread tables, every UPDATE of 11.12) — [docs/archive/plan/coord-handoff-2026-12-11.md](../archive/plan/coord-handoff-2026-12-11.md) and [coord-handoff-2026-12-02-to-12-10.md](../archive/plan/coord-handoff-2026-12-02-to-12-10.md).

## State 11.12 night

- Live children: none. bb threads of the old setup are not used; their worktrees (`~/.bb/plugins/environment-git-worktree/...`) hold only merged or abandoned branches.
- Merged 11.12: TK-985, 988, 989, 990, 991, 992, 993, 1003, 1004 (see the archive for each result).
- MAIN ORDERS: В-277 (never agree because it was said; numbers first), В-278 (critical thinking = checking, not distrust; `docs/research/CRITICAL-THINKING.md`). Frame: В-276 communicating vessels, `docs/research/VESSELS.md` (every task starts as its row). 08.12 owner: «работаем без клира сам решу когда» — never ask the owner for /clear.
- srv unit `tk986-liqrest` (all liquidation hours → `/data/liq-vendor/all`) may still run; nobody waits for it.

## Open

1. Owner decisions asked, no answer: size 1,5× on wide coins = leverage (В-274); В-273 rewrite (asked 3×); docs inventory (kb attachments → Storage Box, old Bybit plan → archive); a new `!forceOrder@arr` recorder for a second source of liquidation prints.
2. Next candidates (owner direction = entry filter / pools): pools by the setup's own stats known at entry (level age, touches, approach) — untried; forward read of the leads H-372 / H-373.
3. Untested, named only: «do not buy back while a liquidation cluster runs»; time exit (cell inert twice); far take alone.
4. Rules review with the owner, group by group; open question — the coordinator model (Opus in `coordinator` line of the rules; the 11.12 order does not name it).
