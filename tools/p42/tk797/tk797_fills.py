#!/usr/bin/env python3
"""TK-797 этап В, srv: проверки исполнения по всем сделкам (raw окна из tk797_facts.py + сторона сделки из склада тиков).
(1) Сторона: рыночная ПОКУПКА (выход шорта: rt, стоп, безубыток, трейл, nx/tu/tx, exit) исполняется по первой сделке покупателя-агрессора
    (is_buyer_maker = 0, цена аска) не раньше момента исполнения движка; рыночная ПРОДАЖА (вход e1 / e2) — по первой сделке продавца-агрессора
    (is_buyer_maker = 1, бид). Проскальзывание 1 bp — как у движка. Δ$ = валовый лота с исправленными ценами − валовый движка (комиссия та же).
(2) Цена вне тиков: сырая цена исполнения (без 1 bp) вне [мин, макс] тиков в ±5 мс от момента исполнения.
(3) `rt` взведён поздно: касание L (первая сделка ≤ L после сигнала, включая тик входа) раньше входа лота или раньше постановки `rt` лота > 5 мс;
    оценка — мини-симулятор лота со взведённым с касания `rt` (как simlot TK-795: тейки, `rt` L+20 / L после тейка, стоп, +4 мс, 1 bp).
  python3 tk797_fills.py <facts dir> > fills.json"""
import bisect, glob, gzip, json, os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.argv, _a = sys.argv[:1], sys.argv[1:]
import tk797_facts as T  # noqa: E402  (подмена load, read_zip n2)
B = T.B
d = _a[0]
BUY_EXIT = ('rt', 'stop', 'nx', 'tu', 'tx', 'exit', 'trail_limit')
FEE_T, FEE_M = 3.15e-4, 1.26e-4
_tc = {}


