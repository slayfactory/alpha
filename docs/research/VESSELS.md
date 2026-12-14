# The working frame: communicating vessels

Owner 11.12.2026 (verbatim): «я думаю что мы все время теперь будем работать в системе сообщающихся сосудов, строить оттуда бизнес идеи/гипотезы для того, чтобы понимать как вообще можно» · «нам надо зафиксировать событийный подход и сообщающиеся сосуды в доке?».

Decisions behind this page: В-276 (the frame), В-275 (method), В-273 (rules that act in the moment), В-272 (no runs «in the hope it hits»), В-271 (ladder 2 → 3 → 4 → 5 % a month), В-274 (position = the whole deposit, no leverage). Read this page before posing any task of the breakout line (П-42). **It is guidance, not a gate (В-282):** a row frames a task and blocks none; the ceiling orders the queue and refuses nothing. The page is the coordinator's reduction of the owner's order of 10.12 «найди … сообщающиеся сосуды математические»; the coupled-metrics study he wanted («в сообщающихся сосудах можно вывести более замкнутые метрики, типа рискреворд и прочее»: stops ↔ win rate ↔ small loss ↔ profit, risk-reward 2 / 3 / 5 as a business-plan row, closed systems of metrics from which hypotheses are built) is wider than this page — `kb/decision/В-282.md`, «Not what VESSELS became». The study itself: `docs/findings/vessels-2026-12-10.md` (TK-985; critic PASS).

## 1. The system

Per month, in % of the deposit (position = the whole deposit, no leverage, fees inside):

**month % = wins n × W − small minuses n × S − stops n × L**

Four vessels: **stops** (n, L), **small minuses** (n, S), **wins** (n, W), **size** (what the deposit can carry; size multiplies every $ line and changes no ratio). They are coupled: a change in one is paid by another (a wider stop removes stops and adds «пересидка»; a skip filter removes stops and wins together). Every result shows all four and the net; every rule names its price in the other vessels (a skip also removes wins; an unfilled limit exit makes the stop larger).

A fifth gauge, not a flow: **MFE / MAE** (МПП / МПУ, В-293) — how far trades go into plus and into minus after entry; it enters no sum, it tells what a stop or take lever really trades (§ 6).

Where the lines stood when the study was read (per month, K0N + e / K5N + e, 2026): wins ≈ 17–19 × +0,42 %, small minuses ≈ 11–13 × −0,12 %, stops ≈ 1,4–2,0 × −1,6 % → +3,25 / +3,90 % at 500 $ on the engine's fills. Live numbers — the task cards, not this page. The level is quoted as the interval of the fill line (500 $: K0N + e 2,4 … 3,8, K5N + e 3,2 … 4,4) until live fills place it; gaps are computed from the engine line and from the lower end, both shown.

## 2. Every task is framed as one row

| field | content |
|---|---|
| vessel | which of the four it moves |
| reason | one line: why money comes in this exact test (a reason; who pays only where the feed shows it, never a condition) |
| size of the move | pp a month at the stated deposit, and what it takes from the other vessels |
| ceiling | the most it can give if it never errs: how many of our trades / stops / exits it can touch × the saving each — counted in minutes, BEFORE any run |
| rung | the gap to the next rung of В-271 at that deposit is the target of the SUM of levers (ledger, § 5), never the bar of one task. A COUNTED never-errs ceiling below 0,2 pp a month marks a small lever for the ledger and moves the task down the queue; it refuses nothing (В-282). A ceiling is a count on stored rows; an estimate orders nothing; a count that costs under an hour is always made |
| opposite direction | the same object with the action reversed (exit ↔ hold, tighter ↔ wider, skip ↔ size up) is counted in the same pass |
| data | the data that SEES the object (a wall → the order book, a liquidation → the liquidation stream); no proxy that changes the object or the moment of entry |
| tail read | for a stop / take lever only: the MFE / MAE table of § 6 at the lever's distances (the base's tails, the saved / crossed row) — in the brief before the run (guidance, В-282) |

