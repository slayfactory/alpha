#!/usr/bin/env python3
"""TK-798, srv: признаки ДО входа и исход по каждой сделке (факты TK-797 / TK-798 + сырьё окна + склад тиков Binance + минутки кэша окна).
  python3 -I tk798_feat.py <facts dir> <окно> <out.jsonl>
Признаки до входа (всё — по данным не позже сигнала): час GMT+4; e1 / сигнал; ход цены за 5/15/60/240 мин до сигнала (bps);
высота 60-мин максимума над L; NATR 30-мин баров (14, %); средний 1-мин размах за 60 мин и размах последней минуты (bps);
минут в зоне L…L+30 bps до сигнала (после последнего пивота-члена); объём 5 / 60 мин к обычному за 3 ч; доля агрессивных продаж 5 мин;
тиков в секунду за последние 60 с; BTC за 15 / 60 / 240 мин (bps).
"""
import bisect, gzip, json, os, statistics, sys

sys.path.insert(0, '/data/p42-tk797/code')
_a, sys.argv = sys.argv[1:], sys.argv[:1]
import tk797_facts as T  # noqa: E402
B = T.B
T.WIN['wc'] = ('2026-09-01', '2026-09-25', '2026-11-24', '/data/p42-tk621/wc/cache')
T.WIN['n1'] = ('2026-10-25', '2026-09-25', '2026-11-24', '/data/p42-tk621/n1/cache')


def bps(a, b): return None if (a is None or not b) else round((a / b - 1) * 1e4, 1)


def feat(f, R):
    L = R['L']; sig = R['sig_ms']; T0 = R['T0']; mc = R['mc']; m0 = mc['m0']; sm = mc['sm']
    o, h, l, c = mc['o'], mc['h'], mc['l'], mc['c']
    ts = [a[0] for a in R['ticks']]
    k = bisect.bisect_right(ts, sig) - 1
    ps = R['ticks'][k][1] if k >= 0 else c[sm - m0 - 1]
    g = {}
    i = sm - m0                                # индекс минуты сигнала
    for n in (5, 15, 60, 240):
        j = i - n - 1
        g['r%d' % n] = bps(ps, c[j]) if j >= 0 else None
    g['hi60_L'] = bps(max(h[i - 60:i]), L) if i >= 60 else None
    rng = [(h[j] - l[j]) / c[j] * 1e4 for j in range(max(0, i - 60), i) if c[j]]
    g['rng1m60'] = round(statistics.mean(rng), 1) if rng else None
    g['rng_last'] = round((h[i - 1] - l[i - 1]) / c[i - 1] * 1e4, 1) if i >= 1 else None
    g['rng_max5'] = round(max(rng[-5:]), 1) if rng else None
    # NATR 30-мин баров (14), по барам, закрытым до сигнала
    b0 = (sm // 30) * 30
    bars = []
    for s in range(b0 - 30 * 15, b0, 30):
        a0, a1 = s - m0, s - m0 + 30
        if a0 < 0: continue
        bars.append((max(h[a0:a1]), min(l[a0:a1]), c[a1 - 1]))
    trs = [max(bars[q][0] - bars[q][1], abs(bars[q][0] - bars[q - 1][2]), abs(bars[q][1] - bars[q - 1][2])) for q in range(1, len(bars))]
    g['natr30'] = round(statistics.mean(trs[-14:]) / bars[-1][2] * 100, 3) if len(trs) >= 5 else None
    # минуты в зоне до сигнала после последнего пивота-члена
    lc = max(m['conf'] for m in R['members']) if R['members'] else sig - 3600_000
    a0 = max(0, (lc - T0) // 60000 + 1 - m0)
    zone = L * 1.003
    g['pre_zone_min'] = sum(1 for j in range(a0, i) if l[j] <= zone)
    g['pre_min_L'] = bps(min(l[a0:i]), L) if a0 < i else None
    # объём и сторона — склад тиков [сигнал − 3 ч, сигнал]
    t, p, q, s, qd, miss, fl = B.ticks_window(R['sym'], sig - 3 * 3600_000, sig)
    if t:
        nb = [0.0] * 36                       # 5-мин корзины, последняя = [сиг − 5 мин, сиг]
        sell5 = tot5 = 0.0; n60 = 0
        for x in range(len(t)):
            v = p[x] * q[x]; bk = 35 - min(35, (sig - t[x]) // 300_000)
            nb[bk] += v
            if bk == 35:
                tot5 += v
                if s[x] == 1: sell5 += v
            if sig - t[x] <= 60_000: n60 += 1
        base = statistics.median(nb[:-1]) or 1.0
        g['v5'] = round(nb[-1] / base, 2)
        g['v60'] = round(sum(nb[-12:]) / 12 / base, 2)
        g['sell5'] = round(sell5 / tot5, 3) if tot5 else None
        g['tps60'] = round(n60 / 60, 2)
    # BTC
    try:
        bm0, (bo, bh, bl, bc) = T.load_min(T.WIN[R['win']][3], 'BTCUSDT', sm - 245, sm)
        for n in (15, 60, 240):
            g['btc%d' % n] = bps(bc[-1], bc[-1 - n]) if len(bc) > n else None
    except Exception:
        pass
    return g


def main():
    d, win, outp = _a
    F = [json.loads(x) for x in open(os.path.join(d, win + '.jsonl'), encoding='utf-8')]
    RAW = json.load(gzip.open(os.path.join(d, win + '-raw.json.gz'), 'rt', encoding='utf-8'))
    with open(outp, 'w', encoding='utf-8') as fo:
        for f, R in zip(F, RAW):
            try: g = feat(f, R)
            except Exception as ex: g = {'err': repr(ex)}
            g['id'] = f['id']
            fo.write(json.dumps(g) + '\n')
    print(win, len(F))


if __name__ == '__main__':
    main()
