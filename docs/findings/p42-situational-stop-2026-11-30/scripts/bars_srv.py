#!/usr/bin/env python3
"""TK-786: бары по тикам Binance для what-if ситуационного стопа (только чтение srv).
Вход argv[1] JSON [{n,sym,ent_ms,ext_ms}]. Выход: на сделку 1-с бары [ent-60м, ext] и 1-мин бары [ent-240м, ext]:
[t_s_or_min, o, h, l, c (e8), buy_usd, sell_usd, n] — buy = тейкер-покупка (buyer_maker=0)."""
import json, sys
sys.path.insert(0, '/data/p42-ctor/code')
import tk753_book as B
def bars(t, p, q, s, qd, lo, hi, step):
    out = {}; k = 10 ** qd
    for i in range(len(t)):
        if t[i] < lo or t[i] > hi: continue
        b = t[i] // step; u = p[i] / 1e8 * q[i] / k
        r = out.get(b)
        if r is None: out[b] = r = [b, p[i], p[i], p[i], p[i], 0.0, 0.0, 0]
        else:
            if p[i] > r[2]: r[2] = p[i]
            if p[i] < r[3]: r[3] = p[i]
            r[4] = p[i]
        if s[i]: r[6] += u
        else: r[5] += u
        r[7] += 1
    return [[r[0], r[1], r[2], r[3], r[4], round(r[5], 1), round(r[6], 1), r[7]] for r in sorted(out.values())]
res = []
for w in json.loads(sys.argv[1]):
    lo = w['ent_ms'] - 240 * 60_000
    t, p, q, s, qd, miss, fl = B.ticks_window(w['sym'], lo, w['ext_ms'])
    res.append({'n': w['n'], 'miss': miss, 's1': bars(t, p, q, s, qd, w['ent_ms'] - 60 * 60_000, w['ext_ms'], 1000),
                'm1': bars(t, p, q, s, qd, lo, w['ext_ms'], 60_000)})
    print(w['n'], len(t), miss, file=sys.stderr)
json.dump(res, sys.stdout, separators=(',', ':'))
