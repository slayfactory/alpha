# Coordinator handoff — READ FIRST

Route (stages, queue, owner decisions): docs/plan/PLAN.md — read with this file.

Runtime: Orca (since 11.12.2026, В-279, TK-1005). Children = native agents (`.claude/agents/`), long ones = Orca workers; procedure — `.claude/skills/poteto-mode/references/orca-runtime.md`. English; the owner's words verbatim in Russian; answers to the owner in Russian. Clock — `date`, GMT+4 (the PC clock is GMT+4). Re-read the alpha-research skill before any trading conclusion. Keep this file short: one current block; a replaced block goes to `docs/archive/plan/`.

Older blocks (02.12 – 11.12, the bb era, thread tables, every UPDATE of 11.12) — [docs/archive/plan/coord-handoff-2026-12-11.md](../archive/plan/coord-handoff-2026-12-11.md) and [coord-handoff-2026-12-02-to-12-10.md](../archive/plan/coord-handoff-2026-12-02-to-12-10.md).

## State 12.12 ~05:30 (coordinator context 266k — handoff)

Merged 12.12 (tags archive/tk-NNNN): TK-1012 old panel removed (Pitwall community plugin = native list) · TK-1013 RULEBOOK §0 closed by «later word wins» · TK-1014 engine vs decisions (a, c engine right; b inert) · TK-1016 В-233 pauses inert on the base (0 of 927) · TK-1017 memory staleness check + `memory:` field on decision cards · TK-1018/1019 kb site cleaned, then REMOVED (owner: no site; agents use kb.py / chron.py CLI; archived cards hidden in find, `--all`) · TK-1021 П-42 inventory `kb/task/TK-1021/inventory-2026-12-12.md` · TK-1022 order-words hook + `tools/order_sweep.py` (run before every handoff) · TK-1023 В-282: no rigid selection anywhere, critic = 7 moves + «be water» + two axes, the verdict on a study belongs to the critic (preferences 49), В-273 event-driven without liquidations · TK-1025 decisions 12.12 carded В-283…В-292 · hook messages one short line · 32 of 37 bb worktrees removed (5 kept: unmerged work).

Running: nothing.

Last research (TK-1024, far take + insurance stop, Chronicle L-941/L-942, critic records tk1024-critic-*.md): measurement OK (fresh base = L-757 minus 7 rows of 4 TK-947 symbols). Null: far take alone and the 10 cells S 4–8 × M 2–4 above p50 in 4 of 4, above p95 in 0 of 4 → not a candidate yet, develop. Both 6 % ×2: +3,42 / +1,48 pp a month (2025 / 2026), days to a new high K0N 2025 base 75 (DD 8,0 %) vs 60 (DD 5,5 %), 2026 49 → 54. Owner told: numbers + development paths, cells pending this null.

Next (owner order «давай что то прогоним», principle В-282 — develop, never cut):
1. Tell the owner the null result in one line (above p50 4/4, above p95 0/4 → a lead to develop, not a candidate) with the development branches.
2. Development branches (critic): S 4–8 block on forward days (S 6 not crowned); far take by alt-market regime; choose M by days to a new high; tune near takes; event stop (in-the-moment, В-273); lev-3 row; outsiders kept.
3. Open idea, not decided: allocation rule for «all variants alive» (e.g. 80 % effort to leaders / 20 % to outsiders) — coordinator proposed, owner did not answer.
4. Owner's event-driven direction (В-273 rewritten: in-the-moment stop / size / management / entry-exit; arbitrage collapse example) — no study yet.
5. Vessels: the owner asked for coupled metrics (stops ↔ win rate ↔ small loss ↔ profit, risk-reward, «более замкнутые метрики»); VESSELS.md became a budget — the coupled-metrics study he asked for is not done (critic TK-1023: «inverse R:R × WR calculator next»).
6. srv disk 90 % full (TK-1021).
- MAIN ORDERS: В-277, В-278, В-282. Never ask the owner for /clear.

## Open

1. Owner decisions asked, no answer: size 1,5× on wide coins = leverage (В-274); docs inventory leftovers; `!forceOrder@arr` recorder; 80/20 allocation (above).
2. Untested, named only: «do not buy back while a liquidation cluster runs»; time exit; far take alone (now measured: develop by regime).

### Update 12.12 (after 05:30)

- Merged: TK-1024 rr (reward/risk at S 4–8: avg win 0,20 of a stop at S 6, best trade 0,77; no trade ≥ 1 stop at S 5–8), TK-1026 MFE/MAE vessel (VESSELS §6; 24 h MAE ≥ 30 % 11 % vs MFE 3 %; S 6 saves 28 / crosses 14), TK-1027 portable workflow in ~/.claude (install.py --check; preferences 51 sync rule).
- Decisions: В-293 (MFE/MAE in the vessels), В-294 (portable workflow), В-295 (executor effort high for code/doc, xhigh for research; split big tasks).
- Orca voice: dictation language set to ru in profile-state.db (backup beside it); owner moved serving to the PC, works.
- Next: N1 prereg (S 4–8 × M 2–4 block on unseen days) read against the MFE/MAE tail; critic first.
- Later 12.12: merged TK-1028 (first-passage map; risk-equal Sharpe > engine in 1 of 289 cells; paths: S 6 × T 1 outsider, equal-risk map, 2026 plateau in engine, funding, retests), TK-1029 (retest examples; long retests ≥ 60 s fail 30 % vs 9 %, a time cutoff loses more held than it catches), TK-1030 (IMG_6842 trader: 26 features, H-376…H-384). Retest hypothesis H-375 (fixed + event-driven; return exit paused on the retest window).
- Owner frame of the vessels (12.12): fewer coins by filters / size down / size up / long profit / cut long loss, and combinations; retests to grow long profit and trim small minuses.
- Next: retest protocol (H-375 + H-376…378 adds), event sensors on the retest (flow, book), critic first.
- 13.12 03:00: context compacted (pause for the owner, not the network). Orders up to 12.12 19:06 all carry cards / PLAN.md; no children running. Open: owner word on moving class B 175,9 GB to the Storage Box; next = PLAN.md queue item 1 (retest protocol).
- 13.12 later: В-298 (class B → Storage Box) running as srv unit tk1035-move2 (/root/tk1035-move.sh, per-dir copy → check → delete); its executor was stopped to free a slot — card TK-1035 still to write from the srv log. Retest protocols TK-1036 (fixed, PASS, param cells running) and TK-1037 (event, PASS v3, prereg + run). TK-1038 (rw / rre code) waits for a slot. New owner material: 4 video transcripts in speechless/output → SRC-003…006; TK-1039 does SRC-003/004, SRC-005/006 wait for a slot.

