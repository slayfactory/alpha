import sys, csv, gzip, collections, datetime as dt
import numpy as np
R = sys.argv[1]
def rd(p):
    with gzip.open(R + '/' + p, 'rt', encoding='utf-8', newline='') as f: return list(csv.DictReader(f))
E1 = [(r['coin'], float(r['t_in']), float(r['t_out']), float(r['net_bps']) / 1e4 * 500) for r in rd('r4-return-features/features.csv.gz')]
R2 = [(r['sym'], float(r['t_in']), float(r['t_out']), float(r['net']) / 1e4 * 500) for r in rd('r5-stack-exits/fills-key-cells.csv.gz') if r['cell'] == 'ctrl-live']
t0 = dt.datetime(2026, 10, 14, tzinfo=dt.timezone.utc).timestamp() * 1e3; D = 86400e3
def book(F):
    if not F: return (0, 0, 0, 0)
    fl = sorted(F, key=lambda x: x[2]); cum = np.concatenate([[0], np.cumsum([x[3] for x in fl])]); dd = (np.maximum.accumulate(cum) - cum).max()
    ev = sorted([(x[1], 1) for x in F] + [(x[2], -1) for x in F]); o = m = 0
    for _, k in ev: o += k; m = max(m, o)
    return (round(cum[-1]), round(dd), m, round(dd / (m * 500) * 100, 1), round(cum[-1] / (m * 500) * 100, 1))
for tag, sel in (('all', lambda x: True), ('exUAI', lambda x: x[0] != 'UAIUSDT'), ('exUAI h1', lambda x: x[0] != 'UAIUSDT' and x[1] < t0 + 15.5 * D), ('exUAI h2', lambda x: x[0] != 'UAIUSDT' and x[1] >= t0 + 15.5 * D), ('all h1', lambda x: x[1] < t0 + 15.5 * D), ('all h2', lambda x: x[1] >= t0 + 15.5 * D), ('ex AGT', lambda x: x[0] != 'AGTUSDT'), ('ex AGT,UAI', lambda x: x[0] not in ('AGTUSDT', 'UAIUSDT'))):
    print(tag, '[net $, book dd $, most open, dd % of book capital, net % of book capital] E1', book([x for x in E1 if sel(x)]), 'R2', book([x for x in R2 if sel(x)]))
late = [x for x in R2 if x[1] >= t0 + 31 * D or x[1] < t0]; print('R2 fills outside the month by t_in:', len(late))
