# Decision cards: bodies read, statuses flipped, conflicts — 12.12.2026

Owner (12.12, verbatim): «ты все правила свёл?» · «а че не доделал то?». Task TK-1010 finishes the decisions part of TK-1008 (audit `kb/task/TK-1008/decisions-in-force-2026-12-11.md`, critic `docs/research/reviews/tk1008-critic-2026-12-12.md`).
Row: n/a — rule documents, no trading run. Window: all 477 decision cards (248 В-N + 229 S-N), no shorter window.

## Answer

- **Bodies read: 477 of 477 at body level** — owner words and the decision (first 300–560 characters; 206 cards whole, measured by length), plus a full-text keyword scan (никогда / нельзя / запрещ / всегда / обязательн …) over the 245 flip rows (29 hits read) and over the other 217 fact / rule / strategy cards (21 hits read). Not every character of the long tails was read (see Weak points).
- **Class changes: 8** (В-33, S-88, S-90, В-3, В-155, В-159, S-51, S-15) and 1 caveat without a class change (S-52). Of 477 classes the body confirmed 469 and corrected 8.
- **Statuses flipped: 238** `done` → `superseded` (237 of the 245 rows + S-15); each with a reason below; each replacer lists its cards in `supersedes:`; `python tools/kb.py check` 0 errors, 0 warnings. **Held: 8** of the 245 (reasons in section 3).
- **Conflicts:** В-32 (PGO) and S-200 (Haiku effort) — both stay «owner decision pending» (section 4); a third found here, **C18 page leverage 3 vs 5** (В-238 vs В-255), added to RULEBOOK §0.
- **Standing rules found outside digest / RULEBOOK / agents / hooks: 4**, placed in RULEBOOK §3 (section 5); the digest gets none.

## 1. Counts

| class | audit 12.12 | after reading | note |
|---|---|---|---|
| in-force conduct rule | 80 (+ 2 conflicts В-32, S-200) | 83 (+ 2) | + S-88, S-90 (stand in part), В-23 (stands in part) |
| in-force P-42 strategy rule | 14 | 14 | not checked against the engine keys |
| in-force fact | 123 | 127 | + В-33, В-3, В-155, В-159, S-51 (kept `done`, partial or parked); − S-15 |
| superseded | 258 (13 `superseded`, 245 `done`) | 251 (13 + 238 flipped) | 8 rows of the 245 left the class (held), S-15 joined |
| total | 477 | 477 | 83 + 2 + 14 + 127 + 251 |

Status field after the flips (`kb.py list --type decision`): 220 done · 251 superseded · 4 running (В-259, В-262, В-264, В-266) · 1 open (В-231) · 1 dropped (В-265); the open / running cards of TK-1008 are untouched.

## 2. Class changes after reading the body

| id | audit class → now | what the body says |
|---|---|---|
| В-33 | superseded → fact (parked) | «В метод на потом добавь - формирование корзин активов с устойчивыми метриками»: a parked method, «не считать до слова владельца»; it is no wall decision and В-56 does not touch it |
| S-88 | superseded → rule (in part) | «Защита от прокидов обязательна по построению»: before a live contour — lot from the worst case, exposure cap, emergency switch, exchange stop, stress test on 10–11.10.2025; the coin list and numbers are wall-era. Placed in RULEBOOK §3 |
| S-90 | superseded → rule (in part) | «пока без лимита» on the NUMBER of positions; the dollar cap «вводится, когда будет число» is still open (pairs with S-88) |
| В-3 | superseded → fact (partial) | В-134 lifts it only «для этой страницы»; caveat line added |
| В-155 | superseded → fact (partial) | the replacer is the owner's 09.12 stop («коллектор стопаем», AGENTS.md), a word with no decision card: nothing can list it in `supersedes:`; caveat line added |
| В-159 | superseded → fact (partial) | its 245 k handoff went (В-161), its 265 k guard number is the one threshold of В-280: numbers moved, not gone; caveat extended |
| S-51 | superseded → fact (partial) | the refusal of two Bybit collector streams stands; В-260 reopens liquidations only as a hypothesis on Binance data; caveat line added |
| S-15 | fact → superseded | the bincode advisory ignore exists for `hftbacktest@0.9.4`; В-270 removed the crate: `Cargo.lock` has 0 `bincode`, 0 `hftbacktest` (measured) |
| S-52 | fact (caveat only) | «микроструктура как инструмент, сетап — из ручной торговли»: the wall features of the practical part fell with В-56, the principle stands (В-241); caveat line added |

