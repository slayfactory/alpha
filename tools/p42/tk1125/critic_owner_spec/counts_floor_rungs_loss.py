import csv, gzip, sys, datetime as dt, collections as C, statistics as S
R = "C:/visual projects/alpha/kb/task/TK-1125/data/wick-only/"
M0 = int(dt.datetime(2026,10,14,tzinfo=dt.timezone.utc).timestamp()*1000)
M1 = int(dt.datetime(2026,11,14,tzinfo=dt.timezone.utc).timestamp()*1000)
def rd(f):
    o = gzip.open(R+f,'rt',encoding='utf-8') if f.endswith('.gz') else open(R+f,encoding='utf-8')
    return list(csv.DictReader(o))
def fl(r,k): return float(r[k])
W = rd("k1-own-book/windows.csv.gz")
floor = {(w['coin'], float(w['D'])): float(w['floor']) for w in W}
ka = [r for r in rd("k1-own-book/fills.csv.gz") if M0 <= fl(r,'t_in') < M1]
for r in ka:
    sd = fl(r,'sd'); r['dsig'] = sd*(fl(r,'centre')-fl(r,'level'))/fl(r,'sigma'); r['dV'] = sd*(fl(r,'centre')-fl(r,'level'))/fl(r,'unit')
    r['fl'] = floor.get((r['coin'], fl(r,'D')), float('nan')); r['Vs'] = fl(r,'unit')/fl(r,'sigma'); r['hold']=(fl(r,'t_out')-fl(r,'t_in'))/1000; r['u']=fl(r,'usd')
    r['dbps'] = sd*(fl(r,'centre')-fl(r,'level'))/fl(r,'centre')*1e4
by = C.defaultdict(list)
for r in ka: by[r['coin']].append(r)
coins = sorted(by, key=lambda k:-len(by[k]))
print("5 FLOOR per coin, month, h6c-all: coin n $ | floor sigma min-max | depth/floor p25 p50 p75 | share of fills with depth < 1.25 floor, their $ | depth in V p50 | V/sigma p50 | depth bps p50")
q = lambda a,p: sorted(a)[min(len(a)-1,int(p*len(a)))]
for k in coins[:30]:
    L = by[k]; rt = [r['dsig']/r['fl'] for r in L]; nb = [r for r in L if r['dsig']/r['fl'] < 1.25]
    fls = [r['fl'] for r in L]
    print(f"{k:13s} {len(L):4d} {sum(r['u'] for r in L):+7.0f} | {min(fls):5.1f}-{max(fls):5.1f} | {q(rt,.25):4.2f} {q(rt,.5):4.2f} {q(rt,.75):4.2f} | {len(nb)/len(L):4.0%} {sum(r['u'] for r in nb):+7.0f} | {q([r['dV'] for r in L],.5):5.1f} | {q([r['Vs'] for r in L],.5):5.1f} | {q([r['dbps'] for r in L],.5):6.0f}")
print("\nfills with depth/floor < 1.0 (should be 0):", sum(1 for r in ka if r['dsig']/r['fl'] < 0.999))
# rung table: count by mult, coins where each mult >0 / <0
print("\n6 RUNG j: coins with a fill, $>0 coins, $<0 coins, fills")
for m in sorted({fl(r,'mult') for r in ka}):
    pc = C.defaultdict(float); n=0
    for r in ka:
        if fl(r,'mult')==m: pc[r['coin']]+=r['u']; n+=1
    print(f"j={m:4.1f} coins {len(pc):2d} up {sum(v>0.5 for v in pc.values()):2d} down {sum(v<-0.5 for v in pc.values()):2d} fills {n}")
print("\nper coin $ by j (top 12 coins):")
ms = sorted({fl(r,'mult') for r in ka})
print("coin         " + " ".join(f"{m:>7.1f}" for m in ms))
for k in coins[:14]:
    print(f"{k:13s}" + " ".join(f"{sum(r['u'] for r in by[k] if fl(r,'mult')==m):+7.0f}" for m in ms))
print("fills n by j:")
for k in coins[:14]:
    print(f"{k:13s}" + " ".join(f"{sum(1 for r in by[k] if fl(r,'mult')==m):7d}" for m in ms))
# 7 exit at the centre at a loss
print("\n7 EXIT AT THE MAKER CENTRE AT A LOSS (how 0, usd<0): coin | win n/$ | loss n/$ | loss hold p50 s | win hold p50 s")
for k in coins[:30]:
    L = by[k]; lo=[r for r in L if r['u']<0]; wi=[r for r in L if r['u']>=0]
    print(f"{k:13s} {len(wi):4d} {sum(r['u'] for r in wi):+7.0f} | {len(lo):4d} {sum(r['u'] for r in lo):+7.0f} | {q([r['hold'] for r in lo],.5) if lo else 0:6.0f} | {q([r['hold'] for r in wi],.5) if wi else 0:6.0f}")
