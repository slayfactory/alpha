# Coordinator handoff — READ FIRST

Route (stages, queue, owner decisions): docs/plan/PLAN.md — read with this file.

Runtime: T3 Code (the Orca runtime of В-279 was left on 13.12; harness handoff `docs/plan/harness-handoff-2026-12-13.md`). Children = native agents (`.claude/agents/`); procedure — `.claude/skills/poteto-mode/references/t3-runtime.md`. English; the owner's words verbatim in Russian; answers to the owner in Russian. Clock — `date`, GMT+4 (the PC clock is GMT+4). Re-read the alpha-research skill before any trading conclusion. Keep this file short: one current block; a replaced block goes to `docs/archive/plan/`.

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

## Handoff 13.12 ~07:00 GMT+4 (context 265k)

Read first: docs/plan/PLAN.md (queue with why / checked, В-300; kb check enforces it).
Owner decisions today (all carded): В-298 class B → Storage Box (unit tk1035-move2 on srv; TK-1035 card still to write from /root/tk1035-move-log.csv — its executor was stopped), collectors restart at M4; В-299 reports = monthly table + robustness block, averages secondary; В-300 nothing in the plan by inertia (wide stop S 4–8, S 6 × T 1, equal-risk map removed); В-301 test five third-party levers; В-302 at most 4 children, a 5th only if PC ≥ 4 GB free RAM and CPU < 70 %. Also said, no card: use all 8 srv cores when free («почему на 6? ядер 8»); no more Python «прикидки» unless code would take days («до каких пор будем прикидывать?»).
Landed today: TK-1036 (retest stage 1), TK-1037 (event retests stage A), TK-1038 (rw / rre engine keys), TK-1039 (SRC-003…006), TK-1041 (plan gate).
Running children: TK-1040 (coin stop-lists + dynamic size, prereg PS-1383, run: S6 + tilt first), TK-1044 (entry levers H-381/382/389/394, protocol draft), TK-1045 (exit levers H-383, H-407 BTC turn cover, protocol draft). (TK-1042 + TK-1043 landed.)
Results to remember: rt loosening rf 0.5 = +2.98 pp a month seen, −4.79 pp on the 27 unseen days; critic: money is from not exiting at the entry price (60 % of gain in dips < 0.1 %), not retests; rt search rests until new days. Re-sell on retest: true negative at these settings. Event retests: no lead (liquidations partial, BTC reversed).
Open owner questions: restart collectors now for new unseen days (data end 10.12)? H-380 «don't chase» yes / no? BTC as retest filter — dropped to exit-only (H-407).
Landed later: TK-1042, TK-1043 (verifier nits: TK-1042.md:434 «candidate» wording, H-414 should name its twin H-015). Next: critic on TK-1044 / TK-1045 drafts; TK-1040 result → critic; then PLAN queue (rebuild the rt lever around the entry price, re-sell after a 0.3 % turn).
- 13.12 later: TK-1044 protocol draft v1 ready (branch worktree-agent-ae7b6d8329116ee9b, SHA 85e2a8751; 21 cells, no engine code; streak premise reads against the thesis: 4 stops in 101 entries after a stop cluster vs ~6 expected). Next step: critic on it (not yet spawned — context limit).
- 13.12 later: TK-1045 protocol draft ready (branch worktree-agent-a7bdbb22b5861a124, SHA 45fca17a8; 27 trials = 15 engine + 12 model; grid chosen AFTER viewing fire counts — critic must judge that forking risk). Next: critic on TK-1044 and TK-1045 drafts; TK-1040 run still going.
- 13.12 later: TK-1040 run done (branch worktree-agent-a08f25d91e828921c, SHA 32e75999b; PS-1383, L-950; executor: no cell works or is a candidate; best C skip T20 +1.62 pp vs base +3.15, перехай 80 d vs 49; G3 fixed after a first failed xk pass, 13 passes). Next: result critic on TK-1040 (the executor's words are not a verdict), then verifier. No children running now.

### 13.12 afternoon (GMT+4) — state
- Landed today after 14:30: TK-1046 (days 11–12.12 from Binance archives), TK-1047 (daily timer `p42-daily-day` + 1m bars), TK-1049 (funding to 12.12 + daily funding), TK-1040 (coin stop-lists; critic: C skip true negative; riskiest fifth + new listings hold the money), TK-1050 + TK-1051 (indicator revision; GCD sidecar + prefetch, byte-equal, m02 18.5 → 4.75 s). Context guard fixed (В-280 correction: handoff, then keep working). В-303: retests — break level first, then below; liquidation retests removed.
- Running: TK-1045 registered run (exit levers; his H-407 cascade blind n = 10; H-418 ours; H-383), TK-1048 registered run (coin keep-list, NATR / MAD / listing age; unit tk1048-r3), TK-1044 v5 wording fixes (result critic: all cells unclear; BT1 false+; next = no-burst-in-60 s as an EXIT via `xx`).
- Next: TK-1044 v5 → verifier → land; TK-1045 result → critic; TK-1048 result → critic; new task: no-burst exit (`xx`); new runs use the TK-1051 binary (build from master on srv). Move tk1035-move2: 13 h on tk956 (rclone check by hash over sftp) — size-only check offered to the owner, not changed.

### 13.12 evening (GMT+4) — handoff at 270 k
- Landed since the afternoon block: TK-1044 (entry levers: all unclear; BT1 false+; no-burst lead), TK-1045 (exit levers: H-418 no money; H-383 F2n/F3n lead +3.71/+3.85 without own 2 best months vs base +2.26, F3n DD 27.9 %, Sharpe 1.98 vs 3.12), TK-1048 (coin keep-list: no cell reads 4–6; calm coins carry recovery; next = calm coins at half size, forward), TK-1050/1051 (engine speedup, byte-equal), TK-1049 (funding). Hooks: event replies need a number («Без цифры — молчи.»), context guard keeps working after handoff. Cards В-303 (retests: break level first, then below), В-304 (runs ultra fast).
- Running: TK-1053 registered run (SMA20 far-part sleeve; reading A no leverage is the label of record; H-419; A-pre cells via `xx`), queued behind the engine lock; TK-1054 part 1 (resident multi-cell engine, Rust) and part 2 (PGO default + continuous cell-queue driver, tools/p42/tk1054/) in parallel worktrees — the coordinator merges both cards.
- TK-1052 result: critic PASS (record 30ec63b5e on worktree-agent-a11e950a486e85732): all 18 cells not distinguishable, tape-gated market exit true− seen only; H1 −$84 at $500 (stops +$89, 47 wins −$146, small minuses −$27). Two card-wording fixes pending, then verifier → land.
- Next: TK-1052 wording + verifier; TK-1053 result → critic (short); TK-1054 parts → verifier → land, then every new run uses the driver; plan queue: calm coins half size forward (TK-1048 Next), retest below the level (В-303), H-383 development (maker far take, k sweep). Move tk1035-move2: 6 of 189 dirs, 155 GB free at 14:04 UTC.
- Owner style (13.12): write only a result with a number or his decision; no process notes; correct own wrong numbers at once (the sleeve +0.5–0.9 was a leverage model; without leverage ≈ +0.05 pp).

### 13.12 late (GMT+4)
- Landed: TK-1052 (no-burst exit: critic PASS, true− seen only), TK-1053 (SMA20 sleeve registered run, reading A; card done), TK-1054 part 1 (`breakout tick --jobs`, 34 cells 32.9 → 8.3 s, byte-equal; tag archive/tk-1054-p1). Cards В-305 (speed is an axiom; executor run briefs need `Speed:` — hook `spawn-speed`).
- Running: TK-1054 part 2 (PGO + continuous driver, worktree of its own; its card section will conflict with part 1's TK-1054.md — merge by hand).
- Next: TK-1054 part 2 → verifier → land, then driver + --jobs default for all runs; offer to the owner: recorded price paths per trade for exit-only campaigns (≈ 1000× for exit cells, догадка) — awaiting his yes.
