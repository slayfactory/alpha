#!/usr/bin/env python3
"""TK-789: каждая сделка R2 (живой движок TK-800, 01.01–24.09), вышедшая по стопу 4 %: путь от входа до стопа по тикам склада,
что было видно до входа и между входом и стопом; R:R по всем сделкам периода. Только srv, stdlib.
Вход — факты `tk789_facts.sh` (`facts/<окно>.jsonl` + `facts/<окно>-raw.json.gz`, сырьё `tk797_facts.py`).
  python3 tk789_stops.py <каталог facts> <выход.json> <выход.csv>
Деньги — на позицию 1 500 $ (В-238: движок считает номинал 500 $, × 3); проценты — от маржи 500 $.
Классы пути (записаны в PS до счёта кандидатов, описательные):
  gap  — исполнение стопа дальше цены стопа на ≥ 25 bps (разрыв + проскальзывание);
  jump — от последнего тика ниже вход + 2 % до стопа ≤ 60 с (скачок);
  steady — остальное (ровный подъём)."""
import collections, csv, datetime, gzip, json, os, sys

TZ4 = datetime.timezone(datetime.timedelta(hours=4))
WINS = ('m01', 'm02', 'm03', 'm04', 'm05', 'm06', 'wa', 'wb')
K = 3.0                    # В-238: номинал 500 $ → позиция 1 500 $
GAP_BPS, JUMP_S, JUMP_FROM = 25.0, 60.0, 200.0


def bps(a, b): return (a / b - 1) * 1e4


def r1(x, k=1): return None if x is None else round(x, k)


def natr30(mc, i):
    """NATR 30 минут (средний истинный диапазон / закрытие), bps, по закрытым минутам до i (не включая i)"""
    h, l, c = mc['h'], mc['l'], mc['c']
    if i < 31: return None
    tr = [max(h[j], c[j - 1]) - min(l[j], c[j - 1]) for j in range(i - 30, i)]
    return sum(tr) / 30 / c[i - 1] * 1e4


def pre(R):
    """видно до входа: по минуткам кэша окна до сигнальной минуты (закрытые)"""
    mc = R['mc']; i = mc['sm'] - mc['m0']
    c, l, h = mc['c'], mc['l'], mc['h']
    if i < 1441: return {}
    e = R['fills'][0][3]
    ll = [x for x in l[i - 1440:i] if x > 0]; hh = [x for x in h[i - 1440:i] if x > 0]
    if 2 * len(ll) < 1440: return {}          # меньше половины суток минуток — нет значения (как cons_range движка)
    d = {'lo24': r1(bps(e, min(ll))), 'hi24': r1(bps(e, max(hh)))}
    for nm, j in (('ret60', 61), ('ret5', 6), ('ret24h', 1441)):
        d[nm] = r1(bps(c[i - 1], c[i - j])) if c[i - 1] > 0 and c[i - j] > 0 else None
    d['natr'] = r1(natr30(mc, i)) if all(c[j] > 0 for j in range(i - 31, i)) else None
    return d


