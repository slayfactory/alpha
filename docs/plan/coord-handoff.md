# Coordinator handoff — READ FIRST

Thread `thr_ty6ae9r46y`. Written in English from 02.12.2026 (В-248); the owner's words — verbatim in Russian; answers to the owner in chat — in Russian. Clock — `date`, GMT+4. Re-read the alpha-research skill before any trading conclusion.

Older blocks (02.12 – 11.12 ~04:10) — [docs/archive/plan/coord-handoff-2026-12-02-to-12-10.md](../archive/plan/coord-handoff-2026-12-02-to-12-10.md) (TK-982). Keep only the latest block here: a new handoff replaces this block; the old one goes to the archive file.

## 11.12 ~08:30 GMT+4 — CLEAN HANDOFF (coordinator at 260k) — READ THIS BLOCK FIRST

Clock: the PC clock IS GMT+4 (srv `date -u` + 4 h). The previous block (11.12 ~04:00 + its 04:10 update) is appended to the archive file above.

OWNER RULES OF THIS DAY (memory + cards): `short-messages-verdicts-only`, `name-the-line-first` (Stop hook `.claude/hooks/coord_brief.py`: agent event ≤ 4 prose lines + 1 table ≤ 8 rows; an agent event with no finished checked result → end the turn with the task number only), `child-models` (executors Sonnet 5.5 xhigh, verifier + critic Fable 5.2 high, no fast tier), `design-vs-owner-words-before-run` (11.12 «бессмысленная хуёвина без мысли»). NEW CARDS 11.12: В-272 (no runs «in the hope it hits»: data must SEE the object, no proxy), В-273 (event direction), В-274 (position = deposit), В-275 (method), В-276 (the working frame = communicating vessels; event rules are one kind of lever inside it). FRAME PAGE: `docs/research/VESSELS.md` (every task starts as its row: vessel, reason, pp a month, ceiling counted before any run, data that sees the object) — pointer in AGENTS.md and the alpha-research skill. Facts corrected today: our breakout lines are SHORT trades; the exit yardstick 22–29 of 100 is compared with a random timer 26–31, not with 5–8. 08.12 owner: «работаем без клира сам решу когда» — never ask the owner for /clear.

TASK AUDIT (owner order, Fable): `docs/research/reviews/tasks-audit-2026-12-11.md` (TK-987, merged). Costliest finding = the fill line (TK-989 below).

LIVE (PC 3 children, Deck 3 — both at the limit; executors burn 260k fast → clear + tell the SAME thread; briefs in coordinator storage `C:/Users/Георгий/.bb/thread-storage/thr_ty6ae9r46y/brief-tk9NN.md`):

