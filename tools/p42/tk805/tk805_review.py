#!/usr/bin/env python3
"""TK-805: «Разбор» сделок R2 01.07–30.09 на «Сделках» (:8090, период «01.07–30.09», data/trades-q3) — класс минуса, вид выхода, месяц и текст по каждой сделке.
Факты — tk805_facts.py (формат TK-797), тексты — docs/findings/p42-q3-trades-review/texts.json ({id факта: текст}, написаны по фактам вручную).
Деньги — В-238 (position.py): $ на позицию 1 500 $, % от маржи 500 $; расстояния в текстах — % цены, не bps.

  python tk805_review.py brief <каталог facts> <index.json>                                    # строка фактов на сделку (для написания текстов)
  python tk805_review.py build <каталог facts> <index.json> <texts.json> <выход review.json>   # review.json рядом с index.json набора; сделка без текста — ошибка
"""
from __future__ import annotations

import datetime
import glob
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
import position as P  # noqa: E402

GMT4 = 4 * 3600      # время страницы — GMT+4
MONTH_RU = {7: 'июль', 8: 'август', 9: 'сентябрь'}
# классы минуса TK-798 (`tk798_losers.cls`); класс F («плюс только у движка») к исправленному движку TK-800 не относится — выход уже по стороне покупателя
CLS_RU = {'S1': 'стоп без касания уровня', 'S2': 'стоп после касания', 'D1': 'лот 2 вышел у уровня после тейка лота 1', 'T': 'прочие с тейками',
          'R1': 'возврат, убыток = комиссия', 'R2': 'возврат, минус от лота 2', 'R3': 'возврат, лот 1 вошёл ниже порога', 'R4': 'возврат, лот 1 выше порога, выход выше входа'}
XK_RU = {'stop': 'стоп', 'rt': 'возврат к уровню', 'trail': 'трейл', 'take': 'тейки', 'other': 'прочее'}


def load_facts(d):
    F = []
    for fp in sorted(glob.glob(os.path.join(d, '*.jsonl'))):
        F += [json.loads(x) for x in open(fp, encoding='utf-8') if x.strip()]
    return F


def cls(f):
    """Класс минусовой сделки — как tk798_losers.cls, без F; плюсовая или ноль — None."""
    if f['pnl'] >= 0:
        return None
    lots = f['lots']
    l1, l2 = lots[0], (lots[1] if len(lots) > 1 else None)
    if f['kind'] == 'stop':
        return 'S1' if all(x.get('touch_s') is None for x in lots) else 'S2'
    if f['rule'].get('d1'):
        return 'D1'
    if f['takes'] > 0 or f['kind'] == 'trail':
        return 'T'
    if all(x['gross'] >= 0 for x in lots):
        return 'R1'
    if l2 and l1['gross'] >= 0 and l2['gross'] < 0:
        return 'R2'
    return 'R3' if l1['e_L'] < 20 else 'R4'


def exit_kind(f):
    """Вид выхода для фильтра: стоп / трейл / rt без тейков / тейки (были тейки, остаток вышел по rt) / прочее."""
    k = f['kind']
    if k in ('stop', 'trail'):
        return k
    if k == 'rt':
        return 'take' if f['takes'] > 0 else 'rt'
    return 'other'


def match(F, idx):
    """факт → № сделки страницы по (монета, время входа мс); всё обязано сойтись один к одному."""
    c = {k: j for j, k in enumerate(idx['cols'])}
    by = {(a[c['sym']], a[c['entry_ms']]): a for a in idx['trades']}
    out = {}
    for f in F:
        a = by.get((f['sym'], f['entry_ms']))
        assert a is not None, ('нет сделки на странице', f['id'], f['sym'], f['entry_ms'])
        assert abs(a[c['pnl']] - (f['gross'] - f['fees'])) < 1e-3, ('P&L факта ≠ страницы', f['id'], a[c['pnl']], f['gross'] - f['fees'])
        out[f['id']] = a[c['i']]
    assert len(out) == len(idx['trades']) == len(set(out.values())), ('сделок фактов и страницы не поровну', len(out), len(idx['trades']))
    return out


def pc(bps):
    return None if bps is None else round(bps / 100.0, 2)


