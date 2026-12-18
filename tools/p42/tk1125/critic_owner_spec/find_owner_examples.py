import csv, gzip, datetime as dt, glob, os
R = "C:/visual projects/alpha/kb/task/TK-1125/data/wick-only/"
def ms(*a): return int(dt.datetime(*a,tzinfo=dt.timezone.utc).timestamp()*1000)
T = {"AKEUSDT": (ms(2026,9,30,9,0), ms(2026,9,30,9,30)), "ONEUSDT": (ms(2026,9,29,9,15), ms(2026,9,29,9,50))}
for f in sorted(glob.glob(R+"*/*fills*.csv.gz")):
    rd = csv.DictReader(gzip.open(f,'rt',encoding='utf-8'))
    n = 0; rows = []
    for r in rd:
        k = r.get('sym') or r.get('coin')
        if k in T and T[k][0] <= float(r['t_in']) < T[k][1]:
            rows.append((k, r))
    if rows:
        print("==", os.path.relpath(f, R), len(rows))
        for k, r in rows[:40]:
            ti = dt.datetime.utcfromtimestamp(float(r['t_in'])/1000 + 4*3600).strftime('%d.%m %H:%M:%S.%f')[:-3]
            hold = (float(r['t_out'])-float(r['t_in']))/1000
            sd = float(r['sd']); c=float(r['centre']); L=float(r['level']); sg=float(r['sigma']) if r.get('sigma') else float('nan'); un=float(r['unit']) if r.get('unit') else float('nan')
            print(f"  {k} {ti} GMT+4 set {r.get('setting', r.get('variant',''))} var {r.get('variant','')} vid {r.get('vid')} sd {sd:+.0f} rung {r.get('rung')} j {r.get('mult','')} p_in {r['p_in']} p_out {r['p_out']} how {r['how']} hold {hold:.1f}s usd {float(r['usd']):+.2f} depth {sd*(c-L)/c*1e4:.0f}bps {sd*(c-L)/sg:.1f}sig {sd*(c-L)/un:.1f}V V/sig {un/sg:.1f} mfe {r.get('mfe','')[:6]} mae {r.get('mae','')[:7]}")
