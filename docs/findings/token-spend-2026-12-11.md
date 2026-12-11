# Where the Claude tokens of alpha go — 7 days to 11.12.2026 (measured, with 9 levers)

Owner (11.12): «ну и сразу сходу посмотрим как снизить расход токенов». Tool: `python -X utf8 tools/token-split.py 168` (new, one pass, streams files; `tools/token-usage.py` kept).
Window: 168 h back from 11.12 18:00 UTC (04.12 and 11.12 are partial days). Source: `~/.claude/projects/*alpha*` (401 files, 397 sessions, 24 530 turns) + thread titles from `~/.bb/bb.db`.

## Algorithm
- Variants: (a) bb CLI roles as in `token-usage.py` — bb is gone, 80 % fell into «thr-other»; (b) role from `bb.db` thread title (исп/пров/крит/чит), helper = subagent file inside a thread dir; (c) first-message regex — fallback only.
- Measurement: unit = effective tokens (input ×1, cache write ×1,25, cache read ×0,1, output ×5) × model weight (Opus 1, Sonnet 0,6, Haiku 0,2, **Fable 1,0 = assumption**). Effort, thinking tokens, cache TTL come from the transcript itself (measured).
- Chosen (b): the only one that splits executor / critic / verifier / helper with certainty. Tool-result and content tokens = chars / 3 (estimate).

## 1. Total and kind (measured)
Total **516,1 M** effective tokens in 7 days (≈ 74 M a day, 111 M on the 09.12 peak). Raw: cache read 3 912 M, cache write 73,8 M, output 24,75 M, fresh input 0,05 M.
| kind | share of effective | what it is |
|---|---|---|
| cache read | 64,7 % | the whole context re-read on every turn (98,5 % of raw tokens) |
| output | 19,9 % | thinking 8,05 + tool-call inputs 10,98 + prose 0,92 (of which text between tool calls 0,05) |
| cache write | 15,3 % | new context; 1 h-TTL writes would cost +9,2 % more at ×2,0 (not in the base) |

## 2. By role, model, effort (measured; share of 516,1 M)
| role | M | % | turns | ctx/turn | out/turn | model · effort of the money |
|---|---|---|---|---|---|---|
| executor (исп) | 261,4 | 50,6 | 13 255 | 149 k | 968 | Opus high 201,9 · Sonnet xhigh 55,0 · Sonnet high 4,5 |
| executor-helper (Agent inside an исп thread) | 72,2 | 14,0 | 3 270 | 251 k | 1 493 | Sonnet xhigh 60,9 · medium 10,9 |
| coordinator | 93,5 | 18,1 | 3 869 | 188 k | 583 | Opus high 79,0 · Fable high 14,5 |
| critic (крит) | 61,6 | 11,9 | 2 299 | 138 k | 1 384 | Fable high 34,9 · Opus high 25,2 |
| verifier (пров) | 19,7 | 3,8 | 1 296 | 83 k | 660 | Opus medium 9,9 · high 9,4 |
| readers, light, web, critic-helper, orca | 7,7 | 1,5 | | | | |
By model: Opus 63,9 % · Sonnet 26,5 % · Fable 9,7 % (weight assumed) · Haiku 0. By effort: high 72,1 % · xhigh 22,7 % · medium 5,2 %.
Per kind inside a role (cr / cw / out %): coordinator 77/11/12 · executor 65/14/21 · helper 67/12/20 · critic 50/24/26 · verifier 53/26/22.
Per day (M, UTC): 04.12 3,8 (partial) · 05.12 71,8 · 06.12 68,9 · 07.12 77,3 · 08.12 73,8 · 09.12 111,1 · 10.12 75,2 · 11.12 34,3 (partial).
Per day coordinator / executors / critic+verifier: 05.12 12,0/43,2/15,0 · 08.12 13,1/54,1/6,5 · 09.12 20,3/72,1/18,7 · 10.12 14,6/49,4/10,9 · 11.12 9,6/3,9/17,4 (executors stopped, Fable critics run).

## 3. Context size (measured) — the main mechanism
| context per turn | <50k | 50–100k | 100–200k | 200–400k | 400k+ |
|---|---|---|---|---|---|
| turns | 1 532 | 5 499 | 10 301 | 6 628 | 570 |
| share of 516,1 M | 3,3 % | 14,4 % | 41,2 % | 36,5 % | 4,5 % |
Turns with ctx ≥ 150 k = 62,4 % of the spend (executor 30,4 · coordinator 13,9 · helper 11,3 · critic 6,3); ≥ 265 k (the existing 260 k watchdog) = **15,2 %**, 2 314 turns (helper 7,3 · coordinator 5,7 · executor 1,9).
The watchdog hook fired 1 577 times (1 124 coordinator, 444 thread, 9 in 3 of 59 subagent files) yet 15 of 18 coordinator, 60 of 177 executor and 16 of 51 helper sessions went past 265 k; peak 927 k.

