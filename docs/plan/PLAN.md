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

1. Return-exit lever, next form: exit around the entry price (60 % of A8's gain sits in dips under 0,1 %), re-sell after a 0,3 % turn; read on new days by the PS-1384 gauge. why: TK-1036 / TK-1042 (rf 0.5 +2.98 pp a month seen, −4.79 pp unseen 27 days; re-sell family true negative at its settings). then where else the retest comes (below the level), owner 13.12 В-303 «базово нужно проверить сначала гипотезу о ретесте уровне пробоя и там уже рассуждать о том, куда еще может прийти ретест». checked: 13.12.
2. Unseen days without collectors: Binance daily archives (owner 13.12 «Зачем запускать коллектор? За вчера можно подгрузить»): 11–12.12 in the store (TK-1046); daily timer + 1m bars (TK-1047, running). why: every lever is «seen only» until new days. checked: 13.12.
3. Coin lists, next form: keep-list (trade only the riskiest fifth + coins under 60 days) with its own prereg; a per-coin breakout follow-through score; S4 tilt forward. why: TK-1040 (critic: C skip true negative, Δ −1.54 pp; riskiest fifth 230 trades +25.2 %, new listings 149 trades +22.8 %, calm 236 trades +2.6 %; «пробои в целом» unclear, blind). checked: 13.12.
4. Third-party five. why: В-301, owner «остальное в целом делай прикольное». Exit levers H-383 / H-418 (TK-1045, registered run in progress; his H-407 cascade object blind, n = 10 in 16 months); entry levers H-381 / H-382, H-389, H-394 as trigger (TK-1044 v3: an engine key without the closed-trade gate, then prereg and run). checked: 13.12.
5. The other third-party rows SRC-001…009, one at a time, nearest to a vessel first. why: В-296 lobby, owner «щас много будет». checked: 13.12. H-380 parked: our entry is a limit at the level, it cannot chase (owner 13.12 «Не догонять это что такое? Я не знаю»).

Parked (a why holds, data missing): book sensors on the retest and the stop behind an ask wall (H-401) — srv holds no book (only best bid/ask 05, 06, 09.12); the source is to be decided.

Removed: wide stop S 4–8 × M 2–4 and the S 6 × T 1 outsider, the equal-risk map built for them — 13.12, owner «почему стоп 4-8 %? мы же обсуждали что длинный стоп это хуета»: the gain is mostly risk scale (2.2–2.4× per trade), the MAE tail is fatter than MFE (TK-1026, TK-1028). The wide-stop line stays only as a comparison line inside other protocols. Retests by liquidation events stage B — 13.12, owner «Откуд юа ретесты по соьытиям ликвидаций? Это де залупа» (his «ивен дривен» was ours to read as liquidations).

## D. Owner decisions

| question | state |
|---|---|
| move old run outputs (175,9 GB, class B of TK-1034) to the Storage Box | decided В-298 13.12; running on srv (unit tk1035-move2) |
| raw data class C (140,2 GB; tick store 56,9 GB stays) | keep |
| collectors restart for the forward stage M4 | decided В-298: at M4, when M3 has a config |
| BTC sensor in the retest work | open: owner 13.12 «причём тут биткоин?» |