The row helps to frame a task and goes into the brief and the pre-registration; a task without one is first written as its row, never blocked (В-282). Ledger: every measured lever with net > 0 in both years enters § 5 with its three lines and its overlaps; the rung is called on the ledger sum; a lever outside the ledger is a direction with the part that works named, not dead. Example of a small counted ceiling: «a short-liquidation cluster starts against our short → exit before the stop» touches 11 of 616 trades and 4 of 42 stops → ≤ 0,3 pp a month — a small lever for the ledger, not «failed» (rule changed 11.12 after the framing audit, `docs/research/reviews/framing-audit-2026-12-11.md`: the single-lever gate compared one lever with the whole gap).


## 3. Rules that act in the moment

Owner 10.12: «в моменте менять стоп и его длину … объём, ведение позиции, вход выход». A rule of this kind is a plain conditional rule: «if X is seen in feed F, do Y». It is one kind of lever and is a row of § 2 like any other. Three questions before a run:

1. **what we see** — the feed, since when it is stored, how late the fact is known, whether the bot receives it live;
2. **how many of our trades it touches** — stops n, small minuses n, wins n, and whether the trade lives long enough (half of the wins and small minuses are over in 30–35 s; the big stops live a median 841 s and 38 of 42 never go 10 bps our way);
3. **its twin** — the same exit by price alone at the same adverse move and the same trade age.

«Somebody is forced to trade» is a fact only where the feed says so (a liquidation print, the funding stamp). Elsewhere it is a reason, not a check, and it is not a condition for a rule. Liquidations as a lever of our trade were measured three times (L-796, L-900, L-909): no money at those three definitions; the direction stays open.

A rule is judged by money: Δ pp a month per line (stops, small minuses, wins) and per month, beside the twin. «Из 100 срабатываний N» is a descriptive line with the twin's N beside it, never the bar: by price alone 17 (30 bps against us) to 37 (100 bps) of 100 firings land on a stop trade with all stops caught, and «open 300 s and ≥ 100 bps against» gives 56 of 100 for −0,2 … +0,2 pp a month by arithmetic (`kb/task/TK-995/data/probe.md`). Our lines are SHORT trades: a stop is a rise. An «add» at position = the whole deposit is leverage (В-274).

A strategy that trades an event itself (a liquidation flush, the funding stamp, a gap between venues) is a separate line, opened by the owner's word, not a rule of the breakout trade.

Which feeds see what, with what delay: `docs/findings/event-data-fitness-2026-12-11.md`. The review behind this section: `docs/research/reviews/event-driven-soundness-2026-12-11.md`.

## 4. Order of work

1. Thought experiment on the vessels: what the next rung needs (budget in pp a month). Three arms: cancel the cost, lower it bluntly, a rule that acts in the moment.
2. The row of § 2 with its ceiling count. Critic checks the row before any compute. A stop / take lever also gets its tail read (§ 6).
3. Pre-registration → run on the data that sees the object → read: wins, small minuses and stops as separate lines with counts, per month, the base beside.
4. Reading by the four cells of В-264 (labels, not closures; every result ends in development paths, В-282); a result of a proxy is never a verdict on the idea. A twin / mirror is a check of a PLUS (is it more than volatility); a variant with net > 0 in both years that does not beat its twin is reported as «плюс, не отличим от волатильности», never as «не работает». Every hindsight bound is printed with the plain always-fires number of the same rule beside it. «Net ≥ the gap in both years» is not the ledger bar; «net > 0 in both years» is. Stop cells are read in month % at position = deposit (В-274); the per-R unit is a description.

## 5. Ledger of measured levers (net > 0 in both years)

pp a month at position = deposit, periods K0N + e 2025 / 2026 · K5N + e 2025 / 2026. Source: `docs/research/reviews/framing-audit-2026-12-11.md` (seen data, not pre-registered — sizes, not proofs).

| lever | pp a month (4 periods) | paid by | overlap |
|---|---|---|---|
| far take (stored cells, all trades) | +1,38 / +0,16 / +0,64 / +0,39 | fewer wins taken, z ≤ 1,3 | adds exactly to the next row |
| insurance stop 4 % / 10 % instead of 2,5 % | +0,7 … +1,1 in 4 of 4 | the tail: 3–5 trades a period end at −5 … −10 % (owner 10.12: «пересидка») | same 4 cells |
| both | +2,30 / +1,34 / +1,36 / +1,39 | both prices | — |

