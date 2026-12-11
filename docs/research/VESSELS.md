# The working frame: communicating vessels + event rules

Owner 11.12.2026 (verbatim): «я думаю что мы все время теперь будем работать в системе сообщающихся сосудов, строить оттуда бизнес идеи/гипотезы для того, чтобы понимать как вообще можно» · «нам надо зафиксировать событийный подход и сообщающиеся сосуды в доке?».

Decisions behind this page: В-276 (the frame), В-275 (method), В-273 (event rules), В-272 (no runs «in the hope it hits»), В-271 (ladder 2 → 3 → 4 → 5 % a month), В-274 (position = the whole deposit, no leverage). Read this page before posing any task of the breakout line (П-42). The study itself: `docs/findings/vessels-2026-12-10.md` (TK-985; critic PASS).

## 1. The system

Per month, in % of the deposit (position = the whole deposit, no leverage, fees inside):

**month % = wins n × W − small minuses n × S − stops n × L**

Four vessels: **stops** (n, L), **small minuses** (n, S), **wins** (n, W), **size** (what the deposit can carry; size multiplies every $ line and changes no ratio). They are coupled: a change in one is paid by another (a wider stop removes stops and adds «пересидка»; a skip filter removes stops and wins together). Every result shows all four and the net; every rule names its price in the other vessels (a skip also removes wins; an unfilled limit exit makes the stop larger).

Where the lines stood when the study was read (per month, K0N + e / K5N + e, 2026): wins ≈ 17–19 × +0,42 %, small minuses ≈ 11–13 × −0,12 %, stops ≈ 1,4–2,0 × −1,6 % → +3,25 / +3,90 % at 500 $ on the engine's fills. Live numbers — the task cards, not this page.

## 2. Every task starts as one row

| field | content |
|---|---|
| vessel | which of the four it moves |
| reason | one line: why money comes in this exact test (who pays) |
| size of the move | pp a month at the stated deposit, and what it takes from the other vessels |
| ceiling | the most it can give if it never errs: how many of our trades / stops / exits it can touch × the saving each — counted in minutes, BEFORE any run |
| rung | the gap to the next rung of В-271 at that deposit; a ceiling below the gap → the task is not started |
| data | the data that SEES the object (a wall → the order book, a liquidation → the liquidation stream); no proxy that changes the object or the moment of entry |

No row — no task. The row goes into the brief and the pre-registration. Example of a row that failed on the ceiling: «a short-liquidation cluster starts against our short → exit before the stop» touches 11 of 616 trades and 4 of 42 stops → ≤ 0,3 pp a month against the 0,7–1,8 pp the next rung needs.

## 3. Event rules — one kind of lever inside the system

An event rule replaces a fixed rule (stop at X, take at Y) by an action tied to a fact that forces somebody to trade. It has four parts, all four or it is a threshold with a story:

1. **payer** — who is forced or trapped (liquidated shorts must buy; breakout buyers under the level must sell);
2. **observable start** — what we see, in which feed, how late;
3. **reaction** — what the price does while the forced flow lasts;
4. **end of the cause** — when the fuel is spent; the action (entry, add, stop move, exit) is tied to the start or the end, the hard stop is insurance only.

An event is judged by the vessel it moves. The only yardstick computed so far: an EXIT event (exit at −0,3 % adverse) pays when 22–29 of 100 firings come on a trade that ends in a stop (27–37 with a 20 bps exit cost). The comparison base is NOT the 5–8 of 100 share of stop trades: a rule firing at a random second of an open trade lands on a stop trade 26–31 of 100 by trade length alone (stops live a median 841–888 s, the rest 32–35 s). The next rung needs 30–46 of 100 at recall 0,5. Entries have no yardstick yet; an «add» at position = the whole deposit is leverage (В-274). Our measured breakout lines are SHORT trades: a stop is a rise. Report format: «из 100 срабатываний N», the base rate beside it, never AUC.

Which events our data can see, with what delay and bound: `docs/findings/event-data-fitness-2026-12-11.md`.

## 4. Order of work

1. Thought experiment on the vessels: what the next rung needs (budget in pp a month). Three arms: cancel the cost, lower it bluntly, a behavioural (event) trigger.
2. The row of § 2 with its ceiling count. Critic checks the row before any compute.
3. Pre-registration → run on the data that sees the object → read: wins, small minuses and stops as separate lines with counts, per month, the base beside.
4. Verdict by the four cells of В-264; a result of a proxy is never a verdict on the idea.