Replacer corrections against the audit's groups (24 of 238): S-29 … S-57 (17 early lob-plan cards) and S-94 → В-270 (lob code, not wall research); S-89 → В-238; S-102 → В-184 (the later rule «never skip ticks» contradicts it); S-150 → S-157 («Отменяет В-150»); S-229 → В-279 (bb session review); S-223 → В-103; В-2 → В-280.

## 3. Flip log — 238 rows, one reason each

Columns: id · replaced by · reason (one line). Every row: body read, replacer written into its `supersedes:`. The critic's read of S-29, S-54, S-60, S-83, S-94, S-117, S-119, S-144, S-173, S-190, S-197, S-206, S-212, S-39, В-3, В-6, В-10 (all «correct») is repeated where marked.


### В-56 — walls closed (owner 23.10: «отменяй все про стены») — 102 cards

| id | by | reason |
|---|---|---|
| В-12 | В-56 | puts R1 wall families into the form pipeline; wall work cancelled |
| В-13 | В-56 | R1 volume not ordered, one small check; wall work cancelled |
| В-14 | В-56 | keep-or-erase of stray R1 data; wall data decision, direction closed |
| В-24 | В-56 | control and hypotheses on the random wall level Г-03; wall work |
| В-27 | В-56 | approves П-14 §11 r4 F2 narrowing for wall hypotheses |
| В-28 | В-56 | approves П-15 r2 wall-level control and five wall hypotheses |
| В-29 | В-56 | Г-02 walk-forward protocol of the wall family |
| В-31 | В-56 | approves П-17 r2 count of six wall hypotheses |
| В-35 | В-56 | П-14 base B1: which wall axes are titrated; wall base |
| В-36 | В-56 | approves П-18 (B1) with wall-set axes usd_min and strength |
| В-37 | В-56 | М-04 position size by level-touch number on the wall base B1 |
| В-38 | В-56 | approves П-19 v3 (М-04) size by touch number; wall base |
| В-41 | В-56 | basket scouting for М-05 on B1 vs Г-03 doubles; wall base |
| В-45 | В-56 | Bybit spot book converted to binlogs, wall runs on spot; lob code removed |
| В-49 | В-56 | loss-feature recount on wall bases S0 and B1 |
| В-50 | В-56 | П-22 spot-book signal to futures trade, long only; wall signal |
| В-51 | В-56 | П-23 filter on σ240 for wall base B1 |
| S-58 | В-56 | preregistration of the bounce-from-wall trade base; wall base |
| S-60 | В-56 | bounce-grid verdict from one day, cluster hour; wall verdict rule (critic read: correct) |
| S-61 | В-56 | wall density threshold: notional or strength, no median; wall |
| S-62 | В-56 | bounce geometry in σ units not ticks; wall trade |
| S-64 | В-56 | cancel innovations until the whole «bounce» practitioner base exists; wall |
| S-65 | В-56 | stop forms for the wall bounce base; wall |
| S-66 | В-56 | density floors $10k and 100 % strength; wall |
| S-67 | В-56 | strength = ×flow, bounce base clarifications; wall |
| S-69 | В-56 | E7 half-take and eat-exit for the wall bounce; wall |
| S-70 | В-56 | wall age floor 15 min and overnight run; wall |
| S-71 | В-56 | wall age 15 min hard floor, hand-over plan; wall |
| S-72 | В-56 | post-only maker entry at the wall touch; wall entry |
| S-73 | В-56 | best entry 0.05–0.1 % above the wall; wall entry |
| S-74 | В-56 | entry lifetime while the wall lives; wall entry |
| S-75 | В-56 | scenario cancel by wall eaten/removed; wall |
| S-76 | В-56 | no flips, eat-through scenario after the bounce gate; wall |
| S-77 | В-56 | break-through cancels the leg, touch does not; wall |
| S-78 | В-56 | partial fills of the wall ladder are normal; wall |
| S-79 | В-56 | cancel-confirmation ceiling 1 s in the wall strategy; wall code removed |
| S-80 | В-56 | F10 preregistration numbers eat% and queue model; wall |
| S-83 | В-56 | money on the full planned lot (wall bounce P&L); superseded by position rules В-238 |
| S-84 | В-56 | global plan after F10: flash-loss scenarios, titration of wall families |
| S-87 | В-56 | short postponed, long exit titration with trail; wall |
| S-91 | В-56 | BTC −1.5 %/1 h switch as working variant for wall-long checks |
| S-92 | В-56 | exclude coins with a history of wicks, working variant for wall longs |
| S-95 | В-56 | pool narrowed by 24 coins without walls; wall pool |
| S-96 | В-56 | check month: count only chosen wall setups, no wide grids |
| S-97 | В-56 | quant dashboard «Long in drawdown» for the wall variant |
| S-98 | В-56 | ETH regime data only, not a wall trade filter |
| S-99 | В-56 | BTC 2 h / 3 h drawdown axes for the wall variant |
| S-101 | В-56 | research queue Г-01, Г-04+Г-06 on old walls |
| S-103 | В-56 | B8 setup cache postponed, wall queue goes without it |
| S-104 | В-56 | main wall variant BTC 4 h drawdown, trail 1/1 |
| S-105 | В-56 | TRX out of the wall trading pool |
| S-106 | В-56 | July not downloaded for the wall check; Steam Deck data plan |
| S-107 | В-56 | wall dashboard without a position cap |
| S-108 | В-56 | run fresh wall days at once, delete copies on the Deck |
| S-110 | В-56 | write code for every planned wall hypothesis (П-02, T5) |
| S-111 | В-56 | П-02 four questions decided by the Judge, one-off, wall |
| S-112 | В-56 | LSKUSDT 14.09 excluded as a technical failure on the Deck; wall run |
| S-113 | В-56 | П-02 owner decisions on wall hypotheses and the queue |
| S-114 | В-56 | speedups К1–К4 of the wall bounce code; code removed |
| S-115 | В-56 | decide on Aug+Sep, do not wait for fresh days; wall premise; kept by S-109, S-116 |
| S-117 | В-56 | П-02 signal hypotheses in money at entry; wall (critic read: correct) |
| S-121 | В-56 | main wall variant rejected, KPI перехай ≤ 5 days; wall variants |
| S-122 | В-56 | Г-85 «entry from front-run» main wall candidate |
| S-123 | В-56 | «wall or market» not tested; fall-side threshold; wall |
| S-125 | В-56 | П-07 titration of Г-85 goes to the count; wall |
| S-126 | В-56 | Г-85 enters with a ladder at the wall; wall |
| S-127 | В-56 | two Г-85 variants: single order and ladder of 3; wall |
| S-128 | В-56 | method questions to the Judge, shorts postponed; wall protocol |
| S-130 | В-56 | Judge decisions v128 on wall verdict threshold ≥ 10 days |
| S-131 | В-56 | entry geometry by tick and coin volatility; wall ladder |
| S-133 | В-56 | no re-try after a failed wall setup instead of a pause; wall |
| S-135 | В-56 | recheck fees everywhere, finish П-07 grids; wall bounce |
| S-137 | В-56 | T-38 optimizations of the wall cell counter; code removed |
| S-140 | В-56 | T-38 closed, big Aug+Sep batch on wall variants |
| S-141 | В-56 | wall dashboard structure, drop hedge×caps and pause tabs |
| S-142 | В-56 | wall dashboard re-made by mockup; tools/dashboard of wall variants |
| S-143 | В-56 | best wall variant Г-85б K≤1 and the July start |
| S-144 | В-56 | minus in Aug or Sep: not to July; selection rule of wall variants |
| S-145 | В-56 | seven wall hypotheses in one new-code run |
| S-146 | В-56 | П-08 approved: July selection without the 30-trade rule; wall |
| S-148 | В-56 | Г-55 exit rule, two eat reasons separated; wall |
| S-151 | В-56 | all hypotheses on all three months; wall count |
| S-155 | В-56 | pool not topped up with coins without walls |
| S-157 | В-56 | all variants × coins × Jan–Sep fastest way; wall count |
| S-158 | В-56 | Aug–Sep: finish the remaining wall hypotheses |
| S-167 | В-56 | pool = top-100 by turnover with hysteresis; wall pool |
| S-168 | В-56 | pool hysteresis yes, download top-100 from 1 Jan; wall data |
| S-169 | В-56 | within-hour validation algorithm for the wall data |
| S-171 | В-56 | pool rule: only days in the pool, 7-day hysteresis; wall pool |
| S-175 | В-56 | backtest on the whole top-100 pool except BTC, ETH; wall |
| S-186 | В-56 | speed reference = half of January wave of the wall count |
| S-187 | В-56 | end-to-end time accounting of the wall backtest |
| S-189 | В-56 | resource distribution CPU/RAM/disks of the wall count |
| S-190 | В-56 | wall П-12 R1/R2; the method is carried by prereg + trial budget (RULEBOOK §2) |
| S-197 | В-56 | speed/gate measurements on other months; wall-count runs (critic read: correct) |
| S-198 | В-56 | inventory of hyperparameters +9 cells to П-12; TRX back in the pool |
| S-201 | В-56 | stop 3 % and 4 % removed from П-12 cells; wall |
| S-210 | В-56 | TRUMP, TRX, BCH out of the wall pool v171c |
| S-211 | В-56 | one count window Jan–Sep for wall reports |
| S-224 | В-56 | volume of the count in cell hashes; wall-era Chronicle count |
| S-226 | В-56 | П-14 fractional titration approved; wall protocol |
| S-227 | В-56 | hypotheses of matrix rows 3–6 into the plan; wall runtime |

