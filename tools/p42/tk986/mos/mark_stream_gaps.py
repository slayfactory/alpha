import sys
import datetime as dt
import numpy as np
sys.path.insert(0, '/data/tk986/code')
import vlib
m = vlib.load('/data/tk986/dl_casc', [('2025-10-10', 20), ('2025-10-10', 21), ('2025-10-10', 22)], 'BTCUSDT', 'mark_price')
E = np.sort(m['event_time'])
g = np.diff(E)
hm = lambda ms: dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).strftime('%H:%M:%S')
idx = np.where(g > 3000)[0]
print('gaps > 3 s:', len(idx), 'total missing seconds', int(sum(g[i] // 1000 - 1 for i in idx)))
for i in idx:
    print(hm(E[i]), '->', hm(E[i + 1]), int(g[i] // 1000), 's')
mins = (E // 60000)
u, c = np.unique(mins, return_counts=True)
print('minutes with < 58 rows:', [(hm(int(a) * 60000)[:5], int(b)) for a, b in zip(u, c) if b < 58])
# receive - E during the gap boundary
R = m['received_time'] // 1_000_000
