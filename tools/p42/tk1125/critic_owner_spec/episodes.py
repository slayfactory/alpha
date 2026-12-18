import csv, collections as C, math, datetime as dt
F = {(r['set'], r['coin'], r['t_in']): r for r in csv.DictReader(open("feat_out.csv",encoding="utf-8"))}
rows = list(csv.DictReader(open("fills_in.csv",encoding="utf-8")))
FE = ["age_h","trend60","er60","ext_age_min","lvl24","sh10_60","sh60_600","r10_bps","burn1","burn10","sweep_lv","sweep_usd","imp_bps_per_k","dirshare1"]
for r in rows:
    f = F[(r['set'], r['coin'], r['t_in'])]
    for k in FE: r[k] = float(f[k]) if f[k] not in ("", "nan") else float('nan')
    for k in ("sd","t_in","t_out","usd","level","centre","sigma","unit"): r[k]=float(r[k])
    r['dV'] = r['sd']*(r['centre']-r['level'])/r['unit']; r['Vs']=r['unit']/r['sigma']
FE2 = FE + ["dV","Vs"]
ex = [r for r in rows if r['set']=='ex']
print("OWNER EXAMPLES (h6c fills):")
for r in ex:
    ti = dt.datetime.utcfromtimestamp(r['t_in']/1000+4*3600).strftime('%d.%m %H:%M:%S')
    print(f" {r['coin']} {ti} sd {r['sd']:+.0f} usd {r['usd']:+.1f} | " + " ".join(f"{k}={r[k]:.2f}" for k in FE2))
A = [r for r in rows if r['set']=='all' and r['age_h']==r['age_h']]
print("\nmonth fills with features", len(A), "of", sum(1 for r in rows if r['set']=='all'))
# episodes: coin, side, chained entries within 60 s
by = C.defaultdict(list)
for r in A: by[(r['coin'], r['sd'])].append(r)
E = []
for k, L in by.items():
    L.sort(key=lambda r: r['t_in']); cur = None
    for r in L:
        if cur is None or r['t_in'] - cur['last'] > 60_000:
            cur = dict(r); cur['n']=0; cur['usd']=0.0; cur['maxdV']=0.0; E.append(cur)
        cur['n']+=1; cur['usd']+=r['usd']; cur['last']=r['t_in']; cur['maxdV']=max(cur['maxdV'], r['dV'])
print("episodes (coin, side, entries chained within 60 s):", len(E))
ec = C.defaultdict(list)
for e in E: ec[e['coin']].append(e)
def split(name, fn, labels):
    print(f"\nSPLIT {name}: coin | {labels[0]} episodes/$ | {labels[1]} episodes/$")
    cnt = [[0,0],[0,0]]
    for c in sorted(ec, key=lambda c:-len(ec[c])):
        a = [e for e in ec[c] if fn(e) is True]; b = [e for e in ec[c] if fn(e) is False]
        sa, sb = sum(e['usd'] for e in a), sum(e['usd'] for e in b)
        if len(ec[c]) >= 12: print(f" {c:13s} {len(a):4d} {sa:+8.0f} | {len(b):4d} {sb:+8.0f}")
        for j,(L_,s) in enumerate(((a,sa),(b,sb))):
            if L_: cnt[j][0]+= s>0.5; cnt[j][1]+= s<-0.5
    print(f" coins: {labels[0]} $>0 on {cnt[0][0]}, $<0 on {cnt[0][1]} | {labels[1]} $>0 on {cnt[1][0]}, $<0 on {cnt[1][1]}")