def path(R, f):
    """путь лота 1 от входа до стопа (цены шорта: против = вверх)"""
    tk = R['ticks']; L = R['L']
    en = [x for x in R['fills'] if x[1] == 0 and x[0] in ('e1', 'e2')][0]
    e_ms, e = en[2], en[3]
    st = sorted([x for x in R['fills'] if x[0] == 'stop'], key=lambda x: x[2])
    s_ms, s_px = st[0][2], st[0][3]
    stop_lvl = [p for p in R['places'] if p[0] == 'stop']
    s_lvl = stop_lvl[0][3] if stop_lvl else round(e * 1.04)
    seg = [a for a in tk if e_ms <= a[0] <= s_ms]
    d = {'e_L': r1(bps(e, L)), 'min_s': r1((s_ms - e_ms) / 60000, 2), 'slip': r1(bps(s_px, s_lvl)), 'stop_e': r1(bps(s_px, e))}
    if not seg: return d
    lo = min(seg, key=lambda a: a[1])
    d['mfe'] = r1(-bps(lo[1], e)); d['mfe_min'] = r1((lo[0] - e_ms) / 60000, 2); d['near_L'] = r1(bps(lo[1], L))
    for k in (100, 200, 300):
        hit = next((a for a in seg if bps(a[1], e) >= k), None)
        d['t%d' % k] = r1((hit[0] - e_ms) / 60000, 2) if hit else None
    last_lo = max((a[0] for a in seg if bps(a[1], e) < JUMP_FROM), default=e_ms)
    d['leg_s'] = r1((s_ms - last_lo) / 1000)
    # доля времени в плюсе (цена ниже входа) до стопа, по тикам (время между тиками)
    pos = sum(seg[j + 1][0] - seg[j][0] for j in range(len(seg) - 1) if seg[j][1] < e)
    d['in_profit_pct'] = r1(100 * pos / max(1, s_ms - e_ms))
    # самый быстрый ход против за 1 мин и за 10 с (bps от входа, скользящее окно по тикам)
    for w, nm in ((60_000, 'v60'), (10_000, 'v10')):
        best, dq = 0.0, collections.deque()      # монотонная очередь минимумов окна
        for i in range(len(seg)):
            while dq and seg[dq[-1]][1] >= seg[i][1]: dq.pop()
            dq.append(i)
            while seg[i][0] - seg[dq[0]][0] > w: dq.popleft()
            best = max(best, (seg[i][1] - seg[dq[0]][1]) / e * 1e4)
        d[nm] = r1(best)
    # где цена через 60 мин после стопа: минутки tmin (середина минуты), bps от цены стопа и от входа
    tm = {m: (lo_, hi_) for m, lo_, hi_ in R['tmin']}
    m60 = (s_ms + 3_600_000) // 60000
    if m60 in tm:
        mid = (tm[m60][0] + tm[m60][1]) / 2
        d['p60_s'] = r1(bps(mid, s_px)); d['p60_e'] = r1(bps(mid, e))
    win = [tm[m] for m in range(s_ms // 60000 + 1, m60 + 1) if m in tm]
    if win:
        d['hi60_e'] = r1(bps(max(x[1] for x in win), e)); d['lo60_e'] = r1(bps(min(x[0] for x in win), e))
    d['cls'] = 'gap' if d['slip'] is not None and d['slip'] >= GAP_BPS else ('jump' if d['leg_s'] <= JUMP_S else 'steady')
    return d


def main():
    fd, outj, outc = sys.argv[1], sys.argv[2], sys.argv[3]
    allt, rows = [], []
    for w in WINS:
        facts = [json.loads(l) for l in open(os.path.join(fd, w + '.jsonl'), encoding='utf-8')]
        allt += [{'id': x['id'], 'kind': x['kind'], 'pnl': x['pnl'] * K} for x in facts]
        st = {x['id']: x for x in facts if x['kind'] == 'stop'}
        if not st: continue
        raw = json.load(gzip.open(os.path.join(fd, w + '-raw.json.gz'), 'rt', encoding='utf-8'))
        for n, R in enumerate(raw, 1):
            fid = '%s-%03d' % (w, n)
            if fid not in st: continue
            f = st[fid]
            R['ticks'] = [a for a in R['ticks']]
            row = {'id': fid, 'sym': f['sym'], 'entry': f['entry'], 'usd': round(f['pnl'] * K, 2), 'lots': len(f['lots']),
                   'lot_kinds': '/'.join(l['exits'][-1][0] if l['exits'] else '-' for l in f['lots']),
                   'sigdist': f.get('sigdist'), 'age_d': f['rule']['age_d'], 'n_mem': f['rule']['n_mem'], 'neigh_pierced': f['rule']['neigh_pierced'],
                   'min_from_pivot': f['rule']['min_from_pivot']}
            row.update(pre(R)); row.update(path(R, f))
            rows.append(row)
    win = [t['pnl'] for t in allt if t['pnl'] > 0]
    stp = [t['pnl'] for t in allt if t['kind'] == 'stop']
    oth = [t['pnl'] for t in allt if t['pnl'] <= 0 and t['kind'] != 'stop']
    trl = [t['pnl'] for t in allt if t['kind'] == 'trail']
    S = {'n': len(allt), 'sum': round(sum(t['pnl'] for t in allt), 2), 'wins': len(win), 'win_mean': round(sum(win) / len(win), 3),
         'stops': len(stp), 'stop_sum': round(sum(stp), 2), 'stop_mean': round(sum(stp) / len(stp), 3),
         'other_losers': len(oth), 'other_sum': round(sum(oth), 2), 'trail': len(trl), 'trail_sum': round(sum(trl), 2), 'trail_mean': round(sum(trl) / len(trl), 3),
         'rr_win': round(sum(win) / len(win) / abs(sum(stp) / len(stp)), 3), 'rr_trail': round(sum(trl) / len(trl) / abs(sum(stp) / len(stp)), 3),
         'wins_per_stop': round(abs(sum(stp) / len(stp)) / (sum(win) / len(win)), 2),
         'cls': {c: [sum(1 for r in rows if r.get('cls') == c), round(sum(r['usd'] for r in rows if r.get('cls') == c), 2)] for c in ('gap', 'jump', 'steady')}}
    json.dump({'summary': S, 'stops': rows}, open(outj, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    keys = list(dict.fromkeys(k for r in rows for k in r))
    with open(outc, 'w', newline='', encoding='utf-8') as fo:
        wr = csv.DictWriter(fo, keys); wr.writeheader(); wr.writerows(rows)
    print(json.dumps(S, ensure_ascii=False))


if __name__ == '__main__':
    main()
