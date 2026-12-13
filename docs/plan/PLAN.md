# PLAN — how work moves and the track to money (owner 12.12.2026)

Owner 12.12.2026: «я крайне не люблю теряться в процессах и когда ты в них теряешься. мне нужно чтобы ты составил план по общему движению процессов и по движению в сторону денег».

This page is the one plan. `docs/plan/coord-handoff.md` holds the state of the moment; this page holds the route. The coordinator updates the «Now» lines here at every handoff and whenever a stage changes.

## A. How work moves (one conveyor, no side roads)

| # | station | who | leaves with |
|---|---|---|---|
| 1 | Intake: owner idea, third-party material (`kb/source/SRC-NNN`, В-296), our own result | coordinator | a hypothesis row H-NNN (`chron.py hyp`) |
| 2 | Frame: which vessel it moves (fewer coins / size down / size up / long profit / cut long loss / small minuses), thesis line, MFE/MAE first for stop / take levers (В-293) | coordinator | a task card TK-NNN with Thesis + Split |
| 3 | Protocol: pre-registration in the Chronicle | executor (xhigh) | PS-NNN |
| 4 | Protocol attack | critic | PASS / FIX |
| 5 | Run (srv, one engine at a time) | executor | data in `kb/task/TK-NNN/` |
| 6 | Result attack: two axes, development paths, no closure (В-282) | critic | record in `docs/research/reviews/` |
| 7 | Land | verifier → coordinator merge + tag | master |
| 8 | Owner line: number first, vessels, paths | coordinator | the next H / TK |

Limits: coordinator + 3 children (В-103); a big task is split before the spawn (В-297); code / doc edits at effort high, research at xhigh (В-295). Nothing lives outside a card: an idea without H-NNN or a thread without TK-NNN does not exist.

## B. Track to money

Goal (В-271, В-268): the next rung of the month % of the whole deposit, unleveraged, 2 → 3 → 4 → 5 %. Base now (measured, engine K0N, TK-1024): +3,05 % (2025) · +3,20 % (2026) a month; перехай 40 / 49 days.

| stage | what has to be true to pass | now |
|---|---|---|
| M1 Levers found | each lever moves a vessel on seen data, with the critic's label | wide stop S 4–8 (removed from the queue 13.12, risk scale); retests H-375 (334 held / 33 failed of 615; protocol next); far take by alt regime; 9 + 18 third-party rows (SRC-001, SRC-002) |
| M2 Levers confirmed | own prereg on unseen days, null above p95, перехай not worse | none yet |
| M3 Combined config | the confirmed levers together in the engine, vessels split by month, Sharpe and перехай vs base | none yet |
| M4 Forward | the config on days after the last seen day (live tape: collectors are stopped, restart = owner's word) | none yet |
| M5 Hand-over | the config and its numbers go to the owner; trading it is the owner's decision | — |

## C. Queue now (in order; the coordinator takes the top item)

1. Retest protocol (H-375 with fixed and event-driven families, the return exit paused on the retest window, the adds H-376…H-378 and SRC-002 H-392 / H-401) → critic → run.
2. ~~N1 prereg S 4–8 × M 2–4 on unseen days~~ — removed 13.12 (owner: «почему стоп 4-8 %? мы же обсуждали что длинный стоп это хуета»; the gain is mostly risk scale, MAE tail fatter than MFE, TK-1026 / TK-1028). The wide-stop line stays only as a comparison line inside other protocols.
3. Equal-risk first-passage map and the S 6 × T 1 outsider (TK-1028 paths).
4. Event sensors on the retest (flow, book): needs book data — srv holds none (SRC-002 part C); decide the source first.
5. The other TK-1028 / TK-1030 / SRC-002 paths (funding, time exit, MA20 hold, climax cover) — one at a time from the bank.

## D. Owner decisions open

| question | coordinator's proposal |
|---|---|
| move old run outputs (175,9 GB, class B of TK-1034) to the Storage Box | yes: reversible, srv goes 53 → ~229 GB free |
| raw data class C (140,2 GB; tick store 56,9 GB stays) | keep until the forward stage needs the space |
| collectors restart for the forward stage M4 | when M3 has a config |
