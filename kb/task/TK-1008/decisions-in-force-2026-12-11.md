# Owner decisions in force — 11.12.2026

Question (owner 11.12): «а мы все правила сводим? … или еще какие то». Task: which of the 477 decision cards (`kb/decision/`: 248 В-N, 229 S-N) still stand, and which standing rules are not in the TK-1006 rule system (`docs/findings/rules-audit-2026-12-11.md`). Plan only: no card was edited.
**12.12 correction (TK-1008, critic `docs/research/reviews/tk1008-critic-2026-12-12.md`, fixes B-1 … B-7); where it differs from the numbers below, this block wins:**
- 8 cards the first pass marked superseded stand: S-116, В-39, В-48, В-20, В-21, S-228 are standing rules (now rows of section 1); В-32 (PGO) and S-200 (Haiku effort) are tree-vs-card conflicts, not superseded (section 6). Superseded: 266 → 258.
- Conduct rules: 74 → 82. Real gaps: 10 + В-20 / В-21 = 12; В-101, S-182 are in AGENTS.md (not gaps); В-232 is a stale number (AGENTS says 23 GB; `tools/vps-sweep.sh` refuses at free < MINFREE 10 + PEAK 2 = 12 GB).
- No bulk status flip. Done by re-reading each card: 19 `open` → `done` (В-190 … В-197, В-232 … В-239, В-246 … В-248), 4 `running` → `done` (В-263, В-267, В-268, В-269), 2 `done` → `superseded` (S-37 by S-68, S-68 by В-168). Held back with reasons: В-231 (its two conditions are not met; conflict C2), В-259 (levers still wait for forward months), В-264 (the deferred re-check of all P-42 verdicts is open), В-262, В-266 (unverified). The other 245 `done` → `superseded` rows are NOT flipped: card by card only, method and statistics cards first (S-12, S-60, S-83, S-94, S-117, S-176, S-197, S-229 at minimum). Partial supersessions got a caveat line: В-233 ← В-234, В-234 ← В-236, В-239 ← В-269, В-268 ← В-271; В-3 is only partly lifted by В-134 («для этой страницы снимает В-3»), so it is not superseded.

Window: all 477 cards, 11.09 → 11.12.2026 (no shorter window). Measured = counted by script over `kb/decision/*.md`; the class of each card is a judgment from its title, the «Rule/Суть» body for ≈ 125 cards, and the state of the tree on 11.12 (what exists in `src/`, `tools/`, `.claude/`).

## Answer

- **74 cards are standing conduct rules; 61 mapped to an audit row, 13 were not in the rule system at the first pass (rows with a «home»). 12.12 (TK-1013): all 13 sit in their one home (В-20 / В-21 added by the critic: 15 rows) — section 7; none is missing.** Of the 13: 3 live in AGENTS.md (В-101, В-232, S-182: placed, not gaps); 10 had no home (В-154, В-162, В-168, В-184, В-193, В-258, В-259, В-267, S-82, S-222), now in the digest or RULEBOOK.
- **14 cards are P-42 strategy rules** (level freshness, pivots, base freeze); their home is the P-42 protocol in the Chronicle, not the conduct rules — table 2.
- **266 of 477 cards are superseded** (11 already marked, **255 still `done`**): most are the Sept–Oct wall / density / calc / team era (table 4).
- **123 cards are one-off facts that stand** (done tasks; 30 arbitrage + 20 collector cards dormant: arb off, collectors stopped 09.12).
- **Status fixes: 20 `open` + 6 `running` → `done`; 255 `done` → `superseded`** (section 5). Cards that do not say they are replaced but conflict with a later card or the tree: section 6.

## Classes and counts (measured)

| class | n | note |
|---|---|---|
| IN-FORCE-RULE (conduct) | 74 | 61 map to an audit row, 13 were GAP — all placed (12.12) |
| IN-FORCE-RULE (P-42 strategy) | 14 | not conduct rules; home = P-42 protocol |
| IN-FORCE-FACT | 123 | 30 arbitrage + 20 collector dormant; 7 with a partial supersession noted |
| SUPERSEDED (full) | 266 | 11 status `superseded`, 255 status `done` |
| STATUS-WRONG (overlay) | 281 | 20 open → done, 6 running → done, 255 done → superseded; `В-262` stays running, `В-266` unverified |
| total | 477 | 248 В-N + 229 S-N, all classed |

