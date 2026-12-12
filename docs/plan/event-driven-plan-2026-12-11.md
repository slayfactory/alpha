# Event-driven plan for the P-42 breakouts — 11.12.2026

Owner order 11.12 (verbatim): «вообще план сформируй большой под это все». Written by the coordinator; critic review — see the section «Critic» at the end (empty = not reviewed yet). Live state of each stage is in the task cards, not here. **Corrected 12.12 (В-273, В-282):** the forced-participant chain and the «not run / dropped / closed» gates below were the coordinator's additions, not the owner's; they are rewritten as guidance (nothing is refused, an event that is not yet testable waits).

## Owner words this plan stands on

- Direction (10.12): «я верю что мне часть детерминированных правил надо заменить на ивент дривен поведенческие паттерны. ну типа в моменте менять стоп и его длину. в моменте менять объём, ведение позиции, вход выход … детерминрованныые правила обкладывают по кругу сетапы которые едва их касаются, и по сути это не является действительной стратегией».
- What an event is (10.12): «схлопывание арбитражей это чистейший ивент дривен - есть альфа - есть поведение - есть выхлоп»; a naive dependency («расширение стопа от волатильности») is not one.
- Where to look (10.12): «неэффективность может вообще работать раз в 2 месяца по 15 минут. Определять надо внутри монеты а не средними».
- Target (В-271, 11.12): ladder 2 → 3 → 4 → 5 % a month without leverage, the next rung only, nothing above 5.
- Data (11.12): «данные тоже надо проверять» · «данные и формат данных».
- Method (10.12): thought experiment (budget from the target) → hypothesis → tune the strategy to the budget; every benchmark = a business-plan row.

## Where we stand (measured, critic PASS)

- Level by deposit, with the order-book depth cost: 500 $ a trade ≈ 3,3 / 3,9 % a month (base line / line with the hot-hour skip), 2 500 $ ≈ 2,2 / 2,9 %, 5 000 $ = 1,2 / 1,9–2,1 %, 10 000 $ = −0,6…+0,6 %. The size cost sits in market exits when the price returns to the level (small losses), not in stops.
- Yardstick of an event exit: it pays when 22–29 of 100 firings precede a stop (27–37 with a 20 bps exit cost) against a base of 5–8; our trades (15–22 stops a period) can prove «pays» only from 35–46 of 100.
- The 12 trade-management rules as first written: 3 events (stop-hunt spike, end of a liquidation cluster, failed break), 1 event without data (sweep), 4 flow indicators, 4 timers / filters; most fire by trade length (stops live a median of 841–888 s, other trades 32–35 s).
- Entry-time features and fixed stop / take cells (the vessels study): no lever PROVEN. Undetermined (above the base in 4 of 4 line-periods but inside the error): far take alone +4,43 / +3,41 / +4,49 / +4,29 and no hard stop alone +4,02…+4,87 % a month against a base of 3,05–3,90; skips remove somewhat more stops than random (−1,9 / −2,3 sd). 2026-only candidate: tight stop × far take. «The gain must come after the entry» is my inference, not a measurement.

## Chain every rule must have

what we see (an observable event, any kind: В-273 «ивент дривен» = trading on events) → what we do → what it brings → the end of the cause. «Who is forced or trapped» is a reason to look, never a condition. The action of the rule is tied to the event: entry = fuel + trigger, add = the event confirmed, stop = the price that invalidates the event, exit = end of the cause; the hard stop is insurance only.

## Stages

