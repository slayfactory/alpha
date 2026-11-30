import gzip, json, datetime, bisect, math
from load import D, fmt, bps

TFM, K, D_PM, TAU_PM = 30, 2, 800, 200


def pierce_tol(tick, px):
    return tick if tick > 0 and tick * 100000 <= 50 * abs(px) else 0


def bars30(R):
    mc = R['mc']; m0 = mc['m0']; o, h, l, c = mc['o'], mc['h'], mc['l'], mc['c']
    n = len(o)
    b0 = m0 // TFM
    nb = (m0 + n) // TFM - b0
    B = {}
    for bi in range(nb):
        b = b0 + bi
        first = True
        for m in range(b * TFM, (b + 1) * TFM):
            j = m - m0
            if j < 0 or j >= n or o[j] == 0: continue
            if first:
                B[b] = [o[j], h[j], l[j], c[j]]; first = False
            else:
                v = B[b]
                if h[j] > v[1]: v[1] = h[j]
                if l[j] < v[2]: v[2] = l[j]
                v[3] = c[j]
    return B


def pivots(B):
    """short frame: pivot = strict local min of low among ±K bars, activated when high >= low*(1+d) before any close below"""
    out = []
    for h in sorted(B):
        ok = all((h + j) in B for j in range(-K, K + 1))
        if not ok: continue
        ph = B[h][2]
        if any(B[h - j][2] <= ph or B[h + j][2] <= ph for j in range(1, K + 1)): continue
        thr = ph + ph * D_PM // 100000
        act = None
        j = h + 1
        while (j in B) or (j - 1 in B and j - 1 > h):
            if j in B:
                if B[j][3] < ph: break
                if B[j][1] >= thr:
                    act = max(j, h + K); break
            j += 1
            if j > h + 400: break
        if act is None: continue
        out.append({'bar': h, 'px': ph, 'act': act, 'conf': (act + 1) * TFM})
    return out


def ext_minute(R, p):
    mc = R['mc']; m0 = mc['m0']; l = mc['l']; o = mc['o']
    for m in range(p['bar'] * TFM, (p['bar'] + 1) * TFM):
        j = m - m0
        if 0 <= j < len(l) and o[j] != 0 and l[j] == p['px']: return m
    return p['bar'] * TFM


def tick_of(R):
    t = R['tick'][0]
    return int(t.split('tick_e8=')[1].split(';')[0])


def pierce_status(R, px, conf_min, upto_min, tick):
    """min minute low after conf (<upto): first pierce beyond tol, first 30m close below px - tol (cl_tol=tol with pp)"""
    mc = R['mc']; m0 = mc['m0']; l = mc['l']; o = mc['o']
    tol = pierce_tol(tick, px)
    pierce = None; minlow = None
    for m in range(max(conf_min, m0), upto_min):
        j = m - m0
        if j >= len(l) or o[j] == 0: continue
        if minlow is None or l[j] < minlow[0]: minlow = (l[j], m)
        if pierce is None and l[j] < px - tol: pierce = m
    # 30m closes after the activation bar
    B = bars30(R) if 'B' not in R else R['B']
    left = None
    b = (conf_min // TFM)
    while (b + 1) * TFM <= upto_min:
        if b in B and (B[b][3] < px - tol): left = (b + 1) * TFM; break
        b += 1
    return pierce, left, minlow, tol


def analyse(R):
    """independent structural checks for one trade (engine rows + minute cache)"""
    T0 = R['T0']
    sm = R['mc']['sm']
    tick = tick_of(R)
    L = R['L']
    B = bars30(R); R['B'] = B
    pv = pivots(B)
    mem = R['members']
    res = {'tick': tick, 'tol': pierce_tol(tick, L)}
    # member sanity: each member in my pivot list?
    for m in mem:
        mine = [p for p in pv if p['bar'] == m['bar'] and p['px'] == m['px']]
        m['mine'] = bool(mine)
        m['conf_min'] = (m['conf'] - T0) // 60000
        m['ext_min'] = (m['ext'] - T0) // 60000
        if mine: m['conf_mine'] = mine[0]['conf']
    # pierce for each member from its confirmation to the signal
    for m in mem:
        pr, left, ml, tol = pierce_status(R, m['px'], m['conf_min'], sm, tick)
        m['pierce'] = pr; m['left'] = left; m['minlow'] = ml; m['minlow_bps'] = bps(ml[0], m['px']) if ml else None
    # last member (max conf, bar)
    last = max(mem, key=lambda x: (x['conf'], x['bar']))
    res['last_bar'] = last['bar']
    res['min_from_pivot'] = sm - last['ext_min']
    res['min_from_set'] = sm - last['conf_min']
    res['age_d'] = (sm - min(m['conf_min'] for m in mem)) / 1440
    res['oldest_ext_age_d'] = (sm - min(m['ext_min'] for m in mem)) / 1440
    # закол: exactly two members, second (later bar) lower than first beyond tol
    res['zakol'] = False
    if len(mem) == 2:
        a, b = mem[0], mem[1]
        res['zakol'] = (b['bar'] > a['bar']) and (b['px'] < a['px'] - pierce_tol(tick, a['px']))
    res['n_mem'] = len(mem)
    res['main_pierced'] = any(m['px'] == L and m['pierce'] is not None for m in mem)
    res['any_pierced'] = any(m['pierce'] is not None for m in mem)
    res['inner_left'] = any(m['px'] != L and m['left'] is not None for m in mem)
    res['inner_pierced'] = any(m['px'] != L and m['pierce'] is not None for m in mem)
    res['all_mine'] = all(m['mine'] for m in mem)
    # neighbour pivots within tau of L confirmed before signal, not members: pierced?
    nb = []
    for p in pv:
        if p['conf'] > sm: continue
        if abs(p['px'] - L) * 100000 > TAU_PM * L: continue
        if any(m['bar'] == p['bar'] and m['px'] == p['px'] for m in mem): continue
        if p['conf'] + 7 * 1440 < sm: continue
        pr, left, ml, tol = pierce_status(R, p['px'], p['conf'], sm, tick)
        nb.append({'bar': p['bar'], 'px': p['px'], 'conf': p['conf'], 'age_d': (sm - p['conf']) / 1440, 'pierce': pr, 'left': left, 'minlow_bps': bps(ml[0], p['px']) if ml else None})
    res['neigh'] = nb
    return res


if __name__ == '__main__':
    bad = 0
    for R in D:
        a = analyse(R)
        if not a['all_mine']:
            bad += 1
            print('members not in my pivots', R['i'], R['sym'], [(m['bar'], m['px'], m['mine']) for m in R['members']])
    print('checked', len(D), 'mismatch', bad)
