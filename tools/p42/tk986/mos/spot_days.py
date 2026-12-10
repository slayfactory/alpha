import json
import numpy as np
r = json.load(open('/data/tk986/out/spot_gap.json'))
print({k: v for k, v in r.items() if k != 'days'})
for d, v in r['days'].items():
    rows = v['rows']
    st = {}
    for x in rows:
        st[x['status']] = st.get(x['status'], 0) + 1
    ok = [x for x in rows if x['status'] == 'ok']
    print(d, len(rows), st)
    ev = sum(x['eval'] for x in ok); fr = sum(x['fresh'] for x in ok)
    ep = sum(x['ep'] for x in ok); d10 = sum(x['d10'] for x in ok); d60 = sum(x['d60'] for x in ok); dgt = sum(x['dgt'] for x in ok); ce = sum(x['cens'] for x in ok)
    print(' fresh', fr, 'eval', ev, 'ep', ep, 'd10', d10, 'd60', d60, 'dgt', dgt, 'cens', ce)
    a = np.array([x['absdev_p50_bps'] for x in ok if x['absdev_p50_bps'] is not None])
    b = np.array([x['absdev_p99_bps'] for x in ok if x['absdev_p99_bps'] is not None])
    print(' absdev p50 over coins p5/50/95', np.percentile(a, [5, 50, 95]), ' p99 over coins p5/50/95', np.percentile(b, [5, 50, 95]))
    fre = np.array([x['fresh'] / 86400 for x in ok])
    print(' fresh share of day p5/50/95', np.percentile(fre, [5, 50, 95]))
    print(' coins with ep>0', sum(1 for x in ok if x['ep'] > 0), 'ep per eval-hour', ep / (ev / 3600))
    print(' leadlag keys', list(v['leadlag'].keys()))