| # | stage | output | gate to the next stage | state |
|---|---|---|---|---|
| 0 | Frame | ladder, yardstick, capacity by deposit, event check of the 12 rules | — | done |
| 1 | Data and format audit | per source (tape, order book, liquidations, mark / index price, open interest): clock and measured offset between sources, resolution, coverage, what is visible directly vs inferred, record = event or aggregate, one ordered event stream per coin, count of occurrences, a known cascade day as ground truth; freshness of the vendor data (last day, lag) for forward dates | per event two verdicts: data fit / fit with a bound / do not fit; format fits / rebuild / cannot be rebuilt. An event with «do not fit» waits for data that fits and stays in the catalogue | ordered |
| 1b | First cheap read of one event kind (liquidations, stop-hunt spike, BTC minute); not decisive for the direction (right after the liquidation part of stage 1; data already on srv, hours) | (a) inside our trades: before every stop and before every trade still open at the same age — the rate of forced-flow events (short-liquidation cluster of the coin, stop-hunt spike, BTC minute ≥ 3 σ); (b) market-wide pilot: liquidation clusters, one definition, one month, all 539 coins, price path 5 s – 15 min against the same coin's matched moments | both negative → «not shown at this resolution» (one month and one definition cannot close the owner's direction): the plan does not stop on it, the pre-listed variants are read next; either positive → stages 2–4 get their priority from it. Each part carries a price-alone control; event start / end are used only as known at that moment (no look-ahead) | protocol next |
| 2 | Event catalogue, ranked by budget | a catalogue of observable events of any kind (book, tape, cross-venue, BTC, schedule) around a level, with the descriptive columns «forced: yes / via stops / no» (a description, not a condition) and «timed by: tape / mark price / schedule»: liquidations (triggered by the mark price), auto-deleveraging (inferred), stop clusters behind a level (incl. trapped breakout traders — forced only through their stops), spot–perpetual gap on the same venue and gaps between venues (the owner's «схлопывание арбитражей»), a BTC forced move, scheduled forced changes (margin / leverage cuts, delistings), open interest falling with the price (5-min history — may not time anything), funding timestamp (parked with funding); market makers pulling quotes = an event like the others. Per row: the chain, the data for each link, and the BUDGET CEILING — which cost line the event can move and its maximum at the next rung (base line 2026 at 500 $: stops −3,2 pp a month, small losses −1,6 pp; at 2 500 $ small losses −2,2 pp; rung 3 → 4 needs +0,7 pp at 500 $, rung 2 → 3 +1,8 pp at 2 500 $) | rows are ordered by their budget ceiling and by what the data of stage 1 see; a row whose event is not yet observable waits for data, a row whose ceiling is below the gap is a small lever for the sum — none is refused (В-282) | next |
| 3 | Event format | one ordered event stream per coin (trades + book updates + liquidations + mark price), bars in event time (by trades / volume) where bars are needed; detectors as one module with tests; a storage and compute budget stated first (539 coins × 17 months of full order book against 46 GB free on srv, one run at a time) | detector fires at the right record on synthetic and on the ground-truth day; causality test | after 1 |
| 4 | Market-wide event study | every occurrence of the event on all 539 coins; t = 0 at the start and at the end of the cause; price path 5 s … 15 min against THE SAME COIN'S own matched quiet moments (volatility, hour); read as a distribution of per-coin / per-episode effects — «of 100 events N», share of coins with an effect, sign test, heterogeneity — not one pooled mean; by month, with the per-day share of events (2–3 wild days must not decide a period); the reaction net of the depth cost at the stated deposit; choice period / check period; the list of definitions per event is fixed in the protocol before the run and its count enters the family line | the reaction exists against the coin's own base in both periods and above «price alone»; a claim about one coin needs that coin's forward episodes (stage 7); else the event is recorded as «no reaction against the coin's own base at these definitions» with the variants read, and the next definitions or axes are listed — the event stays open | after 1–3; protocol before the run, critic first |
| 4b | The event inside a breakout | the reaction of each surviving event in the breakout context: all engine signals of the 539 coins (filled, rejected by the cap, skipped, other cells — thousands against our ≈ 600 trades) with the event inside [signal, signal + 15 min] against the same signals without it | the reaction survives in the breakout context (a short just below a level minutes after a sell burst is a selected situation) | after 4 |
| 5 | From event to trade action | for each surviving event — the action on our breakout trade for each of the owner's levers (stop and its length, size, management, entry, exit), its price tied to the event; the required hit rate for the NEXT rung at the stated deposit against the measured one; a business-plan row: rung → which cost line moves (stops n · %, small losses n · %, wins n · %, size) → measured → gap. Size lever without leverage: cut on bad trades at any deposit; up on good trades only to min(deposit, the depth-sized cap), never above the deposit. Second model on event features only with purged validation and attempts counted | the measured hit rate clears the required one with its error; the 4 lines (stops, small losses, size on good, more wins) shown together with the net | after 4b |
| 6 | Engine | survivors as engine keys (hot-path rules, tests), a fair engine run one arm at a time, with the depth cost at the stated deposit; verifier | engine result = the study's counterfactual within its error; no worse on the other 3 lines than stated | after 5 |
| 7 | Forward dates | dates fixed ahead, rule frozen; the trade line runs on new days; the market-wide reaction of the event is re-measured beside it as a health check (fast: events are frequent) | the rung is called reached only when the forward MONTHS of the trade line are ≥ the rung at the stated deposit (В-271); then the next rung is set | after 6 |

The gates in this table are adoption gates toward the engine: an event that does not pass one stays open with its development paths (what part reacts, other definitions, axes, data); «surviving» and «survivors» mean «reached the next stage».

Parallel track — capacity (it sets the rung by deposit): size per coin by its depth (running), then exit by a limit order / in parts at the return to the level (untested; it is also an event-rule candidate: the exit that costs the most is a fixed rule today).

## What runs now and what it is for

- The 12 rules on our ≈ 600 trades, redefined by the critic's items (event family apart, trade-length control): a description of the trades, not a proof — the proof is stage 4.
- Walls (real / fake wall size, level + wall + burst): their reads close first; for breakouts they give one test only — «does a real wall on the path separate a future stop from a future win».

## Decisions that will come to the owner (not now)

- Forward data (stage 7 is blocked without them): our collectors are stopped (owner 09.12); the vendor's liquidation files on srv reach 04.12.2026, so the vendor may cover forward dates — stage 1 checks its lag and continuity. If the vendor does not fit, the decision «turn the collectors on» goes to the owner at once (every day without collection is a lost forward day).
- After stage 1: if a source does not fit (liquidations ≤ 1 record a second per coin, order book snapshots of 100 ms, open interest history of 5 min) — buy / collect better data or park the events that need it.
- After stage 4: which events that reached stage 4 go into the engine first.

## Risks named in advance

- Few stops: no rule can be proven on our trades alone below 35–46 of 100 → stage 4 and stage 7 carry the proof.
- Trade length: a rule that needs time «catches» stops because stops are long trades → every read is against trades still open at that second.
- Many attempts: every definition tried is counted; the best cell of a grid is a direction, not a setup and not a winner.
- Depth: every rung is quoted with its deposit.
- The event may be visible only after its reaction is over (clock offsets, aggregated records) → stage 1 measures it before any study.
- Liquidations are triggered by the mark price, not by the last trade → the forced flow is timed by the index; stage 1 adds the mark / index price.
- Events cluster on a few wild days → months are lumpy; every read prints the per-day share.
- A reaction can exist where it cannot be traded (thin coins) → every reaction is read net of the depth cost.
- A full ordered event stream for 539 coins is large → stage 3 starts with a storage / compute budget.

## Critic

Round 1, 11.12.2026: FIX 12 items — all applied in this text (record `docs/research/reviews/event-plan-critic-2026-12-11.md` on branch `bb/tk-984-985-v1-thr_ze86mztkv6` @ 931538dce): budget ceiling per catalogue row, per-coin unit of the stage 4 gate, rung reached on forward trade months, mark / index price, stage 4b, stage 1b, size lever without leverage, fixed list of definitions, catalogue rewritten, «none proven» wording, 4 new risks, forward-data decision.