Counted, no money at the tested definitions (not in the ledger sum; directions stay open): exit on the stalled approach with one re-entry (44 cells, −0,86 … −4,38; the stop line itself is cut by +1,8 … +3,4, the wins pay more), time exit, exit at a liquidation cluster end, re-entry after the return exit in 2025. Not counted yet: «do not buy back while the cluster runs», wall against no wall with an interval, a wall at our own fill, the order book in the seconds after our fill. (Far take on «busy coin» trades was counted in TK-997 and is struck from this list: −0,27 / +0,71 pp a month K0N, −0,27 / +0,78 K5N, the mark flips with the year.)

Leads (post hoc or a difference on another line — not in the ledger sum): skip the short when a buy wall ≥ 20 000 $ stands within 10 bps under the level at our fill — +0,40 pp a month (2025 +0,65 / 2026 +0,28), the cut chosen after the look, to be read on unseen trades; a limit buy before a sell wall beats the same buy without a wall by +52,9 bps (2026 +40,8), the wall trade itself +11,2 bps ± 25 (`docs/research/reviews/tk997-critic-2026-12-11.md`). Counted, no money since: do not take profit while long liquidations run (−0,00 pp), far take only on busy coins (sign flips by year).
Counted, not in the ledger (TK-996, critic record `docs/research/reviews/tk996-critic-2026-12-11.md`, seen data): the order book in the seconds after our fill — the two pre-registered snapshot definitions (resting bid notional in a 10-bps band, exit second against fill) are below the bar in count and in money: Def A −0,41 pp a month (2025 −0,85 · 2026 −0,20), Def B −0,23 (+0,68 · −0,67), price alone on the same 241 trades −1,90; orders put back after the sells hit were not read. Nearest to working, not a plus: «stuck 60 s + busy coin» → exit removes 34 of 42 big stops for −0,22 / −0,07 / +0,02 pp a month (no re-entry / one re-entry / re-entry and the rule once more), worst month −2,14 → −0,72 %.

Stop shape (TK-999 engine run, critic `docs/research/reviews/tk999-critic-2026-12-11.md`, seen data): 10 % stop + exit of the stuck short at 60 s on a busy coin, no re-entry — 0 hard stops in 16 months on both lines, month 3,49 / 3,77 % against 3,15 / 3,85 (K0N / K5N), drawdown 8,0 → 4,2 % and 5,5 → 2,5 %, перехай 49 → 34 and 41 → 35 days; money ≈ 0 against the base (16 months +0,34 / −0,08 pp), the rule alone adds no money against the same stop (0 of 24 cells). With far take +2,43 · +0,42 · +1,33 · +0,16 pp over the base — the stop and the take pay. Forward months decide (all 9 tail trades were caught on the data the rule was picked on).

After 11.12 evening (TK-1000 … TK-1002, Fable critics): the 27 unseen days 14.11–10.12.2026 are negative on all four stop lines (base −5,36 %, 10 % stop + stuck exit −12,57 %: one trade, RIVERUSDT −10,15 %); the «chatter» clause on the stuck exit adds no money (24 of 24 cells before RIVERUSDT negative) — on the 10 % stop it is insurance at ≈ 0 (premium 0,65 pp a month, one −10 % trade in 17 months). Month-to-month spread is luck-sized (shuffle 4,15 vs 4,05 pp), not the market direction. Lead (H-371, found on these data): coins that moved ≥ 35 % in the 24 h before the entry — a third of the trades, 34,2 of 43,9 % of the money, stops 4,7 vs 8,5 %, both years.

## 6. MFE / MAE (МПП / МПУ): the tail read of every stop / take lever (В-293)

Owner 12.12: «В систему сообщающихся сосудов нужно добавить Мпп и МПУ для того, чтобы не было вот таких казусов с расширением стопа до бесконечности или вообще его снятия … можно было понимать сразу, что монеты действительно ходят в минус больше, чем в плюс, и наблюдается асимметрия в хвосте».

