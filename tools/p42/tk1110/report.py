#!/usr/bin/env python3
"""TK-1110: the tables of the sweep's reading from `xselect` (summary.csv): per panel x procedure, in the registered units.
   python3 report.py <xsel dir>  > tables.md
Δ = the pick's test-month net minus the base cell's net of the SAME month; pp a month = Σ over the 11 test months ÷ 11, % of the 500 $ deposit, one place, no leverage, engine fills E.
Every row prints N (cells) and the records beside the pick; 'null≥90' = folds at or above the 90th of the Δ null (of 11); 'lead(abdef)' = the row without its trade-level clause."""
import csv, os, sys

d = sys.argv[1]
rows = list(csv.reader(open(os.path.join(d, "summary.csv"), encoding="utf-8")))
head = rows[0]
ix = {h: i for i, h in enumerate(head)}
print("| panel | procedure | N (cells) | records | Δ_oos pp/month | Δ w/o best fold (Σ pp) | folds >0 / =0 / <0 | null≥90 of 11 | test months <0 | 0 months <0 | core(abdf) | row(abdef) | null draws meeting core | test Σ pp/month |")
print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
for r in rows[1:]:
    g = lambda k: r[ix[k]]
    print(f"| {g('panel')} | {g('procedure')} | {g('N_cells')} | {g('records')} | {g('delta_oos_pp_month')} | {float(g('delta_sum_without_best_fold')):+.2f} | {g('folds_above_0')} / {g('folds_at_0')} / {g('folds_below_0')} | {g('folds_at_or_above_null90')} | {g('test_months_below_0')} | {'yes' if g('no_minus_in_each_month') == '1' else 'no'} | {'yes' if g('core_abdf') == '1' else 'no'} | {'yes' if g('row_abdef') == '1' else 'no'} | {g('null_draws_meeting_core')} of {g('null_draws')} | {g('test_sum_pp_month')} |")