def side_ticks(sym, lo, hi):
    k = (sym, lo // 3600_000)
    t, p, q, s, qd, miss, fl = B.ticks_window(sym, lo, hi)
    return t, p, s


def first_side(t, p, s, ms, want):
    i = bisect.bisect_left(t, ms)
    for j in range(i, len(t)):
        if s[j] == want: return t[j], p[j]
    return None, None


def sim_armed(R, lot, arm_ms):
    """лот как simlot TK-795, но `rt` взведён с arm_ms (касание до входа лота)"""
    L = R['L']; tk = R['ticks']; ts = [a[0] for a in tk]
    en = [f for f in R['fills'] if f[1] == lot and f[0] in ('e1', 'e2')][0]
    e_ms, e, size = en[2], en[3], en[4]
    stop = [p[3] for p in R['places'] if p[0] == 'stop' and p[1] == lot and p[5] == 'entry'][0]
    takes = sorted([(p[3], p[4]) for p in R['places'] if p[0].startswith('take') and p[1] == lot], key=lambda x: -x[0])
    rem = size; g = 0.0; fee = size / 1e6 * FEE_T; filled = 0; pend = None
    thr0 = L + L * 20 / 1e4
    for j in range(bisect.bisect_left(ts, e_ms), len(tk)):
        ms, p = tk[j]
        if pend is not None:
            if ms >= pend:
                x = p * (1 + 1e-4); g += rem / 1e6 * (e - x) / e; fee += rem / 1e6 * FEE_T
                return g - fee, 'closed'
            continue
        if p >= stop: pend = ms + 4; continue
        while takes and p < takes[0][0]:
            tp, sz = takes.pop(0); filled += 1; rem -= sz; g += sz / 1e6 * (e - tp) / e; fee += sz / 1e6 * FEE_M
        if rem <= 0: return g - fee, 'closed'
        if ms >= arm_ms and p >= (L if filled else thr0): pend = ms + 4
    x = tk[-1][1]; g += rem / 1e6 * (e - x) / e; fee += rem / 1e6 * FEE_T
    return g - fee, 'open'


res = {'trades': [], 'n': 0}
for fp in sorted(glob.glob(os.path.join(d, '*-raw.json.gz'))):
    win = os.path.basename(fp)[:-12]
    F = [json.loads(l) for l in open(os.path.join(d, win + '.jsonl'), encoding='utf-8')]
    RAW = json.load(gzip.open(fp, 'rt', encoding='utf-8'))
    for f, R in zip(F, RAW):
        res['n'] += 1
        L = R['L']; sym = R['sym']
        fl = sorted(R['fills'], key=lambda x: x[2])
        lo = min(x[2] for x in fl) - 2000; hi = max(x[2] for x in fl) + 120_000
        t, p, s = side_ticks(sym, lo, hi)
        row = {'id': f['id'], 'sym': sym, 'kind': f['kind'], 'pnl': f['pnl'], 'side_d': 0.0, 'side_entry_d': 0.0, 'side_exit_d': 0.0, 'outside': [], 'late_rt': []}
        for lot in sorted({x[1] for x in fl}):
            lf = [x for x in fl if x[1] == lot]
            en = [x for x in lf if x[0] in ('e1', 'e2')][0]
            e_eng = en[3]
            # (1) сторона входа: продажа — первая сделка продавца-агрессора (s = 1) не раньше момента входа
            tt, pp = first_side(t, p, s, en[2], 1)
            e_cor = min(e_eng, pp * (1 - 1e-4)) if pp else e_eng   # не лучше движка: исправляем только оптимизм
            g_eng = g_cor = 0.0; dex = 0.0
            for x in lf:
                if x is en: continue
                xe = x[3]; xc = xe
                if x[0] in BUY_EXIT:
                    tb, pb = first_side(t, p, s, x[2], 0)
                    if pb: xc = max(xe, pb * (1 + 1e-4))       # не лучше движка: исправляем только оптимизм
                g_eng += x[4] / 1e6 * (e_eng - xe) / e_eng
                g_cor += x[4] / 1e6 * (e_cor - xc) / e_cor
                dex += x[4] / 1e6 * (xe - xc) / e_eng
            row['side_d'] += g_cor - g_eng; row['side_exit_d'] += dex; row['side_entry_d'] += (g_cor - g_eng) - dex
            # (2) сырая цена вне тиков ±5 мс
            for x in lf:
                if x[0].startswith('take'): continue
                raw = x[3] / (1 - 1e-4) if x[0] in ('e1', 'e2') else x[3] / (1 + 1e-4)
                i0 = bisect.bisect_left(t, x[2] - 5); i1 = bisect.bisect_right(t, x[2] + 5)
                w = p[i0:i1]
                if w and (raw < min(w) * 0.99995 or raw > max(w) * 1.00005):
                    row['outside'].append([x[0], lot, round((raw / L - 1) * 1e4, 1), round((min(w) / L - 1) * 1e4, 1), round((max(w) / L - 1) * 1e4, 1)])
            # (3) касание до входа лота / `rt` взведён поздно
            ts = [a[0] for a in R['ticks']]
            i = bisect.bisect_left(ts, R['sig_ms'])
            tch = next((a[0] for a in R['ticks'][i:] if a[1] <= L), None)
            rtp = [pl[2] for pl in R['places'] if pl[0] == 'rt' and pl[1] == lot]
            if tch is not None:
                need = max(tch, en[2])
                got = min(rtp) if rtp else None
                exited_before = min(x[2] for x in lf if x is not en) if len(lf) > 1 else None
                if (got is None and (exited_before is None or exited_before > need + 5)) or (got is not None and got - need > 5):
                    net_eng = sum(x[4] / 1e6 * (e_eng - x[3]) / e_eng for x in lf if x is not en) - en[4] / 1e6 * FEE_T \
                        - sum(x[4] / 1e6 * (FEE_M if x[0].startswith('take') else FEE_T) for x in lf if x is not en)
                    est, st = sim_armed(R, lot, need)
                    row['late_rt'].append([lot, en[0], tch - en[2], None if got is None else got - need, round(est - net_eng, 3), st])
        row['side_d'] = round(row['side_d'], 4); row['side_exit_d'] = round(row['side_exit_d'], 4); row['side_entry_d'] = round(row['side_entry_d'], 4)
        res['trades'].append(row)
json.dump(res, sys.stdout, ensure_ascii=False)