### В-270 — lob / bybit / binlog / vendored hftbacktest code removed (10.12) — 58 cards

| id | by | reason |
|---|---|---|
| В-22 | В-270 | drop zip from the vendored hftbacktest copy; vendor removed |
| S-1 | В-270 | review: nested runtime in BybitPublicRest::get; module removed |
| S-2 | В-270 | review: RTT measured over REST vs WS transport; lob probe removed |
| S-3 | В-270 | review: ARCHITECTURE text committed execution to REST; lob design gone |
| S-4 | В-270 | review: lob verify done-condition impossible by construction; verify removed |
| S-5 | В-270 | review: HTTP clients without timeout in rest/probe/clock; code removed |
| S-6 | В-270 | review: steps authority thread sleeps an hour; recorder removed |
| S-7 | В-270 | review: authority thread not behind a trait, seam untested; code removed |
| S-8 | В-270 | review: sidecar book/snapshot u alignment cannot match; verify removed |
| S-9 | В-270 | review: sidecar blocks a tokio worker on HTTP; code removed |
| S-10 | В-270 | review: seven steps marked done without their numbers; lob plan gone |
| S-11 | В-270 | review: pilot 5 min vs plan 2 h and G0 200 levels; lob plan gone |
| S-12 | В-270 | review: six of ten lob subcommands unreachable; lob CLI removed (critic: method card) |
| S-15 | В-270 | bincode advisory muted by name; arrives via hftbacktest@0.9.4, absent from Cargo.lock now |
| S-16 | В-270 | review: pool «middle third» vs top ten, tokenized stocks; lob pick removed |
| S-17 | В-270 | review: ticks incomparable between instruments; lob plan; AGENTS says bps |
| S-18 | В-270 | review: full profile cross unfeasible, marginals + one cross; lob plan |
| S-19 | В-270 | review: «which profiles earn» is a search by construction; lob plan |
| S-20 | В-270 | review: fill and net_fill columns before gates; lob plan |
| S-21 | В-270 | review: disk budget and GC gates measured on one symbol; lob plan |
| S-22 | В-270 | review: test 3 flags trades beyond top-50 coverage wrongly; verify removed |
| S-23 | В-270 | review: distance grid buckets not observable on pool coins; lob plan |
| S-24 | В-270 | measurement: 428 KB per 5 min on BTC, H5 under-estimated; recorder removed |
| S-25 | В-270 | review: minimum lot vs $5 minNotional drops 8 of 10 coins; lob plan |
| S-26 | В-270 | review: test 3 wording catches legal empty-tick trades; verify removed |
| S-27 | В-270 | pilot two hours as planned (closes В-11 of the review); lob pilot removed |
| S-28 | В-270 | review: HTTP timeout 10 s kept, fixtures, nightly fuzz; code removed |
| S-29 | В-270 | two-stage preregistration of lob task 01 (pilot, pool, markout); lob code removed |
| S-30 | В-270 | dynamic H3 density threshold from a lob pilot; lob code removed |
| S-31 | В-270 | the «now» window of lob profiles/shortlist; lob code removed |
| S-32 | В-270 | disk budget of lob recording sessions; recorder removed |
| S-33 | В-270 | lob pilot scored tail 30 min; pilot code removed |
| S-35 | В-270 | pool of ten by turnover, depth only a check; lob pick removed |
| S-36 | В-270 | level birth hour axis for always-on lob records; lob code removed |
| S-38 | В-270 | 30 min / 1 h / 12 h checkpoints of the always-on lob dashboard; removed |
| S-40 | В-270 | add instruments to a running lob record without restart; recorder removed |
| S-41 | В-270 | stop the lob collector by a file <root>/stop; collector removed |
| S-42 | В-270 | touches as a third lob record type, practitioner wall features; lob removed |
| S-43 | В-270 | touch markout base and front-run bucket, lob review fix; lob removed |
| S-44 | В-270 | preregistration of touch axes and bounce trade; wall bounce, lob removed |
| S-45 | В-270 | front-run measured one second before touch; lob code removed |
| S-46 | В-270 | eat-through trade and moved-wall measurement; wall trade, lob removed |
| S-48 | В-270 | binlog format v3 groups and dead fields; src/binlog removed |
| S-49 | В-270 | format v3 frozen, ev table and zstd levels rejected; binlog removed |
| S-50 | В-270 | pool size parameter --top of lob pick; lob code removed |
| S-53 | В-270 | RPI trade flag in the Bybit binlog format; bybit recorder removed |
| S-55 | В-270 | RPI volume kept out of the wall tracker; lob replay removed |
| S-56 | В-270 | verify threshold 0.1 %, integrity exactly zero; verify removed |
| S-57 | В-270 | disk and depth by hand, no watchdogs in the Bybit recorder; recorder removed |
| S-59 | В-270 | verify reads the loss log by meaning; verify removed |
| S-94 | В-270 | midnight carry of the open circle in lob bounce-grid; code removed (critic read: correct) |
| S-118 | В-270 | Bybit archive Jan–Jul to the Storage Box; Bybit lob archive import removed |
| S-176 | В-270 | fix test-3 violating data, do not exclude (superseded by S-177/179/181); verify removed |
| S-177 | В-270 | test 3 as a corruption gate on minute/hour windows; verify removed |
| S-179 | В-270 | «price not in the book» a number only, not a day reject; verify removed |
| S-181 | В-270 | TK-044 gate rejects only bad minutes and hours; verify removed |
| S-183 | В-270 | backtest ×4 faster, Jan+Feb reference; lob backtest removed |
| S-188 | В-270 | hftbacktest fork allowed; vendored hftbacktest removed |

