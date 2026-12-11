---
name: alpha-research
description: >
  The research procedure in the alpha project (a bot on Bybit order-book densities): question → protocol before
  the run (approved by the owner) → run strictly by the protocol → report with noise and the number of trials →
  verdict by a rule written in advance → journal. Load before a step that leads to a trading
  conclusion: a new hypothesis, protocol, grid/backtest of variants, comparison of variants, parameter selection,
  reading a result, verdict, loss analysis — even if asked for «быстро одно число» (a quick single number). Not needed for
  speed measurements, infrastructure, data transfers and code edits without a trading conclusion.
---

# Research in alpha

The owner's standing rules for research (in the memory index before 11.12): `references/owner-rules.md` — read it at the start of a task.

A backtest is a measurement, not a result. Research differs from brute-force search in that the question, the data,
the metric and the verdict rule are written **before** the run, and the result is read with the noise and the number of trials.

The basis is the skill [quant-research-skill](https://github.com/Jimmy7892/quant-research-skill) (MIT,
`LICENSE-quant-research-skill`), reworked for the project: its references are in `references/` (English),
the scripts in `scripts/`. The ManifoldBT engine advertising, the request for a star and the position-size calculation were removed
(the size is set by the owner: $500 / account $2500, В-89…В-91).

## Where things are

| what | where |
|---|---|
| research protocol | the Chronicle (DB on srv): `python tools/chron.py protocol new P-<NN>-<topic> "П-<NN>. …"`, sections by the template `templates/protocol.md` — `chron.py psec add P-<NN> --body-file … [--prereg]`; a section written before the run is immutable, an amendment — `--amends` (`docs/research/CHRONICLE.md`) |
| journal (an entry per step, failures included) | the Chronicle: `python tools/chron.py add --kind prereg / result / verdict / amend / freeze … --link <§, commit, report>` (not md) |
| report with a verdict | the task card `kb/task/TK-N.md` + `kb/task/TK-N/<topic>-<YYYY-MM-DD>.md` by `templates/report.md` (`docs/findings/` is frozen, no new files); the verdict and numbers — a Chronicle entry |
| registry (what was tried, with what value, what came out) | the Chronicle: `chron.py list --project П-<NN>` / the site http://5.231.25.224:8091/chron/ |
| idea bank | the hypothesis bank in the Chronicle DB (TK-970): `python tools/chron.py hyp list / add / set`, http://5.231.25.224:8091/chron/h/ (an idea ≠ a protocol) |

## The data contract — the main rule

