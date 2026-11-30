#!/usr/bin/env python3
"""TK-795 srv collector (read-only): per trade of /data/p42-review/r2-L050 -> raw facts from engine CSV + Binance ticks + minute cache.
Run: ssh srv 'python3 -I - <out.json>' < collect.py   (stdout json)"""
import csv, json, os, struct, sys, bisect
sys.path.insert(0, '/data/p42-ctor/code')
import tk753_book as B

RUN = '/data/p42-review/r2-L050'
WIN = {'wc': (1788220800000, '/data/p42-tk621/wc/cache', RUN + '/trades/r2-L050-sel/wc'),
       'n1': (1792886400000, '/data/p42-tk621/n1/cache', RUN + '/trades/r2-L050-n1/n1')}
TFM, K, D_PM, TAU_PM, LDAYS = 30, 2, 800, 200, 7
RT_PM = 200  # rf 0.2 %

_csv = {}


def load_csv(win):
    if win in _csv: return _csv[win]
    T0, cache, d = WIN[win]
    setup, orders = {}, {}
    for r in csv.DictReader(open(os.path.join(d, '7450001-setup.csv'), encoding='utf-8')):
        setup.setdefault((r['sym'], r['level'], r['sig_ms']), []).append(r)
    for r in csv.DictReader(open(os.path.join(d, '7450001-orders.csv'), encoding='utf-8')):
        orders.setdefault((r['sym'], r['level'], r['sig_ms']), []).append(r)
    _csv[win] = (setup, orders)
    return _csv[win]


_mc = {}


def load_min(win, sym, m0, m1):
    T0, cache, d = WIN[win]
    p = os.path.join(cache, sym + '.b42')
    with open(p, 'rb') as f:
        hd = f.read(8); n = struct.unpack('<I', hd[4:8])[0]
        m1 = min(m1, n); m0 = max(0, m0)
        cols = []
        for c in range(4):
            f.seek(8 + c * n * 8 + m0 * 8)
            cols.append(list(struct.unpack('<%dq' % (m1 - m0), f.read((m1 - m0) * 8))))
    return m0, cols  # o,h,l,c


def pierce_tol(tick, px):
    return tick if tick > 0 and tick * 100000 <= 50 * abs(px) else 0


def main():
    trades = json.load(open(RUN + '/res/trades.json'))
    out = []
    for tr in trades:
        win = tr['win']
        T0, cache, d = WIN[win]
        setup, orders = load_csv(win)
        sym = tr['sym']
        rel_sig = tr['sig_ms'] - T0
        key = (sym, str(tr['level']), str(rel_sig))
        rows = setup[key]
        ords = orders[key]
        R = {'i': tr['i'], 'win': win, 'sym': sym, 'T0': T0, 'sig_ms': tr['sig_ms'], 'entry_ms': tr['entry_ms'], 'exit_ms': tr['exit_ms'],
             'kind': tr['kind'], 'pnl': tr['pnl'], 'gross': tr['gross'], 'fees': tr['fees']}
        L = int([r for r in rows if r['role'] == 'level'][0]['px_e8']); R['L'] = L
        R['level_reason'] = [r for r in rows if r['role'] == 'level'][0]['reason']
        mem = []
        for r in rows:
            if r['role'] == 'touch':
                bar = int(r['reason'].split('pivot bar ')[1].split(' ')[0])
                ext = int(r['reason'].split('extremum_ms=')[1].split(';')[0]); conf = int(r['reason'].split('confirm_ms=')[1].split(';')[0])
                mem.append({'bar': bar, 'px': int(r['px_e8']), 'ext': ext + T0, 'conf': conf + T0})
        mem.sort(key=lambda x: x['bar'])
        R['members'] = mem
        for r in rows:
            if r['role'] in ('main_pierce', 'age', 'tick', 'consol', 'first_touch', 'zone_entry', 'inner'):
                R.setdefault(r['role'], []).append(r['reason'])
        zr = [r for r in rows if r['role'] == 'zone_entry']
        R['zone_dist'] = zr[0]['reason'] if zr else None
        # orders
        fills = []
        places = []
        for r in ords:
            if r['event'] == 'fill':
                fills.append([r['role'], int(r['lot']), int(r['ms']) + T0, int(r['px_e8']), int(r['size_u']), r['note']])
            elif r['event'] == 'place':
                places.append([r['role'], int(r['lot']), int(r['ms']) + T0, int(r['px_e8']), int(r['size_u']), r['note'], int(r['aux_ms'])])
        R['fills'] = fills; R['places'] = places
        # ticks window
        last = max([f[2] for f in fills] + [tr['exit_ms']])
        lo = tr['sig_ms'] - 3 * 3600_000
        hi = last + 4 * 3600_000
        t, p, q, s, qd, miss, fl = B.ticks_window(sym, lo, hi)
        R['tick_n'] = len(t); R['miss'] = miss
        # compact ticks: keep all in [sig-30min, last+30min] (list of [dt,p]) plus decimated rest summarised separately
        keep = [[t[i], p[i]] for i in range(len(t)) if tr['sig_ms'] - 30 * 60_000 <= t[i] <= last + 30 * 60_000]
        # compress: drop consecutive equal prices with same ms
        comp = []
        for a in keep:
            if comp and comp[-1][0] == a[0] and comp[-1][1] == a[1]: continue
            comp.append(a)
        R['ticks'] = comp
        # coarse path: per 1-min min/max over whole [lo, hi]
        mm = {}
        for i in range(len(t)):
            k = t[i] // 60000
            v = mm.get(k)
            if v is None: mm[k] = [p[i], p[i]]
            else:
                if p[i] < v[0]: v[0] = p[i]
                if p[i] > v[1]: v[1] = p[i]
        R['tmin'] = sorted([[k, v[0], v[1]] for k, v in mm.items()])
        # minute cache bars: 30-min pivot recompute window: 9 days before sig .. sig+3h
        sm = (tr['sig_ms'] - T0) // 60000
        m0 = max(0, ((sm - 24 * 60 * (LDAYS + 3)) // TFM) * TFM)
        m1 = sm + 180
        mo, (o, h, l, c) = load_min(win, sym, m0, m1)
        R['mc'] = {'m0': mo, 'o': o, 'h': h, 'l': l, 'c': c, 'sm': sm}
        out.append(R)
    json.dump(out, sys.stdout)


main()
