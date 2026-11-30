#!/usr/bin/env python3
"""TK-798, srv: тиковая хроника сделки для примеров разбора (склад тиков Binance, сторона сделки).
  python3 -I tk798_story.py <facts dir 797> <facts dir 798> <id> [<id> …]  > story.txt
По сделке: события журнала заявок (с от входа, bps от L); посекундно [−20 с; +30 с] от сигнала и [−15 с; +5 с] от каждого выхода (STORY_W)
(мин…макс bps от L, объём покупателей / продавцов-агрессоров, $); между ними — поминутно (мин…макс bps от L).
"""
import bisect, gzip, json, os, sys

W = [int(x) for x in os.environ.get('STORY_W', '20,30,15,5,30').split(',')]   # с до/после сигнала, с до/после выхода, строк поминутно

sys.path.insert(0, '/data/p42-tk797/code')
_a, sys.argv = sys.argv[1:], sys.argv[:1]
import tk797_facts as T  # noqa: E402
B = T.B
_raw = {}


def raw(d1, d2, win):
    if win not in _raw:
        d = d2 if win in ('wc', 'n1') else d1
        F = [json.loads(x) for x in open(os.path.join(d, win + '.jsonl'), encoding='utf-8')]
        RAW = json.load(gzip.open(os.path.join(d, win + '-raw.json.gz'), 'rt', encoding='utf-8'))
        _raw[win] = {f['id']: (f, R) for f, R in zip(F, RAW)}
    return _raw[win]


def bp(p, L): return (p / L - 1) * 1e4


def secs(t, p, q, s, L, a, b, z, out):
    i0 = bisect.bisect_left(t, a); i1 = bisect.bisect_right(t, b)
    cur = None
    for i in range(i0, i1):
        k = (t[i] - z) // 1000
        if cur is None or cur[0] != k:
            if cur: out.append(cur)
            cur = [k, p[i], p[i], 0.0, 0.0]
        cur[1] = min(cur[1], p[i]); cur[2] = max(cur[2], p[i])
        v = p[i] / 1e8 * q[i]
        cur[4 if s[i] == 1 else 3] += v
    if cur: out.append(cur)


def main():
    d1, d2, ids = _a[0], _a[1], _a[2:]
    for tid in ids:
        win = tid.split('-')[0]
        f, R = raw(d1, d2, win)[tid]
        L = R['L']; sig = R['sig_ms']; ent = R['entry_ms']
        fl = sorted(R['fills'], key=lambda x: x[2])
        last = max(x[2] for x in fl)
        t, p, q, s, qd, miss, _ = B.ticks_window(R['sym'], sig - 60_000, last + 60_000)
        sc = 10 ** qd if qd else 1
        q = [x / sc for x in q]
        print('=== %s %s %s %s pnl %.2f L %.8g sig +%.1f e1 %.1f' % (tid, R['sym'], f['entry'], f['kind'], f['pnl'], L / 1e8, f.get('sigdist') or 0, f['lots'][0]['e_L']))
        for x in fl:
            print('  fill %-6s lot%d %+9.3f s  %+7.1f bps  %s' % (x[0], x[1], (x[2] - ent) / 1000, bp(x[3], L), x[5]))
        rows = []
        secs(t, p, q, s, L, sig - W[0] * 1000, sig + W[1] * 1000, ent, rows)
        print('  -- seconds around signal (s from entry: lo..hi bps, buy$/sell$)')
        for k, lo, hi, vb, vs in rows:
            print('   %+5d  %+7.1f..%+7.1f  %8.0f / %8.0f' % (k, bp(lo, L), bp(hi, L), vb, vs))
        if last - ent > 90_000:
            print('  -- minutes entry..exit (lo..hi bps)')
            m = {}
            for i in range(bisect.bisect_left(t, ent), bisect.bisect_right(t, last)):
                k = (t[i] - ent) // 60000; v = m.setdefault(k, [p[i], p[i]])
                v[0] = min(v[0], p[i]); v[1] = max(v[1], p[i])
            ks = sorted(m)
            step = max(1, len(ks) // W[4])
            for k in ks[::step]:
                print('   m%+4d  %+7.1f..%+7.1f' % (k, bp(m[k][0], L), bp(m[k][1], L)))
        for xt in sorted({x[2] for x in fl if x[0] not in ('e1', 'e2') and not x[0].startswith('take')}):
            if xt - ent <= 30_000: continue
            rows = []
            secs(t, p, q, s, L, xt - W[2] * 1000, xt + W[3] * 1000, ent, rows)
            print('  -- seconds around exit at %+.1f s' % ((xt - ent) / 1000))
            for k, lo, hi, vb, vs in rows:
                print('   %+5d  %+7.1f..%+7.1f  %8.0f / %8.0f' % (k, bp(lo, L), bp(hi, L), vb, vs))
        po = f.get('post') or {}
        print('  post60 %s..%s  post240 %s..%s' % (po.get('post60_lo_L'), po.get('post60_hi_L'), po.get('post240_lo_L'), po.get('post240_hi_L')))


if __name__ == '__main__':
    main()
