---
name: alpha-research
description: >
  The research procedure in the alpha project (the П-42 breakout engine on Binance data): VESSELS row and thesis → protocol
  pre-registered in the Chronicle before the run (critic PASS) → run strictly by the protocol → report with noise and the number of
  trials → reading of the result by a rule written in advance (a label, no closure: В-282) → development paths → journal. Load before a step that leads to a trading
  conclusion: a new hypothesis, protocol, grid/backtest of variants, comparison of variants, parameter selection,
  reading a result, verdict, loss analysis — even if asked for «быстро одно число» (a quick single number). Not needed for
  speed measurements, infrastructure, data transfers and code edits without a trading conclusion.
---

# Research in alpha

**All research rules are one file: `docs/research/RULEBOOK.md`** (frame · before a run · the run · the verdict · reporting). Read it at the start of a task. This skill holds the procedure and the method references; it no longer carries rules of its own.

A backtest is a measurement, not a result. Research differs from brute-force search in that the question, the data,
the metric and the reading rule are written **before** the run, and the result is read with the noise and the number of trials.
**Research is search (RULEBOOK §4, В-282):** the result is a direction, never a closure; only the measurement is rigid — gates 2 and 4 below.

The basis is the skill [quant-research-skill](https://github.com/Jimmy7892/quant-research-skill) (MIT,
`LICENSE-quant-research-skill`), reworked for the project: its generic method references are in `references/` (English),
the scripts in `scripts/`. The ManifoldBT engine advertising and the position-size calculation were removed.

## Where things are

| what | where |
|---|---|
| the rules | `docs/research/RULEBOOK.md` · frame `docs/research/VESSELS.md` · thinking moves and the brief checklist `docs/research/CRITICAL-THINKING.md` |
| research protocol | the Chronicle (DB on srv): `python tools/chron.py protocol new P-<NN>-<topic> "П-<NN>. …"`, sections by `templates/protocol.md` — `chron.py psec add P-<NN> --body-file … [--prereg]`; a section written before the run is immutable, an amendment — `--amends` (`docs/research/CHRONICLE.md`) |
| journal (an entry per step, failures included) | the Chronicle: `python tools/chron.py add --kind prereg / result / verdict / amend / freeze … --link <§, commit, report>` (not md) |
| report with a verdict | the task card `kb/task/TK-N.md` + `kb/task/TK-N/<topic>-<YYYY-MM-DD>.md` by `templates/report.md` (`docs/findings/` is frozen, no new files); tables — RULEBOOK §5; the verdict and numbers — a Chronicle entry |
| registry (what was tried, with what value, what came out) | the Chronicle: `python tools/chron.py list --project П-<NN>` |
| idea bank | the hypothesis bank in the Chronicle DB: `python tools/chron.py hyp list / add / set` (an idea ≠ a protocol) |
| before a new hypothesis | `python tools/chron.py known --vessel <stops · small-minuses · wins · size · gauge>`: everything the bank holds on that vessel, dropped and «не работает» rows included (worse variants are material to reason over, В-312; rows H-205 to H-453 are the breakout line: ideas only, its numbers and verdicts prove nothing, В-371); a new П-42 row / verdict needs `--vessel` (`chron.py check`) |
| critic check of a protocol or report | `templates/review.md`; the record goes to `docs/research/reviews/` |

## The order of work — five gates

Before gate 1, for a task of the breakout line (П-42): frame it with the VESSELS row (RULEBOOK §1, `VESSELS.md` § 2) and the one-line thesis (RULEBOOK §2) — guidance, a missing row blocks nothing (В-282).
Every measurement gate (2 and 4) is rigid; a step that does not pass a result gate is a finding with development paths, not a closure and not an obstacle to be bypassed.

| step | question | gate (the rules are in the RULEBOOK) |
|---|---|---|
| 1. Protocol | what we check, what would refute us, what we do on «yes»/«no» | §2: row, thesis, prereg in the Chronicle, critic PASS — the owner does not approve research forks (В-165) |
| 2. Honest run | is the measurement honest? | §3: fee, window, fills, delay, reconciliation with the reference before any number; speed is an axiom — the fastest existing path, wall time and engine idle share in the report (В-305) |
| 3. Surface | is there an edge or one lucky cell? | neighbours of the same sign, only for a titration that has a thesis (`references/03-surface.md`) |
| 4. Search correction | was it brute-force that did this? | §2 trial counter; Holm / DSR printed as info columns (`references/04-selection-bias.md`, `07-effective-sample.md`) |
| 5. Reading | what part works, why, what next? | §4: the label by the rule from the protocol, unchanged; the two axes (four cells); the development paths; the entry `chron.py add --kind verdict --verdict … --usd … --trades … --sharpe …` |

At step 5 «stable» means the vessel's own metric steady month by month (`docs/research/VESSELS.md` §7, В-313), not transfer to neighbours.

Read the step's reference on entering the step: 1 — `references/01-framing.md`; 3 — `03-surface.md`;
4 — `04-selection-bias.md`, `07-effective-sample.md`; 5 — `05-verdict.md` (the reading), the sample —
`worked-example.md`; a live bot — `10-live-monitoring.md`; drawdown — `08-drawdown-risk.md`.

**Gate 0 before a pass > 15 min (RULEBOOK §2, compute only the delta):** the extract — `python tools/registry/guard.py plan --steps <steps file>`; the critic checks it. A new binary equal to the old one byte for byte — record `guard.py equiv`.

The three-stage check of a rule (В-261) is RULEBOOK §3; the framing check of every claim (п. 48) is RULEBOOK §5.

## Roles

Who decides what: Core 18. The executor computes strictly by the protocol and writes deviations into the protocol section «Deviations» and the journal; the verifier checks the gates before a verdict (`.claude/agents/verifier.md`); the critic places the result on the two axes, attacks the cell, and ends with the development paths (`.claude/agents/critic.md`).

If pressed «give one number» — give the mean and the interval and say in one phrase why not the maximum.
