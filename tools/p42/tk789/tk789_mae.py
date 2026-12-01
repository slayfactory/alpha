#!/usr/bin/env python3
"""TK-789 (поправка PS-1103, вопрос владельца «зачем нам ждать в таком сетапе 4%?»): по каждой сделке R2 01.01–24.09 — наибольший ход против от входа
лота 1 до первого тейка позиции (нет тейка — до выхода), в % и в NATR выхода (30 минуток до сигнальной); выигрышные / проигрышные; касание уровня
до этого момента. Только srv, stdlib; вход — факты `tk789_facts.sh`.
  python3 tk789_mae.py <каталог facts> <выход.json>
Деньги — на позицию 1 500 $ (В-238)."""
import gzip, json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import tk789_stops as S  # noqa: E402

K = 3.0
TH = (50, 100, 150, 200, 300)        # bps: 0,5 / 1 / 1,5 / 2 / 3 %


def one(f, R):
    fills = R['fills']
    en = [x for x in fills if x[1] == 0 and x[0] in ('e1', 'e2')][0]
    e_ms, e = en[2], en[3]
    tk = [x[2] for x in fills if x[0].startswith('take')]
    t_end = min(tk) if tk else R['exit_ms']
    seg = [a for a in R['ticks'] if e_ms <= a[0] <= t_end]
    mae = max((S.bps(a[1], e) for a in seg), default=0.0)
    touch = next((a[0] for a in R['ticks'] if a[0] >= e_ms and a[1] <= R['L']), None)
    natr = S.pre(R).get('natr')
    return {'id': f['id'], 'sym': f['sym'], 'kind': f['kind'], 'usd': round(f['pnl'] * K, 2), 'mae': round(max(0.0, mae), 1),
            'mae_natr': round(max(0.0, mae) / natr, 2) if natr else None, 'take': bool(tk),
            'touch_before_end': touch is not None and touch <= t_end, 'touch_min': round((touch - e_ms) / 60000, 2) if touch else None}


def main():
    fd, outp = sys.argv[1], sys.argv[2]
    rows = []
    for w in S.WINS:
        fl = [json.loads(x) for x in open(os.path.join(fd, w + '.jsonl'), encoding='utf-8')]
        raw = json.load(gzip.open(os.path.join(fd, w + '-raw.json.gz'), 'rt', encoding='utf-8'))
        rows += [one(f, R) for f, R in zip(fl, raw)]
    win = [r for r in rows if r['usd'] > 0]
    los = [r for r in rows if r['usd'] <= 0]
    stp = [r for r in rows if r['kind'] == 'stop']

    def dist(g):
        v = sorted(r['mae'] for r in g)
        q = lambda p: v[min(len(v) - 1, int(p * len(v)))]
        vn = sorted(r['mae_natr'] for r in g if r['mae_natr'] is not None)
        qn = lambda p: vn[min(len(vn) - 1, int(p * len(vn)))]
        return {'n': len(g), 'usd': round(sum(r['usd'] for r in g), 2), 'mean_bps': round(sum(v) / len(v), 1), 'p50': q(.5), 'p75': q(.75), 'p90': q(.9),
                'p95': q(.95), 'max': v[-1], 'natr_p50': qn(.5), 'natr_p90': qn(.9), 'natr_max': vn[-1]}

    over = {}
    for t in TH:
        w_ = [r for r in win if r['mae'] > t]
        l_ = [r for r in los if r['mae'] > t]
        over[t] = {'win_n': len(w_), 'win_usd': round(sum(r['usd'] for r in w_), 2), 'win_take_n': sum(1 for r in w_ if r['take']),
                   'lose_n': len(l_), 'lose_usd': round(sum(r['usd'] for r in l_), 2), 'stop_n': sum(1 for r in l_ if r['kind'] == 'stop')}
    big = sorted(win, key=lambda r: -r['mae'])[:12]
    S_ = {'winners': dist(win), 'losers': dist(los), 'stops': dist(stp), 'non_stop_losers': dist([r for r in los if r['kind'] != 'stop']),
          'over': over, 'stops_touch_before_stop': sum(1 for r in stp if r['touch_before_end']), 'stops_n': len(stp), 'top_winners_by_mae': big}
    json.dump({'summary': S_, 'rows': rows}, open(outp, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    print(json.dumps(S_, ensure_ascii=False, indent=0))


if __name__ == '__main__':
    main()
