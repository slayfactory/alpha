# TK-1129: what each ms is worth, version 4 and C (2.01.2027)

Owner: «над посмотреть сколько реально очередь задержки и все прочее и вытащить попробовать максимальный профил».

**Best working variant: C with the limit stop on the exchange, every order waiting by the crowd - {{engine;door-lim-c;year;all;-;usd}} $ at a {{engine;door-lim-c;year;all;-;fall}} % largest fall (R:R {{engine;door-lim-c;year;all;-;rr}}) by the engine's exits, against version 4's {{engine;door-lim-v4;year;all;-;usd}} $ / {{engine;door-lim-v4;year;all;-;fall}} % / {{engine;door-lim-v4;year;all;-;rr}}.**
**The fall is deeper, not the same; C at half size in the crowd is the calmer choice. The order of the sets holds, the levels are a model.** If the queue starts at 660 prints, not 294 (an assumption about the exchange, not our choice), the same C is {{engine-660;door-lim-c;year;all;-;usd}} $ at {{engine-660;door-lim-c;year;all;-;fall}} % (below).
Backtest, 1.02 - 31.12.2026, one 500 $ deposit with its growth, mean of four grids, launch brake, door 4 / 11 ms at 294 prints.
Cells: largest fall % / risk-reward / $ / lots.

## Honest rows: the engine's exits, stop on the exchange (anchored as the critic did)

| set | year | long | short | February - July | 1.10 - 18.12 |
|---|---|---|---|---|---|
| version 4 | {{engine;door-lim-v4;year;all;-}} | {{engine;door-lim-v4;year;long;-}} | {{engine;door-lim-v4;year;short;-}} | {{engine;door-lim-v4;feb-jul;all;-}} | {{engine;door-lim-v4;oct-18dec;all;-}} |
| **C** | {{engine;door-lim-c;year;all;-}} | {{engine;door-lim-c;year;long;-}} | {{engine;door-lim-c;year;short;-}} | {{engine;door-lim-c;feb-jul;all;-}} | {{engine;door-lim-c;oct-18dec;all;-}} |
| C, half in the crowd | {{engine;half-lim-c;year;all;-}} | {{engine;half-lim-c;year;long;-}} | {{engine;half-lim-c;year;short;-}} | {{engine;half-lim-c;feb-jul;all;-}} | {{engine;half-lim-c;oct-18dec;all;-}} |

The anchor: each lot gets the stored engine exit minus this reader's exit of the same send at 4 ms (the stream's mean where there is
none: v4 -23.5, s -17.9, c -21.6 bps); not applied where the stop on the exchange closed the lot over 1 % worse. The three year rows
equal the critic's (`reviews/tk1129-critic-2027-01-02-money-by-ms.md` on `t3/tk1129-money-critic`). With our own sale as the stop the
critic reads: version 4 10.86 / 1.63 / 3484, C 10.59 / 1.60 / 6594, C half 8.35 / 1.71 / 6233.

