#!/usr/bin/env python3
"""TK-797: факты по каждой сделке R2 (ключи L-567) окон TK-793 (m01…m06, wa, wb; сутки входа 01.01–24.09) и n2 TK-794 (25–29.11).
Только srv, stdlib. Логика проверок и мини-симулятор — модули TK-795 (`tools/p42/tk795/`, копия рядом в ./tk795) без правок;
здесь — сбор (журнал `--keep-orders` из /data/p42-tk797/orders/<окно>/r2, тики склада Binance, минутки кэша окна) и одна строка JSONL на сделку.

  python3 tk797_facts.py <окно> <facts.jsonl> [<raw.json.gz>]
"""
import bisect, csv, datetime, gzip, json, os, struct, sys, types

HERE = os.path.dirname(os.path.abspath(__file__))
DAY = 86_400_000
TZ4 = datetime.timezone(datetime.timedelta(hours=4))


def _bps(a, b): return (a / b - 1) * 1e4


# load.py of TK-795 reads collect.json.gz on import — replaced with a module without data (D is empty), the rest is the same
_ld = types.ModuleType('load')
_ld.D = []; _ld.gzip = gzip; _ld.json = json; _ld.datetime = datetime; _ld.TZ = TZ4; _ld.bps = _bps
_ld.fmt = lambda ms: datetime.datetime.fromtimestamp(ms / 1000, TZ4).strftime('%m-%d %H:%M:%S')
sys.modules['load'] = _ld
sys.path.insert(0, os.path.join(HERE, 'tk795'))
sys.path.insert(0, '/data/p42-ctor/code')
import tk753_book as B  # noqa: E402
from an import analyse  # noqa: E402
from sim import lot_info, predict_rt  # noqa: E402
from wsim import simlot  # noqa: E402
from met import metrics  # noqa: E402
from lots import lots_table  # noqa: E402

_rz = B.read_zip


def _read_zip(sym, d):
    """сутки n2 (после 22.11) — zip aggTrades Binance дерева TK-794 (тот же источник, что у движка)"""
    got = _rz(sym, d)
    if got is not None: return got
    import glob, zipfile
    for z in sorted(glob.glob('/data/p42-tk794/n2/tree/aggtrades/%s/%s-aggTrades-%s.zip' % (sym, sym, d))):
        zf = zipfile.ZipFile(z)
        offs, pxs, qs, bms, bad = B.parse_agg_csv(zf.open(zf.namelist()[0]).read().decode(), B.day_start(d))
        return offs, pxs, qs, bms, 8, 0
    return None


B.read_zip = _read_zip
ORD = os.environ.get('TK797_ORD', '/data/p42-tk797/orders')   # TK-789: the log of another run
# window: T0, first / last entry days, minute-bar cache, source trades (for reconciliation)
WIN = {
    'm01': ('2025-12-12', '2026-01-01', '2026-01-31', '/data/p42-tk621/m01/cache'),
    'm02': ('2026-01-12', '2026-02-01', '2026-02-28', '/data/p42-tk621/m02/cache'),
    'm03': ('2026-02-09', '2026-03-01', '2026-03-31', '/data/p42-tk621/m03/cache'),
    'm04': ('2026-03-12', '2026-04-01', '2026-04-30', '/data/p42-tk621/m04/cache'),
    'm05': ('2026-04-11', '2026-05-01', '2026-05-31', '/data/p42-tk621/m05/cache'),
    'm06': ('2026-05-12', '2026-06-01', '2026-06-30', '/data/p42-tk621/m06/cache'),
    'wa': ('2026-06-17', '2026-07-01', '2026-08-25', '/data/p42-tk621/wa/cache'),
    'wb': ('2026-07-25', '2026-08-26', '2026-09-24', '/data/p42-tk621/wb/cache'),
    'n2': ('2026-11-05', '2026-11-25', '2026-11-29', '/data/p42-tk794/n2/cache'),
}
TFM, LDAYS = 30, 7


def epoch_ms(d): return int((datetime.datetime.fromisoformat(d).replace(tzinfo=datetime.timezone.utc)).timestamp()) * 1000


def load_min(cache, sym, m0, m1):
    with open(os.path.join(cache, sym + '.b42'), 'rb') as f:
        hd = f.read(8); n = struct.unpack('<I', hd[4:8])[0]
        m1 = min(m1, n); m0 = max(0, m0)
        cols = []
        for c in range(4):
            f.seek(8 + c * n * 8 + m0 * 8)
            cols.append(list(struct.unpack('<%dq' % (m1 - m0), f.read((m1 - m0) * 8))))
    return m0, cols