### В-102 — calc server not ours; launch form moved to archive — 24 cards

| id | by | reason |
|---|---|---|
| В-4 | В-102 | simple backtest launch form, periods and hypotheses; form moved to archive |
| В-5 | В-102 | launch form content: periods, hypotheses, titrated axes, fixed stack |
| В-6 | В-102 | launch form rules: no AI after the count, form not the only entry |
| В-7 | В-102 | launch form lives on the count server (calc); calc no longer ours |
| В-9 | В-102 | launch form mockup v6 tabs Runs / Chronicle; form gone |
| В-10 | В-102 | hard speed-up of the launch page, event cache, no fonts; page gone |
| В-11 | В-102 | launch tab cells and rings by what the form can count; form gone |
| В-17 | В-102 | RAM vs HDD experiments on calc; calc dropped |
| В-18 | В-102 | optimise calc disk and RAM; calc dropped |
| В-19 | В-102 | calc research continues until the wave; calc dropped |
| В-25 | В-102 | Hypotheses tab in plain words on the launch panel; panel gone |
| В-26 | В-102 | Hypotheses tab as a status funnel (G-004); panel gone |
| В-34 | В-102 | calc: count takes 15 cores with reserve 3; calc dropped |
| В-40 | В-102 | calc: builds and gates on the 16th core; calc dropped |
| В-46 | В-102 | delete finished-run outputs on calc if the Judge agrees; calc dropped |
| В-52 | В-102 | calc job time limit extended if the job is alive; calc dropped |
| S-136 | В-102 | old per-cell scheduler p07-sched deprecated and forbidden; calc pipeline gone |
| S-160 | В-102 | count only on the Steam Deck, VPS not for counts; Deck and calc dropped (В-104) |
| S-161 | В-102 | deliver days to the Deck by disk fetch not sshfs; Deck dropped (В-104) |
| S-162 | В-102 | days into Deck RAM tmpfs; Deck dropped (В-104) |
| S-163 | В-102 | stop collector, data only on the box, trial count on two VPS; hosts replaced |
| S-165 | В-102 | dedicated count server Xeon D-1540 Düsseldorf (= calc); calc dropped |
| S-184 | В-102 | second disk of the count server for the count; calc dropped |
| S-221 | В-102 | warm-run orchestration language Python; lob run --cells gone |

