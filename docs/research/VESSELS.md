# The working frame: communicating vessels + event rules

Owner 11.12.2026 (verbatim): «я думаю что мы все время теперь будем работать в системе сообщающихся сосудов, строить оттуда бизнес идеи/гипотезы для того, чтобы понимать как вообще можно» · «нам надо зафиксировать событийный подход и сообщающиеся сосуды в доке?».

Decisions behind this page: В-276 (the frame), В-275 (method), В-273 (event rules), В-272 (no runs «in the hope it hits»), В-271 (ladder 2 → 3 → 4 → 5 % a month), В-274 (position = the whole deposit, no leverage). Read this page before posing any task of the breakout line (П-42). The study itself: `docs/findings/vessels-2026-12-10.md` (TK-985; critic PASS).

## 1. The system

Per month, in % of the deposit (position = the whole deposit, no leverage, fees inside):

**month % = wins n × W − small minuses n × S − stops n × L**

Four vessels: **stops** (n, L), **small minuses** (n, S), **wins** (n, W), **size** (what the deposit can carry; size multiplies every $ line and changes no ratio). They are coupled: a change in one is paid by another (a wider stop removes stops and adds «пересидка»; a skip filter removes stops and wins together). Every result shows all four and the net; every rule names its price in the other vessels (a skip also removes wins; an unfilled limit exit makes the stop larger).

Where the lines stood when the study was read (per month, K0N + e / K5N + e, 2026): wins ≈ 17–19 × +0,42 %, small minuses ≈ 11–13 × −0,12 %, stops ≈ 1,4–2,0 × −1,6 % → +3,25 / +3,90 % at 500 $ on the engine's fills. Live numbers — the task cards, not this page. The level is quoted as the interval of the fill line (500 $: K0N + e 2,4 … 3,8, K5N + e 3,2 … 4,4) until live fills place it; gaps are computed from the engine line and from the lower end, both shown.

## 2. Every task starts as one row

| field | content |
|---|---|
| vessel | which of the four it moves |
| reason | one line: why money comes in this exact test (who pays) |
| size of the move | pp a month at the stated deposit, and what it takes from the other vessels |
| ceiling | the most it can give if it never errs: how many of our trades / stops / exits it can touch × the saving each — counted in minutes, BEFORE any run |
| rung | the gap to the next rung of В-271 at that deposit is the target of the SUM of levers (ledger, § 5), never the bar of one task. A task is not started only when its COUNTED never-errs ceiling is below 0,2 pp a month; a ceiling is a count on stored rows — an estimate, the critic's included, stops nothing; a count that costs under an hour is always made |
| opposite direction | the same object with the action reversed (exit ↔ hold, tighter ↔ wider, skip ↔ size up) is counted in the same pass |
| data | the data that SEES the object (a wall → the order book, a liquidation → the liquidation stream); no proxy that changes the object or the moment of entry |

No row — no task. The row goes into the brief and the pre-registration. Ledger: every measured lever with net > 0 in both years enters § 5 with its three lines and its overlaps; the rung is called on the ledger sum. Example of a small counted ceiling: «a short-liquidation cluster starts against our short → exit before the stop» touches 11 of 616 trades and 4 of 42 stops → ≤ 0,3 pp a month — a small lever for the ledger, not «failed» (rule changed 11.12 after the framing audit, `docs/research/reviews/framing-audit-2026-12-11.md`: the single-lever gate compared one lever with the whole gap).


## 3. Event rules — one kind of lever inside the system

An event rule replaces a fixed rule (stop at X, take at Y) by an action tied to a fact that forces somebody to trade. It has four parts, all four or it is a threshold with a story:

1. **payer** — who is forced or trapped (liquidated shorts must buy; breakout buyers under the level must sell);
2. **observable start** — what we see, in which feed, how late;
3. **reaction** — what the price does while the forced flow lasts;
4. **end of the cause** — when the fuel is spent; the action (entry, add, stop move, exit) is tied to the start or the end, the hard stop is insurance only.

An event is judged by the vessel it moves. A rule is judged by money as three lines (stops, small minuses, wins) in both years; «из 100 срабатываний N стопов» is printed beside the base 6,8 as a description. The break-even N depends on the action (24 of 100 for a zone exit at + 20 bps with one re-entry, 52 at + 80 bps) and is computed per rule from its own table. Entries have no yardstick yet; an «add» at position = the whole deposit is leverage (В-274). Our measured breakout lines are SHORT trades: a stop is a rise. Report format: «из 100 срабатываний N», the base rate beside it, never AUC.

Which events our data can see, with what delay and bound: `docs/findings/event-data-fitness-2026-12-11.md`.

## 4. Order of work

1. Thought experiment on the vessels: what the next rung needs (budget in pp a month). Three arms: cancel the cost, lower it bluntly, a behavioural (event) trigger.
2. The row of § 2 with its ceiling count. Critic checks the row before any compute.
3. Pre-registration → run on the data that sees the object → read: wins, small minuses and stops as separate lines with counts, per month, the base beside.
4. Verdict by the four cells of В-264; a result of a proxy is never a verdict on the idea. A twin / mirror is a check of a PLUS (is it more than volatility); a variant with net > 0 in both years that does not beat its twin is reported as «плюс, не отличим от волатильности», never as «не работает». Every hindsight bound is printed with the plain always-fires number of the same rule beside it. «Net ≥ the gap in both years» is not a verdict rule; «net > 0 in both years» is. Stop cells are read in month % at position = deposit (В-274); the per-R unit is a description.

## 5. Ledger of measured levers (net > 0 in both years)

pp a month at position = deposit, periods K0N + e 2025 / 2026 · K5N + e 2025 / 2026. Source: `docs/research/reviews/framing-audit-2026-12-11.md` (seen data, not pre-registered — sizes, not proofs).

| lever | pp a month (4 periods) | paid by | overlap |
|---|---|---|---|
| far take (stored cells, all trades) | +1,38 / +0,16 / +0,64 / +0,39 | fewer wins taken, z ≤ 1,3 | adds exactly to the next row |
| insurance stop 4 % / 10 % instead of 2,5 % | +0,7 … +1,1 in 4 of 4 | the tail: 3–5 trades a period end at −5 … −10 % (owner 10.12: «пересидка») | same 4 cells |
| both | +2,30 / +1,34 / +1,36 / +1,39 | both prices | — |

Counted and negative (not in the ledger): exit on the stalled approach with one re-entry (44 cells, −0,86 … −4,38; the stop line itself is cut by +1,8 … +3,4, the wins pay more), time exit, exit at a liquidation cluster end, re-entry after the return exit in 2025. Not counted yet: «do not buy back while the cluster runs», wall against no wall with an interval, a wall at our own fill, far take on «busy coin» trades, the order book in the seconds after our fill.
