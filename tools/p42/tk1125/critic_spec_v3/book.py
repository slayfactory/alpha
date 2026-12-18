import sys, csv, gzip, collections, datetime as dt
import numpy as np
R = sys.argv[1]
def rd(p):
    op = gzip.open if p.endswith('.gz') else open
    with op(R + '/' + p, 'rt', encoding='utf-8', newline='') as f:
        return list(csv.DictReader(f))
base = {r['coin']: r for r in rd('e1-exit-grid/base-per-coin.csv')}
cap = {c: float(r['capital']) for c, r in base.items()}
for r in rd('r2-depth-window-gate/best-cell-per-coin.csv'): cap.setdefault(r['coin'], float(r['capital']))
E1 = [(r['coin'], float(r['t_in']), float(r['t_out']), float(r['net_bps']) / 1e4 * 500) for r in rd('r4-return-features/features.csv.gz')]
R2 = [(r['sym'], float(r['t_in']), float(r['t_out']), float(r['net']) / 1e4 * 500) for r in rd('r5-stack-exits/fills-key-cells.csv.gz') if r['cell'] == 'ctrl-live']
t0 = dt.datetime(2026, 10, 14, tzinfo=dt.timezone.utc).timestamp() * 1e3
for tag, F in (('E1', E1), ('R2', R2)):
    K = sum(cap[c] for c in {x[0] for x in F}); fl = sorted(F, key=lambda x: x[2]); cum = np.concatenate([[0], np.cumsum([x[3] for x in fl])])
    dd = (np.maximum.accumulate(cum) - cum).max()
    day = collections.defaultdict(float)
    for x in F: day[int((x[2] - t0) // 86400e3)] += x[3]
    dv = sorted(day.values())
    # most positions open at once across the book
    ev = sorted([(x[1], 1) for x in F] + [(x[2], -1) for x in F]); o = m = 0
    for _, k in ev: o += k; m = max(m, o)
    print(tag, 'book: sum of coin capitals $', int(K), 'net $', round(cum[-1]), '=', round(cum[-1] / K * 100, 2), '% | realised book dd $', round(dd), '=', round(dd / K * 100, 2), '% | worst day $', round(dv[0]), '=', round(dv[0] / K * 100, 2), '% | days <0:', sum(v < 0 for v in dv), 'of', len(dv), '| most positions open at once in the book', m, '=', m * 500, '$ ; net % of that', round(cum[-1] / (m * 500) * 100, 1), 'dd % of that', round(dd / (m * 500) * 100, 1))
print('--- R5 key cells: cell | dd | money E1 | ex6 | dd lower/higher than gated | n_dd_over_20 | vs gated out30')
for r in rd('r5-stack-exits/cells-summary.csv'):
    if r['cell'] in ('ctrl-live', 'stk-cut4', 'stk-takenat2', 'tog-stopcap2+takepx2', 'stk-stopcap2', 'ref-ctrpart50', 'stk-frozen', 'ref-cut2d'):
        print(r['cell'], '|', round(float(r['largest_dd_pct']), 1), r['largest_dd_coin'][:-4], '|', round(float(r['exUAI_pct_of_base']), 1), '|', round(float(r['ex6_pct_of_base']), 1), '|', r['dd_lower_than_gated_coins'], '/', r['dd_higher_than_gated_coins'], '|', r['n_dd_over_20'], '|', r['vs_gated_out_above_30'], '/', r['vs_gated_out_below_30'], '| end of tape', r['n_end_of_tape'], '| cut fills', r['n_cut_fills'], 'stack-exit fills', r['n_stack_exit_fills'])
rows = rd('r5-stack-exits/cells-summary.csv')
ok = [r for r in rows if float(r['exUAI_pct_of_base']) >= 90 and r['cell'] != 'ctrl-live']
print('R5 cells >= 90 % of E1 money:', len(ok), '; with dd < 17.6:', [(r['cell'], round(float(r['largest_dd_pct']), 1), round(float(r['exUAI_pct_of_base']), 1)) for r in ok if float(r['largest_dd_pct']) < 17.59])
print('R5 cells in 80-90 % money with dd<14:', [(r['cell'], round(float(r['largest_dd_pct']), 1), round(float(r['exUAI_pct_of_base']), 1), r['dd_lower_than_gated_coins'] + '/' + r['dd_higher_than_gated_coins']) for r in rows if 80 <= float(r['exUAI_pct_of_base']) < 90 and float(r['largest_dd_pct']) < 14])
