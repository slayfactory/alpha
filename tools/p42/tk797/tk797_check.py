#!/usr/bin/env python3
"""TK-797 этап В, srv: (1) `rt` позже правила > 5 мс — тики вокруг; (2) стоп короче 4 % на трейл-сделках (симулятор их не считает):
лот остановлен, если до первого своего тейка цена дошла до вход × (1 + s); тогда net = −(s + 1 bp) × ставка − 2 × тейкер.
  python3 tk797_check.py <facts dir> ids <id,id,…>  |  python3 tk797_check.py <facts dir> trailstop"""
import bisect, glob, gzip, json, os, sys

sys.argv += [] if len(sys.argv) > 2 else ['']
d, mode = sys.argv[1], sys.argv[2]
FEE_T = 3.15e-4


def raw(win):
    F = [json.loads(l) for l in open(os.path.join(d, win + '.jsonl'), encoding='utf-8')]
    R = json.load(gzip.open(os.path.join(d, win + '-raw.json.gz'), 'rt', encoding='utf-8'))
    return list(zip(F, R))


if mode == 'ids':
    ids = sys.argv[3].split(',')
    for win in sorted({i.split('-')[0] for i in ids}):
        for f, R in raw(win):
            if f['id'] not in ids: continue
            L = R['L']; tk = R['ticks']; ts = [a[0] for a in tk]
            print('==', f['id'], f['sym'], f['kind'], f['pnl'], 'L', L, 'rt_dms', f['rule']['rt_dms'])
            for x in sorted(R['fills'], key=lambda x: x[2]): print('  F', x[0], x[1], x[2], round((x[3] / L - 1) * 1e4, 1), x[5])
            for x in R['places']:
                if x[0] in ('rt', 'stop') and x[5] != 'entry': print('  P', x[0], x[1], x[2], round((x[3] / L - 1) * 1e4, 1) if x[3] else 0, x[5], x[6])
            for lot in sorted({x[1] for x in R['fills']}):
                e = [x for x in R['fills'] if x[1] == lot and x[0] in ('e1', 'e2')][0]
                tk1 = [x[2] for x in R['fills'] if x[1] == lot and x[0].startswith('take')]
                tkall = [x[2] for x in R['fills'] if x[0].startswith('take')]
                ex = [x for x in R['fills'] if x[1] == lot and x[0] in ('rt',)]
                i = bisect.bisect_left(ts, e[2])
                touch = next((a for a in tk[i:] if a[1] <= L), None)
                if not touch: print('  lot', lot, 'no touch'); continue
                ft = min(tk1) if tk1 else None
                thr = lambda ms: L if (ft and ms >= ft) else L * 1.002
                fst = next((a for a in tk[bisect.bisect_left(ts, touch[0]):] if a[1] >= thr(a[0])), None)
                print('  lot', lot, 'touch', touch, 'own take', ft, 'any take', min(tkall) if tkall else None, 'first>=thr', fst, 'exit', ex[0][2] if ex else None)
                if fst and ex:
                    seg = [a for a in tk if fst[0] - 2 <= a[0] <= ex[0][2] + 2]
                    print('   ticks n', len(seg), 'max', max(a[1] for a in seg), 'thr', thr(fst[0]), 'first 8', seg[:8], 'last 4', seg[-4:])
elif mode == 'trailstop':
    out = {}
    for s in (350, 300, 250, 200):
        tot = 0.0; n = 0; lst = []
        for p in sorted(glob.glob(os.path.join(d, '*.jsonl'))):
            win = os.path.basename(p)[:-6]
            if win == 'n2': continue
            for f, R in raw(win):
                if f['kind'] != 'trail': continue
                tk = R['ticks']; ts = [a[0] for a in tk]
                dl = 0.0; hit = False
                lots = {l['lot']: l for l in f['lots']}
                for lot, l in lots.items():
                    e = [x for x in R['fills'] if x[1] == lot and x[0] in ('e1', 'e2')][0]
                    own = [x[2] for x in R['fills'] if x[1] == lot and x[0].startswith('take')]
                    end = min(own) if own else l['x_t']
                    i0 = bisect.bisect_left(ts, e[2]); i1 = bisect.bisect_right(ts, end)
                    mx = max((a[1] for a in tk[i0:i1]), default=0)
                    if mx >= e[3] * (1 + s / 1e4):
                        size = e[4] / 1e6
                        dl += (-(s + 1) / 1e4 * size - 2 * FEE_T * size) - l['net']; hit = True
                if hit: n += 1; tot += dl; lst.append([f['id'], f['sym'][:-4], round(f['pnl'], 2), round(dl, 2)])
        out[s] = {'n': n, 'delta': round(tot, 2), 'list': lst}
    print(json.dumps(out, ensure_ascii=False))