### В-279 — Orca runtime, bb team and plugin gone — 26 cards

| id | by | reason |
|---|---|---|
| В-16 | В-279 | plugin role-play-vibing no longer released; plugin set off under Orca |
| В-59 | В-279 | update plugin 2.0.6→2.0.11 with /rpv-update; plugin off |
| В-64 | В-279 | commit of six .claude/roles charters; no .claude/roles in the tree |
| В-89 | В-279 | update plugin to 2.0.20; plugin off |
| S-39 | В-279 | context saving: review by task size, clear at ticket boundary; bb regime gone |
| S-132 | В-279 | Engineer sub-role «production efficiency»; roles gone |
| S-138 | В-279 | team of two long roles CEO+Judge, others fresh CLI sessions; bb team gone |
| S-139 | В-279 | role models and overspend protection (budget_usd); bb dispatcher gone |
| S-156 | В-279 | team upgrade after the harness article: contract, self-check; bb roles gone |
| S-164 | В-279 | team v2 after the role-system audit, effort by task; bb roles gone |
| S-173 | В-279 | no money limit per ticket in alpha and the plugin; plugin gone, S-149 stays |
| S-180 | В-279 | event bus as a transport junction; bus replaced by Orca native agents |
| S-191 | В-279 | CEO may not dismiss the Judge; CEO/Judge roles gone |
| S-192 | В-279 | all signals only via the bus with queues; bus gone |
| S-193 | В-279 | plugin: no main protection, no external alarm channel; plugin gone |
| S-194 | В-279 | single source of team mechanics = plugin main on GitHub; plugin gone |
| S-195 | В-279 | task logistics without AI via the bus; bus gone |
| S-203 | В-279 | two main things: Chronicle and plugin; release 1.8.3; plugin gone |
| S-204 | В-279 | daily observations wait to the end, watchdog does not wake them; bb watchdog gone |
| S-205 | В-279 | no second background CEO; triage off; CEO role gone |
| S-206 | В-279 | team autonomy after tasks are set; CEO-centred team gone |
| S-207 | В-279 | plugin: checkpoints not a freeze; plugin gone |
| S-209 | В-279 | plugin: final honest critic, then close development; plugin gone |
| S-212 | В-279 | status = fact: watchdog fixes and wait_for form; watchdog gone |
| S-229 | В-279 | bb session review: event-bus, Judge tickets, calc cores, fast-path rule; runtime gone |
| S-230 | В-279 | plugin subtraction and the 13.10 regime, roles as butterflies; plugin gone |

