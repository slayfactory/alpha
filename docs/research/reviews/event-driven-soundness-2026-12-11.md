# Is the event-driven story sound at all — independent Fable critic (TK-995), 11.12.2026

Owner 11.12 (verbatim): «Также надо проверить критиком вообще состоятельность ивент дривен истории которую соьрали. Есть некое наитие что собрали хуету». Earlier: «ивент дривен я лично не понимаю как будет работать и что это конкретно такое но наверно ты или критик фейбл понимаете лучше».

## Answer for the owner

1. As a direction for the breakout trade the event story is a label, not a tool. Your «наитие» is right.
2. «Somebody is forced to trade» can be checked only where the exchange itself marks the order as forced — liquidations. In every other example it is a guess, and any price pattern can be given such a guess.
3. Liquidations, the one true case, were measured three times: in money on 07.12 (0 of 14 variants pay), on our trades on 11.12 (4 of 42 big stops) and on the whole market (5 minutes later the price is where it was). No lever. The 11.12 test repeated the 07.12 one under a new word.
4. Of the 11 examples: 2 are other strategies (2, 5), 3 the file itself rejects (6, 7, 10), 1 is already in the engine (4), 1 is our own exit cost (8), 2 are measured and empty (1a, 1b), 2 are untested (3, 9). None has changed a decision of our trade for money.
5. The yardstick «N of 100 firings» misleads. A dumb rule «trade open 5 minutes and 100 bps against us» gives 56 of 100 with half of the stops caught — above the page's bar of 30–46 — and earns about nothing (−0,2 … +0,2 pp a month by arithmetic). The measure must be money by line (stops, small minuses, wins) against the same exit by price alone.
6. What is sound: all 42 big stops are slow — a median 14 minutes, 38 of them never went even 10 bps our way — while half of the other trades are over in 30 seconds. «В моменте менять стоп» has room only there. That is your «отмена сценария» stop: a plain rule, no forced payer needed.
7. A true event strategy trades the event itself (your example «схлопывание арбитражей»). It is a separate line, not a layer on a 30-second breakout trade. The only frequent one our data see — buying after a big liquidation flush — has a mean of ≈ 0 after fees in the one month measured.
8. If the word were deleted tomorrow the project would lose nothing: every task stays a row of the vessels table with a rule in it.

## The table

Data: «history» = stored or downloadable files; «live» = a feed the bot receives now. Live is «no» for every row: the collectors are stopped and the stopped collector has neither the liquidation stream nor the order-book stream.

