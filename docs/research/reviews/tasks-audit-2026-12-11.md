# Audit of all tasks of 08.12 – 11.12.2026: origin, posing, state, conclusions

Independent Fable critic (TK-987), 11.12.2026 02:45 – 03:30 GMT+4. Owner 11.12 (verbatim): «вруби критика фейбла глянь статус задач ниче ли не пошло по пизде или с кривой постановкой или выводами» · «обрати внимание вообще какие задачи были. я помню одну - ивент дривен процессы».

Read-only: cards, branches, critic records, the Chronicle, light srv commands. Nothing was rerun or recomputed. Master @ eef8d5117. A claim I could not check from files is marked «not checked».

## 1. Table for the owner

Verdict: OK / FIX / STOP / MIS-POSED. Rows are ordered: the event direction first, then the lines beside it.

| line | owner's order (verbatim, date) | state | verdict | what is wrong |
|---|---|---|---|---|
| Event rules for breakouts: the big plan (stages 0–7) | «я верю что мне часть детерминированных правил надо заменить на ивент дривен поведенческие паттерны …» 10.12 · «вообще план сформируй большой под это все» 11.12 | plan written, critic FIX 12 applied; stages 1 and 1b in work | FIX | the direction has no decision card (the words live only in the plan header and an archived handoff); the plan's «exit by a limit order at the return to the level» — the place where the size cost sits — is «untested» and has no task |
| Do forced-flow events come before our stops (our 616 trades, 42 stops) | none — proposed by the live critic inside the plan order | 6 critic rounds, «undetermined»; a re-read is queued behind a 15-hour download | MIS-POSED → STOP | could not decide from the start: the event touches 11 of 616 trades and 4 of 42 stops; at 100 % precision that is ≤ 0,3 pp a month (upper bound 0,6) against the 0,7–1,8 pp the next rung needs. One count gives this in minutes. The queued re-read cannot change it |
| Liquidation clusters on all 539 coins, one month (price path after the event against the coin's own quiet moments) | none direct — same critic proposal; fits «определять надо внутри монеты а не средними» 10.12 | srv unit running since 21:52 UTC, no output yet | OK | this is the decisive test of the two; one month and one definition — a «no» here closes nothing |
| Do the data fit events (liquidations, tape, order book, mark price, open interest, spot) | «данные тоже надо проверять» · «данные и формат данных» 11.12 | liquidation part critic PASS; rest in work | OK | the full liquidation download (15 h) was justified to the owner by a reason the files do not back; its real use is the later market-wide study |
| The 12 trade-management rules replayed on our trades | «3 arms … behavioural trigger» 11.12 (owner method) | code ready, run queued | STOP | the critic already showed 9 of 12 are not events and most fire by trade length; the plan itself calls the run «a description, not a proof» |
| Communicating vessels: stops, small losses, wins, size as one system; stop × take surface; yardstick «of 100 firings N» | «найди … сообщающиеся сосуды математические … хочу чтобы ты провел исследование» 10.12 | done, critic PASS; not merged | FIX | conclusions hold (no lever proven; wide stop = «пересидка»); one thread and one card now carry four different questions, 13 context handoffs in 30 hours; an engine key judged «not a lever» waits for a verifier; the time exit was never tested (the cell was inert twice) — it is not a «no» |
| Position = whole deposit; how much money the breakouts carry | «да сокращать объём нельзя было а он сокращался. покажи сравнение без сокращения позиции, без плеча и с 3 плечом» · «основная задача вытянуть пробои в 2-3-4% в месяц без плечей» 10.12 | done, merged | FIX | the level 3,3 / 3,9 % a month at 500 $ stands on the engine's fills; the order-book replay of the same trades is 9–24 bps a trade lower (about the whole edge), and on that pre-registered line no deposit reaches 2 %. In money the line gives ≈ 100 $ a month at best (147 $ in one cell). No task settles which fill line is true |
| Walls: money after a wall is eaten / bounce when it is not | «не заложено ниче, ни движение после проедания, ни отскок в случае непроедания» · «так поставь в очередь задачу нанесение меток» 10.12 | done, merged | OK | — («не работает» for market orders holds: both years, 0 of 15 months, even the never-wrong forecast is below the fees) |
| **Walls: level + wall → new local high on a volatile coin (priority row, § 5)** | «совместить уровень + стенку + предикт на проедание с рассчетом на перехай на волатильной монете с плечамми» · entry «до либо в нее, тк как стену разберут ожидается импульс» 10.12 · on the result 11.12: «а нахуй проверялось … это же даже звучит как "закидывание удочки после того как вся рыба съебалась"» | merged 11.12 02:42 (2454c5845), thread to stop | MIS-POSED | the owner's entry (before / into a standing wall) was never run. Every batch entered AFTER a burst of trades, because the tape cannot see a wall — this was written in the protocol before the run («neither pass nor fail is carried to the wall claim; the book run decides»), and then only the tape was run for ≈ 20 hours; the book run was never ordered. Five «не работает» rows hang on the owner's hypothesis in the Chronicle. The right test needs the order-book history: the stores on hand hold 58 such moments (cannot decide), the vendor history ≈ 1 200 (decides ± 15 bps a trade) |
| Walls: real or fake wall size (more right calls of «съедят») | «я думаю что что то конкретное может увеличить процент угадывания и/или деньги. пусть задачу провалидирует и перепоставит» 10.12 | 11 h of srv fits done, the read is next; 10 commits not pushed for 14 h | FIX | the money half of the question was answered before the run: even a never-wrong forecast earns +1…+4 bps in one cell of 2026 only. The read can only say «more right calls or not». Read it, then close the line |
| «0,3 % on a big break» with big size | «раньше весь рынок абьюзил "гарантированные 0.3%" на биткоине …» 09.12 | done, merged; card still says «running» | FIX (status) | BTC as worded is not shown at reachable fees; the only pass (SOL shorts) is a post-hoc split — owner: «звучит странно», postponed |
| Slow approach to a level → 30-day extreme | none direct — a Fable scout candidate; owner «да похуй в очередь поставь» · «либо на стимдеке» 09.12 | parked, branch not merged | FIX (records) | drifted from a failed idea into a statistic without a thesis (owner: «ну и нахуй ты это делаешь если идеи нет чтобы что???», later «фейк»); the card title still says «true + on two years»; its bank row says «in work»; 16 broken Chronicle links point at it |
| Funding stamp capture | same queue order 09.12; owner later «верю но отложим» | done, merged; card still says «running» | FIX (status, title) | the title leads with «working variant +38,5 bps, 13 / 13 months»; the true result is at its end: all profit sits in exits under 15 s after the stamp, whose payment is unproven; the safe variant ≈ 0 |
| Pump «snowflake» (study, page, removal) | «например я беру какой нибудь памп …» 08.12 → «давай идею пампа полностью сворачивать и возвращаться кпробоям» · «удаляем из проекта памп и все датасеты …» 09.12 | closed by the owner, removed | OK | no verdict exists (the run was stopped unread) — it is not a «no» |
| Order-book pressure ± 3 min around the setup | «возвращаться кпробоям где я просил за 3 минуты до сетапа сам сетап и после 3 минуты» 09.12 | done, merged | OK (not re-audited in depth) | «before the signal» was labelled «проверка слепа», not «не работает» — correct |
| ×1,5 size after a stop on the coin; month % table | none direct — the one old lever that survived the Fable re-check, under «пока старыми займёмся» 09.12 | done, merged | OK | «мало сделок» (2026 n 14–19), ≈ +0,1 pp a month |
| Weak months → the 3 % bar | «вытягиванием прибыли и сокращением издержек» · «ало гараж. вытягивать месяцы до 3% без плечей» 09.12 | done, merged | OK | — (weak months = normal spread around the mean; holds against a shuffled-trades null) |
| Hypothesis bank; map of all tested features | «сделай адекватный новый банк …» 09.12 · «две оси» 09.12 | done, merged | FIX (stale rows) | bank rows of the walls and approach lines show «postponed» / «in work» while their tasks ran and ended |
| 2025 against 2026; small-loss cutters (closed 08.12 04:46) | «короче доделывай лайт и разбирайся че там за разница в стратегиях» 08.12 | done, merged | OK (not re-audited in depth) | — |
| Disk cleanup, repo cut, dead code, docs inventory | «мусор убери лишний с срв диска …» 08.12 · «Есть что из проекта убрать? …» · «убирай только коллектор оставляем» · «надо провести инвентаризацию доки и файлов лишних» 10.12 | done, merged | OK | 7 owner decisions from the docs inventory are still unanswered |
| Red tests and broken Chronicle links on the trunk | none | nobody owns it | FIX | the test of the shared verdict module (В-267) has been behind its module since 09.12 19:00 (inferred from history, not rerun); 52 broken Chronicle links (the handoff says 134) |
| Owner decisions and rules not written down | `.claude/preferences.md` header: «a new word of the owner — at once as a card В-<next number>, verbatim» | 3 cards promised twice, not written | FIX | event direction, «position = whole deposit», the thought-experiment method; the 10.12 rules «thesis before a run» and «из 100 сигналов N, not AUC» are only in the coordinator's PC memory |

## 2. Evidence per row

Refs at audit time: `origin/bb/tk-985-v1-thr_drjrqdjfes` @ 6a736acf4 · `origin/bb/tk-986-v1-thr_jip8epscjk` @ cdfcb97c3 · `origin/bb/tk-979-v1-thr_nvjer4jxx4` @ 79a1d4930 · `origin/bb/tk-978-v1-thr_8ihh9b5uzk` @ 492f13017 (local head on the Deck f465949f2) · `origin/bb/tk-984-985-v1-thr_ze86mztkv6` @ 79ec0241e · `origin/bb/tk-978-979-fable-v1-thr_76q8w4fmrp` @ b90205032 · `origin/bb/tk-975-v1-thr_24wi47jf63` @ b424c0010. «archive:N» = `docs/archive/plan/coord-handoff-2026-12-02-to-12-10.md` line N; «handoff:N» = `docs/plan/coord-handoff.md` line N.

### 2.1 Event direction and the plan

- Owner words: archive:1102 (direction, 10.12 ~23:10), archive:1104 («схлопывание арбитражей …»), archive:1054 («раз в 2 месяца по 15 минут. Определять надо внутри монеты»), archive:1122 (plan order). Plan: `docs/plan/event-driven-plan-2026-12-11.md:3-12`.
- No decision card: `python tools/kb.py find "ивент дривен"` → «ничего не найдено»; `grep -l ивент kb/decision/` → В-265, В-76 only. Promised twice: archive:1110 (item 3 a–c), handoff:35.
- В-271 cites В-269 for «position = deposit» (`kb/decision/В-271.md:26`); В-269 is the fee card.
- Budget in the plan: «rung 3 → 4 needs +0,7 pp at 500 $, rung 2 → 3 +1,8 pp at 2 500 $» (plan:32) = 3,5 $ and 45 $ a month. The capacity lever «exit by a limit order / in parts at the return to the level (untested)» — plan:40, handoff:34; no task, while TK-984 places the whole size cost in exactly those exits (`kb/task/TK-984.md:59,75`).

### 2.2 Events before our stops (TK-985 stage 1b (a))

- Origin: plan critic item 9 (`event-plan-critic-2026-12-11.md:27-31` on the critic branch): «if stops are not preceded by forced-flow events more often than matched survivors, event-driven management of this line is empty» — the critic withdrew that wording himself in round 15 item 8 (`tk985-critic-2026-12-10.md:206`).
- Power was not computed before the build: round 15 lists «MDE promised» (`:195`), the numbers arrive in round 18 item 2 after the run (`:254`): set 2 keeps 9 + 9 of 42 stops, «a minus cannot show».
- Result as it stands (`kb/task/TK-985.md` «#13» on the executor branch; `kb/task/TK-985/data/s1b-a-life.md:60-66`): 11 of 616 trades have a firing, 4 end in a stop = 36 of 100 [11–69] against 26,5 for any trade of the same age; recall 4 of 42 (95 % bound 20 %); print-only definition: the same 11 trades and 4 stops (`:64`); «exit at the first cluster» on the engine result −1,37 % of the deposit over 11 trades.
- The decision nobody drew. The plan's own stage 2 gate (plan:32): a row goes on only if it can reach the gap to the next rung at 100 % precision. Stop line = −3,2 pp a month (plan:32). 4 of 42 × 3,2 = 0,30 pp; upper bound 20 % × 3,2 = 0,64 pp; needed 0,7 pp (500 $) or 1,8 pp (2 500 $). The critic had the same line in round 18 item 5 («≤ 0,2 pp a month of the 3,2 pp stop line», `:257`). So «exit before a stop on a short-liquidation cluster of the coin» is parked by the ceiling whatever the association test says; «undetermined» describes only the association.
- False− attack on my own «parked»: (i) the loosest definition (≥ 1 print in the last 5 min) precedes 11 of 40 stops → ceiling 0,9 pp, but its p ≈ 0,10 over 18 cells and the sign turns from 14.04.2026 (round 19, `:271`); (ii) only the stop line and only the exit lever were looked at — size, entry and long-side liquidations were not; (iii) the feed gives ≤ 1 print a second per coin. The verdict covers this event as an exit lever on our trades, not the direction.
- Handoff claims the files do not back:
  - archive:1131 «no power (9 + 9 of 42 stops evaluated — the rest lack liquidation hours)» — the rest are dropped by the matching rule (≥ 5 matched moments at the same adverse excursion), not by missing data: `s1b-a-attack.md` §2, column «missing liquidation hours (now)» is «—» for the stops, one stop lacks one hour file; round 18: «window hours present for 40 of 42 stops» (`:257`).
  - archive:1131 and the TK-985 card «(a) re-run on all 42 stops when `/data/liq-vendor/all` has the plan rows»: the download adds only the 7-day history of the notional clause; the history-free print clause already gives the same 11 trades / 4 stops. The re-read cannot move the result.
  - handoff:22 «records … rounds 1–20»: the pushed record ends at round 19 + handoff (79ec0241e); round 20 exists only in messages.
- Cheapest decisive test (what it should have been): for every catalogue event, one count — how many of the 616 trades and 42 stops it touches — and the ceiling by the stage 2 gate. Minutes on data already on srv, no matching, no critic rounds on statistics. Events that pass the ceiling go to the market-wide study; our trades are the final check only (the coordinator's own proposal, archive:1117).

### 2.3 Market-wide liquidation pilot (stage 1b (b)), data audit (TK-986), the download

- srv 10.12 22:44 UTC: `tk985-s1b-b3` active since 21:52 UTC, 51 CPU-min, `/data/tk985/s1b/b` empty, `b.log` 0 bytes; `tk986-liqrest` active since 21:01 UTC; load 2,5; `/data` 41 GB free (90 %); no other task unit running (`tk978-gates`, `tk978-fit`, `tk979-ev`, `tk985-liqdl` inactive).
- Download, measured: 1 060 hour files, 0,08 GB in total, order chronological from 28.06.2025 (at 18.08.2025 after 108 min) → ≈ 15 h left, ≈ 0,8 GB in all. The handoff's «≈ 8 GB» (archive:1129) is 10 × too high; the 90 % disk is not this unit.
- The stops of 2026 sit at plan rows 4 904 and 9 112 of 10 047 (TK-985 card «#13») — the last 90 % of a chronological download; had the re-read been needed, the trade hours should have been fetched first.
- TK-986 posing matches the owner's words; liquidation part: critic FIX 13 → PASS (`tk986-critic-2026-12-11.md:5,53`). Useful hard facts already found: full order book for all coins ≈ 10+ TB (does not fit; event windows only); vendor files lag 1,4–2,4 h → forward dates without collectors.
- Clock labels: handoff:7 is stamped «11.12 ~04:00 GMT+4», its commit is 02:33; the TK-986 card says «11.12 ~21:40 UTC» for 10.12 21:40 UTC.

### 2.4 The 12 rules on our trades (TK-985 arm 3)

- Critic round 13 (`tk985-critic-2026-12-10.md:143`): 3 events, 1 without data, 4 flow indicators, 4 timers; 7 of 12 actions are fixed numbers; firing mostly by trade length. Plan:44: «a description of the trades, not a proof — the proof is stage 4». Extraction is queued after (b) (TK-985 card «#13» item 4). It produces no decision and one more critic read.

### 2.5 Communicating vessels (TK-985 parts 1–4, event yardstick)

- Origin archive:1078; method archive:1080. Verdict L-890 «описательно», «найдено на этих данных»: 0 of 34 cells ≥ 2 SE above the base; wide stop + far take z ≤ 1,4 — matches the owner's «пересидка банальная» (archive:1102). Yardstick (22–29 of 100 against a base of 5–8; provable on our trades from 35–46) — critic rounds 12, 14 PASS.
- False− left open: time exit — L-890 «0 time exits, identical to base … G8 FAIL, no read»; stops live a median 841–888 s against 32–35 s for other trades (handoff:27). Untested, not closed.
- State: card status «running», title = vessels, body = 13 handoffs (`kb/task/TK-985.md` section list), 62 commits ahead of master; engine key s1 unmerged while its verdict is «not a lever» (L-890).

### 2.6 Position = whole deposit, capacity (TK-983, TK-984)

- Origin archive:1076-1077. TK-983 critic: «the ×2,4–2,9 is size, not edge» (card title) — correct cell: an accounting change, not a new edge.
- `kb/task/TK-984.md:75`: gate I2 FAIL «as expected»: the pre-registered book line at 500 $ is 9 / 24 bps below the engine (2025 / 2026). `:55`: the primary line was changed in critic round 5 to «engine net + (book_S − book_500)». `:98`: «Prereg book line: no size reaches 2 %». `:64`: best grid point 5 000 $, +96 / +107 $ a month; `:24`: +147 $ at 10 000 $ in one cell, within MDE. Open risk carried in handoff:37 — stated, but no task resolves it.
- В-264: the «level by deposit» row is true+ only conditional on the engine fill line; against the book line it is false+. Both are models; neither was checked against a real fill.

### 2.7 Walls (TK-977, TK-979, TK-978)

- Orders: archive:981 (labels queued), H-368 row notes and history (`chron.py hyp show H-368`: owner words and the six answers), archive:1038, 1040 (H-369; H-368 «ну тоже с фейблом надо разбирать эту задачу»). Launch of TK-978 / TK-979: archive:1050 — after 6 h 46 min of waiting for a «да» the owner had not been asked to give (archive:1052).
- TK-977: L-886 true− for market in / market out, 16 of 16 groups negative, never-wrong −4,3 / −2,3 bps. Untested and stated: resting orders at walls, walls ≥ 50 000 $.
- TK-979: L-895 / L-896 / L-897, correction L-898 (period 01.07 – 25.11.2026, not 06.12). Critic review 13 (`tk979-critic-2026-12-10.md:337`): not event-driven by the owner's criterion. Review 15 recompute: 54 of 100 $ of the < 50 ms class are fills in the order's own arrival ms; fills ≥ 10 ms after the print +1,7 bps. Review 15b = LAND (`:442`). Merged to master 11.12 02:42 (2454c5845) while this audit ran. The entry question — § 5.
- TK-978: money ceiling before the run — `docs/research/reviews/h369-fable-restatement-2026-12-10.md:13,29-30`: never-wrong +1,2…+3,6 bps in 2026 on old big walls, 2025 +0,3…+1,1 / −2,1…−2,6; needs 70–90 right of 100 against 13–38 today. srv: fits 10.12 11:08 → 18:52 UTC, score and entries to 22:25, gates 22:34 (`/data/tk978/fit/`); critic review 7 gates 3–4 PASS (`tk978-critic-2026-12-10.md:119`). Branch: origin head 10.12 13:06, 10 local commits not pushed.
- Share of the fleet: 3 of the 6 live threads (handoff:23-25).

### 2.8 Inefficiencies (TK-973, TK-975, TK-976)

- Umbrella order: «нам надо в том числе искать такие "неэффективности" рынка …» 09.12 (`kb/task/TK-976.md` header). TK-973 = the owner's own idea (archive:947). TK-975, TK-976 = candidates of a Fable scout, queued by «да похуй в очередь поставь» (archive:965) and launched on «либо на стимдеке» (archive:967).
- Owner verdicts 10.12: 30-day extreme «фейк», SOL shorts «ближе к фейку», funding «верю но отложим» (archive:1076).
- Stale: `kb/task/TK-973.md:4` and `kb/task/TK-976.md:4` «status: running», no live thread (handoff:17-25); TK-975 card only on its branch (status «dropped», title «true + on two years»); H-363 «in work», H-362 «in work».

### 2.9 Closed lines of 08.12 – 09.12

- Pump: В-265, `kb/task/TK-965.md` (status dropped, «no verdict (rl6 stopped unread)»), TK-969 removal. Side effect recorded by the coordinator: a wrong «restore 2025 H1» order against В-266 (archive:1082), reversed.
- TK-968: `kb/task/TK-968.md`, L-861 – L-863. TK-971: L-858 / L-860. TK-972: card title. TK-970, TK-974: cards. TK-963 / TK-964: merged 08.12 04:46 (380c44ebf, fc6de3c9d).

### 2.10 Trunk health and records

- `python tools/chron.py check` on master: 52 errors — 16 → TK-975, 11 → TK-979, 3 → TK-985, 15 → `docs/findings/` and 1 → `docs/research/` files of unmerged branches, 6 → commits. Handoff:33 says «134 old errors».
- Red pytest (handoff:33: tk674, tk973, test_affected) — not rerun by me. History: `tools/p42/affected.py` last changed e6b45284f 09.12 19:00, its test 949db1ec2 09.12 14:10. CI (`.github/workflows/quality.yml`) does not run these tests, so «CI green» after each merge says nothing about them.
- Cards only on branches: TK-975, TK-978, TK-979, TK-985, TK-986. `python tools/kb.py check`: 0 errors.

### 2.11 The live critics — real attacks or polish

Real. Examples that changed a result: look-ahead in both anchors of the pilot and the bid-ask bounce equal to the threshold (round 15 items 1, 3); the trade-length trap (round 13); the «+11 bps» lead traced to own-arrival-ms fills and the wrong period label (walls review 15); the clock regime switch of the liquidation feed (TK-986 round 1). What they do not do: attack whether a test can decide and whether it is the cheapest one — the (a) test was the critic's own proposal and its power was computed after the build; both «is it event-driven?» reviews were triggered by the owner's question, not by the critics.

## 3. Top 5 findings, by cost to the owner

1. **The level every rung is measured from is not pinned.** Engine fills and the order-book replay of the same trades differ by 9–24 bps a trade — about the whole edge. On the pre-registered book line no deposit reaches 2 % a month; the 3,3 / 3,9 % line became primary after the pre-registration. In money the line tops out near 100 $ a month. Nothing in the plan settles the fill question, and the one lever aimed at the place of the cost (limit exit at the return to the level) has no task. Until this is settled, «rung reached» cannot be called.
2. **The first test of the event direction could not decide, and work on it goes on.** 11 of 616 trades, 4 of 42 stops: the ceiling (≤ 0,3 pp a month, bound 0,6) is below the next rung by the plan's own gate. Still queued: a re-read after a 15-hour download that cannot change the count, a price-alone control (~3 h), and the 12-rule description run. The count that decides takes minutes and should go first for every event in the catalogue.
3. **The owner's wall idea was tested with the wrong entry, and half of the fleet was on walls.** The owner said «до либо в нее»; ≈ 20 hours of one executor, a critic and three srv batches went into entries after the burst, on a proxy the protocol itself had declared unable to decide the wall claim. The flagged step (the order-book run) is the one that was not ordered. The other wall line answers a question whose money half was known before 11 hours of fits. § 5 sizes the proper test: stores on hand cannot decide (58 moments), the vendor order-book history can (≈ 1 200 moments, ± 15 bps).
4. **The owner's words and the real state are not on disk where a thread can find them.** No decision card for the event direction, the whole-deposit position, the method; two 10.12 rules only in PC memory; two finished tasks «running», three bank rows stale, five cards off the trunk, 10 commits unpushed for 14 h. Six handoff claims do not match the files (§ 2.2, § 2.3, § 2.10) — one of them («the rest lack liquidation hours») was relayed to the owner as the reason for a 15-hour wait.
5. **The trunk is red and nobody owns it.** The test of the shared module that issues «работает / кандидат» has been behind the module since 09.12 (inferred); 52 broken Chronicle links; CI does not run these tests, so every «CI green» in the handoff is silent on them.

## 5. Walls: the owner's entry «до либо в нее» against what was run (coordinator's addition, 11.12)

Owner 11.12 (verbatim): «а нахуй проверялось … это же даже звучит как "закидывание удочки после того как вся рыба съебалась"» · «почему не раньше зайти по рынку? или не раньше зайти лимитками?».

### 5.1 Where «before / into the wall» became «after the burst», and who flagged it

| step | what happened to the entry | file |
|---|---|---|
| owner, 10.12 | «до либо в нее, тк как стену разберут ожидается импульс» | bank row H-368, history 2026-12-10T04:43 |
| Fable restatement, 10.12 ~06:00 | «в нее» → «the wall lost ≥ 50 % of its size to prints within 10 s → taker buy» (still into a standing wall, on the ORDER BOOK); «до» (first touch) → «closed without a run» and labelled true − on 58 touches, interval [−79,8; +5,9] covering zero, approximate fills | `docs/research/reviews/h368-fable-restatement-2026-12-10.md:137,153,100,124` |
| live critic, review 0 (before the protocol, no compute) | A2 flags it: «entry «до» is the owner's own variant … not reported as closed before that» → a row of the book pass. The same review, A4, proposes a «tape wall» to cover all 639 coins: on the tape a wall is visible only through the prints that eat it — the entry moves behind the burst by construction | `tk979-critic-2026-12-10.md:17,19` (critic branch) |
| coordinator ruling + protocol, 10.12 | A4 accepted; the protocol names the tape rows «taker burst at one price: neither their pass nor their fail is carried to the wall claim; V1 (book) decides»; the book run «runs regardless» | `kb/task/TK-979/prereg-v2.md:6-7,172,110` |
| what ran, 10.12 07:00 → 11.12 02:43 GMT+4 | only the tape: 250-ms batch, post-hoc 4-ms batch, the «event» pass E1–E4 (ordered after the owner's attack of 10.12 18:30 — on the same tape), the limit-fill split. 15 critic reviews. The book run — «coordinator's decision», not ordered | `kb/task/TK-979.md:29`; L-887 … L-898 |

Answer to (1): the replacement was made in two places — the restatement dropped «до» and moved «в нее» to «half eaten»; the critic's A4 with the coordinator's ruling moved the whole pass from the book to the tape. It was flagged before the compute, twice, in writing. The flagged part is the part that was not run. The critics then attacked each tape read well (reviews 3–15) and nobody stopped to ask why the deciding pass was still not ordered — until the owner did.

### 5.2 Can L-895 be read as a verdict on the owner's idea — yes

- Header: «вердикт не работает · гипотеза H-368 · −79 859 $ · 11 706 trades». The body says «the wall itself is never seen» and «thresholds with a story», and has a scope line — but it does not say that the trade enters after the burst while the owner's entry is before / into the wall, nor that the owner's entry is untested.
- Listed by hypothesis, H-368 carries five «не работает» rows (L-887, L-888, L-891, L-892, L-895) against three «не ясно» (L-889, L-896, L-897). Only L-888 opens with «Not a wall claim». L-887 is the no-wall base — not the owner's claim at all.
- The bank row H-368: status «postponed», verdict «—» — stale; it neither says «не решено» nor names the untested entry.
- It was read that way: the relay to the owner was «вход по рынку после съеденного всплеска».
- FIX (the Chronicle is immutable → correction entries): one correction for L-887 / L-891 / L-892 / L-895 whose first sentence is «Not the owner's entry: the trade enters after a burst of trades; «до либо в нее» is untested and needs the order book»; bank row H-368 → «не ясно», verdict text the same sentence.

### 5.3 The proper test — numbers and design, nothing run

> **Correction 11.12.2026 (coordinator ruling on `docs/research/reviews/tk988-critic-2026-12-11.md` Review 4 (critic branch 2906232a2, TK-988)).** The «до» number **−32,9 bps on 58 first touches is void**: those 58 stored touches are TK-977 row 1 = the *bounce* entry (bid wall + long, ask wall + short, `x60` measured along that direction), i.e. a mirrored bounce trade with the wall on the far side from the level, not the owner's entry (an ask wall between the price and the 60-min high, long into / before it). The sizing built on them — ≈ 1 200 touches, ≈ 960 clusters, «smallest visible effect ≈ 15 bps a trade» — is void with them. Text below is left as written. What stands: the data sees the standing wall; the count of moments of the owner entry is measured in TK-988 (card `kb/task/TK-988.md`).

Cell of the owner's wording: coin at NATR(30 × 1 min) ≥ 1 %, a wall ≥ 12 500 $ standing from 100 bps under the 60-min extreme to 5 bps beyond it.

**Stores on hand** (TK-956: 100 coins, 2 436 scored coin-days of a random sample; built from the same vendor order book). Source `h368-fable-restatement-2026-12-10.md:84-113`:

| moment | n (clusters / coin-days / coins) | measured so far, 5 min, gross bps | reading |
|---|---|---|---|
| first touch of the standing wall («до») | 58 (46 / 33 / 24) | −32,9 [−79,8; +5,9], fills approximated | не ясно — not a «no» |
| model fire while the wall stands | 400 (166 / 58 / 34) | +27,9 [−4,2; +56,2], best of ≈ 500 cells | lead |
| never-wrong forecast (ceiling) | 383 (171 / 62 / 33) | +36,2 [+4,5; +69,2] | ceiling |
| wall exactly at the extreme (± 10 bps) | 8 on 5 coin-days | — | not measured |
| any NATR: big wall met at a pivot | 160 (12 500–50 000 $) + 31 (≥ 50 000 $) | of 100: 34 eaten within 5 min, 44 pulled | base rate |

Can it decide: no. Half-width ≈ 43 bps at n 58 → spread ≈ 165 bps a touch → smallest visible effect (2,8 SE) ≈ 60 bps («модель, на допущении» that the spread of the 58 holds). The TK-979 card's «165 coin-days» has no definition in the card — not checked.

**Vendor order-book history** (CryptoHFTData, Binance futures, from 28.06.2025, ≈ 17 months):

- Does it see a standing wall before it is eaten: yes. Per-level size at 51–100 ms; TK-956 / TK-977 found walls, their age, first touches and walked fills on this feed. Not seen: single orders and the queue (a limit fill needs a queue rule), walls living under 100 ms. No snapshots before 15.09.2026 → every window needs a warm-up before the moment; trade → book delay p50 14–29 ms (TK-986).
- Events on the 100 wall coins: 58 touches per 2 436 coin-days → ≈ 70 touches (≈ 57 clusters) a month → ≈ 1 200 touches / ≈ 960 clusters in 17 months. Smallest visible effect ≈ 2,8 × 165 ÷ √960 ≈ **15 bps a trade** (model, same assumption). The effect to confirm or kill is +20…+36 gross → decidable; an edge under ≈ 10–15 bps stays invisible. «Exactly at the extreme»: ≈ 10 a month, ≈ 170 in all (≈ 35 bps) — a row only.
- All 592 coins: approaches to a 60-min extreme at NATR ≥ 1 % — 6 449 a month against 1 066 on the 100 wall coins (`kb/task/TK-979/prereg-v2.md:124,127`). A 12 500 $ wall is rare on thin volatile coins (`…restatement…:113`); a wall in the coin's own units (k × its usual level size) has never been counted — the first number to get.
- Data cost (restatement estimate, `:180`): ≈ 12 000 coin-hours, ≈ 25 GB on the Storage Box, 1,5–2 days; srv has 41 GB free.
- Money scale (model): the position is capped by the wall at 2 500 $; ≈ 70 trades a month × +10 bps net ≈ 175 $ a month on the 100 coins.

**The three entries, one value each, fixed before the run** (search mode: all three in one pass, best first):

| entry | trigger | fill on the order book | trap to count |
|---|---|---|---|
| market before the wall (owner: «раньше зайти по рынку») | the price first comes within d bps under a wall that has stood ≥ T s | taker at 4 ms, walking the displayed asks under the wall — exact | fast moments: the book is 51–100 ms stale (the same open risk as the capacity study) |
| limit before the wall (owner: «раньше зайти лимитками») | a resting buy placed when the wall is seen | queue ahead = displayed size at our price on arrival; filled when sell prints there exceed it or a print trades through | fills on pullbacks, misses straight runs — read ALL orders: of 100 placed N filled; unfilled → how many ran to the high without us (this selection made the tape «into the wall» rows unreadable: 89 of 100 unfilled) |
| into the wall (owner: «в нее») | the wall stands and is being hit | marketable limit at the wall's price, filled from its displayed size — exact | a wall pulled in the same 100 ms |

Exits tied to the wall, not to a clock: out when the wall is pulled or refilled above its first size, or the price falls back under it; target = the extreme + 1 NATR; hard stop as insurance. Base = the same coin's approaches to a 60-min extreme at the same NATR without a wall; read per coin, «из 100: N до цели, N стоп, N мелкий минус», stops and small minuses apart, by month.

**Cheapest order:** (A) hours, no download — the three entries with real book fills on the 58 moments on hand (598 at NATR ≥ 0,45 % as context) plus the count of coin-relative walls: it cannot decide, it gives the fill rates and the true spread a trade, i.e. the size of (B). (B) the vendor windows of the 100 wall coins → ≈ 960 clusters → a decision at ± 15 bps. Without (A) the 25 GB download is sized on one guessed number.

## 5b. В-272 applied to «posing» (coordinator's addition; owner 11.12: «нельзя гонять бессмысленные хуёвины рассчитывая на то что прокнет»)

Two questions per test: does the data see the object; is there a one-line reason why money comes in this exact test. From the evidence already in § 2 and § 5 — no new reading.

| line (live first) | does the data see the object | one-line reason why money comes | В-272 |
|---|---|---|---|
| liquidation clusters on all coins, one month (running) | yes, with a bound: prints ≤ 1 a second per coin, start of a cluster to ≈ 1–2 s, size only as a lower bound; the END of a cluster is weak (after 30 s of quiet the flow resumes within 60 s in 51 / 43 of 100) | yes: liquidated longs must sell at any price → the price overshoots and comes back when the forced flow ends | passes. It measures a reaction, not a trade of ours; one month and one definition — a «no» closes nothing |
| full liquidation download (running) | it is data, not a test | none of its own: the stated reason (re-read of «events before our stops») cannot change that count; its real user is the later all-coins study, ordered only if the pilot is positive | fails as justified; harmless in cost (≈ 0,8 GB, one core) — keep in the background, drop the re-read |
| real or fake wall size (read is next) | yes: per-level order-book rows show refills and pulls | no: the restatement's own line is «at a wall the money is not in the wall's fate»; the never-wrong ceiling is +1…+4 bps in one cell of 2026 | fails for money — a run in the hope it hits; only «more right calls of 100» is a real question. Read it once, close |
| events before our stops | yes for the print, but the event touches 11 of 616 trades | no: the ceiling (≤ 0,3 pp a month) is below the next rung before any association | fails — stop |
| the 12 rules on our trades | 9 of 12 are not events; most fire by trade length | none: the plan calls it «a description, not a proof» | fails — do not run |
| level + wall, tape batches (merged) | no: the tape cannot see a wall — stated in the protocol before the run | none for the entry that was run (after the burst); the owner's reason («как стену разберут ожидается импульс») belongs to the entry that was not run | failed — the clearest case; § 5 |
| level + wall, order-book test (not ordered) | yes on the vendor order book (§ 5.3) | yes: short stops and breakout buy-stops behind the local high must buy when the last big seller is gone | passes, if step (A) of § 5.3 goes first |
| limit exit at the return to the level (no task) | yes: the order book at our exits is on srv (capacity study) | yes: the size cost of the line sits in market exits at the return to the level | passes and has no task |

## 6. Weak points of this audit

- Nothing rerun: every number is from a card, a critic record, the Chronicle or `ls` / `systemctl` on srv. Round 20 of the TK-985 critic and the coordinator's PC storage (briefs, memory) were not readable from here.
- TK-963, TK-964, TK-968, TK-970 – TK-972, TK-974 were read at the level of card, verdict and critic outcome only.
- The 0,3 / 0,6 pp ceiling uses the plan's stop line for the 2026 base at 500 $ (−3,2 pp a month) and counts a caught stop as fully saved — the true saving is smaller (74–182 bps of a stop), so the ceiling is generous.
- The red-test age is inferred from commit order, not from a test run.
- § 5.3: every event count for the vendor history is a rate from the random TK-956 sample scaled to 17 months, and every «smallest visible effect» assumes the spread of the 58 touches — models, not measurements.
