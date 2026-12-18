import csv, gzip, sys, datetime as dt, collections as C, statistics as S
R = "C:/visual projects/alpha/kb/task/TK-1125/data/wick-only/"
M0 = int(dt.datetime(2026,10,14,tzinfo=dt.timezone.utc).timestamp()*1000)
M1 = int(dt.datetime(2026,11,14,tzinfo=dt.timezone.utc).timestamp()*1000)
def rd(f):
    o = gzip.open(R+f,'rt',encoding='utf-8') if f.endswith('.gz') else open(R+f,encoding='utf-8')
    return list(csv.DictReader(o))
def fl(r,k): return float(r[k])
k1all = rd("k1-own-book/fills.csv.gz")
print("k1 file: src", C.Counter(r['src'] for r in k1all), "k1", C.Counter(r['k1'] for r in k1all), "vid", C.Counter(r['vid'] for r in k1all), "how", C.Counter(r['how'] for r in k1all))
W = rd("k1-own-book/windows.csv.gz")
floor = {(w['coin'], float(w['D'])): float(w['floor']) for w in W}
wm = [w for w in W if M0 <= float(w['D']) < M1]
print("month windows", len(wm), "k1 True", sum(w['k1']=='True' for w in wm), "src", C.Counter(w['src'] for w in wm), "vf", C.Counter(w['vf'] for w in wm))
h6 = [dict(r, coin=r['sym']) for r in rd("h6-leg-depth/h6-fills.csv.gz") if M0 <= fl(r,'t_in') < M1]
ka = [r for r in k1all if M0 <= fl(r,'t_in') < M1]
kk = [r for r in ka if r['k1']=='True']
print("month fills: h6c stored", len(h6), "h6c-all", len(ka), "K1", len(kk), "how K1all", C.Counter(r['how'] for r in ka))
def reentry(F, name):
    g = C.defaultdict(list)
    for r in F: g[(r['coin'], r['sd'], r['rung'], r['D'])].append(r)
    out = C.defaultdict(lambda: [0,0.0,0,0.0, 0,0.0,0,0.0,0,0.0])
    for k, L in g.items():
        L.sort(key=lambda r: fl(r,'t_in'))
        for i, r in enumerate(L):
            o = out[k[0]]
            if i == 0: o[0]+=1; o[1]+=fl(r,'usd')
            else:
                o[2]+=1; o[3]+=fl(r,'usd')
                gap = (fl(r,'t_in') - fl(L[i-1],'t_out'))/1000
                j = 4 if gap < 10 else (6 if gap < 60 else 8)
                o[j]+=1; o[j+1]+=fl(r,'usd')
    print(f"\n3 RE-ENTRY of the same rung, side, window — {name}: coin | first n/$ | re-entry n/$ | gap<10s n/$ | 10-60s | >60s")
    pos=neg=0
    for k,v in sorted(out.items(), key=lambda x:-(x[1][0]+x[1][2])):
        if v[2]:
            print(f"{k:13s} {v[0]:4d} {v[1]:+8.0f} | {v[2]:4d} {v[3]:+8.0f} | {v[4]:3d} {v[5]:+7.0f} | {v[6]:3d} {v[7]:+7.0f} | {v[8]:3d} {v[9]:+7.0f}")
            pos += v[3] > 0.5; neg += v[3] < -0.5
    print("coins with re-entries:", sum(1 for v in out.values() if v[2]), "of", len(out), "; re-entry $ > 0 on", pos, "coins, < 0 on", neg)
reentry(h6, "h6c stored"); reentry(ka, "h6c-all (maker, every window)"); reentry(kk, "K1")