| example or claim | sound / story / other strategy | data sees it (history since · delay · live) | changes which decision of our trade | verdict |
|---|---|---|---|---|
| 1a. Short liquidations start against our short → exit | sound object (the exchange stamps the order as forced) | yes · 28.06.2025 · start known 11–13 s after the first print, + 1 s since 14.04.2026 · live no | exit | empty: 11 of 616 trades, 4 of 42 stops; in money already 0 of 14 variants on 07.12, «a price-only exit picks stops equally well». The examples file does not mention the 07.12 result |
| 1b. Long liquidations end → take the profit | sound object | yes · 28.06.2025 · the end is known 30 s late and is false in 43–50 of 100 · live no | exit | measured after the file was written: 75 of 616 trades, always fires −0,71 / −0,42 pp a month; with perfect hindsight +0,83. The file's «ничего — это правило не считали» is stale |
| 2. Liquidation cascade: overshoot and return | other strategy (a new long trade) | yes · 28.06.2025 · except the strongest hour (the vendor loses more than half of the tape) · live no | none | one month, 91 129 cases: mean after 5 minutes ≈ 0; big flushes 53 up / 44–45 down of 100, mean +3…+7 bps against ≈ 6,3 bps of fees. Not a breakout lever; the only literal event with volume |
| 3. Stop run beyond the level | story: the stop orders are in no feed; what is seen is a price spike | tape yes · all 539 coins · ms · stop orders never | (a) entry, (b) delay of our own stop | (b) does not fit: our 42 stops are a 14-minute drift, not a spike (the stop comes a median 840 s after the price is 30 bps against us). (a) untested, no count |
| 4. Failed break: trapped sellers | story: the «trapped» close by choice — the same fact for which example 6 is rejected | tape yes | exit | already in the engine (the exit at the return to the level; the fattest breakouts were left in a median 8 s). 57–65 of 100 breaks «fail» = background |
| 5. Wall eaten, stops behind it (owner's idea) | other strategy (a new long trade); at the entry nobody is forced (the file says so) | order book only · 28.06.2025 · downloaded per moment (429 moments) · calm hours only · live no | none | belongs to the walls line; measured there: «(A) не решает» |
| 6. Wall pulled | rejected by the file | — | — | correct |
| 7. Absorption | rejected by the file; one action kept (stop behind the holding bid) | order book only · the book is 25–100 ms behind · live no | stop placement | untested, no count; in 28 of 42 stops the price never came within 10 bps of the level, so the object is absent in most stops |
| 8. Sweep of a thin book | not an event: nobody is forced, it is the cost of our own market exit | order book · calm hours · live no | type of the exit order | it is the fill-line question (500 $: 3,25 → 2,4–2,55 % a month). An execution task; the word adds nothing |
| 9. Spot – futures gap closes | sound mechanism (the owner's own example of an event); as a breakout filter a story — which leg closes the gap is unknown | fresh prices on both tapes for 19 of 539 coins | entry skip, exit | cannot be seen on 96 % of our coins; untested |
| 10. Sharp BTC minute | rejected by the file | tape yes | — | correct: 0 of 42 stops |
| Claim: the definition «payer forced → observable start → reaction → end of the cause» | story outside liquidations | — | — | forbids something only where the feed marks the trade as forced. Elsewhere «payer» is a free slot: examples 4 and 6 get opposite verdicts on the same fact, example 8 has no payer and is counted as an event |
| Claim: the yardstick «22–29 of 100, against a random timer 26–31; the next rung needs 30–46 at half of the stops caught» | number about our arithmetic, not about the market | — | — | misleads: holds only for an exit at exactly 30 bps against us. The base moves from 9 to 30 of 100 with trade age alone and from 17 to 37 with price alone. Replace by money per line against the price-only twin |
| Claim: «the main line of P-42 after 10.12 is event-driven management of the breakout trade» (В-273) | oversold | — | — | no event rule has a count above the rung gap; В-276 already says «one kind of lever … not a separate direction». Rewrite В-273 to match |

## The seven questions

**1. Working tool or story? — Story, with one working part.** A plain rule says «if X is observed, do Y». The definition adds «and somebody is forced». That clause can be verified only when the feed itself says so: a liquidation print is a forced order by construction of the exchange. For a stop run the stops are in no feed; for a failed break the sellers close by choice; for a gap the arbitrageur chooses to trade. There the clause is filled by a sentence, and a sentence can be written for any price pattern after the fact («trapped longs», «stops behind the level»). The file shows it: example 4 (trapped sellers close voluntarily) is kept as a «weak» event, example 6 is rejected because «шортисты … закрываются добровольно»; example 8 names «отправитель рыночного ордера — в том числе мы» as the payer and is listed among the events. What the definition does forbid: a threshold on volatility, a timer, a BTC minute, absorption, a pulled wall. It also forbids the owner's own next idea — the stop at «отмена сценария» has no forced payer — and that idea produced the one structural fact of the day. The working part is not the payer: it is «what do we see, in which feed, how late» and «how many of our trades does it touch», and both already are В-272 and the row of VESSELS § 2.

**2. Does it fit what we trade? — Mostly no.** Half of the wins and small minuses are over in 30–35 s; 37 % of all trades live under 15 s (own count, `kb/task/TK-995/data/probe.md`). A liquidation start is known 11–13 s after the first print and its end 30 s after the last one: the chain «start → reaction → end» does not fit inside such a trade. Only the 42 big stops have time (median 841 s; 39 of 42 are still open at 60 s). Count of the 11 examples: 8 name a decision of our trade (1a, 1b, 3, 4, 7, 8, 9, 10), of which 4 are settled by a count (1a, 1b, 10 empty; 4 already in the engine) and 4 have no count (3, 7, 8, 9); 2 are other strategies (2, 5); 1 is nothing (6).

**3. Can our data see the objects? — In history partly, live not at all.** Per example in the table. The liquidation prints: vendor files only, 28.06.2025 onward, one print per coin per second, 7 064 hour files on srv now (the download is running). Order book: vendor only, per moment, unusable in the cascade hour. Stop orders, who sits behind a bid, which leg closes a gap: in no feed. Live: `collect-binance` is inactive, and a restart would bring tape, best prices and mark price only (no liquidation prints, no order-book depth).

**4. Is the yardstick the right measure? — No.** «N of 100 firings on a stop trade» is a count without the money per firing. The 22–29 was computed for an exit at exactly 30 bps against us (saving 1,24–1,43 % per caught stop). A rule that fires later saves less and costs more per false alarm, so its break-even is higher — the page gives one number for all. The base «random timer 26–31» is the share of stop trades in all open seconds (own count: 28,0 %); it is the base only for a rule that fires uniformly in time. By trade age the base is 9 of 100 at 5 s, 14 at 60 s, 24 at 300 s, 30 at 600 s. By price alone: 17,5 of 100 at 30 bps against us, 23 at 50, 31 at 75, 37 at 100 — each with all 42 stops caught. Price and age together: «open 300 s and ≥ 100 bps against» = 36 trades, 20 stops = 56 of 100, both years (8 of 15, 12 of 21). By the page that clears «30–46 at recall 0,5». Its money by arithmetic (model: lot 1 = half the position, average win 0,43 % and small minus 0,12 % of the deposit, no extra fee or slip): exit exactly at 100 bps — 20 × 0,75 − 10 wins × 0,93 − 6 small × 0,38 = +3,4 % of the deposit in 15,4 months = +0,2 pp a month; exit at the price of that second (median 141 / 129 / 133 bps against for the stops / wins / small) — 20 × 0,55 − 10 × 1,08 − 6 × 0,55 = −3,1 % = −0,2 pp a month. The gap to the next rung is 0,7–0,8. On the same day another critic already dropped the timer base for the scenario stops («driven by the 840-s life of a stop»). The measure that should stand there: the trades touched first (stops n, small minuses n, wins n), then Δ pp a month per line and per month, beside the twin «exit by price alone at the same adverse move and the same trade age». «Of 100 firings N» stays a descriptive line with the twin's N beside it.

**5. Evidence — what is a number about the market.** About the market or our trades: the raw price path after a liquidation cluster (mean ≈ 0, one month); the data delays (11–13 s, 1 s emit lag, open interest known 6 minutes late, the tape loss in the cascade); 4 of 42 stops preceded by a short-liquidation cluster, 0 of 42 by a BTC minute; the stops live 841 s, the rest 32–35 s. About our definitions: break-even 22–29, timer 26–31, the hindsight ceiling +0,83, «78 % wins» among trades with a long-liquidation cluster (a falling price is a winning short), the +13,8 bps of the first market-wide read (a biased control). One result that would not exist without the event idea: the market-wide liquidation read and the data-fitness audit — a null and a description of data. The day's facts with content — the 42 stops never touched the level, we were in 70 of the 96 fattest breakouts and left in 8 s, the fill line — came from the owner's own ideas and from the audit, none through the payer chain.

**6. Direction or label? — Label.** В-276 already places it as «one kind of lever inside» the vessels frame. Deleting the word removes no task, no count and no check: «data must see the object», «count the touched trades before a run», «name the price in the other vessels» are rules of В-272 and VESSELS § 2. What the word cost: six critic rounds on «events before our stops», a question the 07.12 verdict had answered in money; a plan of eight stages; and a filter under which the owner's scenario stop is «a threshold with a story».

**7. Sound core (plain words).**
- Our trade has one place where a decision in the moment has time: the trade that does not go our way. All 42 big stops sit there for a median 14 minutes; nothing but the hard stop acts on them.
- So «в моменте менять стоп» = a stop that depends on the state of the trade (age, how far against us, level touched or not). It is judged by money against the exit by price alone.
- A forced payer is needed for a separate strategy that trades the event itself, not for this.

Rules worth a test, best first — one, and one optional; a third would be invented:

| rule | object | data that sees it | count before a run | expected pp a month, source |
|---|---|---|---|---|
| 1. State stop on the stalled short (the owner's «отмена сценария»; the definitions are with the other critic, not repeated here) | a short that is open N seconds, has never gone 10 bps our way, level not touched | tape, ms, all 539 coins, both years; the level from the engine's setup file; live needs only the tape the bot has anyway | 38 of 42 stops never go 10 bps our way and 0 of 42 ever go 30 bps (wins: 307 and 277 of 335; small minuses: 175 and 71 of 239 — a win goes our way by definition, the question is how early). Open at 60 s, never 10 bps our way, not in profit: 182 trades = 84 wins · 60 small · 38 stops (21 of 100). At 300 s and ≥ 50 bps against: 66 = 23 · 16 · 27 (41 of 100) | ceiling: ≈ 2,7 stops a month × 1,24–1,43 % saved = ≈ 3,5 pp (arithmetic, never errs). The twin by price alone is ≈ 0 and the three pivot definitions measured today are −0,18 … −1,04. A real number needs a definition that adds what price and age do not show; I state none |
| 2. Optional, a separate line, only on the owner's word: buy after the end of a big long-liquidation flush (fall ≥ 300 bps in 5 min), exit on a partial return, stop when the prints resume | liquidated longs | liquidation prints + tape, 28.06.2025 onward; the end is known 30 s late; live needs a new recorder | 3 507 such ends in 11.2025 on 544 coins | always fires: mean +6,7 bps, median +21 at 5 min before ≈ 6,3 bps of fees = ≈ 0; 38 of 100 resume within a minute. No promise: one falling month, one definition |

## Four cells for this verdict (В-264)

| cell | what would make it wrong | check run |
|---|---|---|
| «unsound as a direction» is a false alarm | a result exists that would not exist without the idea | listed the day's results by origin (question 5): only the market-wide liquidation read and the data audit come from it; one is a null, one describes data |
| | the definition did real selection work | it did reject 9 of the 12 first management rules and examples 6, 7, 10 — real, cheap kills. But it passed 4 and 8 with the same defect and would reject the scenario stop. Selection yes, direction no |
| | an untested example holds a lever | 3 (a), 7, 9 have no count and no run. «Unsound» here is about the direction; it is NOT «не работает» for these three |
| | one month of the market-wide read is a false minus | open: 11.2025 only, one definition, no order book. Stated in row 2 |
| «sound core = a state stop on the stalled short» is a false pass | it is a price-only exit under a new name | the twin tables (question 4): price alone and price + age already reach 37–68 of 100 with ≈ 0 money; a proposal must beat the twin in money, not in «of 100» |
| | «the stops never go our way» is the engine's construction | partly yes: a trade that goes our way gets the second lot and the exit at the return to the level. It does not weaken the count: this is exactly the state with no exit but the hard stop |
| | the counts are picked | 32 cells printed, all shown, both years in every cell, no cell proposed as a rule; found on these data |
| | measured variants already failed | yes: three pivot definitions today, −0,18 … −1,04 pp a month. «Worth a test» is conditional on a new definition; I do not claim it pays |

## Evidence

- Definition and yardstick: `docs/research/VESSELS.md:32-39`; `kb/decision/В-273.md:23-26`; `kb/decision/В-275.md:24-26`; `kb/decision/В-276.md` (rule, second bullet).
- How the word entered: owner 10.12 ~23:10 «я верю что мне часть детерминированных правил надо заменить на ивент дривен поведенческие паттерны. ну типа в моменте менять стоп и его длину … » and the example «схлопывание арбитражей это чистейший ивент дривен - есть альфа - есть поведение - есть выхлоп» — `docs/archive/plan/coord-handoff-2026-12-02-to-12-10.md:1102,1104`. The chain «payer → event → reaction → end of cause» is the coordinator's answer, marked there «own reasoning, not critic-checked» (line 1104). The owner asked for rules that act in the moment; «forced payer» was added by the coordinator. Earlier uses of the word: the pump study (В-265, 08.12) and the walls «event pass» (TK-979, 10.12), which a critic found «NOT event-driven» (same file, line 1133).
- The 07.12 verdict on the object of example 1a: Chronicle L-796, `kb/task/TK-934.md:5` — exit on the coin's short liquidations after the entry, 0 of 14 cells, 2026 negative in every firing cell, «a price-only exit at the same distance picks stops equally well (stop share 25–40 % vs 26–37 %)»; bank row H-310 «не работает», re-validated by Fable 09.12 as true−. Not cited in `docs/plan/event-driven-plan-2026-12-11.md`, `docs/research/VESSELS.md`, `kb/decision/В-273.md`, `docs/findings/events-stage1b-2026-12-11.md` (grep: no hit for TK-934 / H-310 / L-796).
- The 11.12 measurements: Chronicle L-900 (11 of 616 trades, 4 of 42 stops), L-903 + L-908 (market-wide, control with look-ahead, raw mean ≈ 0), L-909 (exit at the cluster end, −0,71 / −0,42, ceiling +0,83, recorded 04:20; the examples file is dated 03:27); `docs/findings/events-stage1b-2026-12-11.md:7-11,17-27,49-62`; `kb/task/TK-985/data/s1b-a-read.md` (burst 100 of 100 stops against 97–100 of 100 matched = background).
- Early exits move a stop, they do not remove it: `docs/findings/vessels-2026-12-10.md:82`; break-even table and its assumption: `docs/findings/vessels-2026-12-10.md:152-169`, `kb/task/TK-985/data/evspec.md:3`; the price-alone anchor was announced and never computed (`vessels-2026-12-10.md:168`).
- The timer base and its withdrawal for the scenario stops: `docs/research/reviews/tk985-critic-2026-12-10.md:371`; `docs/findings/stops-scenario-cancel-2026-12-11.md:53`.
- The stops never touched the level; pivot definitions −0,18 … −1,04: `kb/task/TK-991.md:45`.
- Data: `docs/findings/event-data-fitness-2026-12-11.md:14-24` (table), `:42-51` (what stands; nothing is real-time; open decision on a recorder); srv spot reads in `kb/task/TK-995/data/probe.md` (last section).
- Own counts (lifetimes, share of open seconds, price alone, age × adverse move): `kb/task/TK-995/data/probe.md`.

## Text to change

**`docs/research/VESSELS.md` § 3** — replace the section (lines 30–41) by:

> ## 3. Rules that act in the moment
>
> Owner 10.12: «в моменте менять стоп и его длину … объём, ведение позиции, вход выход». A rule of this kind is a plain conditional rule: «if X is seen in feed F, do Y». It is one kind of lever and is a row of § 2 like any other. Three questions before a run:
>
> 1. **what we see** — the feed, since when it is stored, how late the fact is known, whether the bot receives it live;
> 2. **how many of our trades it touches** — stops n, small minuses n, wins n, and whether the trade lives long enough (half of the wins and small minuses are over in 30–35 s; the big stops live a median 841 s and 38 of 42 never go 10 bps our way);
> 3. **its twin** — the same exit by price alone at the same adverse move and the same trade age.
>
> «Somebody is forced to trade» is a fact only where the feed says so (a liquidation print, the funding stamp). Elsewhere it is a reason, not a check, and it is not a condition for a rule. Liquidations as a lever of our trade were measured three times (L-796, L-900, L-909): none.
>
> A rule is judged by money: Δ pp a month per line (stops, small minuses, wins) and per month, beside the twin. «Из 100 срабатываний N» is a descriptive line with the twin's N beside it, never the bar: by price alone 17 (30 bps against us) to 37 (100 bps) of 100 firings land on a stop trade with all stops caught, and «open 300 s and ≥ 100 bps against» gives 56 of 100 for −0,2 … +0,2 pp a month by arithmetic (`kb/task/TK-995/data/probe.md`). Our lines are SHORT trades: a stop is a rise. An «add» at position = the whole deposit is leverage (В-274).
>
> A strategy that trades an event itself (a liquidation flush, the funding stamp, a gap between venues) is a separate line, opened by the owner's word, not a rule of the breakout trade.
>
> Which feeds see what, with what delay: `docs/findings/event-data-fitness-2026-12-11.md`. The review behind this section: `docs/research/reviews/event-driven-soundness-2026-12-11.md`.

Also line 1 title «communicating vessels + event rules» → «communicating vessels»; line 5 «В-273 (event rules)» → «В-273 (rules that act in the moment)»; § 4 item 1 «a behavioural (event) trigger» → «a rule that acts in the moment».

**`kb/decision/В-273.md`, section «Rule»** — the owner's words stay untouched; replace the four bullets by:

> - Part of the fixed rules of the breakout trade is to be replaced by rules that act in the moment (stop, size, management, entry, exit). Such a rule is a plain conditional rule and one kind of lever inside the vessels frame (В-276), not a separate main line.
> - A naive dependency («расширение стопа от волатильности») is not such a rule. A wide stop that wins by sitting through («пересидка») is not a result.
> - Before a test: what we see and how late, how many of our trades / stops it touches, the ceiling in pp a month against the next rung (В-271), and the twin by price alone. «Somebody is forced» is not a condition (review `docs/research/reviews/event-driven-soundness-2026-12-11.md`).
> - A strategy that trades an event itself (the owner's «схлопывание арбитражей») is a separate line.

Title: «… replace part of the deterministic rules with rules that act in the moment (stop, size, position management, entry, exit)». Status `done` stays; the changed rule is a correction of the coordinator's reading, not of the owner's word — it needs the owner's «да» before it is written (it is his decision card).

**`kb/decision/В-275.md`** — one line. «A thought experiment has three arms: cancel the cost outright, lower it bluntly («в тупую»), a behavioural trigger (В-273).» → «… a rule that acts in the moment (В-273).» Add to the last bullet: «A hit rate is never the bar of a rule: the bar is money per line against the twin by price alone.»

**The examples file** (`event-examples-2026-12-11.md`, the coordinator's storage; Russian text, replacements in quotes):

- line 3: «Это теория — ни один пример не подтверждён расчётом.» → «Это теория. Счёт на сегодня: 1а и 1б посчитаны — рычага нет; 4 уже есть в движке; 10 — ноль; 2 и 5 — другие стратегии; 3 и 9 не считали.»
- line 7: «Событие — только если есть все четыре части: вынужденный участник, видимое начало, реакция, конец причины. Иначе это «порог с историей».» → «Вынужденного участника видно только там, где биржа сама пишет «ликвидация». В остальных примерах это догадка, а не проверка.»
- line 9, the whole «Мерка для правила выхода» paragraph → «Мерка — деньги: сколько стопов, мелких минусов и плюсов правило задевает и сколько это в п.п. в месяц, рядом с тем же выходом просто по цене. «Из 100 срабатываний N» мерой не служит: выход просто по цене даёт от 17 до 37 из 100 и не зарабатывает.»
- example 1a, row «Уже измерено»: add «07.12 это же правило считали в деньгах: 0 вариантов из 14, в 2026 минус везде; выход просто по цене ловит стопы так же.»
- example 1b, line 33: «ничего — это правило не считали» → «посчитано 11.12: задевает 75 сделок из 616, если срабатывает всегда — минус 0,71 / 0,42 п.п. в месяц; потолок при идеальном знании +0,83.»
- line 141: «Из десяти примеров события — 1а, 1б, 2, 3(а, б), 5 (после проедания), 8, 9; слабое — 4; не события — 6, 7, 10.» → «Из одиннадцати: другие стратегии — 2 и 5; уже в движке — 4; цена нашего же выхода — 8; посчитаны и пусты — 1а, 1б; не считали — 3, 9; отклонены — 6, 7, 10.»
- line 142, after «На нём не проходят 10 и 1а (в измеренном определении).» replace «1б не считали.» → «1б посчитан: минус.»

## Weak points

- My counts use the 616 stored trades (both lines together), 1-s last prices, the adverse move from the lot-1 entry price; inside a second nothing is seen. The money of the «56 of 100» rule is my arithmetic (model, average win and small minus of the lines, not of those 16 trades), not an engine cell.
- I did not re-run or re-derive the data-fitness numbers; I read four of them from the stored outputs on srv (hours of liquidation files, collector state, spot pairs, false end of a cluster) — they match the findings.
- Walls on the order book and the fill line are taken from the coordinator handoff and the cards as recorded; not re-checked here.
- Examples 3 (a), 7 and 9 have no count; nothing here is a «не работает» on them.
- The other critic (TK-994) audits the scenario stops and the false minuses of today's verdicts; rule 1 above gives only the count and the twin, its definitions are that critic's work.