Status field now: 437 done · 20 open · 8 running · 11 superseded · 1 dropped (`kb.py list`). `В-265` dropped is right.
A card with a partial supersession keeps its class (RULE / FACT) and a note; only a full replacement is SUPERSEDED. Definitions: FACT = a one-off decision about one task, done, nothing later contradicts it; SUPERSEDED = replaced by a later card, or its object (tool, host, direction, code) no longer exists on 11.12.

## 1. IN-FORCE-RULE — conduct rules (id | rule | card date | audit row)

`GAP` = no audit row at the first pass; 12.12 (TK-1013): every GAP row now names its home (rows below). A note after «·» is a stale part or a conflict.

| id | rule | date | audit row |
|---|---|---|---|
| В-47 | Spot fee at the owner's account rate: taker 7.5, maker 6.25 bps | 2026-10-20 | M09 · spot part only; futures numbers = В-269; spot rates left unchecked in the audit |
| В-53 | Owner does not decide research forks or method numbers; coordinator + critic do | 2026-10-22 | O18 · roles CEO / Judge in the text = coordinator / critic now |
| В-71 | Binance P&L uses the Bybit account fee schedule | 2026-10-30 | M09 · extended to all Binance work by В-269 |
| В-76 | One modular system, not two runtimes; no standalone sim copies | 2026-10-30 | P12 |
| В-77 | Result per coin (which coins are in plus), never one summary over all coins | 2026-10-31 | E16 |
| В-78 | Show results by year, month, coin and side | 2026-10-31 | E16 · M01 keeps the monthly table; the yearly total is no benchmark (M07) |
| В-101 | VPS Sofia may join the П-40 G0 check; otherwise no runs there | 2026-11-08 | home AGENTS.md Machines («except В-101»); placed, not a gap |
| В-102 | calc 89.163.242.211 is not ours; never rely on it | 2026-11-08 | P38 |
| В-103 | cargo builds on srv and Sofia; never on the owner's PC | 2026-11-08 | P37 |
| В-104 | Steam Deck: do not switch on, do not rely on | 2026-11-08 | P38 · audit P16 calls the Deck overflow obsolete; this ban stays in AGENTS |
| В-147 | Executors do not wait for rare events; long measures = background unit | 2026-11-12 | P03 · the build-place part was replaced by В-100 → В-103 |
| В-151 | Child briefs and reports in English; owner quotes verbatim | 2026-11-12 | P20 · the docs-language part was replaced by В-248 |
| В-154 | Solta and docker services on VPS Sofia are the owner's: do not touch | 2026-11-13 | home digest 30 + hook `sofia-owner-services` (12.12) |
| В-158 | Output through tail/grep/reader; prove a bug before the fix; scripts into tools/ | 2026-11-18 | P05 · partly replaced: 220 k guard threshold → В-159 → В-161 → В-280 |
| В-161 | Handoff goes into the cards, not a new file; 260 k figure is gone | 2026-11-20 | P14 · partly replaced by В-280 (one threshold, 265 k) |
| В-162 | Robot latency is not emulated: count 4 ms (close server) | 2026-11-20 | home RULEBOOK §3 (headline 4 ms) (12.12) |
| В-163 | Owner messages short: result / decision / deadline shift / failure only | 2026-11-20 | O01 · also O02 (no process reports) |
| В-164 | Executor report: short fixed template, no commentary on stages | 2026-11-20 | P20 · card text says ≤ 8 lines; AGENTS and the hook say ≤ 5 lines, ≤ 20 words (stale card) |
| В-165 | P-42 research forks are decided by coordinator and critic, not the owner | 2026-11-20 | O18 |
| В-168 | Execution delay is 4 ms flat; the topic is closed | 2026-11-20 | home RULEBOOK §3, same line as В-162 (12.12) |
| В-169 | Drawdown and перехай are mandatory in every report and variant table | 2026-11-21 | M01 · its «250 $ at leverage 2» part was replaced by В-238 |
| В-179 | Analysis and measurement results live in the DB, not in md files | 2026-11-23 | P44 |
| В-184 | Engine speedup never skips ticks: every tick stays visible to the strategy | 2026-11-25 | home RULEBOOK §3 (12.12) |
| В-193 | Owner pages: React + shadcn/ui front, dark theme by default | 2026-11-28 | home digest 31 (12.12) |
| В-232 | Sofia disk watchdog cuts a build only when free space < 10 GB | 2026-11-29 | home AGENTS.md Machines, now «12 GB» (MINFREE 10 + PEAK 2); placed, not a gap |
| В-238 | Position $1,500 = margin $500 × 3; $ on position, % of $500 | 2026-12-01 | M05 · headline role replaced by В-274 on 10.12 (TK-1013): $1,500 = $500 × 3 is a row on request; card caveat line added |
| В-239 | P-42 trades on Binance (data and execution) | 2026-12-01 | E37 · its fee line 1.26 / 3.15 bps was replaced by В-269; status «open» |
| В-241 | What practitioners say is a hypothesis, not an axiom | 2026-12-02 | E02 |
| В-243 | Show the p=1 number beside R2 and every P-42 variant | 2026-12-02 | M11 |
| В-247 | Attack every result before the report; a mechanical outcome is no result | 2026-12-02 | E05 · status «open» |
| В-248 | All repository documents in English; owner quotes verbatim in Russian | 2026-12-02 | P21 · status «open»; В-249 / В-250 narrowed its scope |
| В-258 | Keep no copies of data re-downloadable from Binance; derived formats only | 2026-12-06 | home digest 32 (12.12); reconciled with P22: delete with the hook's escape line |
| В-259 | A lever changes the size of a trade the base takes, never which trades | 2026-12-06 | home RULEBOOK §1 (12.12) |
| В-261 | A new rule is checked alone, with each lever, then in combinations | 2026-12-06 | E10 |
| В-263 | Every owner proposal and verdict goes under a critic; stops and small losses by month | 2026-12-07 | E13 · also M02, E11 |
| В-264 | Every verdict sits in the 4 cells TP / FP / TN / FN with its checks | 2026-12-07 | E11 |
| В-267 | An action is compared on the affected setups vs a same-count month-stratified random null | 2026-12-09 | home RULEBOOK §3 and §4 (12.12) |
| В-268 | Goal is smooth monthly growth; a yearly return is never a benchmark | 2026-12-09 | M08 · its ≥ 3 % working bar was replaced by the В-271 ladder |
| В-269 | Default fee for every P&L: Bybit VIP 3, maker 1.4, taker 3.5 bps | 2026-12-10 | M09 |
| В-271 | Benchmark = month % unleveraged ladder 2→3→4→5; next rung only after the current | 2026-12-11 | M08 |
| В-272 | Run only when its data can see the object; a proxy is no first step | 2026-12-11 | E25 · E24 |
| В-274 | Headline = month % unleveraged, whole deposit never cut; leverage a separate row | 2026-12-10 | M08 · reconciled 12.12 (TK-1013): the later word sets the headline; В-238 becomes a row on request (RULEBOOK §5, digest 11) |
| В-275 | Budget from the target → hypothesis → tune; a grid winner is not a setup | 2026-12-10 | E28 · also E24 |
| В-276 | Working frame = communicating vessels; every task starts as a VESSELS row | 2026-12-11 | E24 |
| В-277 | Never agree because the owner said it; numbers first | 2026-12-11 | E01 |
| В-278 | Critical thinking = checking, not distrust; attack every reading | 2026-12-11 | E02 |
| В-279 | Runtime is Orca; children are native agents; token spend super economical | 2026-12-11 | P17 |
| В-280 | Handoff at one threshold, 265 k tokens; never ask the owner for /clear | 2026-12-11 | P14 |
| В-281 | Verifier and critic Opus 5.5 high; turbo-critic Fable 5.2 only on request | 2026-12-11 | P18 |
| S-63 | Fees at the owner's account rates, per leg by order type | 2026-09-18 | M09 · VIP 3 numbers in В-269 |
| S-82 | n ≥ 100 trades is only the «we trade» gate, not an analysis filter | 2026-09-22 | home RULEBOOK §4 (12.12) |
| S-85 | Rules, numbers, statuses by code; the model only for free-text meaning | 2026-09-22 | O29 · audit cites it as «TypeSafe В-85» |
| S-86 | «Просадка» for a drawdown, never «пролив» | 2026-09-23 | O08 |
| S-93 | Dollars in a report only with the position size | 2026-09-23 | M05 |
| S-109 | Look for alpha on the data we have; do not wait | 2026-09-25 | P03 |
| S-120 | Search goal = steady earning; a 15-day flat or drawdown is a bad strategy | 2026-09-27 | M08 · M01 перехай is the measure |
| S-124 | Trial count N for DSR = the variant's lineage, not the whole journal | 2026-09-27 | E12 · also E10 |
| S-129 | A variants config table is a mandatory part of every protocol | 2026-09-27 | E14 · carried by the alpha-research protocol template |
| S-134 | Delete only inside your own folder | 2026-09-27 | P22 |
| S-147 | Builds are never on the owner's machine | 2026-09-28 | P37 |
| S-149 | Do not economize to a stall: token budget never stops the owner's task | 2026-09-28 | O30 · tension with В-279 «super economical» |
| S-153 | Executors on Sonnet 5.5 xhigh | 2026-10-02 | P18 · verifier, critic part replaced by В-281 |
| S-159 | No workarounds instead of a solution (renting servers, hiring): speed up the method | 2026-10-02 | O26 |
| S-170 | Algorithm: compare variants, take the optimal and proven, not the first | 2026-10-03 | P08 |
| S-172 | Data and sim as on the exchange, no simplification for code | 2026-10-03 | E33 |
| S-178 | Pick the count mode (parallelism, reads) before every long run | 2026-10-04 | P08 · P27 |
| S-182 | VPS Sofia only small jobs: builds, file compare; no runs | 2026-10-04 | home AGENTS.md Machines; placed, not a gap |
| S-185 | Backtest speed goal ×10, do not stop | 2026-10-04 | O25 |
| S-196 | Ask the registry before every count or measure | 2026-10-07 | P29 |
| S-199 | ×10 = research throughput, not P&L | 2026-10-08 | O25 · P&L goal softened by В-268 |
| S-208 | «New high in 5 days» is an observation, not a selection condition | 2026-10-08 | M01 · перехай later became a mandatory metric (В-169) |
| S-213 | Never count the same thing twice, least of all many times | 2026-10-09 | P29 |
| S-222 | A refactor cuts code: less code, less reading, fewer tokens | 2026-10-10 | home digest 33 (12.12) |
| S-225 | The Chronicle is the master of plan and fact; documents are showcases | 2026-10-11 | P43 · now a DB (TK-646); P44 |
| S-116 | (1) «not worse than base»: day-difference lower bound ≥ −$X each month; (2) fit on one part, check on the other, both ways; (3) no third month | 2026-09-26 | T06, T22, T29 · added by critic B-1: В-263 replaces none of the three |
| В-39 | Merges by gate, cleanup: no owner; the owner gets money, direction, risk, the irreversible | 2026-10-18 | O18 (with В-53) · added by critic B-2: role names CEO / Judge = coordinator / critic now |
| В-48 | Cleanup of merged branches: no owner | 2026-10-20 | O18 · added by critic B-2, same note |
| В-20 | Speed comparisons only on the production path, real data, not benches | 2026-10-16 | home RULEBOOK §3 (12.12); the form path is gone, the principle stands (owner 16.10 «рантайм только реальный и быстрый») |
| В-21 | Speedups: before / after on the real runtime | 2026-10-16 | home RULEBOOK §3, same line as В-20 (12.12) |
| S-228 | Hypotheses and methods kept apart; methods stay out of the Holm counter | 2026-10-12 | B13 · added by critic B-5: the M-04 part is wall-era, the split rule is general |