## 4. What the context consists of (carried cost = chars/3 × (1,25 + 0,1 × turns it stays), measured life)
| content | % of 516,1 M | note |
|---|---|---|
| model's own output, carried + paid: thinking 18,6 · tool-call inputs 24,5 · prose 2,3 | **45,4** | **thinking stays in the context** (n = 2 087 turns, median Δctx/thinking = 1,15) |
| tool results (estimate) | 21,1 | sed 3,7 · cat 3,1 · ssh 3,0 · git 2,8 · Read 2,2 · grep 1,5 |
| fixed prefix: median min-context 37 k tokens in every child, ×(read each turn) | 17,0 | executor 9,3 · coordinator 2,6 · critic 2,3 · verifier 1,3 · helper 1,1 |
| owner text, briefs, hook / queued attachments | 4,7 | brief alone 0,28 (median 540–660 tokens) |
| not explained (chars/3 error, images) | 11,8 | rows sum to 88,2 % |
Context growth check: Σ Δctx 59,8 M tokens = previous output 24,3 M (thinking 10,2 M) + new tool results / text 23,2 M (est) + 12,3 M unexplained.
Tool-call inputs: Bash 7,26 % (5,1 M tokens) + Write 3,16 % + Edit 0,29 % at output price only — exact repeats of a >300-char command 0,2 %, Write over a file already written 0,15 M tokens: real work, not waste.
Fixed prefix, Orca shape (measured chars): system 8,4 k, 23 tool schemas 70 k (claude-artifacts MCP 18,9 k = 27 %), AGENTS.md 7,3 k, skill listing 12,4 k, agent listing 3,5 k.

## 5. Thinking vs visible output (measured, `output_tokens_details.thinking_tokens`)
| role · model · effort | thinking % of output | thinking tok per turn | share of 516,1 M, price + carry |
|---|---|---|---|
| executor Opus high | 34 | 293 | 6,05 |
| executor Sonnet xhigh (Sonnet high: 329 per turn) | 46 | 574 | 2,40 |
| helper Sonnet xhigh (medium: 503 per turn) | 53 | 853 | 3,89 |
| critic Fable high / Opus high | 56 / 46 | 1 022 / 446 | 1,75 / 0,95 |
| coordinator Opus high | 23 | 128 | 1,57 |
All roles: thinking 10,34 M tokens of 24,75 M output (42 %), visible 14,41 M (of it tool-call inputs ≈ 92 %, prose ≈ 8 %); thinking cost 8,05 % at the output price + 10,6 % carried = **18,6 %** of the week.

## 6. The 10 costliest sessions (17,0 % of the week; top 30 = 31,9 %, top 100 of 397 = 63,7 % — spread, no single outlier)
| M | % | who | turns | ctx first→peak (median) k | % cost at ctx ≥ 200 k | what made it costly |
|---|---|---|---|---|---|---|
| 14,8 | 2,9 | helper TK-965 Sonnet xhigh | 351 | 27→927 (619) | 96 | grew 2,6 k tokens a turn, 57 % thinking; tool results only 187 k of 900 k growth |
| 13,0 | 2,5 | coordinator Opus high «продолжай…» | 460 | 36→415 (257) | 77 | 460 turns in one context, 583 out/turn |
| 12,2 | 2,4 | coordinator Fable 261 + Opus 159 turns | 420 | 39→366 (221) | 70 | same; cache write 14 % (highest in the top 10) |
| 8,9 | 1,7 | coordinator «шорт лист задач» | 318 | 37→396 (253) | 78 | same |
| 7,1 / 7,0 | 1,4 / 1,4 | two helpers TK-968 Sonnet xhigh | 252 / 250 | 26→600 (369) / →622 (353) | 90 / 89 | same: 46–51 % thinking |
| 7,0 | 1,4 | coordinator «продолжим» | 296 | 37→318 (184) | 56 | same |
| 6,8 | 1,3 | executor TK-965 Opus high | 261 | 38→359 (192) | 65 | same |
| 6,0 / 4,7 | 1,2 / 0,9 | coordinators «глянь передачу», «продолжим» | 249 / 201 | →315 / →319 | 63 / 58 | same |
Common cause (measured): one thread carried 200–460 turns at 180–620 k; cache read 74–86 % of each. Not huge tool outputs (7 results > 40 k chars = 0,13 %), not repeated verifier rounds, not re-reads (0,21 %).
Critic sessions: 59, mean 1,04 M each (verifier 0,39 M); TK-968 pressure-park alone has at least 4 critic threads of 2,3–3,2 M (≈ 2,1 %).

