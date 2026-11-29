#!/usr/bin/env python3
"""TK-759 §4.2: гейт оценки портфеля в браузере против движка. Алгоритм — как `tick.rs` (портфель): сигналы по времени (мс), монета занята, пауза монеты `c` и после `m` стопов подряд,
общая пауза после `s_glob` стопов за `w` мин, мест `p`; отказанный сетап пробует следующую сохранённую строку Парето, прошедшую набор (поздние доминируемые минуты не хранятся — оценка).
Вход: universe.json с `R.g`, `R.h` (tk754_pack.py при TK759_PORT=1) и result.json движка (/data/p42-tk754/recalc/*/). Допуск: ≤ 3 % сделок и ≤ 5 $ Σ.
  python tk759_port_gate.py <universe.json> <каталог с */result.json>
"""
import sys
import json, glob, heapq, bisect
U = json.load(open(sys.argv[1] if len(sys.argv) > 1 else 'universe2.json', encoding='utf-8'))
S, R = U['S'], U['R']
NAX = 10; LO = 2 ** 30
def unq(q, a):
    lo = q % LO
    return (lo >> (5 * a)) & 31 if a < 6 else (((q - lo) // LO) >> (5 * (a - 6))) & 31
nS = len(S['w'])
Rq = [[unq(q, a) for a in range(NAX)] for q in R['q']]
STOP = U['kinds'].index('stop')
SIG = [R['t'][r] * 60000 + R['g'][r] for r in range(len(R['t']))]
def passes(r, need, zb):
    if not (R['z'][r] & zb): return False
    v = Rq[r]
    return all(v[a] >= need[a] for a in range(NAX))
MIN = 60000
def run(q, zone, retry=True, c=5, m=3, mm=60, sg=4, w=10, ww=60, p=3, busy_on=True):
    zb = 1 << zone; heap = []
    for i in range(nS):
        for r in range(S['r0'][i], S['r0'][i+1]):
            if passes(r, q, zb):
                if R['d'][r] >= 0: heapq.heappush(heap, (SIG[r], U['syms'][S['s'][i]], S['l'][i], i, r))
                break
    busy = {}; cool = {}; cp = {}; streak = {}; gst = []; gp = 0; opn = []; out = []; rej = [0]*5
    while heap:
        t, sym, lv, i, r = heapq.heappop(heap)
        while opn and opn[0][0] <= t:
            ex, sy, kind = heapq.heappop(opn)
            busy[sy] = False; cool[sy] = ex + c*MIN
            if kind == STOP:
                streak[sy] = streak.get(sy, 0) + 1
                if streak[sy] >= m: cp[sy] = ex + mm*MIN; streak[sy] = 0
                gst.append(ex)
                while gst and ex >= gst[0] + w*MIN: gst.pop(0)
                if len(gst) >= sg:
                    if ww > 0: gp = ex + ww*MIN
                    gst = []
            else: streak[sy] = 0
        k = None
        if busy_on and busy.get(sym): k = 1
        elif t < cool.get(sym, 0) or t < cp.get(sym, 0): k = 2
        elif t < gp: k = 3
        elif len(opn) >= p: k = 4
        if k is not None:
            rej[k] += 1
            if retry:
                for r2 in range(r+1, S['r0'][i+1]):
                    if R['d'][r2] >= 0 and SIG[r2] > t and passes(r2, q, zb):
                        heapq.heappush(heap, (SIG[r2], sym, lv, i, r2)); break
            continue
        busy[sym] = True; heapq.heappush(opn, (t + R['h'][r], sym, R['x'][r])); out.append(r)
    return out, rej
NATR=["0.05","0.1","0.15","0.2","0.25","0.3","0.35","0.4","0.45","0.5","0.55","0.6","0.65","0.7","0.75","0.8","0.85","0.9","0.95","1"]
T1H=["0.1","0.2","0.3","0.5","0.75","1","2"]; T24=["3","6","12","24","48"]; WAIT=["5","10","15","30","60","120"]; RS=["1000","900","800","700","600","500"]
ZONES=["0.05","0.1","0.15","0.2","0.25","0.3","0.4","0.5","0.75","1","1.5","2"]
def q_of(keys):
    kv = dict(x.split('=') for x in keys.split())
    ix = lambda arr, v: 0 if v == '0' else arr.index(v)+1
    q = [ix(NATR, kv['natr_min']), ix(T1H, kv['t1h']), ix(T24, kv['t24']), ix(WAIT, kv['fw']), 0, int(kv['ft']), int(kv['fc']), 0, 0, 0]
    if 'nq' in kv:
        a = 7 if kv['nq'] == '1' and kv.get('nb', '1440') == '1440' else 8 if kv['nq'] == '1' else 9
        q[a] = RS.index(kv['nr']) + 1
    if kv['fm'] != '0': q[4] = ["10","25","50"].index(kv['fm']) + 1
    return q, ZONES.index(kv['e'])
def eng_sets():
    for f in sorted(glob.glob((sys.argv[2] if len(sys.argv) > 2 else 'eng') + '/*/result.json')):
        d = json.load(open(f, encoding='utf-8'))
        if 'natr_min' not in d['keys']: continue
        yield d, *q_of(d['keys'])
if __name__ == '__main__':
    for d, q, z in eng_sets():
        o, rej = run(q, z, True)
        n, s = len(o), sum(R['n'][r] for r in o) / 1e4
        ok = abs(n - d['n']) <= 0.03 * d['n'] and abs(s - d['sum']) <= 5
        print('%s зона %d · движок %d / %.2f $ · оценка %d / %.2f $ · Δ %+d сд. (%.1f %%), %+.2f $ · %s' % (q, z, d['n'], d['sum'], n, s, n - d['n'], 100 * abs(n - d['n']) / max(1, d['n']), s - d['sum'], 'сдан' if ok else 'НЕ СДАН'))