## 2. IN-FORCE-RULE — P-42 strategy (not conduct; home = P-42 protocol)

| id | rule | date | status → fix |
|---|---|---|---|
| В-192 | Base short without a time exit | 2026-11-28 | open → done |
| В-194 | No middle levels; a beaten pivot = «закол», scenario cancelled | 2026-11-28 | open → done |
| В-195 | Breakout entry only with trading near the level; «touch in 4 h» is not freshness | 2026-11-28 | open → done |
| В-196 | Level freshness (owner's definition) and закол: 2 levels cancel, a cascade tolerates beats | 2026-11-28 | open → done |
| В-197 | Breakout price = the near pivot; any minute prick kills the level (≤ 0.05 %) | 2026-11-28 | open → done |
| В-233 | fw = continuous trading at the level ≥ 30 min; portfolio pause 3 min, no limit | 2026-11-29 | open → done |
| В-234 | Window from the pivot 30 min … 5 h (fx); return counted to the breakout level | 2026-11-29 | open → done |
| В-236 | Entry window counted from the pivot itself, not from confirmation | 2026-11-30 | open → done |
| В-237 | A beaten pivot never enters a pair: «pivot → breakout → second pivot» is no setup | 2026-11-30 | open → done |
| В-254 | P-42 base = R2 keys + nc24 = 190 000 (frozen) | 2026-12-03 | done |
| В-255 | Base stop 2.5 % per lot; page leverage 5 | 2026-12-04 | done |
| В-256 | Base skips signals 00:00–03:59 GMT+4 | 2026-12-05 | done |
| В-257 | Base skips an overheated coin (n60 ≥ 1.25 × nc24/24) | 2026-12-05 | done |
| В-262 | Forward switch K5N ↔ K0N decided after ≥ 60 forward skipped signals (pending) | 2026-12-07 | running (right: pending) |

The open ones (В-194…197, В-233…237) have every linked task done; whether R2 keys (L-567) still carry each rule was not checked against the engine: **not verified**.

## 3. IN-FORCE-FACT

123 cards: done tasks that stand and are not rules for future work. By block:

- Arbitrage G-021 / П-40 (dormant, arb off): В-86…88, В-90…92, В-99, В-105…116, В-120…130.
- Collectors G-022 (dormant, stopped 09.12): В-133…138, В-140…146, В-148…150, В-152, В-153, В-156, В-166.
- Other В-N facts (56): В-15, В-30, В-42, В-55, В-56, В-60, В-62, В-63, В-74, В-79, В-82…85, В-131, В-132, В-157, В-160, В-167, В-170…178, В-180…183, В-185…191, В-231, В-235, В-240, В-242, В-244…246, В-249…253, В-260, В-265, В-266, В-270, В-273.
- S-N facts (17): S-13…15, S-34, S-52, S-81, S-100, S-154, S-166, S-202, S-214…220.

Facts with a partial supersession (class kept, caveat to add where missing):

- В-148: parts replaced by В-149 (Rust) and В-150 (byte gate).
- В-166: «do not stop collectors» replaced by owner 09.12 stop; the hold stays.
- В-170: part replaced by В-181 and В-183 (Jan–Jun).
- В-240: auditors on Fable 5.2: the model part is replaced by В-281.
- В-249: narrowed by В-250.
- В-273: event-driven is one lever inside the vessels frame (В-276); rewrite asked 3× in coord-handoff.
- S-100: partly replaced by В-260 (liquidations) and the hypothesis bank in the Chronicle DB (TK-970).

## 4. SUPERSEDED — by group (replacing card, reason, ids)

Explicit = the replacing card itself says it cancels the scope; implicit = inferred from the tree or a later practice. «status now» = how many are still `done` (to fix).

| group | by | basis | n | still done | ids |
|---|---|---|---|---|---|
| wall / density research closed | В-56 | explicit | 126 | 126 | В-12…14, В-23, В-24, В-27…29, В-31, В-33, В-35…38, В-41, В-45, В-49…51, S-29…33, S-35, S-36, S-38, S-42…46, S-50, S-53, S-55, S-57, S-58, S-60…62, S-64…67, S-69…80, S-83, S-84, S-87…92, S-94…99, S-101…108, S-110…115, S-117, S-121…123, S-125…128, S-130, S-131, S-133, S-135, S-137, S-140…143, S-145, S-146, S-148, S-150, S-151, S-155, S-157, S-158, S-167…169, S-171, S-175, S-186, S-187, S-189, S-197, S-198, S-201, S-210, S-211, S-224, S-226, S-227, S-229 |
| Bybit lob code audit, recorder and verify (modules removed) | В-270 | explicit (code removed) | 38 | 38 | В-22, S-1…12, S-16…28, S-40, S-41, S-48, S-49, S-56, S-59, S-176, S-177, S-179, S-181, S-183, S-188 |
| calc server / launch form / old count pipeline | В-102 | explicit (calc) + implicit (form: `tools/launch` absent) | 25 | 25 | В-4…7, В-9…11, В-17…19, В-25, В-26, В-34, В-40, В-46, В-52, S-136, S-160…163, S-165, S-184, S-221, S-223 |
| team plugin, CEO / Judge roles, old runtime and token regime | В-279 | implicit | 26 | 26 | В-2, В-16, В-59, В-64, В-89, S-39, S-132, S-138, S-139, S-156, S-164, S-173, S-180, S-191…195, S-203…207, S-209, S-212, S-230 |
| smart-money G-019 removed | В-82 | explicit | 11 | 11 | В-61, В-65…67, В-69, В-70, В-72, В-73, В-75, В-80, В-81 |
| pumps G-017 closed | В-108 | explicit | 6 | 6 | В-57, В-58, В-94…97 |
| Storage Box / compute hosts replaced | В-132 / В-135 / В-103 | implicit | 6 | 6 | В-44, S-54, S-118, S-119, S-152, S-174 |
| latency measured / 20 ms | В-168 | explicit | 2 | 0 | S-37, S-68 (flipped 12.12: S-37 ← S-68 ← В-168) |
| ~~roles CEO / Judge named in an owner-only-money rule~~ | — | critic B-2: В-39, В-48 stand (section 1) | 0 | 0 | — |
| already `superseded` (В-1, 8, 43, 54, 68, 98, 100, 117, 118, 119, 139) | their replacers | explicit, in the card | 11 | 0 | В-1, В-8, В-43, В-54, В-68, В-98, В-100, В-117…119, В-139 |

Single cards (critic 12.12: В-32 and S-116 and S-200 removed — section 1 / section 6; В-3 is only partly lifted, see the correction block):

| id | by | reason |
|---|---|---|
| В-3 | В-134 | owner dashboards now exist: collector health (В-134, В-138), kb site, Chronicle, :8090 pages· 12.12 (TK-1008): В-134 itself says «для этой страницы снимает В-3» — a lift for one page; not flipped, partial |
| В-93 | В-175 | TradFi removed from the P-42 universe and from disk (В-175) |
| В-155 | owner 09.12 | collectors STOPPED (owner 09.12 «коллектор стопаем», AGENTS Now); В-155 ordered permanent collection |
| В-159 | В-280 | guard threshold 265 k / handoff 245 k: overtaken by В-161 and В-280 |
| S-51 | В-260 | liquidations are an ordinary hypothesis again (В-260); `!forceOrder@arr` recorder asked in coord-handoff |
| S-144 | В-263 | wall-era «minus in Aug/Sep not to July»; audit E21 is SITUATIONAL |
| S-190 | В-275 | «do not substitute numbers, enumerate by grid» (R1/R2 wall era); В-275: a grid winner is not a setup |

Group reasons: wall — В-56 «all decisions and works about walls are cancelled», `src/lob` removed (В-270); lob code — `src/lob`, `src/bybit`, `src/binlog`, `src/feed`, vendored hftbacktest removed (В-270); calc — В-102, В-104, В-103; team — В-279 (bb runtime, native agents, Orca), plugin `role-play-vibing` set false (audit), no `.claude/roles` in the tree (measured); smart-money — В-82; pumps — В-108; Storage Box — in use again (В-132, В-135, В-258), Sofia is a build host (В-103).

## 5. Status fixes (to do later; no card edited here)

1. `open` → `done`, DONE 12.12 for 19 (each card re-read; linked tasks done): В-190…197, В-232…239, В-246…248; В-231 stays `open` (its two conditions are not met, conflict C2). The first pass listed 20: Every linked task card is done (measured); В-238 and В-194 have no task link but are applied in all reports / folded into В-195…197.
2. `running` → `done`, DONE 12.12 for 4 (В-263, В-267, В-268, В-269). В-259 stays `running` (levers wait for forward months) and В-264 stays `running` (the deferred re-check of all P-42 verdicts, `docs/plan/p42-plan.md`, is open); the first pass listed 6 as «no execution step left». `В-262` stays `running` (waits for ≥ 60 forward skipped signals). `В-266` (delete data before 28.06.2025) `running`: **unverified** — check on srv before setting `done`.
3. `done` → `superseded`: NOT a bulk flip (critic B-6). Flipped 12.12 after reading: S-37, S-68. The rest only card by card, the explicit groups after reading every S-N card whose title is a method or statistics rule (S-12, S-60, S-83, S-94, S-117, S-176, S-197, S-229 at minimum), the implicit groups (calc, team) one by one. First-pass text: each needs a `supersedes:` entry in the replacing card (`kb.py check` rejects `superseded` without a replacement) — the replacing cards are В-56, В-270, В-102, В-279, В-82, В-108, В-135, В-168, В-165, В-175, В-280, В-260, В-134, В-263, В-275.
4. Partial supersessions without a caveat line yet (status stays, README rule 4): В-169 ← В-238; В-239 ← В-269; В-268 ← В-271; В-273 ← В-276; В-240 ← В-281; В-166 ← owner 09.12; В-161 ← В-280 (has one); В-164 text ≤ 8 lines vs ≤ 5 lines, ≤ 20 words.

## 6. Stale text and conflicts found (rule stands, wording or neighbour does not)

- **В-274 (10.12) vs В-238 (01.12)** — CLOSED 12.12 (TK-1013): В-274 is later and sets the headline (month % of the whole deposit, no leverage); В-238's $1,500 = $500 × 3 is a row on request (RULEBOOK §5, digest 11, caveat line on В-238). The page leverage (В-238 3 vs В-255 5) is closed the same way: no leverage in the headline, page parameter 5 by В-255.
- **В-232 vs AGENTS.md Machines**: AGENTS says the Sofia watchdog cuts builds at free < 23 GB; В-232 sets MINFREE 10 + PEAK 2, so `tools/vps-sweep.sh` refuses at free < 12 GB (10 GB reserve; critic B-7: the first pass said 10). AGENTS.md fixed to «12 GB» on 12.12 (TK-1008).
- **AGENTS.md opening line** «Work in bb follows pstack» is replaced by В-279 (Orca runtime); `Now` still names bb threads in places.
- **Tree vs card (critic B-4): В-32 (PGO) and S-200 (Haiku effort)** — CLOSED 12.12 (TK-1013) by the line «a file is not an owner word»: the card wins. В-32: every new build before a production run is PGO and byte-equal to non-PGO (RULEBOOK §3; `tools/build-release.sh` is older than the card and stale). S-200: `.claude/agents/light.md` set to Haiku xhigh (В-281 names Opus / Fable only; no card after 08.10 names Haiku).
- **S-149 / О30 (do not economise to a stall) vs В-279 (token spend super economical)**: both stand; the digest line 20 holds both, no rule says which wins when they collide.
- **В-258 (keep no raw copies) vs P22** — CLOSED 12.12: В-258 is the owner's word for re-downloadable Binance data; the delete goes with the hook's escape line (digest 32).
- **S-154 / В-154 neighbours** — CLOSED 12.12: the digest line 30 and the hook `sofia-owner-services` hold В-154.

## 7. Gaps — standing rules not in the rule system

| id | rule | where it lives now | proposed home |
|---|---|---|---|
| В-101 | VPS Sofia may join the П-40 G0 check; otherwise no runs there | AGENTS.md Machines | NOT a gap (critic B-7): AGENTS.md is the rule system; keep |
| В-154 | Solta and docker services on VPS Sofia are the owner's: do not touch | nowhere | DONE 12.12: digest line 30 + hook `sofia-owner-services` (`.claude/hooks/alpha_hooks.py`, test in `tools/tests/test_alpha_hooks.py`) |
| В-162 | Robot latency is not emulated: count 4 ms (close server) | code constant only | DONE 12.12: RULEBOOK §3 (headline 4 ms); note the conflict C17 with p45 and В-245 (a side-row curve) |
| В-168 | Execution delay is 4 ms flat; the topic is closed | code constant only | DONE 12.12: same line as В-162 |
| В-184 | Engine speedup never skips ticks: every tick stays visible to the strategy | nowhere | DONE 12.12: RULEBOOK §3 |
| В-193 | Owner pages: React + shadcn/ui front, dark theme by default | nowhere | DONE 12.12: digest line 31 |
| В-232 | Sofia disk watchdog cuts a build only when free space < 12 GB (MINFREE 10 + PEAK 2) | `tools/vps-sweep.sh`; AGENTS says 23 | a stale number, not a gap: AGENTS.md fixed to 12 GB on 12.12 |
| В-258 | Keep no copies of data re-downloadable from Binance; derived formats only | nowhere | DONE 12.12: digest line 32 (the delete hook still wants its escape line) |
| В-259 | A lever changes the size of a trade the base takes, never which trades | VESSELS.md partly | DONE 12.12: RULEBOOK §1 |
| В-267 | An action is compared on the affected setups vs a same-count month-stratified random null | Chronicle prereg texts only | DONE 12.12: RULEBOOK §3 and §4 (guards, «кандидат», «мало сделок») |
| S-82 | n ≥ 100 trades is only the «we trade» gate, not an analysis filter | nowhere | DONE 12.12: RULEBOOK §4 |
| S-182 | VPS Sofia only small jobs: builds, file compare; no runs | AGENTS.md Machines | NOT a gap (critic B-7); keep |
| S-222 | A refactor cuts code: less code, less reading, fewer tokens | nowhere | DONE 12.12: digest line 33 |
| В-20, В-21 | Speed comparisons and speedups only before / after on the real runtime and real data, not benches | nowhere (found by the critic, B-3) | DONE 12.12: RULEBOOK §3 |

12.12 (TK-1013): each home above was re-read (digest 30–33, RULEBOOK §1 / §3 / §4, AGENTS.md Machines, the hook); no rule sits twice (grep over `.claude/`, AGENTS.md and the research files found none in `preferences.md` or the agent files).

## Algorithm and weak points

Algorithm: variants — read every card body (477 cards, 1.6 MB of text, measured) vs titles plus targeted bodies vs front-matter links only; measurement — one pass over `kb.py list` titles, ≈ 125 bodies by script excerpt, explicit supersession extracted by script from the «Supersedes / Заменяет» sections (40 relations), tree and agent-file checks; chosen — titles plus targeted bodies because a card's first line is its decision and the full read is a token cost the brief did not ask for.

Weak points:

- The S-N block (231 cards, Sept–Oct) is classed by topic from titles and ~35 bodies; a verifier should read 20 of the 255 `done` → superseded rows at random before any status is flipped.
- «Superseded by the tree» (implicit) assumes the removed tool has no successor with the same rule; for the launch-form group the basis is only a missing directory.
- Strategy rules (table 2) were not checked against the R2 keys in the engine.
- Audit rows were matched by meaning, not by quoting; a GAP can be a rule that the audit carries under another wording.
- `В-266` execution on srv was not checked (PC session).
