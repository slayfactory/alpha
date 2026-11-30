#!/usr/bin/env python3
"""TK-780: разбор сделок прогона «Конструктора» — числа по каждой сделке и картинка (тики Binance USD-M + минутки). Только srv, движок не запускает.

  /opt/venv/bin/python tk780_review.py <метка> <каталог вывода> [--no-png] [--only 1,2,…]

Вход (всё уже лежит после прогона и упаковки): `/data/p42-review/<метка>/res/trades.json` (сделки движка), файлы сделок страницы
`/data/pages/ml/data/runs/<метка>/trades/<i>.json` (заявки `ord`, минутки, формат — tk745_orders.py / trades-app lib/bars.ts),
тики окна сделки `/data/pages/ml/data/book/<монета>-<вход_мс>.json` (tk753_book.py: сигнал − 60 мин … выход + 15 мин).
Выход: `trades.json` (строка на сделку, поля — ниже), `png/t<№>.png` (№ — по времени входа), `sheet.png` (все сделки мелко).

Шорт (граф side=short), простой P&L: часть размера S $ от входа p0 до выхода p1 даёт S·(1 − p1/p0). Ставка 500 $ (две части по 250 $).
МПП / МПУ — по тикам: кривая = закрытое + плавающее открытых частей до комиссий, на каждом тике в позиции.
Стоп-убыток и R:R план/факт — как trades-app lib/metrics.ts (жёсткий стоп `s`, % от входа); «рт-риск» — убыток при выходе по линии возврата
(первая цена заявки rt) — фактический стоп системы. После выхода — минутки 60 мин: глубина ниже уровня и дошла ли цена до первого тейка.
"""
import datetime as dt
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import position  # noqa: E402

STAKE = position.ENGINE_USD      # номинал движка (В-238: $ здесь — движка; на страницах × 3 = позиция 1 500 $)
REV = '/data/p42-review'
PAGE = '/data/pages/ml/data'
GMT4 = dt.timezone(dt.timedelta(hours=4))


def hm(ms):
    return dt.datetime.fromtimestamp(ms / 1000, tz=GMT4).strftime('%d.%m %H:%M:%S')


def bars(P):
    """Минутки файла сделки → [(t_ms, o, h, l, c) | None] (цены — float)."""
    gap, step, out, prev = set(P['g']), P['tick'] / 1e8, [], 0
    for k in range(P['n']):
        if k in gap: out.append(None); continue
        o = prev + P['o'][k]; c = o + P['c'][k]; hi = max(o, c) + P['h'][k]; lo = min(o, c) - P['l'][k]; prev = c
        out.append((P['t0'] + k * 60_000, o * step, hi * step, lo * step, c * step))
    return out


def ticks(B):
    tr, t, p, out = B['tr'], B['lo'], B['tr']['px0'], []
    for dtm, dp in zip(tr['t'], tr['p']):
        t += dtm; p += dp * tr['g']; out.append((t, p / 1e8))
    return out


def orders(P):
    """ord → список dict: роль, лот, тип, конец, время конца (мс эпохи), цена конца, причина, путь [(мс, цена, код)], размер исполнения $."""
    t0, res = P['t0'], []
    for o in P['ord']:
        path = [(t0 + o[9][i], o[9][i + 1] / 1e8, o[9][i + 2]) for i in range(0, len(o[9]), 3)]
        res.append({'role': o[0], 'lot': o[1], 'type': o[2], 'pm': o[3], 'end': o[4], 'end_ms': t0 + o[5] if o[5] else 0, 'px': o[6] / 1e8, 'why': o[7], 'path': path,
                    'fsz': o[11] / 1e6})
    return res


