#!/usr/bin/env python3
"""TK-798, srv: откуда пришла цена к сигналу — максимум цены за 1 / 3 / 10 / 60 с до сигнала (bps от L) по тикам сырья окна (TK-797 / TK-798).
Всё — до сигнала. python3 -I tk798_spike.py <facts dir> <окно> >> spike.jsonl"""
import bisect, gzip, json, os, sys

d, win = sys.argv[1], sys.argv[2]
F = [json.loads(x) for x in open(os.path.join(d, win + '.jsonl'), encoding='utf-8')]
RAW = json.load(gzip.open(os.path.join(d, win + '-raw.json.gz'), 'rt', encoding='utf-8'))
for f, R in zip(F, RAW):
    L = R['L']; sig = R['sig_ms']; tk = R['ticks']; ts = [a[0] for a in tk]
    g = {'id': f['id']}
    i1 = bisect.bisect_left(ts, sig)
    for s in (1, 3, 10, 60):
        i0 = bisect.bisect_left(ts, sig - s * 1000)
        seg = [a[1] for a in tk[i0:i1]]
        g['hi%ds' % s] = round((max(seg) / L - 1) * 1e4, 1) if seg else None
    print(json.dumps(g))