### В-82 — smart-money removed from alpha — 11 cards

| id | by | reason |
|---|---|---|
| В-61 | В-82 | verify the Sancho strategy on Binance 1 m data; smart-money removed |
| В-65 | В-82 | Sancho verification layers 3–4; smart-money removed |
| В-66 | В-82 | add bp axes to the Sancho check, big plan; smart-money removed |
| В-67 | В-82 | plan Sancho + bp approved; smart-money removed |
| В-69 | В-82 | breakeven also as scenario cancel (G-019 detail); smart-money removed |
| В-70 | В-82 | find reasons for minus trades in Sancho + bp; smart-money removed |
| В-72 | В-82 | split Sancho/bp results by timeframe and side; smart-money removed |
| В-73 | В-82 | speed up the Sancho count before D2b; smart-money removed |
| В-75 | В-82 | analyse bottlenecks of TK-461/464/453; smart-money removed |
| В-80 | В-82 | find the «core» of coins that pay for Sancho/bp/S; smart-money removed |
| В-81 | В-82 | 2026 closed as holdout for smart-money configs; smart-money removed |

### В-108 — pumps closed and deleted — 6 cards

| id | by | reason |
|---|---|---|
| В-57 | В-108 | definition of a pump, trend ≥ 1.5 h; pumps closed and deleted |
| В-58 | В-108 | goal of pump research: now-or-not prediction; pumps closed and deleted |
| В-94 | В-108 | download 1 m candles and funding for pumps; pumps closed and deleted |
| В-95 | В-108 | download via Sofia in 10 GB batches for pumps; pumps closed and deleted |
| В-96 | В-108 | first pump task on Binance 1 m, funding, OI; pumps closed and deleted |
| В-97 | В-108 | pump count on an ultra-fast algorithm; pumps closed and deleted |

### В-103 — builds on srv and Sofia — 2 cards

| id | by | reason |
|---|---|---|
| S-54 | В-103 | old server 13.140.29.171 not touched, build path closed; В-103 builds on Sofia again |
| S-223 | В-103 | builds and tests on the count server; В-103 builds on srv and Sofia |

### В-135 — Storage Box in use again — 2 cards

| id | by | reason |
|---|---|---|
| В-44 | В-135 | Storage Box closed, no copies; В-135 saves closed days there again |
| S-174 | В-135 | Storage Box reversed by В-135; pool age filter ≥ 30 days = wall pool (В-171, fell with В-56); no stocks/ETF, replaced by В-175 |

### В-104 — Steam Deck dropped — 1 cards

| id | by | reason |
|---|---|---|
| S-119 | В-104 | night run on the Steam Deck off; Deck dropped (В-104) |

### В-132 — datasets deleted incl. Storage Box — 1 cards

| id | by | reason |
|---|---|---|
| S-152 | В-132 | all data to the Storage Box, dedupe, restart collector; datasets deleted (В-132) |

### В-175 — TradFi removed from the P-42 universe — 1 cards

| id | by | reason |
|---|---|---|
| В-93 | В-175 | 1 m candles of all TradFi on three exchanges; TradFi removed (В-175) |

### В-184 — speedups never skip ticks — 1 cards

| id | by | reason |
|---|---|---|
| S-102 | В-184 | count only setups from cached snapshots; В-184 later: speedups never skip ticks |

### В-238 — position $1,500 = $500 × 3 — 1 cards