## 7. Levers (share of 516,1 M; label = measured base / model / guess). Not additive.
| # | lever | measured base | cut | label |
|---|---|---|---|---|
| 1 | context ceiling: handoff at 265 k (the hook exists but is not obeyed, helpers barely reached) | 15,2 % of spend at ≥ 265 k | −9,0 % (handoff 10 k) … −4,9 % (40 k) | model |
| 1b | same at 200 k / at 150 k | 41,0 % at ≥ 200 k; 62,4 % at ≥ 150 k | −19,8 … −10,4 % / −24,9 … −7,1 % | model |
| 2 | executors Opus high → Sonnet xhigh (owner order 11.12, realised next week) | Opus-high executors 9 116 turns 201,9 M = 22,1 k per turn vs Sonnet xhigh 14,8 k at the same 150 k ctx | −12,9 % | model (price 0,6) |
| 3 | critic: one thread per TK (later threads 23 = 6,88 % vs first 27 = 3,94 %); verifier only on risky units (whole role 3,8 %, only 1 repeat) | 6,88 % / 3,8 % | ≤ −6,9 % (−3,4 if half justified) / ≤ −1,9 % at half skipped | measured cap / guess |
| 4 | trim child prefix: unused MCP tool schemas ≈ 5,4 k + skill listing ≈ 3,5 k of 37 k tokens | children prefix 14,1 % | −3,4 % | model |
| 5 | effort Sonnet xhigh → high: thinking per turn −42 % (574 → 329; helper 853 → 503 at medium) | thinking cost of those turns 6,29 % | −2,6 % | model (task mix confounds) |
| 6 | tool-output cap 8 k chars (head / ranges instead of sed / cat of whole files): 20 k cap only −0,5 % | tool results 21,1 %; sed+cat+Read 9,0 % | −4,2 % | model, lossy |
| 7 | batch micro-turns (ctx > 100 k, result < 1,5 k chars, out < 250: 2 264 turns, ssh polls, ls, git status) | 8,8 % of spend | −4,4 % at half | guess |
| 8 | coordinator Opus → Sonnet (quality risk, owner decision) | Opus coordinator 79,0 M | −6,1 % | model (price 0,6) |
| 9 | thinking blocks of old turns dropped from context (keep last only) | carried thinking 10,6 % | ≤ −10,6 % | guess (client setting, cache effect untested) |
Stack of 2 + 1b(200 k, 40 k handoff) + 4 + 5 ≈ −27 % (model, overlap ignored). Top three by size: 1b, 2, 3.
Measured as NOT levers: chatter (prose 0,92 %, between tool calls 0,05 % — cut to zero already), brief size 0,28 %, cache-miss restarts at 1 h TTL 1,8 % (48 turns), a 5 min TTL would add +45 % (1 133 gaps > 5 min turn cache reads into rewrites) against a 9,2 % write saving — keep 1 h.

## Weak points
- Weights are API price ratios from `token-usage.py`; Fable 1,0 is a guess (Fable = 9,7 % of the base). If the plan limit counts tokens differently (cache reads free), 98,5 % of raw tokens vanish and the ranking turns to thinking + tool-call output + cache write.
- This week is the bb regime (Opus executors); only 11.12 is Sonnet / Fable / Orca. Lever 2 and the Fable critic cost (31,5 k per turn vs Opus 22,8 k at equal weight) need next week's rerun.
- Handoff simulation = uniform ceiling per session, no quality loss, H unknown (10–40 k); the range is wide on purpose. Critic spend ≠ waste: whether later rounds found defects is not measured.
- Content shares use chars/3 (88 % coverage); per-turn `output_style` reminder (157 chars × 20 k turns, est 1,3 %) may not persist; effort ratio is confounded by task mix (Sonnet high = 423 turns).
- Thread role = title prefix in `bb.db`; helper = subagent file inside a thread dir. One project, one week.

## Next
Rerun `python -X utf8 tools/token-split.py 168` after the 11.12 changes; test lever 1 on helpers first (largest measured: 7,3 % at ≥ 265 k, no hook coverage).

## Critic corrections (11.12, record `docs/research/reviews/tk1006-critic-2026-12-11.md`)

The total 516,1 M reproduces, no double counting of subagent transcripts. Cache writes are 100 % 1-hour (base with 1 h write price 563,5 M). Corrected levers (model, on the replay assumption): handoff at 265k −3…−7 %, at 200k −8…−17 %; executors Opus → Sonnet −12,6 % (done 11.12); «one critic per task» = 0 until counted. Owner decision 11.12: handoff at 265k (В-280); verifier and critic Opus 5.5 high, Fable only on request (В-281).