def one(r, P, B):
    od = orders(P)
    fills = sorted([o for o in od if o['end'] == 'f' and o['fsz'] > 0], key=lambda o: (o['end_ms'], 0 if o['role'] in ('e1', 'e2') else 1))
    ent = {o['lot']: o for o in fills if o['role'] in ('e1', 'e2')}
    exits = [o for o in fills if o['role'] not in ('e1', 'e2')]
    sz_in = sum(o['fsz'] for o in ent.values())
    p_in = sum(o['fsz'] * o['px'] for o in ent.values()) / sz_in      # средняя цена входа по долларам
    t_in, t_out = min(o['end_ms'] for o in ent.values()), max(o['end_ms'] for o in fills)
    gross = sum(o['fsz'] * (1 - o['px'] / ent[o['lot']]['px']) for o in exits if o['lot'] in ent)
    # кривая по тикам: события исполнений + тики между
    tk = ticks(B) if B else []
    ev = [(o['end_ms'], 0 if o['role'] in ('e1', 'e2') else 1, o) for o in fills]
    opn, real, mfe, mae, i = {}, 0.0, 0.0, 0.0, 0
    seq = sorted([(t, 2, p) for t, p in tk if t_in <= t <= t_out] + [(t, k, o) for t, k, o in ev], key=lambda x: (x[0], x[1]))
    for t, k, x in seq:
        if k == 0: opn[x['lot']] = [x['px'], x['fsz']]; p = x['px']
        elif k == 1:
            l = opn.get(x['lot'])
            if l:
                s = min(x['fsz'], l[1]); real += s * (1 - x['px'] / l[0]); l[1] -= s
                if l[1] <= 1e-9: del opn[x['lot']]
            p = x['px']
        else: p = x
        e = real + sum(s * (1 - p / p0) for p0, s in opn.values())
        mfe, mae = max(mfe, e), min(mae, e)
    # стоп и лестница, как lib/metrics.ts
    risk, rt_risk, sz = 0.0, 0.0, 0.0
    for lot, e in ent.items():
        st = next(o for o in od if o['role'] == 'stop' and o['lot'] == lot)
        risk += e['fsz'] * (st['path'][0][1] - e['px']) / e['px']
        rt = next((o for o in od if o['role'] == 'rt' and o['lot'] == lot), None)
        rt_risk += e['fsz'] * (rt['path'][0][1] - e['px']) / e['px'] if rt else float('nan')
        sz += e['fsz']
    tw = td = 0.0
    takes = [o for o in od if o['role'].startswith('take') and o['lot'] in ent]
    for o in takes:
        if o['pm'] > 0: tw += o['pm']; td += o['pm'] * (ent[o['lot']]['px'] - o['path'][0][1]) / ent[o['lot']]['px']
    fees = r['fees']; pnl = r['pnl']
    risk_usd = risk + fees; rt_usd = rt_risk + fees
    rr_plan = (td / tw) / (risk / sz) if tw and risk > 0 else None
    rr_plan_rt = (td / tw) / (rt_risk / sz) if tw and rt_risk > 0 else None
    lvl = r['lvl']; natr = r['natr']
    t1 = min((o['path'][0][1] for o in takes), key=lambda p: abs(p - p_in), default=None)      # ближний тейк
    # путь в сделке и после неё
    inside = [p for t, p in tk if t_in <= t <= t_out]
    lo_in = min(inside) if inside else min(r['entry_px'], r['exit_px'])
    hi_in = max(inside) if inside else max(r['entry_px'], r['exit_px'])
    cross, side = 0, None
    for p in inside:
        s = p < lvl
        if side is not None and s != side: cross += 1
        side = s
    bm = bars(P)
    k_out = (t_out - P['t0']) // 60_000
    post = [b for b in bm[k_out + 1:k_out + 61] if b]
    post30 = [b for b in bm[k_out + 1:k_out + 31] if b]
    lo60 = min((b[3] for b in post), default=None); hi60 = max((b[2] for b in post), default=None)
    lo30 = min((b[3] for b in post30), default=None)
    pre = [b for b in bm[max(0, (t_in - P['t0']) // 60_000 - 60):(t_in - P['t0']) // 60_000] if b]
    bps = lambda a, b: (a / b - 1) * 1e4
    t_lo60 = next((b[0] for b in post if b[3] == lo60), None)
    # касание уровня в сделке (шорт: цена ≤ уровня) — до него возврат `rt` не взведён, защита — только жёсткий стоп
    touch_ms = next((t for t, p in tk if t_in <= t <= t_out and p <= lvl), None)
    # после выхода: путь 30 мин — тики (окно тиков до выхода + 15 мин), дальше минутки; пробой = цена ≤ ближнего тейка
    path = [(t, p, p) for t, p in tk if t > t_out] ; t_tk_end = path[-1][0] if path else t_out
    path += [(b[0] + 30_000, b[2], b[3]) for b in bm[k_out + 1:k_out + 31] if b and b[0] + 60_000 > t_tk_end]
    path = [q for q in path if q[0] <= t_out + 30 * 60_000]
    bd = next((q for q in path if t1 and q[2] <= t1), None)
    up_before = max([q[1] for q in path if bd is None or q[0] <= bd[0]] or [x_p for x_p in [r['exit_px']]])
    rt_o = [o for o in fills if o['role'] == 'rt']
    rt_trig = rt_o[-1]['path'][-1][1] if rt_o else None
    above_s = None
    if rt_trig:      # сколько цена держалась выше порога возврата после исполнения rt (тики, до 15 мин)
        tb = next((t for t, p in tk if t > rt_o[-1]['end_ms'] and p < rt_trig), None)
        above_s = (tb - rt_o[-1]['end_ms']) / 1000 if tb else 900.0
    rt_ep = None
    if rt_trig:      # эпизод возврата, на котором сработал rt: непрерывно цена ≥ порога (назад от срабатывания и вперёд до первого тика ниже), с
        tf = rt_o[-1]['end_ms']; prev = [(t, p) for t, p in tk if t <= tf]
        st = tf
        for t, p in reversed(prev):
            if p < rt_trig: break
            st = t
        tb = next((t for t, p in tk if t > tf and p < rt_trig), None)
        rt_ep = ((tb if tb else tf + 900_000) - st) / 1000
    lo30n = (lvl - min(q[2] for q in path)) / lvl / natr if path else None
    return {
        'i': r['i'], 'sym': r['sym'], 'win': r['win'], 'side': 'short', 'kind': r['kind'],
        'entry_ms': t_in, 'exit_ms': t_out, 'entry_t': hm(t_in), 'exit_t': hm(t_out), 'hold_min': (t_out - t_in) / 60_000,
        'entry_px': p_in, 'e1_px': ent[0]['px'] if 0 in ent else None, 'e2_px': ent[1]['px'] if 1 in ent else None, 'n_entries': len(ent), 'size_usd': sz_in,
        'exit_px': r['exit_px'], 'exits': [(o['role'], round(o['fsz'], 2), o['px'], o['why']) for o in exits],
        'pnl': pnl, 'gross': r['gross'], 'gross_chk': gross, 'fees': fees,
        'stop_loss_usd': -risk_usd, 'rt_loss_usd': -rt_usd, 'rr_plan': rr_plan, 'rr_plan_rt': rr_plan_rt,
        'rr_real': pnl / risk_usd if risk_usd > 0 else None, 'rr_real_rt': pnl / rt_usd if rt_usd > 0 else None,
        'mfe_usd': mfe, 'mae_usd': mae, 'mfe_bps': mfe / sz_in * 1e4, 'mae_bps': mae / sz_in * 1e4,
        'lvl': lvl, 'dist_bps': bps(p_in, lvl), 'natr_pct': natr * 100, 'dist_natr': (p_in / lvl - 1) / natr,
        'take1_px': t1, 'take1_bps': bps(p_in, t1) if t1 else None, 'rt0_px': next((o['path'][0][1] for o in od if o['role'] == 'rt'), None),
        'n_takes': sum(1 for o in exits if o['role'].startswith('take')),
        'min_in_bps_vs_lvl': bps(lo_in, lvl), 'max_in_bps_vs_entry': bps(hi_in, p_in), 'cross': cross,
        'post60_lo_bps_vs_lvl': bps(lo60, lvl) if lo60 else None, 'post30_lo_bps_vs_lvl': bps(lo30, lvl) if lo30 else None,
        'post60_hi_bps_vs_exit': bps(hi60, r['exit_px']) if hi60 else None,
        'post60_lo_min': (t_lo60 - t_out) / 60_000 if t_lo60 else None,
        'post60_hit_t1': bool(t1 and lo60 is not None and lo60 <= t1),
        'post60_pnl_if_held': STAKE * (1 - post[-1][4] / p_in) - fees if post else None,
        'pre60_ret_bps': bps(pre[-1][4], pre[0][1]) if len(pre) > 1 else None,
        'touch_s': (touch_ms - t_in) / 1000 if touch_ms else None, 'rt_trig': rt_trig, 'rt_trig_bps_vs_lvl': bps(rt_trig, lvl) if rt_trig else None, 'above_rt_s': above_s, 'rt_episode_s': rt_ep,
        'rt_slip_bps': (rt_o[-1]['px'] / rt_trig - 1) * 1e4 if rt_o else None,
        'bd30_min': (bd[0] - t_out) / 60_000 if bd else None, 'up_before_bd_bps': bps(up_before, lvl), 'post30_lo_natr': lo30n,
        'f': r.get('f', {}), 'cluster': r.get('cluster'),
        'tick_n': len(inside), 'od': od, 'fills': fills,
        'stop0_px': sum(e['fsz'] * next(o for o in od if o['role'] == 'stop' and o['lot'] == l)['path'][0][1] for l, e in ent.items()) / sz_in,
        'fills_plot': [(o['end_ms'], 'take' if o['role'].startswith('take') else o['role'], o['px'], o['why']) for o in fills],
    }


def bars15(tk, a, b):
    """Тики → 15-секундные свечи [(t0_мс, o, h, l, c)] на [a, b]; пустые интервалы пропущены."""
    out, cur = [], None
    for t, p in tk:
        if t < a or t > b: continue
        k = t - (t - a) % 15_000
        if cur is None or cur[0] != k:
            if cur: out.append(tuple(cur))
            cur = [k, p, p, p, p]
        else: cur[2] = max(cur[2], p); cur[3] = min(cur[3], p); cur[4] = p
    if cur: out.append(tuple(cur))
    return out


def spec(x, tk):
    """Признаки общей спецификации разбора (b-tr0221-split.md): R — дистанция начального (жёсткого) стопа; пересечения цены входа — по
    закрытиям 15-с свечей в удержании; возврат через вход за 15 мин после выхода; откат против позиции до первого тейка / трейла, в R."""
    p0, R = x['entry_px'], x['stop0_px'] - x['entry_px']
    cross, sgn = 0, None
    for q in bars15(tk, x['entry_ms'], x['exit_ms']):
        if q[4] == p0: continue
        s = q[4] > p0
        if sgn is not None and s != sgn: cross += 1
        sgn = s
    first_tp = min([f[0] for f in x['fills_plot'] if f[1] == 'take' or f[3] == 'trail'] or [x['exit_ms']])
    adv = max([p for t, p in tk if x['entry_ms'] <= t <= first_tp] or [p0])
    after = [p for t, p in tk if x['exit_ms'] < t <= x['exit_ms'] + 15 * 60_000]
    ret = any(p < p0 for p in after) if x['pnl'] <= 0 else any(p > p0 for p in after)
    return {'R_px': R, 'cross15': cross, 'adv_R': (adv - p0) / R if R > 0 else None, 'ret15': ret,
            'after15_lo_bps': (min(after) / p0 - 1) * 1e4 if after else None, 'after15_hi_bps': (max(after) / p0 - 1) * 1e4 if after else None}


CATS = ('чистый пробой', 'честный стоп', 'флуктуация', 'другое')


def category(x):
    """Категории — b-tr0221-split.md. Стоп системы = выход rt (возврат за уровень) или жёсткий стоп; выход в плюсе — тейки / трейл / rt после тейков."""
    if x['pnl'] > 0:
        if x['n_takes'] > 0 or x['kind'] == 'trail':
            if x['adv_R'] is not None and x['adv_R'] >= 0.5: return 'флуктуация', 'плюс, но до первого тейка цена уходила против на %.1f R' % x['adv_R']
            return 'чистый пробой', 'тейков %d, выход %s' % (x['n_takes'], x['kind'])
        return 'другое', 'плюс без тейков'
    if x['touch_s'] is None and x['kind'] == 'stop' and not x['ret15']:
        return 'другое', 'уровень не тронут, жёсткий стоп 4 %'
    if x['cross15'] >= 2: return 'флуктуация', 'пила: цена пересекла вход %d раз' % x['cross15']
    if x['ret15']: return 'флуктуация', 'после выхода цена вернулась ниже входа за 15 мин (до %+.0f bps от входа)' % x['after15_lo_bps']
    return 'честный стоп', 'уровень устоял, ниже входа за 15 мин не вернулась'


def money(v):
    return ('%+.2f' % v).replace('.', ',')


def plot(x, P, B, path):
    import matplotlib
    matplotlib.use('Agg')
    import matplotlib.dates as mdates
    import matplotlib.pyplot as plt
    plt.rcParams['text.parse_math'] = False
    a, b = x['entry_ms'] - 30 * 60_000, x['exit_ms'] + 15 * 60_000
    tk = ticks(B) if B else []
    br = bars15(tk, a, b)
    if not br: br = [q for q in bars(P) if q and a <= q[0] <= b]
    D = lambda ms: dt.datetime.fromtimestamp(ms / 1000, tz=GMT4).replace(tzinfo=None)
    fig, ax = plt.subplots(figsize=(14, 7), dpi=100)
    w = (15 if len(br) > 1 and min(br[i + 1][0] - br[i][0] for i in range(len(br) - 1)) < 60_000 else 60) / 86400
    for t, o, h, l, c in br:
        col = '#26a69a' if c >= o else '#ef5350'
        ax.vlines(D(t) + dt.timedelta(days=w / 2), l, h, color=col, lw=0.7)
        ax.add_patch(plt.Rectangle((mdates.date2num(D(t)) + w * 0.1, min(o, c)), w * 0.8, max(abs(c - o), 1e-12), color=col, lw=0))
    od = x['od']
    tps = sorted({o['path'][0][1] for o in od if o['role'].startswith('take')})
    near = [p for p in tps if abs(p / x['entry_px'] - 1) < 0.03]
    rt = next((o for o in od if o['role'] == 'rt'), None)
    ys = [q[2] for q in br] + [q[3] for q in br] + [x['lvl'], x['entry_px']] + near + ([rt['path'][0][1]] if rt else [])
    y0, y1 = min(ys), max(ys)
    ax.axvspan(D(x['entry_ms']), D(x['exit_ms']), color='#ffd54f', alpha=0.18, lw=0)
    ax.axhline(x['lvl'], color='#777', ls='--', lw=1.3, label='уровень %.6g' % x['lvl'])
    ax.axhline(x['entry_px'], color='#1565c0', lw=1.3, label='вход %.6g (%d ч.)' % (x['entry_px'], x['n_entries']))
    for p in near: ax.axhline(p, color='#2e7d32', lw=0.8, ls=':', alpha=0.9)
    if near: ax.plot([], [], color='#2e7d32', ls=':', label='тейки (%d)' % len(tps))
    st = x['stop0_px']
    if st <= y1 + (y1 - y0) * 0.5:
        ax.axhline(st, color='#c62828', lw=1.5, label='начальный стоп %.6g' % st); ys.append(st)
    else:
        ax.annotate('начальный стоп %.6g (+%.0f bps от входа) — выше графика' % (st, (st / x['entry_px'] - 1) * 1e4), xy=(0.5, 0.985), xycoords='axes fraction',
                    ha='center', va='top', fontsize=10, color='#c62828', weight='bold')
    if rt: ax.axhline(rt['path'][0][1], color='#c62828', lw=1, ls='-.', label='выход rt до тейка: возврат за уровень +0,2 %% (%.6g); после тейка — сам уровень' % rt['path'][0][1])
    lim = y1 + (y1 - y0) * 0.5
    for o in od:      # путь стопа после тейков / трейла — оранжевая ступенька
        if o['role'] != 'stop' or len(o['path']) < 2: continue
        pts = o['path'][1:] + [(o['end_ms'] or x['exit_ms'], o['path'][-1][1], -1)]
        xs, yv = [], []
        for (t, p, _), (t2, _, _) in zip(pts[:-1], pts[1:]):
            if p <= lim: xs += [D(t), D(t2)]; yv += [p, p]
        if xs: ax.plot(xs, yv, color='#ef6c00', lw=1.6); ys += yv
    ax.plot([], [], color='#ef6c00', lw=1.6, label='стоп после тейков / трейл')
    for o in x['fills_plot']:
        m, c, s = ('v', '#1565c0', 70) if o[1] in ('e1', 'e2') else ('o', '#2e7d32', 30) if o[1] == 'take' else (None, None, 0)
        if m: ax.scatter([D(o[0])], [o[2]], marker=m, s=s, color=c, edgecolor='k', lw=0.4, zorder=5)
    ax.scatter([D(x['exit_ms'])], [x['exit_px']], marker='x', s=120, color='k', lw=2.2, zorder=6, label='выход %.6g (%s)' % (x['exit_px'], x['kind']))
    y0, y1 = min(ys), max(ys); pad = (y1 - y0) * 0.06 or y1 * 1e-3
    ax.set_ylim(y0 - pad, y1 + pad); ax.set_xlim(D(a), D(b))
    ax.xaxis.set_major_formatter(mdates.DateFormatter('%H:%M')); ax.grid(alpha=0.25)
    ax.set_xlabel('GMT+4, %s · свечи 15 с по тикам Binance USD-M · жёлтое — удержание' % D(x['entry_ms']).strftime('%d.%m.%Y'))
    ax.set_title('#%02d %s шорт · %s→%s GMT+4 · P&L %s $ · R %s · %s · %s мин\n%s: %s'
                 % (x['n'], x['sym'], x['entry_t'], x['exit_t'][6:], money(x['pnl']), ('%.2f' % x['rr_real']).replace('.', ','), x['kind'],
                    ('%.1f' % x['hold_min']).replace('.', ','), x['cat'], x['why']), fontsize=11)
    ax.legend(loc='lower left', fontsize=8.5)
    if x['hold_min'] < 3 and tk:      # короткая сделка — тики крупно
        za, zb = x['entry_ms'] - 60_000, x['exit_ms'] + 120_000
        z = [(t, p) for t, p in tk if za <= t <= zb]
        if z:
            ins = ax.inset_axes([0.70, 0.60, 0.29, 0.36])
            ins.plot([D(t) for t, _ in z], [p for _, p in z], color='#455a64', lw=0.7)
            for yv, c, ls in ((x['lvl'], '#777', '--'), (x['entry_px'], '#1565c0', '-')): ins.axhline(yv, color=c, ls=ls, lw=1)
            if rt: ins.axhline(rt['path'][0][1], color='#c62828', ls='-.', lw=1)
            ins.axvspan(D(x['entry_ms']), D(x['exit_ms']), color='#ffd54f', alpha=0.3, lw=0)
            ins.scatter([D(x['exit_ms'])], [x['exit_px']], marker='x', s=60, color='k', lw=1.8, zorder=6)
            ins.xaxis.set_major_formatter(mdates.DateFormatter('%H:%M:%S')); ins.tick_params(labelsize=7); ins.set_title('тики: −1 мин … +2 мин', fontsize=8)
    fig.tight_layout(); fig.savefig(path); plt.close(fig)


def main():
    a = sys.argv[1:]
    tag, out = a[0], a[1]
    only = {int(v) for v in a[a.index('--only') + 1].split(',')} if '--only' in a else None      # номера сделок для картинок (P1 — 1…21)
    os.makedirs(os.path.join(out, 'png'), exist_ok=True)
    R = sorted(json.load(open(os.path.join(REV, tag, 'res/trades.json'))), key=lambda r: r['entry_ms'])
    rows = []
    for n, r in enumerate(R, 1):
        P = json.load(open(os.path.join(PAGE, 'runs', tag, 'trades', '%d.json' % r['i'])))
        bf = os.path.join(PAGE, 'book', '%s-%d.json' % (r['sym'], r['entry_ms']))
        B = json.load(open(bf)) if os.path.exists(bf) else None
        x = one(r, P, B); x['n'] = n
        x.update(spec(x, ticks(B) if B else []))
        x['cat'], x['why'] = category(x)
        if '--no-png' not in a and (not only or n in only): plot(x, P, B, os.path.join(out, 'png', 't%02d.png' % n))
        x.pop('od'); x.pop('fills'); rows.append(x)
    json.dump(rows, open(os.path.join(out, 'trades.json'), 'w'), ensure_ascii=False, indent=0)
    print('сделок %d, Σ %.2f $, max |gross − gross_chk| %.4f $, без тиков %d' % (len(rows), sum(x['pnl'] for x in rows), max(abs(x['gross'] - x['gross_chk']) for x in rows),
                                                                                 sum(1 for x in rows if not x['tick_n'])))
    if '--no-png' not in a and not only: sheet(out, len(rows))


def sheet(out, n):
    from PIL import Image
    fs = sorted(os.listdir(os.path.join(out, 'png')))
    W, H, cols = 440, 224, 6
    im = Image.new('RGB', (W * cols, H * ((len(fs) + cols - 1) // cols)), 'white')
    for k, f in enumerate(fs):
        t = Image.open(os.path.join(out, 'png', f)).convert('RGB'); t.thumbnail((W, H))
        im.paste(t, ((k % cols) * W, (k // cols) * H))
    im.save(os.path.join(out, 'sheet.png'))


if __name__ == '__main__':
    main()
