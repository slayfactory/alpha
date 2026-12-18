import csv, gzip, sys, datetime as dt, collections as C
R = "C:/visual projects/alpha/kb/task/TK-1125/data/wick-only/"
M0 = int(dt.datetime(2026,10,14,tzinfo=dt.timezone.utc).timestamp()*1000)
M1 = int(dt.datetime(2026,11,14,tzinfo=dt.timezone.utc).timestamp()*1000)
def rd(f):
    o = gzip.open(R+f,'rt',encoding='utf-8') if f.endswith('.gz') else open(R+f,encoding='utf-8')
    return list(csv.DictReader(o))
def fl(r,k): return float(r[k])
h6 = [r for r in rd("h6-leg-depth/h6-fills.csv.gz") if M0 <= fl(r,'t_in') < M1]
print("h6c stored month fills", len(h6), "coins", len({r['sym'] for r in h6}))
# 1 entry mode
d = C.defaultdict(lambda: [0,0.0,0,0.0])
for r in h6:
    v = int(float(r['vid'])); k = r['sym']
    if v < 2: d[k][0]+=1; d[k][1]+=fl(r,'usd')
    else: d[k][2]+=1; d[k][3]+=fl(r,'usd')
print("\n1 ENTRY MODE h6c stored: coin maker n/$ | turn-taker n/$")
tm=tt=0
for k,v in sorted(d.items(), key=lambda x:-(x[1][0]+x[1][2])):
    print(f"{k:14s} {v[0]:4d} {v[1]:+9.0f} | {v[2]:4d} {v[3]:+9.0f}")
    tm+=v[0]; tt+=v[2]
print("count of fills maker", tm, "turn-taker", tt, "coins with turn fills", sum(1 for v in d.values() if v[2]), "with maker", sum(1 for v in d.values() if v[0]))
# 2 how
hw = C.Counter((r['sym'], int(float(r['how']))) for r in h6)
print("\n2 HOW h6c stored:", C.Counter(int(float(r['how'])) for r in h6))
for (k,h),n in sorted(hw.items()):
    if h!=0: print(k,h,n, round(sum(fl(r,'usd') for r in h6 if r['sym']==k and int(float(r['how']))==h),1))