| id | by | reason |
|---|---|---|
| S-89 | В-238 | position $500 full, deposit $2,500, no leverage; replaced by $1,500 = $500 × 3 |

### S-157 — direct replacer named in the body — 1 cards

| id | by | reason |
|---|---|---|
| S-150 | S-157 | Jan–Jun not counted; S-157 cancels it («Отменяет В-150») |

### В-280 — one handoff threshold 265 k — 1 cards

| id | by | reason |
|---|---|---|
| В-2 | В-280 | clear the CEO session at 400 k tokens; thresholds now В-280 (265 k) |

### Held — 8 of the 245 rows not flipped

| id | class now | why not flipped |
|---|---|---|
| В-23 | RULE-partial | the principle stands (RULEBOOK §3 search line); the П-14 wall protocol it was written for is gone |
| В-3 | FACT-partial | В-134 lifts В-3 only «для этой страницы»; alert-only line stands |
| В-33 | FACT | parked method «baskets of coins with stable metrics», not a wall decision; waits for the owner |
| S-88 | RULE-partial | pre-live protections list (worst-case lot, exposure cap, kill switch, exchange stop, stress test) stands; coin list wall-era |
| S-90 | RULE-partial | no cap on the NUMBER of positions; the dollar exposure cap «when the number is named» still open; pairs with S-88 |
| В-155 | FACT-partial | permanent collection ordered; stopped 09.12 by owner word in AGENTS.md, no decision card, nothing to list in supersedes |
| В-159 | FACT-partial | handoff 245 k replaced (В-161); guard 265 k reappears as the one threshold in В-280, so numbers moved, not gone |
| S-51 | FACT-partial | Bybit streams priceLimit/allLiquidation refused for the collector; В-260 reopens liquidations as a hypothesis (Binance), stream refusal untouched |

Held back earlier by TK-1008 and unchanged: В-231 (conditions unmet), В-259 (levers wait for forward months), В-264 (the deferred re-check of P-42 verdicts is open), В-262 (waits for ≥ 60 forward skipped signals), В-266 (execution on srv unverified).

## 4. The two open conflicts and the one found here

**В-32 — PGO build (tree vs card): owner decision pending.**
- Card side: В-32 (16.10.2026), owner «А ну давай с пго хули там»; rule «каждая новая сборка alpha перед боевым счётом — PGO-сборка (профиль на настоящих данных), гейт «байт в байт» против не-PGO; боевой счёт на сборке без PGO не запускать». В-100 (07.11.2026): «гейт «байт в байт» и PGO (В-32) в силе».
- File side: `tools/build-release.sh` line 8: «PGO-сборки здесь нет: обычный release (профиль в манифесте = то, что собрано)» — written 10.10.2026 (commit 838d5eb3e, TK-145), six days BEFORE В-32; last touched 24.11 (98a35655f); the script still copies `target/release/lob`, a binary В-270 removed — the whole script is stale.
- Later: the owner's cards (16.10, 07.11) are later than the file line (10.10); no card after 07.11 repeats or drops PGO. Practice after that is mixed, measured: TK-706 (25.11) built the PGO binary `alpha-tk706pgo-plain.06367f45` (m3) and TK-760 (29.11) still cites it for TK-741; TK-738 (28.11) gated a plain binary against m3 and wrote «результат от PGO не зависит, скорость не меряли»; `tools/turbo/build-pgo.sh` exists (12.11).
- Verdict: no later card settles it → **owner decision pending**: «PGO обязателен для каждой боевой сборки (В-32) — остаётся или снимается?» If it stays, the file and the plain builds are wrong; if it goes, a new card supersedes В-32 (and В-100 in part).

**S-200 — Haiku effort (tree vs card): owner decision pending.**
- Card side: S-200 (08.10.2026), owner «Хайку ставь на экстра хай»: Haiku 5.5 everywhere on xhigh, «экономия усилием на Haiku не делается» (табло, помощник чтения, сортировщик сигналов, разбор упавших заданий).
- File side: `.claude/agents/light.md` (11.12, TK-1005): `effort: high`, «Haiku 5.5 high (owner rules)»; `.claude/skills/poteto-mode/references/orca-runtime.md` line 16 the same. History: commit 31670748b (12.11.2026, pstack) writes «Роли назначил владелец 12.11 … мелкие правки — Haiku 5.5 high» — an agent's text, the owner's literal words are not quoted; TK-1005 repeats «owner 11.12 lines unchanged … trivial Haiku 5.5 high». The memory digest (line 27) names no Haiku.
- Later: the files (12.11, 11.12) are later than S-200 but are no owner quote and no decision card; S-200 is the only verbatim owner word on Haiku effort.
- Verdict: **owner decision pending**: «Haiku на xhigh (твоё слово 08.10) или на high (как в light.md)?». Until then the file is not the truth and the card is not proven current.

