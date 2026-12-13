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

Limits: coordinator + 4 children, a 5th if the PC has ≥ 4 GB free and CPU < 70 % (В-103, В-302); a big task is split before the spawn (В-297); code / doc edits at effort high, research at xhigh (В-295). Nothing lives outside a card: an idea without H-NNN or a thread without TK-NNN does not exist.

## B. Track to money

Goal (В-271, В-268): the next rung of the month % of the whole deposit, unleveraged, 2 → 3 → 4 → 5 %. Base now (measured, engine K0N, TK-1024): +3,05 % (2025) · +3,20 % (2026) a month; перехай 40 / 49 days.

| stage | what has to be true to pass | now |
|---|---|---|
| M1 Levers found | each lever moves a vessel on seen data, with the critic's label | return exit loosened rf 0.5 on the 2.5 % stop: critic «candidate, paired clauses pass», seen only (TK-1036); retests by events: stage A read, no lead yet (TK-1037); 33 third-party rows (SRC-001…006) |
| M2 Levers confirmed | own prereg on unseen days, null above p95, перехай not worse | none yet |
| M3 Combined config | the confirmed levers together in the engine, vessels split by month, Sharpe and перехай vs base | none yet |
| M4 Forward | the config on days after the last seen day (live tape: collectors are stopped, restart = owner's word) | none yet |
| M5 Hand-over | the config and its numbers go to the owner; trading it is the owner's decision | — |

## C. Queue now (in order; the coordinator takes the top item)

Rule (owner 13.12 «ничего не может оставаться в плане по инерции!», В-300): every item carries **why** (the owner's words, or a measured result with its task) and **checked** (the date the coordinator last confirmed the why still holds). An item whose why no longer holds is removed the same day, with a line in «Removed». `tools/kb.py check` fails on an item without both.

1. Cut the cost of the return-exit lever: pause from the break (rw 5 / 15 min), exit and re-sell on the retest (rre B1–B5), maker return exit — stage 2, seen data only. why: TK-1036 loosening rf 0.5 paid on seen days (+2.98 pp a month) but lost on the 27 unseen days (−4.79 pp total, small minuses 16 vs 12); critic 13.12 «true positive on seen data; as a rule unclear, regime-dependent, false+ risk», next = rw window and maker exit; owner «для ретестов на время можно выключить или ослабить выход по возврату за уровень». checked: 13.12. now: TK-1042 prereg draft.
2. Unseen days for any lever: none after 10.12 (collectors stopped). why: TK-1036 unseen window used up. checked: 13.12. now: owner's word on restarting collectors before M4.
3. Coin stop-lists and dynamic per-coin size, walk-forward. why: owner 13.12 «я хотел протестить в плане стоп листы монет и динамический объём … где то характер самой монеты такой что скорее разъебёт чем заработаем». checked: 13.12. now: protocol TK-1040.
4. Retests by events, stage B on the engine (liquidations by size, continuous label). why: owner «ретесты как раз надо посчитать не только фиксированные но и ивен дривен»; TK-1037 critic paths. checked: 13.12. The BTC sensor waits for the owner's word (13.12 «причём тут биткоин?»).
5. Third-party five (В-301): base compression as size score (H-381 / H-382), stricter selection after a stop streak (H-389), tape acceleration as the break trigger (H-394), hold the last part on the 1-hour SMA20 (H-383), cover alt shorts when BTC turns up off a liquidation low (H-407). why: owner 13.12 «остальное в целом делай прикольное». checked: 13.12. now: waits for a free thread (3 of 3 busy).
6. The other third-party rows SRC-001…009, one at a time, nearest to a vessel first. why: В-296 lobby, owner «щас много будет». checked: 13.12. H-380 waits for the owner's yes after the plain explanation.

Parked (a why holds, data missing): book sensors on the retest and the stop behind an ask wall (H-401) — srv holds no book (only best bid/ask 05, 06, 09.12); the source is to be decided.

Removed: wide stop S 4–8 × M 2–4 and the S 6 × T 1 outsider, the equal-risk map built for them — 13.12, owner «почему стоп 4-8 %? мы же обсуждали что длинный стоп это хуета»: the gain is mostly risk scale (2.2–2.4× per trade), the MAE tail is fatter than MFE (TK-1026, TK-1028). The wide-stop line stays only as a comparison line inside other protocols.

## D. Owner decisions

| question | state |
|---|---|
| move old run outputs (175,9 GB, class B of TK-1034) to the Storage Box | decided В-298 13.12; running on srv (unit tk1035-move2) |
| raw data class C (140,2 GB; tick store 56,9 GB stays) | keep |
| collectors restart for the forward stage M4 | decided В-298: at M4, when M3 has a config |
| BTC sensor in the retest work | open: owner 13.12 «причём тут биткоин?» |
