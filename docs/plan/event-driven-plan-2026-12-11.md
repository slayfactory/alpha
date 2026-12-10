# Event-driven plan for the P-42 breakouts — 11.12.2026

Owner order 11.12 (verbatim): «вообще план сформируй большой под это все». Written by the coordinator; critic review — see the section «Critic» at the end (empty = not reviewed yet). Live state of each stage is in the task cards, not here.

## Owner words this plan stands on

- Direction (10.12): «я верю что мне часть детерминированных правил надо заменить на ивент дривен поведенческие паттерны. ну типа в моменте менять стоп и его длину. в моменте менять объём, ведение позиции, вход выход … детерминрованныые правила обкладывают по кругу сетапы которые едва их касаются, и по сути это не является действительной стратегией».
- What an event is (10.12): «схлопывание арбитражей это чистейший ивент дривен - есть альфа - есть поведение - есть выхлоп»; a naive dependency («расширение стопа от волатильности») is not one.
- Where to look (10.12): «неэффективность может вообще работать раз в 2 месяца по 15 минут. Определять надо внутри монеты а не средними».
- Target (В-271, 11.12): ladder 2 → 3 → 4 → 5 % a month without leverage, the next rung only, nothing above 5.
- Data (11.12): «данные тоже надо проверять» · «данные и формат данных».
- Method (10.12): thought experiment (budget from the target) → hypothesis → tune the strategy to the budget; every benchmark = a business-plan row.

## Where we stand (measured, critic PASS)

- Level by deposit, with the order-book depth cost: 500 $ a trade ≈ 3,3 / 3,9 % a month (base line / line with the hot-hour skip), 2 500 $ ≈ 2,2 / 2,9 %, 5 000 $ ≈ 1,2 / 2,1 %, 10 000 $ ≈ 0. The size cost sits in market exits when the price returns to the level (small losses), not in stops.
- Yardstick of an event exit: it pays when 22–29 of 100 firings precede a stop (27–37 with a 20 bps exit cost) against a base of 5–8; our trades (15–22 stops a period) can prove «pays» only from 35–46 of 100.
- The 12 trade-management rules as first written: 3 events (stop-hunt spike, end of a liquidation cluster, failed break), 1 event without data (sweep), 4 flow indicators, 4 timers / filters; most fire by trade length (stops live a median of 841–888 s, other trades 32–35 s).
- No lever found among entry-time features (the vessels study): the gain has to come from what happens after the entry.

## Chain every rule must have

payer (who is forced or trapped) → observable event (start) → expected reaction → end of the cause. The action of the rule is tied to the event: entry = fuel + trigger, add = forced flow confirmed, stop = the price that invalidates the event, exit = end of the cause; the hard stop is insurance only.

## Stages

| # | stage | output | gate to the next stage | state |
|---|---|---|---|---|
| 0 | Frame | ladder, yardstick, capacity by deposit, event check of the 12 rules | — | done |
| 1 | Data and format audit | per source (tape, order book, liquidations, open interest): clock and measured offset between sources, resolution, coverage, what is visible directly vs inferred, record = event or aggregate, one ordered event stream per coin, count of occurrences, a known cascade day as ground truth | per event two verdicts: data fit / fit with a bound / do not fit; format fits / rebuild / cannot be rebuilt. An event with «do not fit» is dropped or waits for new data | ordered |
| 2 | Event catalogue | one table of forced participants in perpetual futures around a level: liquidated longs / shorts, stop clusters behind a level, trapped breakout traders, market makers pulling quotes, a BTC forced move, closing of a price gap between venues, funding payers (parked: owner «верю но отложим»). Per row: the chain, the data that shows each link, visible / inferred. Each row = one hypothesis in the bank | only rows whose payer and end are observable in data that passed stage 1 go on | next |
| 3 | Event format | one ordered event stream per coin (trades + book updates + liquidations), bars in event time (by trades / volume) where bars are needed; detectors as one module with tests | detector fires at the right record on synthetic and on the ground-truth day; causality test | after 1 |
| 4 | Market-wide event study | every occurrence of the event on all 539 coins; t = 0 at the start and at the end of the cause; price path 5 s … 15 min against matched quiet moments (same coin, volatility, hour); read as «of 100 events N» against the base, per coin and per episode (not averages), by month; choice period / check period; number of definitions tried is stated | the reaction exists: ≥ 2 SE above the matched base in both periods and above «price alone»; else the event is closed with the false− attack written (other definition, opposite direction, other horizon) | after 1–3; protocol before the run, critic first |
| 5 | From event to trade action | for each surviving event — the action on our breakout trade for each of the owner's levers (stop and its length, size, management, entry, exit), its price tied to the event; the required hit rate for the NEXT rung at the stated deposit against the measured one; a business-plan row: rung → which cost line moves (stops n · %, small losses n · %, wins n · %, size) → measured → gap. Size on good trades = a second model on event features (purged validation, attempts counted) | the measured hit rate clears the required one with its error; the 4 lines (stops, small losses, size on good, more wins) shown together with the net | after 4 |
| 6 | Engine | survivors as engine keys (hot-path rules, tests), a fair engine run one arm at a time, with the depth cost at the stated deposit; verifier | engine result = the study's counterfactual within its error; no worse on the other 3 lines than stated | after 5 |
| 7 | Forward dates | dates fixed ahead, rule frozen; the market-wide reaction of the event is re-measured on new days (fast: events are frequent), the trade result accumulates beside it (slow: 2–4 stops a month) | the forward reaction inside the pre-stated band → the rung is called reached and the next rung is set | after 6 |

Parallel track — capacity (it sets the rung by deposit): size per coin by its depth (running), then exit by a limit order / in parts at the return to the level (untested; it is also an event-rule candidate: the exit that costs the most is a fixed rule today).

## What runs now and what it is for

- The 12 rules on our ≈ 600 trades, redefined by the critic's items (event family apart, trade-length control): a description of the trades, not a proof — the proof is stage 4.
- Walls (real / fake wall size, level + wall + burst): their reads close first; for breakouts they give one test only — «does a real wall on the path separate a future stop from a future win».

## Decisions that will come to the owner (not now)

- After stage 1: if a source does not fit (liquidations ≤ 1 record a second per coin, order book snapshots of 100 ms, open interest resolution unknown) — buy / collect better data or drop the events that need it. Forward dates (stage 7) need fresh data: the vendor's updates or our own collectors (stopped by the owner 09.12).
- After stage 4: which surviving events go into the engine first.

## Risks named in advance

- Few stops: no rule can be proven on our trades alone below 35–46 of 100 → stage 4 and stage 7 carry the proof.
- Trade length: a rule that needs time «catches» stops because stops are long trades → every read is against trades still open at that second.
- Many attempts: every definition tried is counted; a winner of a grid is not a setup.
- Depth: every rung is quoted with its deposit.
- The event may be visible only after its reaction is over (clock offsets, aggregated records) → stage 1 measures it before any study.

## Critic

(not reviewed yet)