- **The decision data is August and September (В-115):** the premise «bounce off a wall is alpha» is not
  burned for months (the owner's practice). A change of a variant is accepted if it is better than the base **in August and
  in September, each month separately**, by a protocol with thresholds and a verdict rule written **before
  the run**. Crashes (`e-crash`) — separately, outside the two months.
- **«Burned» — only for fitting:** what was selected on a month (thresholds, shape, set) is not checked on that
  same month without a split — the split (month ↔ month: selection on August, check on
  September, or the other way round; a rolling window by weeks; CPCV `bounce-verdict`) is written in the protocol before
  the run. What is selected goes cross-wise: selection on August → check on September and selection on September →
  check on August; the decision — if it holds both ways. Cross-fitting is for
  what is selected by search; the owner's practitioner rules with parameters set before the run are not
  counted as fitting (В-116: «да, но тут нужно осторожно»).
- **Fresh days (П-01) — an observation, not a check (В-115):** our record **from 24.09**, the nightly run
  (`nightly-grid.sh` → `fresh-days.py`) tracks only breakage — the run went through, trades n, no errors,
  no sharp divergence from the expectation. It is not a condition of a decision and not a reason to wait: the numbers from them
  do not take part in a decision, one day gives nothing.
- **Hypotheses found on August/September are checked on the same data:** the report marks «found on this
  data», the trial counter includes the whole search the hypothesis came out of (Holm over the batch
  of the protocol; in the report — the number of this check in the end-to-end registry of checks on August/September
  (context, not a correction)). The split «search / check» by the candidate's registration date — was in В-109, cancelled by
  В-115. **The specific Г-134…Г-138** (the Judge's note `6278d98` п.4б/4в) — the Judge decides on them,
  within В-115.
- **We look for alpha in what we have — we do not wait** (owner 25.09, В-109; confirmed by В-115). A new
  hypothesis that has not yet been fitted to this data is checked **inside the old data**: selection on
  one part, check on another, the split written in the protocol before the run. In the report — the mark
  «checked on old data» and division by the whole trial counter.
- **Mechanism before data:** a bounce off a density is the practitioners' trade (`docs/transcripts/`, В-64),
  it has a mechanism; hypotheses from the practitioners' rules are stronger than those found by search.
- For us OOS (`references/01,03,05,10`, English) = the second month / the split from the protocol, not fresh
  days (В-115).

## The order of work — five gates

Before gate 1, for every task of the breakout line (П-42): the row of `docs/research/VESSELS.md` § 2 (vessel, one-line reason, pp a month, ceiling counted before any run, the data that sees the object) — owner В-276, В-272. The gap to the next rung (В-271) is the target of the SUM of levers, never the bar of one task; a task is not started only when its COUNTED never-errs ceiling is below 0,2 pp a month (VESSELS § 2, changed 11.12). Thinking standard — `docs/research/CRITICAL-THINKING.md` (В-277, В-278).

Every step ends with a gate; not passing is a finding, not an obstacle to be bypassed.

| step | question | gate |
|---|---|---|
| 1. Protocol | what we check, what would refute us, what we do on «yes»/«no» | the protocol is written, **the owner approved** («ок» in chat → into the protocol with the date) |
| 2. Honest run | is the measurement honest? | the costs and latency of В-68 are included, K1 reconciliation markers, queue `prob:3`, no look-ahead |
| 3. Surface | is there an edge or one lucky cell? | for selection — a plateau, not a peak; neighbors of the same sign |
| 4. Search correction | was it brute-force that did this? | the trial counter, DSR/PBO, noise by days |
| 5. Verdict | what do we do? | the rule from the protocol, unchanged; the report; the entry `chron.py add --kind verdict --verdict … --usd … --trades … --sharpe …` |

Read the step's reference on entering the step: 1 — `references/01-framing.md`; 3 — `03-surface.md`;
4 — `04-selection-bias.md`, `07-effective-sample.md`; 5 — `05-verdict.md`, the sample —
`worked-example.md`; a live bot — `10-live-monitoring.md`; drawdown — `08-drawdown-risk.md`.

**Gate 0 before submitting a pass > 15 min (В-213):** an extract from the Chronicle — «what exists / what we newly compute / the cost» (`python tools/registry/guard.py plan --steps <steps file>`); the Judge checks it before submission. What lies ready must not be recomputed; a new binary equals the old one by the «байт в байт» (byte-for-byte) gate — record `guard.py equiv`, and the old one's ready results count.

**Three-stage check of a rule (В-261, preferences п. 47).** (1) the rule alone on K0 and on the current base, no levers — the verdict; (2) + each bank lever (В-259) one by one; (3) × all lever combinations, trial count, best-of-many flagged. Each stage: prereg section first, months per year, trade lists, what Σ rests on — the microscope, not averages.

**Framing check of every claim (preferences п. 48).** n + expected count from the base rate; both cost lines (big stops and small minuses, n·$) beside wins; was the split / threshold / metric chosen after the outcomes; how many splits looked at; what it rests on. Otherwise the label is «фрейминг».

## Statistics in this project

- **Months separately** (August, September, October…); the common column is only additional.
- **The observation is a day, not a trade.** The trades of the main variant sit in the same hours (the entry — when
  BTC falls), overlap and are correlated: 150 trades are tens of independent observations.
  Never compute a t-statistic over trades. The effective number — `scripts/effective_n.py`
  (overlap in time). The conclusion — by the rule R2: the sign in both months, the interval of the block
  bootstrap by days (block ⌈n^{1/3}⌉) does not cover 0 after Holm over the batch, the effect does not rest
  on one or two days or a coin. Effective N is for reference.
- **Comparison of exit variants on the same trades** — the difference by day in a pair, the interval by the
  bootstrap by days: «Δ +$13 [−$20; +$41]», not «+$13».
- **The trial counter** — everything that was looked at, including the discarded and what was sketched in chat. The search of
  25.09 (E27–E34) — about 60 exit variants on August/September; any win from there
  is divided by this search (`scripts/selection_bias.py`: the expected maximum of noise, DSR, PBO).
- **Money — with the position size** (В-93), distances — in bps, time — GMT+4 for the owner.
- A number — only after the method has passed its check (reconciliation against a full run).
- **Drawdown and the P&L re-high (В-169, 21.11) are mandatory in every run:** the max drawdown $ and % of margin, the days between new highs (the longest, the mean, p90, the tail, the share under water) — in every table of cells, report, Chronicle verdict, next to the base; the method of TK-663. Without them the report is returned.
- **The KPI «дней до перехая» (days to re-high) (В-120)** is the main criterion for selecting variants, money is secondary: in every table of variants — a KPI column (the longest period with the tail and p90 in time, by months, by the curve of closes); the goal is a stable income.
- **Not worse than the base:** for changes that reduce drawdown or costs, the protocol's rule may be
  «the lower bound of the difference by days ≥ −$X in every month» (X — before the run; В-116).

## Roles

- **The owner** approves the protocol before the run and reads the verdict. Do not start a heavy run without an approved
  protocol.
- **The executor** (a subagent ≤ 100 steps) computes strictly by the protocol; a deviation — into the protocol's section
  «Deviations» and into the journal, not silently.
- **The verifier** (the `verifier` agent, a different model than the executor;
  `.claude/agents/verifier.md`): before the approval of the protocol and before the
  verdict looks for gate violations. For a verdict, a pre-registration — per В-39.

## Refusals (hard, even if asked)

| do not | why |
|---|---|
| «the best variant is X» after a search | that is the maximum of noise; the answer is the region/plateau and its mean |
| a number without an interval and the trial counter | cannot be read |
| deciding by fresh days | one day gives nothing (В-115) |
| editing and re-reading a check | that is fitting, whatever you call it |
| a conclusion that rests on one day or one coin / the interval covers 0 | the metrics are undefined |
| a t-statistic over trades | grows with the number of trades, not with knowledge |
| months together as the main result | hides what worked in one month |
| «the direction is worked out» without a list of what was checked | what was checked ≠ everything possible |
| a new experiment on August/September outside the protocol as proof | the protocol with thresholds before the run decides, not an observation on the way (В-115) |
| the realized drawdown as a risk budget | one realization, the tail is worse |

If pressed «give one number» — give the mean and the interval and say in one phrase why not the maximum.
Writing «no edge» is a normal and the most frequent honest conclusion.