def brief_line(f, i):
    usd = P.usd(f['gross'] - f['fees'])
    ex = []
    for x in f['lots']:
        ex.append('L%d %s e%+.2f%% [%s] mfe %.2f%% @%ss mae %.2f%% @%ss touch %s net %+.2f$' % (
            x['lot'] + 1, x['role'], pc(x['e_L']), ' '.join('%s%s@%+.2f%%/%ss' % (e[0], ('(' + e[1] + ')') if e[1] and e[1] != e[0] else '', pc(e[2]), e[3]) for e in x['exits']),
            pc(x.get('mfe') or 0), x.get('mfe_s'), pc(x.get('mae') or 0), x.get('mae_s'), x.get('touch_s'), P.usd(x['net'])))
    pa, po, ru = f.get('path') or {}, f.get('post') or {}, f['rule']
    wi = f.get('whatif') or {}
    best = max(((k, v[0]) for k, v in wi.items() if v[1] == 0), key=lambda z: z[1], default=None)
    return ' | '.join(str(z) for z in [
        f['id'], i, f['sym'][:-4], f['entry'][5:16], f['kind'] + '/' + str(f['takes']), '%+.2f$ %+.2f%%' % (usd, P.pct(usd)), 'fee %.2f$' % P.usd(f['fees']), cls(f) or '+',
        'sig %+.2f%%' % (pc(f['sigdist']) or 0), 'hold %.0fs' % f['hold_s'], ' ; '.join(ex), 'maePre %s%%' % pc(pa.get('mae_pre')), 'minL %s%%' % pc(pa.get('min_L')),
        'p60L %s..%s%%' % (pc(po.get('post60_lo_L')), pc(po.get('post60_hi_L'))), 'p240L %s..%s%%' % (pc(po.get('post240_lo_L')), pc(po.get('post240_hi_L'))),
        'tpFar %s%%' % pc(f.get('tp_far_L')), 'nb %d/%d' % (ru['neigh'], ru['neigh_pierced']), 'piv %smin age %sd' % (ru['min_from_pivot'], ru['age_d']),
        'd1' if ru.get('d1') else '', 'e2x:' + ','.join(f.get('e2_cancel') or []), 'rtd %s' % ru.get('rt_dms'),
        'best %s %+.2f$' % (best[0], P.usd(best[1])) if best else ''])


def build(F, idx, texts):
    ids = match(F, idx)
    miss = [f['id'] for f in F if not (texts.get(f['id']) or '').strip()]
    assert not miss, ('нет текста разбора', miss)
    out = {}
    for f in F:
        m = datetime.datetime.fromtimestamp(f['entry_ms'] / 1000 + GMT4, datetime.timezone.utc).month      # месяц — по времени входа GMT+4, как время в таблице страницы
        t = texts[f['id']].strip()
        assert 'bps' not in t and ' bp' not in t, ('в тексте bps — владелец читает $ и %', f['id'])
        out[str(ids[f['id']])] = dict(fid=f['id'], m=m, xk=exit_kind(f), cls=cls(f), t=t)
    return dict(v=1, months={str(k): v for k, v in MONTH_RU.items()}, xk=XK_RU, cls=CLS_RU, trades=out)


def main(a):
    if len(a) < 3:
        raise SystemExit(__doc__)
    F = load_facts(a[1])
    idx = json.load(open(a[2], encoding='utf-8'))
    if a[0] == 'brief':
        ids = match(F, idx)
        for f in sorted(F, key=lambda f: f['entry_ms']):
            print(brief_line(f, ids[f['id']]))
        return 0
    if a[0] == 'build' and len(a) == 5:
        r = build(F, idx, json.load(open(a[3], encoding='utf-8')))
        json.dump(r, open(a[4], 'w', encoding='utf-8', newline='\n'), ensure_ascii=False, separators=(',', ':'))
        tr = r['trades'].values()
        print('review.json: сделок %d, с текстом %d, классы %s' % (len(r['trades']), sum(1 for x in tr if x['t']), {k: sum(1 for x in tr if x['cls'] == k) for k in CLS_RU}))
        return 0
    raise SystemExit(__doc__)


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