**C18 — page leverage 3 vs 5 (found here, not in the critic's record): owner decision pending.**
- В-238 (01.12): position $1,500 = margin $500 × 3; $ on the position, % of $500. В-255 (04.12), owner «2.5 раскатывай на плече 5…»: «Leverage of the page money: 5 (2 500 $ position on 500 $ margin)»; its «Заменяет» names only the 4 % stop of В-254, not В-238.
- The later card does not say it replaces the earlier, so by the RULEBOOK line both stay and both are printed; entered in RULEBOOK §0 as C18. Question: «Деньги на страницах — плечо 3 ($1 500) или 5 ($2 500)?»

## 5. Standing rules found in bodies and placed

| rule | card | placed in |
|---|---|---|
| Before any live contour: real position size with real fills under no deadline; lot from the worst case; cap on total exposure (the dollar number is his, not named); emergency switch; exchange stop; wick-history coins out; stress test on the 10–11.10.2025 crash; no cap on the number of positions | S-88, S-90, S-93 | RULEBOOK §3 (new line) |
| No hit on a wide fraction → narrow it first; reject only when the narrow one shows no plateau either | В-23 | RULEBOOK §3 search-mode line |
| Forward check = the same frozen engine and cells on the days after the freeze, run on his word, not by the calendar | В-185 | RULEBOOK §3 (new line) |
| A change of the headline reading after a count is his word, written as a deviation | В-157 | RULEBOOK §3 (same line) |
| (conflict, not a rule) page leverage 3 vs 5 | В-238, В-255 | RULEBOOK §0 C18 |

Digest (`MEMORY.md`): none added — it is loaded whole every session and these are research-procedure lines.
Looked at and not placed: S-13 (a self-hosted runner on a public repo only with approval of outsider runs — `live.yml` is gone, В-270); В-107 / В-114 / В-115 («схождения не нужно проверять», «плотности не нужны никогда» — arbitrage only, arb is off; they must not be read for P-42, where В-272 says the data must see the object); S-139 («бюджет — стоп-линия, а не норма») — covered by digest line 20 and В-279; S-229 items (3), (11) (wait on the exit code; no silent fall-back to an old binary) — covered by digest line 25 and the bb runtime is gone; В-140 (limits fixed fully, no partial cure) — G-022, on hold.

## 6. Side findings (no action taken)

- В-162 keeps the template placeholders in its «Слово владельца» / «Суть» headers (`(дословно, по-русски; …)`, `(одно-два предложения …)`); the rule text after them is intact. A card defect, not edited (owner card).
- `deny.toml` still carries the `hftbacktest` / `bincode` advisory ignores although `Cargo.lock` has neither crate — stale file outside this task.
- В-107 says «закономерности механические, проверять не нужно»: true for arbitrage only; the RULEBOOK verdict rules apply to P-42.

## Algorithm and weak points

Algorithm: variants — (a) read every character of 574 KB of card text; (b) read the owner words and the decision of every card, whole cards where short, then a keyword scan over the tails and targeted full reads; (c) trust the audit and the critic's 27-card sample; measurement — a script printing body excerpts per audit class, targeted full reads of about 70 named cards, keyword scans (245 flip rows full text; 217 fact / rule / strategy tails), tree checks (`tools/launch` absent, COMMANDS.md archive note, `Cargo.lock`, `deny.toml`, `build-release.sh` history, `light.md`); chosen — (b) because the decision of a card sits in its first lines and the tails are rationale; the keyword scan covers the rule-like phrases a long tail can hide.

Weak points:
- The tails of ~270 long cards (rationale paragraphs) were read only through the keyword scan; a standing rule worded without a trigger word can still hide there. The critic's own sample (27 + 13 + 12 cards) was not repeated.
- A flip rests on «the card's object is gone or the replacing card contradicts it». For the implicit groups (calc, team) the replacer does not name each card; it lists 24–103 ids in `supersedes:`, so the kb site shows В-56 as «replaces» 103 cards although the owner order names walls only. The reasons in the log carry the actual basis.
- 24 replacers differ from the audit's groups; the choice is a judgment, a wrong replacer is a one-line edit.
- The 14 P-42 strategy cards (В-192 … В-262) were not checked against the engine keys; В-266 execution on srv was not checked.
- S-88 / S-90 «stand in part» is my reading; the owner may call them dead with the walls. The RULEBOOK line is one line.
- В-155 stays `done` because the owner's 09.12 stop has no decision card; a new card (coordinator's call) would let it flip.