nn = lambda v: v==v
split("arm age", lambda e: (e['age_h']<=3) if nn(e['age_h']) else None, ("wick <= 3 h old","3-24 h old"))
split("arm age 6h", lambda e: (e['age_h']<=6) if nn(e['age_h']) else None, ("<= 6 h","6-24 h"))
split("new 24-h extreme at the fill level", lambda e: (e['ext_age_min']>=1440) if nn(e['ext_age_min']) else None, ("new 24-h extreme","inside the 24-h range"))
split("hourly levels pierced by the leg", lambda e: (e['lvl24']==0) if nn(e['lvl24']) else None, ("0 levels","1+ levels"))
split("wick vs 60-min drift", lambda e: (e['trend60']>0) if nn(e['trend60']) else None, ("against the drift","with the drift"))
def rank(a):
    o = sorted(range(len(a)), key=lambda i:a[i]); r=[0]*len(a); i=0
    while i < len(o):
        j=i
        while j+1<len(o) and a[o[j+1]]==a[o[i]]: j+=1
        for k in range(i,j+1): r[o[k]]=(i+j)/2
        i=j+1
    return r
def sp(x,y):
    rx,ry=rank(x),rank(y); n=len(x); mx=sum(rx)/n; my=sum(ry)/n
    sxx=sum((a-mx)**2 for a in rx); syy=sum((b-my)**2 for b in ry)
    return sum((a-mx)*(b-my) for a,b in zip(rx,ry))/math.sqrt(sxx*syy) if sxx>0 and syy>0 else float('nan')
print("\nSPEARMAN of episode $ against the first fill's feature, per coin (coins with >= 15 episodes): feature | coins | rho>0 | rho<0 | rho > +2/sqrt(n) | rho < -2/sqrt(n) | named coins")
big = [c for c in ec if len(ec[c])>=15]
named = ["AINUSDT","AGTUSDT","BULLAUSDT","UAIUSDT","QUSDT","IDOLUSDT","SIRENUSDT","AKEUSDT"]
for k in FE2 + ["n","maxdV"]:
    res = {}
    for c in big:
        L = [e for e in ec[c] if nn(e[k])]
        if len(L) >= 15:
            r_ = sp([e[k] for e in L],[e['usd'] for e in L])
            if nn(r_): res[c]=(r_, len(L))
    up = sum(1 for r_,n in res.values() if r_>0); dn = sum(1 for r_,n in res.values() if r_<0)
    su = sum(1 for r_,n in res.values() if r_>2/math.sqrt(n)); sdn = sum(1 for r_,n in res.values() if r_<-2/math.sqrt(n))
    print(f" {k:14s} {len(res):2d} | {up:2d} | {dn:2d} | {su:2d} | {sdn:2d} | " + " ".join(f"{c[:-4]} {res[c][0]:+.2f}" for c in named if c in res))
# UAI / SIREN / LYN loss episodes vs the coin's own winners: feature values
print("\nWORST 12 EPISODES of the month and their features:")
for e in sorted(E, key=lambda e:e['usd'])[:12]:
    ti = dt.datetime.utcfromtimestamp(e['t_in']/1000+4*3600).strftime('%d.%m %H:%M')
    print(f" {e['coin']:11s} {ti} n {e['n']:2d} usd {e['usd']:+7.0f} | age {e['age_h']:.1f}h trend {e['trend60']:+.2f} er {e['er60']:.2f} extage {e['ext_age_min']:.0f} lvl {e['lvl24']:.0f} sh10/60 {e['sh10_60']:.2f} sh60/600 {e['sh60_600']:.2f} burn1 {e['burn1']:.0f} sweep {e['sweep_lv']:.0f} dV {e['dV']:.1f} maxdV {e['maxdV']:.1f} V/s {e['Vs']:.1f}")
print("\nBEST 12 EPISODES:")
for e in sorted(E, key=lambda e:-e['usd'])[:12]:
    ti = dt.datetime.utcfromtimestamp(e['t_in']/1000+4*3600).strftime('%d.%m %H:%M')
    print(f" {e['coin']:11s} {ti} n {e['n']:2d} usd {e['usd']:+7.0f} | age {e['age_h']:.1f}h trend {e['trend60']:+.2f} er {e['er60']:.2f} extage {e['ext_age_min']:.0f} lvl {e['lvl24']:.0f} sh10/60 {e['sh10_60']:.2f} sh60/600 {e['sh60_600']:.2f} burn1 {e['burn1']:.0f} sweep {e['sweep_lv']:.0f} dV {e['dV']:.1f} maxdV {e['maxdV']:.1f} V/s {e['Vs']:.1f}")
