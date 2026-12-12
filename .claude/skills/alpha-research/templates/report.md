# <Topic>: report on П-<NN> (<YYYY-MM-DD>)

**Line 1:** its line in trading words with the number — Да / Нет / Частично / Не посчитано. Last line of the report: the count that would decide it and its cost.

## Protocol
A link to the Chronicle protocol, the critic PASS date, the verdict rule verbatim.

## Data
Source, symbols, bounds, gaps, checks, window; days and effective observations by year and month.

## Measurement
The first number — перехай; beside it DD, WR, Sharpe, max stops and minuses in a row, R:R; stops, small minuses, wins as lines with n and $; by year and month; the trade-by-trade list and the sum without its top 3; a multi-place row only on request; the interval and the number of trials. The tables live in the srv DB (run-keyed); here a pointer.
Measurement and interpretation are separate: here only numbers.

## Deviations
From the protocol «Deviations» and what they change in the conclusion.

## Verdict (a label, not a closure — В-282)
The rule → the result → the cell (TP / FP / TN / FN) and the stored word (works / does not work / unclear / descriptive) → the decision (adopt or not; the idea stays open). What was NOT checked; the nearest-to-working variant for a «no»; the one caveat for a «yes». If the rule now seems wrong — say so plainly, do not move the threshold.

## Development paths
What part works and why; the next variants to try — the earlier steps of a titration and the outsiders too; what was found after the look (labelled so) and how it will be checked on days not yet seen. Nothing is cut or crowned.

## Meaning (interpretation)
Marked as interpretation. What it means for the bot, which ideas — in the hypothesis bank (`python tools/chron.py hyp add / set`).
