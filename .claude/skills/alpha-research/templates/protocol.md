# П-<NN>. <The question in one line>

**Status:** draft | approved by the owner <date, quote> | run | report | closed
**Chronicle:** the protocol and sections — `python tools/chron.py psec add P-<NN> …` (a section before the run — `--prereg`); step entries — `chron.py add --project П-<NN> …` (`docs/research/CHRONICLE.md`)

## 1. Question and decision
- The question: <what we want to find out>.
- If «yes» → <what we do>. If «no» → <what we do>. If «unclear» → <which new data and when>.

## 2. Mechanism
Why this should pay: who is on the other side and why they keep going. No mechanism — write
so: «search by noise», the expectation — «no edge».

## 3. Hypothesis and refutation
- H1: <a statement with a number>.
- Refuted by: <a concrete result with a number, written before the run>.

## 4. Data
| role | what | dates (UTC) | state |
|---|---|---|---|
| August — decision | `e-aug` + the record | 01–31.08 | decision data (В-115) |
| September — decision | `e-archive` + the record | 01–23.09 (from 24.09 — the П-01 observation; a whole month becomes decision data after it ends — by the owner's decision) | decision data (В-115), separate from August; a third independent month is not required — the decision is on the months we have (В-116(3)) |
| from 24.09 — observation | our record, `fresh-days.py` | <from the registration date> | П-01, does not take part in the decision |

The pool, exclusions (TRX — В-105), the K1 reconciliation, known gaps (`gaps.csv`).

## 5. What is frozen
The set, the entry/exit shape, thresholds, bounds, the binary (`bin/alpha-<hash>`), scripts (commit).
Nothing is selected on the check.

**The config of variants (mandatory, owner 27.09, В-129).** A table «like a strategy config» — a row = every variant
of the protocol (the base, the reference bases H0, candidates; for titration axes — the base + what changes and in which values),
columns in trade order: label · side · entry (shape, how many orders and where relative to the wall, TTL) · approach
(what is counted, bps) · wall (age, size, strength) · depends on (BTC window/threshold, pool, exclusions) · round numbers ·
repeats (what is allowed with a free coin, pause) · approach number · stop (kind, place) · take/trail (kind, place) ·
holding · exit by the wall · position cap · position/leverage. Values — from the names of the shapes/sets and the arguments of the run, not
from memory; «no» — where there is no mechanics; differences from the main one — highlight. The rows of the main and of ready variants — a copy from
`kb/task/TK-N/strategy-config-<date>.md` (the source of truth; older ones — `docs/findings/`, frozen).

## 6. Metric
The owner's KPI (В-120) — mandatory next to money: «days to re-high» — all periods «account maximum → new maximum» by the curve of closes, in hours; by months: the longest with the unclosed tail and p90, weighted by time (computed by `kpi-newhigh.py` on top of `portfolio-sim --closes-out`).
- The main (one): <for example, $ per month per $500 position, account $2500, no leverage>.
- Auxiliary (not for the verdict): <stops, the worst day, drawdown, …>.

## 7. Trial budget
The maximum of variants: <N>. The counter is kept in the journal; everything that was looked at is counted.

## 8. Day noise and distinguishability on August and September
- The observation: a day (not trades). Day noise: σ = <$…> separately for August and for September (the measurement,
  how it was computed).
- Distinguishability: days in a month (31 / 23), day noise σ, the minimal distinguishable effect ≈ 2.8·σ/√n for
  each month; if it is larger than the plausible effect — write before the run that we expect «unclear», or
  change the metric/data.
- The П-01 observation: fresh days from 24.09 — only the health of the run, they do not take part in the decision (В-115).
- Early stop (only to the worse side): <the rule, for example a loss worse than <$…> by <date>>.

## 9. Analysis plan
How noise is computed (bootstrap by days, pairs for variants on the same trades), correction for search
(DSR/PBO — `scripts/selection_bias.py`), effective N (`scripts/effective_n.py`), by months separately.

## 10. Verdict rule
Write the KPI rule (В-120) before the run: «better by KPI» = a smaller longest period and p90 in time in both months; how we compare with the base — here as well.
Verbatim, with numbers: «confirmed if …; refuted if …; otherwise — unclear».

A sample by rule R2: «confirmed — the sign of the difference is the same in August and September, the interval of the block
bootstrap by days (block ⌈n^{1/3}⌉) does not cover 0 after Holm over the batch, the effect does not rest on
one or two days or one coin; refuted — the sign diverges or the interval covers 0, and it is
not one or two days/a coin; otherwise — unclear». Item 3 (robustness: not one or two days or a coin) —
is checked for «refuted» too, not only for «confirmed».

## 11. Cost
Hours of the Steam Deck run, disk space, the owner's participation.

## 12. Deviations
Filled in along the way: the date, what deviated from the protocol, why, how it affects the conclusion.