| thread | where | line | state / next |
|---|---|---|---|
| thr_drjrqdjfes | PC, Sonnet | VESSELS study + event stage 1b (TK-985) — CLOSING | told: critic round-23 fixes → final card → Rust gate (engine key s1: vps-check module test + clippy + fmt) → LAND request to thr_ze86mztkv6 → I merge (tag archive/tk-985-v1), stop the thread. Verdicts: 1b (a) L-900 «не ясно» (11 of 616 trades, ceiling ≤ 0,3 pp), 1b (b) L-903 «не ясно» (control had look-ahead; raw price after a cluster ≈ 0); «exit when long liquidations end»: 78 of 616 trades, −0,71 pp a month, never-errs ceiling +0,83 → no causal-control run (my ruling, critic agrees). Reported to the owner |
| (next in that slot) | PC | STOPS by local scenario cancellation + chatter guard + one re-entry (owner idea 11.12) = TK-991 | NOT SPAWNED — brief `brief-tk991.md` ready; spawn (Sonnet xhigh, --parent-self) as soon as thr_drjrqdjfes is merged and stopped; critic thr_ze86mztkv6 checks the definitions against the owner words before the count. The owner was told «запущено» — do it first |
| thr_bbg936e5pf | PC, Sonnet | FILL LINE: engine fills vs order-book replay (9 / 24 bps a trade, 2025 / 2026) + limit exit at the return to the level (TK-989) | prereg PS-1360 PASS (critic round 2, 7 items); cleared at 272k, continues: stored-file tables, gates G2 / G3, leg pass. TK-870 already tested a maker return exit on the old base (−31 $) |
| thr_ze86mztkv6 | PC, Fable | live critic: TK-985, TK-989, TK-990, TK-991 | records on bb/tk-984-985-v1-thr_ze86mztkv6: tk985-critic (round 23), tk989-critic, tk990-critic, tk986-critic. Asked to review the fat-breakouts read @ afa217d7c |
| thr_4r829t6kxy | Deck, Sonnet | FATTEST BREAKOUTS (owner idea 11.12; TK-990) | read done @ afa217d7c, `docs/findings/fat-breakouts-2026-12-11.md`: fat = ≥ 670 bps beyond the level in 60 min = 96 of 981 confirmed breaks, every one of 17 months, 78 coins, 70 on our two lines; entry features E3, E10, E12, K2 «visible»; perfect classifier + far take +21,6 / +17,5 pp a month = hindsight bound only. Critic read review = FIX, 7 items from stored outputs (record tk990-critic @ 89bc7cf49): the «visible» features are a likely false+ as a selector (a mark lifts the hit rate from 9,8 to ≈ 13–14 of 100); THE STRONGER FACT: we were in 70 of the 96 fattest and left within seconds by the return exit (holds 0–8 s in the top-30) — the lever is staying or one re-entry, not selection at the entry (ties to TK-991). NEXT: executor applies the 7 items → critic LAND → owner table (top-30 trade by trade, in / out times, what we took vs the move) → merge |
| thr_gfha96jci9 | Deck, Sonnet | WALLS: owner's entry before / into a standing wall on the ORDER BOOK, step (A) (TK-988) | prereg PS-1359 PASS; trigger stage running on srv (units tk988-*), then gates → critic PASS → run → read. (A) cannot decide (58 moments): gives fill rates and the size of step (B) (vendor book history, ≈ 1 200 touches, ≈ 25 GB — disk 90 %, plan the Storage Box first) |
| thr_76q8w4fmrp | Deck, Fable | live critic of the walls line (TK-988) | records on bb/tk-978-979-fable-v1-thr_76q8w4fmrp (tk979-critic, tk978-critic, tk988-critic) |

MERGED TODAY: TK-979 walls level + wall on the tape (2454c5845; owner: «а нахуй проверялось "вход по рынку после съеденного всплеска"» — his entry «до либо в нее» was never run → TK-988), TK-987 audit, TK-986 data fitness for events (a567c0548; open owner decision: a second source of liquidation prints needs a NEW `!forceOrder@arr` recorder, not a collector restart), TK-978 real / fake wall size (f7b53dab1, L-901 «не работает» for the tested population). Threads stopped: thr_nvjer4jxx4, thr_42xttz5ypa, thr_jip8epscjk, thr_8ihh9b5uzk. srv unit tk986-liqrest (all liquidation hours → /data/liq-vendor/all) still runs in the background, nobody waits for it.

OWNER FILE (not in the repo): `event-examples-2026-12-11.md` in coordinator storage — 10 theoretical event examples, version 2 after the critic.

OPEN / PROMISED:
1. Spawn TK-991 (stops by scenario cancellation) — see the table.
2. Fat breakouts → owner table after the critic.
3. Merges after LAND: TK-985, TK-990, TK-988, TK-989, both critic branches at the end; tags; stop threads; CI check after merges (not checked today).
4. Rules review with the owner (joint, group by group): table given; models.md updated (eef8d5117); open owner question — coordinator model (Opus in the rules; the 11.12 order does not name it). Audits: `rules-audit-memory.md`, `rules-audit-repo.md` in coordinator storage.
5. Red trunk: test of the shared verdict module behind since 09.12; 32–52 broken Chronicle links (children report «not mine»); stale statuses (TK-973, TK-976 cards «running», bank rows) → one fix task for a free slot.
6. Unanswered owner decisions: docs inventory (kb attachments → Storage Box, old Bybit plan → archive), the liquidation recorder (above).
7. Untested, named only: «do not buy back while a liquidation cluster runs»; time exit (cell inert twice); far take alone (above the base in 4 of 4 periods, inside the error) — the fat-breakouts read is its next evidence.