**What it is.** Per trade, in % of the lot-0 entry fill: MAE = the farthest the price goes against us (a short: the maximum rise), MFE = the farthest it goes our way (the maximum fall). Always two windows: **own life** (entry … exit under our exit rule; it cannot see past the stop, so its tail is censored at the stop distance) and a **raw window after entry with no stop and no take** (24 h headline, 4 h side; the coin's own movement). Beside them: the **log form** (a +100 % rise is +69 log points, a fall stops at −100 %, so the simple-% MAE exceeds the MFE by arithmetic) and the **random-time twin** on the same coin (what a short entered at a random moment sees). Means and tail shares, never medians; per year, pooled as an extra column; the extreme trades by name.

**How a stop / take lever is read against it** (before any «wider stop wins» table):
1. Tail shares at the lever's own distances — share of trades with MAE ≥ S and MFE ≥ T in the raw window, per year, twin beside. A fatter minus tail at S than the plus tail at T says the lever buys rare saves at the price of that tail.
2. The population the lever acts on — the trades that end on the base stop: **saved** (MAE in [base stop; S), the wider stop did not fire) with their end result against **crossed** (MAE ≥ S) with their average loss, n each, per year. The lever pays while Σ saved gain > Σ crossed extra loss; the crossed average loss grows with S and is the price of the tail.
3. The worst MAE trades by symbol and date, and the figure without the top 3, so a few parabolic coins are not read as the mean.

Guidance, not a gate (В-282): the read frames a stop / take lever and cuts no variant; an ugly tail row is developed (a cap on the tail, the part that works), never closed.

**Numbers** (TK-1026, measured, seen data; `kb/task/TK-1026/data/report.md`, `tools/p42/tk1026/`): the 615 TK-1024 base trades (stop 2,5 %, M 1), tick store, 16 months. Own life (censored): mean MAE 0,59 % · MFE 0,91 %. Raw 24 h: mean MAE 13,9 % · MFE 10,9 % (MFE / MAE 0,78 [0,68; 0,90]), but in log form 1,05 [0,93; 1,20], and the same-coin random-time twin is 0,63 (log 0,86): the simple-% asymmetry is mostly arithmetic and the coins' own upward pumps, not our entries. Tail shares (raw 24 h, MAE · MFE): ≥ 4 % 69 · 81 %, ≥ 6 % 54 · 69 %, ≥ 8 % 46 · 55 %, ≥ 10 % 38 · 44 %, ≥ 15 % 28 · 21 % ≥ 20 % 21 · 12 %, ≥ 30 % 11 · 3 % — at the stop distances 4–10 % the plus side is reached as often or more (2025 crosses at about 8 %, 2026 at about 14 %), the minus tail overtakes at about 13 % pooled and is 1,8 × at 20 %, 3 × at 30 %; the same-coin twin has the same shape (≥ 30 %: 9 · 3 %). On the 42 base stops a wider stop S 6 saves 28 (end +0,16 % of the deposit on average, 17 of them ≥ 0) and 14 cross it (average loss −3,27 %); S 10 saves 33 and 9 cross at −5,58 %; the crossed loss per trade grows with S, the net against the base on these 42 setups is +24,1 · +19,3 pp over 16 months (S 6 · S 10).

## 7. Stability (В-313)

Owner 14.12: «это НЕ переносимость на соседей. это скорее устойчавые метрики из месяца в месяц. необязательно большие» (our reading below).

- The metric is the one of the vessel the study works on: monthly %, win rate, risk-reward, … Name it in the row before the run.
- Judged month by month: the monthly value, its spread, the count of negative months, the worst month. Small and steady (2–3 % a month on breakouts) stands beside large.
- Transfer to neighbouring coins or parameters is not his bar; a neighbourhood table is a description, not the stability verdict.
- Sharpe is not the headline (his doubt, «ну мне кажется», not a ban); monthly Sharpe stays a secondary line.
- Open, not asked yet: what «профит ОТ» meant.
