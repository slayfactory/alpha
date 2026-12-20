# П-<NN>. <The question in one line>

**Chronicle:** the protocol and its sections — `python tools/chron.py psec add P-<NN> …` (a section before the run — `--prereg`, immutable; a change — `--amends`); step entries — `chron.py add --project П-<NN> …` (`docs/research/CHRONICLE.md`). The rules behind every line: `docs/research/RULEBOOK.md`.
**Approval:** critic PASS on the row and this protocol (date, record path); the owner's design words quoted verbatim in the brief.

## 1. VESSELS row
A stop / take lever: the MFE / MAE (МПП / МПУ) table at its distances and the base's tails are read first and named here (В-293, `VESSELS.md` §6).
Vessel · reason (why money comes; who pays only where the feed shows it — a reason, never a condition) · pp a month at the stated deposit · the COUNTED ceiling (a count, before the run) · the opposite direction · the data that SEES the object (`docs/research/VESSELS.md` § 2).

## 2. Question and decision
- The question: <what we want to find out>.
- If «yes» → <what we do>. If «no» → <what part we develop next and how>. If «unclear» → <which new data and when>. Every outcome ends in development paths; none closes the idea (В-282).

## 3. Thesis
One line: what we see → what we do → why money comes (В-273: no condition on who is forced or pays). No thesis — «search over noise», no run.

## 4. Hypothesis and refutation
- H1: <a statement with a number>.
- Shown wrong at this definition by: <a concrete result with a number, written before the run> — a label of the reading, not a closure.

## 5. Data
Source (Binance only for П-42), symbols, bounds, gaps, checks; the raw series was looked at. Window = all data for all participants (a shorter one only with a named reason); the pick year and the check year; the unseen days named (used once, RULEBOOK §3).

## 6. What is frozen
The set, the entry / exit shape, thresholds, the binary hash, the scripts commit. Nothing is selected on the check.
**The variants table (mandatory):** one row per variant (the base, the references, the candidates; for a titration — the base + what changes and in which values); columns in trade order; values taken from the run arguments (`keys.tsv` of the run), not from memory. The rows of the base and of ready variants are a copy of `kb/task/TK-N/strategy-config-<date>.md` (the source of truth; older ones in `docs/findings/`, frozen).

## 7. Metrics
Fee: Bybit VIP 3 (maker 1,4 / taker 3,5 bps per leg by order type); delay 4 ms (a latency curve is a side row). The first number — перехай (max days to a new P&L high, day axis named); beside it DD $ and %, WR, Sharpe, max stops and minuses in a row, n of each, R:R; stops n·$ and small minuses n·$ as two lines, wins n·$, NET; by year, month, coin and side; a multi-place (p=3) row only on request; the base beside (RULEBOOK §5).

## 8. Trial budget
The maximum of variants: <N>. The counter is kept in the journal; everything that was looked at is counted.

## 8.1 Drop basis
Every filter, gate, admission bar, label or measure that removes a trade, a position, a coin or a grid cell (В-350, `kb/decision/В-350.md`), one row each: condition · whose notion (his quote verbatim, or «ours») · the formula, units in words · how it was checked as a detector of that notion (the episodes he named, flagged / not flagged counts) or «not checked» · how many trades / cells it removes. A condition that is «ours» or «not checked» only LABELS: its trades stay in the result, shown with and without it; it never rejects, fixes a lever «off» or decides «0 carried». Nothing drops anything → the heading `## Drop basis: none`. `chron.py psec add --prereg`, `psec lock` and `psec flag --prereg 1` are refused for a protocol without this section; the brief of the run says `Drops: <path / § of this table>` or `Drops: none`.

## 9. What the bar can see
Day noise σ (the observation is a day, not a trade), the minimal distinguishable effect ≈ 2.8·σ/√n per year and per month, a dumb rule beside it. If the plausible effect is smaller, write before the run: «expected unclear».

## 10. Analysis plan
Speed (В-305): the run takes the fastest existing path (`--sig-cache`, PGO, `--jobs` / resident engine, the driver); a slower one needs a written reason; the report gives wall time and the engine idle share.
How noise is computed (day-block bootstrap, pairs for variants on the same trades), the same-count month-stratified null for an action (`tools/p42/affected.py`), Holm / DSR printed as info, the three stages of a rule (RULEBOOK §3).

## 11. Reading rule
Verbatim, with numbers, before the run: «works if …; does not work if …; otherwise unclear» — the labels, with how they are counted (the record of the plan, not a guillotine: no label kills or crowns a variant, В-282). For an action — the В-267 form, the bar for adopting it (RULEBOOK §4). Each reading sits in one of the four cells TP / FP / TN / FN with its checks. A blind bar → «not distinguishable (sees ≥ X)» by an amendment, never relabelled to fit the look. What is found after the look is labelled «found after the look» and developed on days not yet seen.
The development paths (what part works, why, the next variants incl. the outsiders) go into the report.

## 12. Deviations
Filled in along the way: the date, what deviated from the protocol, why, how it affects the conclusion.