**Why C pays:** twice the lots ({{engine;door-lim-c;year;all;-;lots}} against {{engine;door-lim-v4;year;all;-;lots}}) on the same deposit. A 3 - 5 % stick's send is crowded in **{{share;send/s+c}} %** of cases against
**{{share;send/v4}} %** for a 5 % one, but among filled lots it is **{{share;stored 4 ms lot/s+c}} % against {{share;stored 4 ms lot/v4}} %** (a stick's order lives 40 ms, so quiet ones often do not fill).

- **Measured:** nothing on the exchange. Stored engine fills at 3 / 4 / 11 ms, stored tick tapes, stored books at 4 ms.
- **Model:** a crowded stick's fill and crowded version 4 in August, September and after 18.12 = the prints model sent 11 ms.
- **Not counted:** late news at the entry; which of the crowded stick orders stay unfilled live.

## A nearer price for crowded sends: no

Thesis: the order 10 or 20 bps nearer the market than the strategy's price is reached by more prints and fills more good sticks than
it costs. Only crowded sends change; the fill is the nearer price, stop, size (5 $ of risk), take and exits follow from it.
A crowded send's fill is the prints model here, so the like-for-like base is «model, 0 bps». Engine's exits, stop on the exchange.

| set, price of a crowded send | February - July (read first) | 1.10 - 18.12 | year | year long | year short |
|---|---|---|---|---|---|
| version 4, today's order (door) | {{engine;door-lim-v4;feb-jul;all;-}} | {{engine;door-lim-v4;oct-18dec;all;-}} | {{engine;door-lim-v4;year;all;-}} | {{engine;door-lim-v4;year;long;-}} | {{engine;door-lim-v4;year;short;-}} |
| version 4, model, 0 bps | {{engine;hm-lim-v4;feb-jul;all;-}} | {{engine;hm-lim-v4;oct-18dec;all;-}} | {{engine;hm-lim-v4;year;all;-}} | {{engine;hm-lim-v4;year;long;-}} | {{engine;hm-lim-v4;year;short;-}} |
| version 4, 10 bps nearer | {{engine-near;near10-lim-v4;feb-jul;all;-}} | {{engine-near;near10-lim-v4;oct-18dec;all;-}} | {{engine-near;near10-lim-v4;year;all;-}} | {{engine-near;near10-lim-v4;year;long;-}} | {{engine-near;near10-lim-v4;year;short;-}} |
| version 4, 20 bps nearer | {{engine-near;near20-lim-v4;feb-jul;all;-}} | {{engine-near;near20-lim-v4;oct-18dec;all;-}} | {{engine-near;near20-lim-v4;year;all;-}} | {{engine-near;near20-lim-v4;year;long;-}} | {{engine-near;near20-lim-v4;year;short;-}} |
| C, today's order (door) | {{engine;door-lim-c;feb-jul;all;-}} | {{engine;door-lim-c;oct-18dec;all;-}} | {{engine;door-lim-c;year;all;-}} | {{engine;door-lim-c;year;long;-}} | {{engine;door-lim-c;year;short;-}} |
| C, model, 0 bps | {{engine;hm-lim-c;feb-jul;all;-}} | {{engine;hm-lim-c;oct-18dec;all;-}} | {{engine;hm-lim-c;year;all;-}} | {{engine;hm-lim-c;year;long;-}} | {{engine;hm-lim-c;year;short;-}} |
| C, 10 bps nearer | {{engine-near;near10-lim-c;feb-jul;all;-}} | {{engine-near;near10-lim-c;oct-18dec;all;-}} | {{engine-near;near10-lim-c;year;all;-}} | {{engine-near;near10-lim-c;year;long;-}} | {{engine-near;near10-lim-c;year;short;-}} |
| C, 20 bps nearer | {{engine-near;near20-lim-c;feb-jul;all;-}} | {{engine-near;near20-lim-c;oct-18dec;all;-}} | {{engine-near;near20-lim-c;year;all;-}} | {{engine-near;near20-lim-c;year;long;-}} | {{engine-near;near20-lim-c;year;short;-}} |

**Reading:** on February - July neither distance earns more than today's order, nor than the model at 0 bps: the thesis is false, so
October - December was not used to choose a distance. A nearer price does fill more: {{diff;engine-near;near10-lim-c;engine;hm-lim-c;year;lots}} | {{diff;engine-near;near20-lim-c;engine;hm-lim-c;year;lots}} lots a year for C (10 | 20 bps),
{{diff;engine-near;near10-lim-v4;engine;hm-lim-v4;year;lots}} | {{diff;engine-near;near20-lim-v4;engine;hm-lim-v4;year;lots}} for version 4, but every crowded fill pays the bps: {{diff;engine-near;near10-lim-c;engine;hm-lim-c;year;usd}} | {{diff;engine-near;near20-lim-c;engine;hm-lim-c;year;usd}} $ (C), {{diff;engine-near;near10-lim-v4;engine;hm-lim-v4;year;usd}} | {{diff;engine-near;near20-lim-v4;engine;hm-lim-v4;year;usd}} $ (v4) against the model at 0.
By this reader's kinder exits the sign on February - July is the same (C: {{near;near10-lim-c;feb-jul;all;-;usd}} | {{near;near20-lim-c;feb-jul;all;-;usd}} against {{k;door-lim-c;feb-jul;all;-;usd}}). Rows `rows-near.tsv`, `rows-engine-near.tsv`.

## The door at 660 prints instead of 294

Reason (the critic): 6 of 6 live dummies at 311 - 659 prints did not wait. Engine's exits, stop on the exchange. Nearer prices at 660 do not pay either: February - July {{engine-near-660;near10-lim-v4;feb-jul;all;-;usd}} | {{engine-near-660;near20-lim-v4;feb-jul;all;-;usd}} $ against {{engine-660;door-lim-v4;feb-jul;all;-;usd}} (v4), {{engine-near-660;near10-lim-c;feb-jul;all;-;usd}} | {{engine-near-660;near20-lim-c;feb-jul;all;-;usd}} against {{engine-660;door-lim-c;feb-jul;all;-;usd}} (C).

| set, door | February - July | 1.10 - 18.12 | year | year long | year short |
|---|---|---|---|---|---|
| version 4, 294 | {{engine;door-lim-v4;feb-jul;all;-}} | {{engine;door-lim-v4;oct-18dec;all;-}} | {{engine;door-lim-v4;year;all;-}} | {{engine;door-lim-v4;year;long;-}} | {{engine;door-lim-v4;year;short;-}} |
| version 4, 660 | {{engine-660;door-lim-v4;feb-jul;all;-}} | {{engine-660;door-lim-v4;oct-18dec;all;-}} | {{engine-660;door-lim-v4;year;all;-}} | {{engine-660;door-lim-v4;year;long;-}} | {{engine-660;door-lim-v4;year;short;-}} |
| C, 294 | {{engine;door-lim-c;feb-jul;all;-}} | {{engine;door-lim-c;oct-18dec;all;-}} | {{engine;door-lim-c;year;all;-}} | {{engine;door-lim-c;year;long;-}} | {{engine;door-lim-c;year;short;-}} |
| C, 660 | {{engine-660;door-lim-c;feb-jul;all;-}} | {{engine-660;door-lim-c;oct-18dec;all;-}} | {{engine-660;door-lim-c;year;all;-}} | {{engine-660;door-lim-c;year;long;-}} | {{engine-660;door-lim-c;year;short;-}} |
| C, half in the crowd, 294 | {{engine;half-lim-c;feb-jul;all;-}} | {{engine;half-lim-c;oct-18dec;all;-}} | {{engine;half-lim-c;year;all;-}} | {{engine;half-lim-c;year;long;-}} | {{engine;half-lim-c;year;short;-}} |
| C, half in the crowd, 660 | {{engine-660;half-lim-c;feb-jul;all;-}} | {{engine-660;half-lim-c;oct-18dec;all;-}} | {{engine-660;half-lim-c;year;all;-}} | {{engine-660;half-lim-c;year;long;-}} | {{engine-660;half-lim-c;year;short;-}} |
| version 4, 660, model, 0 bps | {{engine-660;hm-lim-v4;feb-jul;all;-}} | {{engine-660;hm-lim-v4;oct-18dec;all;-}} | {{engine-660;hm-lim-v4;year;all;-}} | {{engine-660;hm-lim-v4;year;long;-}} | {{engine-660;hm-lim-v4;year;short;-}} |
| version 4, 660, 10 bps nearer | {{engine-near-660;near10-lim-v4;feb-jul;all;-}} | {{engine-near-660;near10-lim-v4;oct-18dec;all;-}} | {{engine-near-660;near10-lim-v4;year;all;-}} | {{engine-near-660;near10-lim-v4;year;long;-}} | {{engine-near-660;near10-lim-v4;year;short;-}} |
| version 4, 660, 20 bps nearer | {{engine-near-660;near20-lim-v4;feb-jul;all;-}} | {{engine-near-660;near20-lim-v4;oct-18dec;all;-}} | {{engine-near-660;near20-lim-v4;year;all;-}} | {{engine-near-660;near20-lim-v4;year;long;-}} | {{engine-near-660;near20-lim-v4;year;short;-}} |
| C, 660, model, 0 bps | {{engine-660;hm-lim-c;feb-jul;all;-}} | {{engine-660;hm-lim-c;oct-18dec;all;-}} | {{engine-660;hm-lim-c;year;all;-}} | {{engine-660;hm-lim-c;year;long;-}} | {{engine-660;hm-lim-c;year;short;-}} |
| C, 660, 10 bps nearer | {{engine-near-660;near10-lim-c;feb-jul;all;-}} | {{engine-near-660;near10-lim-c;oct-18dec;all;-}} | {{engine-near-660;near10-lim-c;year;all;-}} | {{engine-near-660;near10-lim-c;year;long;-}} | {{engine-near-660;near10-lim-c;year;short;-}} |
| C, 660, 20 bps nearer | {{engine-near-660;near20-lim-c;feb-jul;all;-}} | {{engine-near-660;near20-lim-c;oct-18dec;all;-}} | {{engine-near-660;near20-lim-c;year;all;-}} | {{engine-near-660;near20-lim-c;year;long;-}} | {{engine-near-660;near20-lim-c;year;short;-}} |

The map's row (a), no queue at the entry, by this reader's exits, year (% / R:R / $, difference):
door 294: version 4 {{k;q0-lim-v4;year;all;-;usd}} $ (**{{diff;k;q0-lim-v4;k;door-lim-v4}}**), C {{k;q0-lim-c;year;all;-;usd}} $ (**{{diff;k;q0-lim-c;k;door-lim-c}}**);
door 660: version 4 {{660;q0-lim-v4;year;all;-;usd}} $ (**{{diff;660;q0-lim-v4;660;door-lim-v4}}**), C {{660;q0-lim-c;year;all;-;usd}} $ (**{{diff;660;q0-lim-c;660;door-lim-c}}**);
the door itself: version 4 {{k;door-lim-v4;year;all;-}} -> {{660;door-lim-v4;year;all;-}}, C {{k;door-lim-c;year;all;-}} -> {{660;door-lim-c;year;all;-}}.

## Below: this reader's own exits (kinder: a lot exits about 20 bps better than in the engine) - compare rows, not levels

| set, exit of the stop | all | long | short |
|---|---|---|---|
| version 4, own sale (today) | {{k;door-own-v4;year;all;-}} | {{k;door-own-v4;year;long;-}} | {{k;door-own-v4;year;short;-}} |
| C, own sale | {{k;door-own-c;year;all;-}} | {{k;door-own-c;year;long;-}} | {{k;door-own-c;year;short;-}} |
| version 4, limit stop | {{k;door-lim-v4;year;all;-}} | {{k;door-lim-v4;year;long;-}} | {{k;door-lim-v4;year;short;-}} |
| C, limit stop | {{k;door-lim-c;year;all;-}} | {{k;door-lim-c;year;long;-}} | {{k;door-lim-c;year;short;-}} |
| 3 - 5 % sticks alone, own sale | {{k;door-own-sticks;year;all;-}} | {{k;door-own-sticks;year;long;-}} | {{k;door-own-sticks;year;short;-}} |
| 3 - 5 % sticks alone, limit stop | {{k;door-lim-sticks;year;all;-}} | {{k;door-lim-sticks;year;long;-}} | {{k;door-lim-sticks;year;short;-}} |

| month of exit | v4, limit stop | C, limit stop | v4, own sale | C, own sale | sticks alone, limit |
|---|---|---|---|---|---|
| 02 | {{k;door-lim-v4;year;all;202602}} | {{k;door-lim-c;year;all;202602}} | {{k;door-own-v4;year;all;202602}} | {{k;door-own-c;year;all;202602}} | {{k;door-lim-sticks;year;all;202602}} |
| 03 | {{k;door-lim-v4;year;all;202603}} | {{k;door-lim-c;year;all;202603}} | {{k;door-own-v4;year;all;202603}} | {{k;door-own-c;year;all;202603}} | {{k;door-lim-sticks;year;all;202603}} |
| 04 | {{k;door-lim-v4;year;all;202604}} | {{k;door-lim-c;year;all;202604}} | {{k;door-own-v4;year;all;202604}} | {{k;door-own-c;year;all;202604}} | {{k;door-lim-sticks;year;all;202604}} |
| 05 | {{k;door-lim-v4;year;all;202605}} | {{k;door-lim-c;year;all;202605}} | {{k;door-own-v4;year;all;202605}} | {{k;door-own-c;year;all;202605}} | {{k;door-lim-sticks;year;all;202605}} |
| 06 | {{k;door-lim-v4;year;all;202606}} | {{k;door-lim-c;year;all;202606}} | {{k;door-own-v4;year;all;202606}} | {{k;door-own-c;year;all;202606}} | {{k;door-lim-sticks;year;all;202606}} |
| 07 | {{k;door-lim-v4;year;all;202607}} | {{k;door-lim-c;year;all;202607}} | {{k;door-own-v4;year;all;202607}} | {{k;door-own-c;year;all;202607}} | {{k;door-lim-sticks;year;all;202607}} |
| 08 | {{k;door-lim-v4;year;all;202608}} | {{k;door-lim-c;year;all;202608}} | {{k;door-own-v4;year;all;202608}} | {{k;door-own-c;year;all;202608}} | {{k;door-lim-sticks;year;all;202608}} |
| 09 | {{k;door-lim-v4;year;all;202609}} | {{k;door-lim-c;year;all;202609}} | {{k;door-own-v4;year;all;202609}} | {{k;door-own-c;year;all;202609}} | {{k;door-lim-sticks;year;all;202609}} |
| 10 | {{k;door-lim-v4;year;all;202610}} | {{k;door-lim-c;year;all;202610}} | {{k;door-own-v4;year;all;202610}} | {{k;door-own-c;year;all;202610}} | {{k;door-lim-sticks;year;all;202610}} |
| 11 | {{k;door-lim-v4;year;all;202611}} | {{k;door-lim-c;year;all;202611}} | {{k;door-own-v4;year;all;202611}} | {{k;door-own-c;year;all;202611}} | {{k;door-lim-sticks;year;all;202611}} |
| 12 | {{k;door-lim-v4;year;all;202612}} | {{k;door-lim-c;year;all;202612}} | {{k;door-own-v4;year;all;202612}} | {{k;door-own-c;year;all;202612}} | {{k;door-lim-sticks;year;all;202612}} |

## The map: one change against «as the door says», limit stop, year (fall % / R:R / $; difference in $ a year)

| change | version 4 | difference | C | difference |
|---|---|---|---|---|
| as the door says | {{k;door-lim-v4;year;all;-;fall}} / {{k;door-lim-v4;year;all;-;rr}} / {{k;door-lim-v4;year;all;-;usd}} | - | {{k;door-lim-c;year;all;-;fall}} / {{k;door-lim-c;year;all;-;rr}} / {{k;door-lim-c;year;all;-;usd}} | - |
| **(a) no queue at the entry: 4 ms for every send** | {{k;q0-lim-v4;year;all;-;fall}} / {{k;q0-lim-v4;year;all;-;rr}} / {{k;q0-lim-v4;year;all;-;usd}} | **{{diff;k;q0-lim-v4;k;door-lim-v4;year;usd}}** | {{k;q0-lim-c;year;all;-;fall}} / {{k;q0-lim-c;year;all;-;rr}} / {{k;q0-lim-c;year;all;-;usd}} | **{{diff;k;q0-lim-c;k;door-lim-c;year;usd}}** |
| (e) the crowd's wait halved (7 ms), against the model's 11 ms * | {{k;halfwait-lim-v4;year;all;-;fall}} / {{k;halfwait-lim-v4;year;all;-;rr}} / {{k;halfwait-lim-v4;year;all;-;usd}} | {{diff;k;halfwait-lim-v4;k;hm-lim-v4;year;usd}} | {{k;halfwait-lim-c;year;all;-;fall}} / {{k;halfwait-lim-c;year;all;-;rr}} / {{k;halfwait-lim-c;year;all;-;usd}} | {{diff;k;halfwait-lim-c;k;hm-lim-c;year;usd}} |
| (b) news and road 1 ms faster (3 / 10 ms), 1.02 - 29.12 ** | {{k;ms3-lim-v4+to29;year;all;-;fall}} / {{k;ms3-lim-v4+to29;year;all;-;rr}} / {{k;ms3-lim-v4+to29;year;all;-;usd}} | {{diff;k;ms3-lim-v4+to29;k;hm-lim-v4+to29;year;usd}} | {{k;ms3-lim-c+to29;year;all;-;fall}} / {{k;ms3-lim-c+to29;year;all;-;rr}} / {{k;ms3-lim-c+to29;year;all;-;usd}} | {{diff;k;ms3-lim-c+to29;k;hm-lim-c+to29;year;usd}} |
| (c) the stop never late | {{k;free-lim-v4;year;all;-;fall}} / {{k;free-lim-v4;year;all;-;rr}} / {{k;free-lim-v4;year;all;-;usd}} | {{diff;k;free-lim-v4;k;door-lim-v4;year;usd}} | {{k;free-lim-c;year;all;-;fall}} / {{k;free-lim-c;year;all;-;rr}} / {{k;free-lim-c;year;all;-;usd}} | {{diff;k;free-lim-c;k;door-lim-c;year;usd}} |
| (d) exits' news 65 ms late in busy minutes (on time is the base) | {{k;late65b-lim-v4;year;all;-;fall}} / {{k;late65b-lim-v4;year;all;-;rr}} / {{k;late65b-lim-v4;year;all;-;usd}} | {{diff;k;late65b-lim-v4;k;door-lim-v4;year;usd}} | {{k;late65b-lim-c;year;all;-;fall}} / {{k;late65b-lim-c;year;all;-;rr}} / {{k;late65b-lim-c;year;all;-;usd}} | {{diff;k;late65b-lim-c;k;door-lim-c;year;usd}} |
| (d) the same, late all year | {{k;late65a-lim-v4;year;all;-;fall}} / {{k;late65a-lim-v4;year;all;-;rr}} / {{k;late65a-lim-v4;year;all;-;usd}} | {{diff;k;late65a-lim-v4;k;door-lim-v4;year;usd}} | {{k;late65a-lim-c;year;all;-;fall}} / {{k;late65a-lim-c;year;all;-;rr}} / {{k;late65a-lim-c;year;all;-;usd}} | {{diff;k;late65a-lim-c;k;door-lim-c;year;usd}} |

\* base = crowded sends by the prints model at 11 ms: version 4 {{k;hm-lim-v4;year;all;-;fall}} / {{k;hm-lim-v4;year;all;-;rr}} / {{k;hm-lim-v4;year;all;-;usd}}, C {{k;hm-lim-c;year;all;-;fall}} / {{k;hm-lim-c;year;all;-;rr}} / {{k;hm-lim-c;year;all;-;usd}}.
\*\* the 3 ms tables end on 29 December; base on the same days, crowded by the model: {{k;hm-lim-v4+to29;year;all;-;usd}} (v4), {{k;hm-lim-c+to29;year;all;-;usd}} (C).
**Where to dig:** the entry's queue; the exits' news is worth about nothing with the stop on the exchange (`late-exits.md`). (a) also takes the
engine's 4 ms fill model for the crowded sends, so part of its sum is that model. (c) = never rejected before the fill, rest gone 4 ms after 100 ms.

## Levers on crowded sends (named before the count; limit stop, reader's exits)

| set, lever | February - July (read first) | 1.10 - 18.12 (read once) | year |
|---|---|---|---|
| version 4, as is | {{k;door-lim-v4;feb-jul;all;-}} | {{k;door-lim-v4;oct-18dec;all;-}} | {{k;door-lim-v4;year;all;-}} |
| version 4, not sent | {{k;skip-lim-v4;feb-jul;all;-}} | {{k;skip-lim-v4;oct-18dec;all;-}} | {{k;skip-lim-v4;year;all;-}} |
| version 4, half size | {{k;half-lim-v4;feb-jul;all;-}} | {{k;half-lim-v4;oct-18dec;all;-}} | {{k;half-lim-v4;year;all;-}} |
| C, as is | {{k;door-lim-c;feb-jul;all;-}} | {{k;door-lim-c;oct-18dec;all;-}} | {{k;door-lim-c;year;all;-}} |
| C, not sent | {{k;skip-lim-c;feb-jul;all;-}} | {{k;skip-lim-c;oct-18dec;all;-}} | {{k;skip-lim-c;year;all;-}} |
| C, half size | {{k;half-lim-c;feb-jul;all;-}} | {{k;half-lim-c;oct-18dec;all;-}} | {{k;half-lim-c;year;all;-}} |

**No direction by the rule set:** both levers lose $ on both spans. Both cut the fall and raise R:R; by the engine's exits C at half size
keeps {{engine;half-lim-c;year;all;-;usd}} $ at {{engine;half-lim-c;year;all;-;fall}} % against version 4's {{engine;door-lim-v4;year;all;-;usd}} $ at {{engine;door-lim-v4;year;all;-;fall}} % (the critic: about three quarters of the fall's cut is size alone).
With our own sale as the stop (reader's exits): not sent {{k;skip-own-v4;year;all;-;usd}} | {{k;skip-own-c;year;all;-;usd}} $, half {{k;half-own-v4;year;all;-;usd}} | {{k;half-own-c;year;all;-;usd}} $ (v4 | C).

## Again with a re-fitted door, or a nearer price

On srv, one command (DOOR = calm ms, crowd ms, prints in 10 ms; `:near10,near20` counts the nearer prices only):
`cd /root/tk1129-xq2 && ./money.sh run 5,13,250 && ./money.sh rows 5,13,250` -> `money/5,13,250/rows.tsv`, `count.tsv`
(about 20 + 8 minutes); engine's exits: `money.sh engine <door> <ctl door> <arms>`. Inputs in `/dev/shm` do not survive a reboot.

How: `looks/src/bin/xdoor/money.rs`, `anchor.rs` (tape tests), glue `tools/p42/tk1129/money-by-ms.sh`; rows `money-by-ms/rows*.tsv`
(arm `<scenario>-<own|lim>-<v4|c|sticks>`), crowd counts `count.tsv`; this page: `python tools/p42/tk1129/money-page.py [--check]`.