def ticks(sym, lo, hi):
    """склад тиков по суткам UTC (ticks_window читает только сутки lo и hi — режем по суткам)"""
    t, p, miss = [], [], []
    d = lo
    while d <= hi:
        e = min(hi, (d // DAY + 1) * DAY - 1)
        tt, pp, q, s, qd, m, fl = B.ticks_window(sym, d, e)
        t += tt; p += pp; miss += m
        d = e + 1
    return t, p, miss


def build(win, tr, setup, orders, T0):
    sym = tr['sym']
    key = (sym, tr['level'], tr['sig_ms'])
    rows, ords = setup[key], orders[key]
    sig, ent, ex = int(tr['sig_ms']) + T0, int(tr['entry_ms']) + T0, int(tr['exit_ms']) + T0
    R = {'win': win, 'sym': sym, 'T0': T0, 'sig_ms': sig, 'entry_ms': ent, 'exit_ms': ex, 'kind': tr['kind'], 'pnl': float(tr['net']),
         'gross': float(tr['gross']), 'fees': float(tr['fees']), 'funding': float(tr['funding']), 'takes_n': int(tr['takes']), 'level': int(tr['level'])}
    lv = [r for r in rows if r['role'] == 'level'][0]
    R['L'] = int(lv['px_e8']); R['level_reason'] = lv['reason']
    mem = []
    for r in rows:
        if r['role'] == 'touch':
            bar = int(r['reason'].split('pivot bar ')[1].split(' ')[0])
            e_ = int(r['reason'].split('extremum_ms=')[1].split(';')[0]); c_ = int(r['reason'].split('confirm_ms=')[1].split(';')[0])
            mem.append({'bar': bar, 'px': int(r['px_e8']), 'ext': e_ + T0, 'conf': c_ + T0})
    mem.sort(key=lambda x: x['bar'])
    R['members'] = mem
    for r in rows:
        if r['role'] in ('main_pierce', 'age', 'tick', 'consol', 'first_touch', 'zone_entry', 'inner'):
            R.setdefault(r['role'], []).append(r['reason'])
    zr = [r for r in rows if r['role'] == 'zone_entry']
    R['zone_dist'] = zr[0]['reason'] if zr else None
    R['fills'] = [[r['role'], int(r['lot']), int(r['ms']) + T0, int(r['px_e8']), int(r['size_u']), r['note']] for r in ords if r['event'] == 'fill']
    R['places'] = [[r['role'], int(r['lot']), int(r['ms']) + T0, int(r['px_e8']), int(r['size_u']), r['note'], int(r['aux_ms'])] for r in ords if r['event'] == 'place']
    R['cancels'] = [[r['role'], int(r['lot']), int(r['ms']) + T0, r['note']] for r in ords if r['event'] == 'cancel' and r['role'] in ('e2',)]
    last = max([f[2] for f in R['fills']] + [ex])
    t, p, miss = ticks(sym, sig - 3 * 3600_000, last + 4 * 3600_000)
    R['tick_n'] = len(t); R['miss'] = miss
    comp = []
    for i in range(len(t)):
        if sig - 30 * 60_000 <= t[i] <= last + 30 * 60_000:
            if comp and comp[-1][0] == t[i] and comp[-1][1] == p[i]: continue
            comp.append([t[i], p[i]])
    R['ticks'] = comp
    mm = {}
    for i in range(len(t)):
        k = t[i] // 60000; v = mm.get(k)
        if v is None: mm[k] = [p[i], p[i]]
        else:
            if p[i] < v[0]: v[0] = p[i]
            if p[i] > v[1]: v[1] = p[i]
    R['tmin'] = sorted([[k, v[0], v[1]] for k, v in mm.items()])
    sm = (sig - T0) // 60000
    m0 = max(0, ((sm - 24 * 60 * (LDAYS + 3)) // TFM) * TFM)
    mo, (o, h, l, c) = load_min(WIN[win][3], sym, m0, sm + 180)
    R['mc'] = {'m0': mo, 'o': o, 'h': h, 'l': l, 'c': c, 'sm': sm}
    return R


def r1(x, k=1): return None if x is None else round(x, k)


def lot_path(R, lot):
    """по лоту: вход, выход (последнее исполнение), MFE / MAE от входа до выхода лота с временем, касание L"""
    L = R['L']; tk = R['ticks']; ts = R['tsx']
    fl = [f for f in R['fills'] if f[1] == lot]
    en = [f for f in fl if f[0] in ('e1', 'e2')][0]
    xs = [f for f in fl if f[0] not in ('e1', 'e2')]
    e_ms, e = en[2], en[3]
    x_ms = max(f[2] for f in xs) if xs else R['exit_ms']
    i0 = bisect.bisect_left(ts, e_ms); i1 = bisect.bisect_right(ts, x_ms)
    seg = tk[i0:i1]
    d = {'lot': lot, 'role': en[0], 'e_L': r1(_bps(e, L)), 'e_t': e_ms, 'x_t': x_ms, 'hold_s': r1((x_ms - e_ms) / 1000),
         'exits': [[f[0], f[5], r1(_bps(f[3], L)), r1((f[2] - e_ms) / 1000, 2)] for f in sorted(xs, key=lambda f: f[2])]}
    if seg:
        mn = min(seg, key=lambda a: a[1]); mx = max(seg, key=lambda a: a[1])
        d['mfe'] = r1(-_bps(mn[1], e)); d['mfe_s'] = r1((mn[0] - e_ms) / 1000)
        d['mae'] = r1(_bps(mx[1], e)); d['mae_s'] = r1((mx[0] - e_ms) / 1000)
    tch = next((a for a in seg if a[1] <= L), None)
    d['touch_s'] = r1((tch[0] - e_ms) / 1000, 2) if tch else None
    return d


SCEN = {'rf10': dict(rf_bps=10.0), 'rf0': dict(rf_bps=0.0), 'd1': dict(pos_take=True), 'd1_rf10': dict(pos_take=True, rf_bps=10.0),
        'stop35': dict(stop_bps=350), 'stop30': dict(stop_bps=300), 'stop20': dict(stop_bps=200)}


def facts(R, n):
    R['tsx'] = [a[0] for a in R['ticks']]
    a = analyse(R)
    L = R['L']
    f = {'id': '%s-%03d' % (R['win'], n), 'win': R['win'], 'sym': R['sym'], 'level': R['level'],
         'entry': datetime.datetime.fromtimestamp(R['entry_ms'] / 1000, TZ4).strftime('%Y-%m-%d %H:%M:%S'),
         'sig_ms': R['sig_ms'], 'entry_ms': R['entry_ms'], 'exit_ms': R['exit_ms'], 'hold_s': r1((R['exit_ms'] - R['entry_ms']) / 1000),
         'kind': R['kind'], 'takes': R['takes_n'], 'pnl': round(R['pnl'], 4), 'gross': round(R['gross'], 4), 'fees': round(R['fees'], 4), 'funding': round(R['funding'], 4),
         'L': L, 'tick_n': R['tick_n'], 'miss': R['miss']}
    try: f['sigdist'] = r1(int(R['zone_dist'].split('signal dist_e8=')[1]) / 1e8 * 1e4)
    except Exception: f['sigdist'] = None
    # step 1: rules
    f['rule'] = {'n_mem': a['n_mem'], 'mem_mine': a['all_mine'], 'main_pierced': a['main_pierced'], 'inner_pierced': a['inner_pierced'], 'inner_left': a['inner_left'],
                 'zakol': a['zakol'], 'min_from_pivot': a['min_from_pivot'], 'min_from_set': a['min_from_set'], 'age_d': r1(a['age_d'], 2),
                 'neigh': len(a['neigh']), 'neigh_pierced': sum(1 for x in a['neigh'] if x['pierce'] is not None)}
    li = lot_info(R)
    rtc = []
    for lot, d in li.items():
        if d['exit'] and d['exit'][0] == 'rt':
            ms, p, tch, thr = predict_rt(R, lot)
            if ms is None: rtc.append(None); continue
            k = bisect.bisect_left(R['tsx'], ms + 4)          # execution = the first tick not earlier than trigger + 4 ms
            rtc.append(d['exit'][1] - R['tsx'][k] if k < len(R['tsx']) else None)
    f['rule']['rt_lots'] = len(rtc); f['rule']['rt_dms'] = rtc     # ms: actual − rule (0 = exactly by the rule; ≠ 0 — tick order within the ms or a departure)
    lots = {r['lot']: r for r in lots_table(R)}
    f['lots'] = []
    for lot in sorted(lots):
        d = lot_path(R, lot)
        d['gross'] = round(lots[lot]['gross'], 4); d['fees'] = round(lots[lot]['fees'], 4); d['net'] = round(lots[lot]['net'], 4)
        f['lots'].append(d)
    f['e2_cancel'] = [c[3] for c in R['cancels']]
    # D1: lot 2 exited at L+rf (not at L) after the take of lot 1, it has no take of its own
    d1 = False
    if len(f['lots']) == 2:
        t1 = [x for x in f['lots'][0]['exits'] if x[0].startswith('take')]
        l2 = f['lots'][1]; t2 = [x for x in l2['exits'] if x[0].startswith('take')]
        rt2 = [x for x in l2['exits'] if x[0] == 'rt']
        if t1 and not t2 and rt2:
            t1_ms = min(fl[2] for fl in R['fills'] if fl[1] == 0 and fl[0].startswith('take'))
            d1 = l2['x_t'] > t1_ms
    f['rule']['d1'] = d1
    # step 2/3: path and move after the exit (lot 1)
    try:
        m = metrics(R)
        f['path'] = {k: r1(m.get(k)) for k in ('e1', 'sigdist', 'slip_e', 'touch_s', 'mae_pre', 'mfe', 'mfe_t', 'mae', 'mae_t', 'min_L', 'mae_L')}
        f['post'] = {k: r1(m.get(k)) for k in ('post5_lo_L', 'post5_hi_L', 'post15_lo_L', 'post15_hi_L', 'post60_lo_L', 'post60_hi_L', 'post240_lo_L', 'post240_hi_L',
                                               'post60_lo_e', 'post60_hi_e')}
        f['post']['tp1_after_min'] = m.get('tp1_after_min'); f['post']['stop_after_min'] = m.get('stop_after_min')
    except Exception as ex:
        f['path'] = {'err': repr(ex)}; f['post'] = {}
    # take ladder of lot 1: the last (farthest) take, bps from L; whether it is reached within 60 min after the exit
    tp = sorted([p[3] for p in R['places'] if p[0].startswith('take') and p[1] == 0])
    f['tp_far_L'] = r1(_bps(tp[0], L)) if tp else None
    # TK-795 mini-simulator (no trail; trail trades are not recomputed)
    if R['kind'] != 'trail':
        base = {l: simlot(R, l) for l in lots}
        f['sim_err'] = round(sum(b['net'] for b in base.values()) - sum(v['net'] for v in lots.values()), 3)
        f['sim_open'] = sum(1 for b in base.values() if b['kind'] == 'open')
        w = {}
        for k, kw in SCEN.items():
            ss = {l: simlot(R, l, **kw) for l in lots}
            w[k] = [round(sum(s['net'] for s in ss.values()) - sum(b['net'] for b in base.values()), 3), sum(1 for s in ss.values() if s['kind'] == 'open')]
        f['whatif'] = w    # {scenario: [Δ$ versus the simulator base, lots not closed by the end of the tick window]}
    else:
        f['whatif'] = None
    return f


def main():
    win, outp = sys.argv[1], sys.argv[2]
    rawp = sys.argv[3] if len(sys.argv) > 3 else None
    t0, lo, hi, cache = WIN[win]
    T0 = epoch_ms(t0)
    d0 = datetime.date.fromisoformat(t0); dlo = datetime.date.fromisoformat(lo); dhi = datetime.date.fromisoformat(hi)
    d = os.path.join(ORD, win, 'r2')
    setup, orders = {}, {}
    for r in csv.DictReader(open(os.path.join(d, 'short-setup.csv'), encoding='utf-8')):
        setup.setdefault((r['sym'], r['level'], r['sig_ms']), []).append(r)
    for r in csv.DictReader(open(os.path.join(d, 'short-orders.csv'), encoding='utf-8')):
        orders.setdefault((r['sym'], r['level'], r['sig_ms']), []).append(r)
    trs = [r for r in csv.DictReader(open(os.path.join(d, 'short-trades.csv'), encoding='utf-8'))
           if dlo <= d0 + datetime.timedelta(days=int(r['entry_ms']) // DAY) <= dhi]   # as tk793_oos.read_trades
    raw = []
    with open(outp, 'w', encoding='utf-8') as fo:
        for n, tr in enumerate(trs, 1):
            R = build(win, tr, setup, orders, T0)
            try:
                f = facts(R, n)
            except Exception as ex:
                f = {'id': '%s-%03d' % (win, n), 'sym': tr['sym'], 'err': repr(ex), 'pnl': float(tr['net']), 'kind': tr['kind']}
            fo.write(json.dumps(f, ensure_ascii=False) + '\n'); fo.flush()
            if rawp:
                R.pop('B', None); R.pop('tsx', None); R.pop('a', None); raw.append(R)
    if rawp:
        json.dump(raw, gzip.open(rawp, 'wt', encoding='utf-8'))
    print(win, len(trs))


if __name__ == '__main__':
    main()
