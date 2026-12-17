import csv, collections as C, math, datetime as dt
F = {(r['set'], r['coin'], r['t_in']): r for r in csv.DictReader(open("feat_out.csv",encoding="utf-8"))}
rows = [r for r in csv.DictReader(open("fills_in.csv",encoding="utf-8")) if r['set']=='all']
FE = ["age_h","trend60","er60","ext_age_min","lvl24","sh10_60","sh60_600","r10_bps","burn1","burn10","sweep_lv","sweep_usd","imp_bps_per_k","dirshare1"]
for r in rows:
    f = F[(r['set'], r['coin'], r['t_in'])]
    for k in FE: r[k] = float(f[k]) if f[k] not in ("", "nan") else float('nan')
    for k in ("sd","t_in","t_out","usd","level","centre","sigma","unit"): r[k]=float(r[k])
    r['dV'] = r['sd']*(r['centre']-r['level'])/r['unit']
by = C.defaultdict(list)
for r in rows: by[(r['coin'], r['sd'])].append(r)
E = []
for k, L in by.items():
    L.sort(key=lambda r: r['t_in']); cur=None
    for r in L:
        if cur is None or r['t_in']-cur['last']>60_000:
            cur=dict(r); cur['n']=0; cur['usd']=0.0; E.append(cur)
        cur['n']+=1; cur['usd']+=r['usd']; cur['last']=r['t_in']
ec = C.defaultdict(list)
for e in E: ec[e['coin']].append(e)
nn=lambda v:v==v
NAMED = ["AINUSDT","AGTUSDT","BULLAUSDT","AKEUSDT","PARTIUSDT","IDOLUSDT","QUSDT","UAIUSDT","SIRENUSDT","LYNUSDT","PTBUSDT","LIGHTUSDT"]
def split(name, fn, labels, show=NAMED):
    cnt=[[0,0],[0,0]]; out=[]
    for c in ec:
        a=[e for e in ec[c] if fn(e) is True]; b=[e for e in ec[c] if fn(e) is False]
        sa,sb=sum(e['usd'] for e in a),sum(e['usd'] for e in b)
        for j,(L_,s) in enumerate(((a,sa),(b,sb))):
            if L_: cnt[j][0]+=s>0.5; cnt[j][1]+=s<-0.5
        if c in show: out.append(f"{c[:-4]} {len(a)}/{sa:+.0f} vs {len(b)}/{sb:+.0f}")
    print(f"\n{name}: [{labels[0]}] $>0 on {cnt[0][0]} coins, $<0 on {cnt[0][1]} | [{labels[1]}] $>0 on {cnt[1][0]}, $<0 on {cnt[1][1]}\n   " + " · ".join(out))
split("SHARP vs SLIDE (share of the 60-s range made in the last 10 s >= 0.5)", lambda e:(e['sh10_60']>=0.5) if nn(e['sh10_60']) else None, ("sharp","slide"))
split("neighbour 0.33", lambda e:(e['sh10_60']>=0.33) if nn(e['sh10_60']) else None, (">=0.33","<0.33"))
split("neighbour 0.9", lambda e:(e['sh10_60']>=0.9) if nn(e['sh10_60']) else None, (">=0.9","<0.9"))
split("OWNER EXAMPLE 1 type: against the 60-min drift AND no hourly level pierced", lambda e:(e['trend60']>0 and e['lvl24']==0) if nn(e['trend60']) and nn(e['lvl24']) else None, ("type 1","other"))
split("minute-long slide that IS the 10-min range: sh10_60 < 0.5 and sh60_600 >= 0.5", lambda e:(e['sh10_60']<0.5 and e['sh60_600']>=0.5) if nn(e['sh10_60']) and nn(e['sh60_600']) else None, ("slide = the 10-min range","other"))
# own-median splits
print("\nOWN-MEDIAN SPLITS (coins with >= 12 episodes): feature | coins | above-median half earns more | less | named: above $ / below $")
for k in ["sweep_usd","sweep_lv","imp_bps_per_k","burn1","burn10","sh10_60","r10_bps","age_h","er60","dV"]:
    up=dn=0; out=[]
    n=0
    for c in ec:
        L=[e for e in ec[c] if nn(e[k])]
        if len(L)<12: continue
        v=sorted(e[k] for e in L); med=v[len(v)//2]
        a=sum(e['usd'] for e in L if e[k]>=med); b=sum(e['usd'] for e in L if e[k]<med)
        n+=1; up+=a>b+0.5; dn+=a<b-0.5
        if c in NAMED: out.append(f"{c[:-4]} {a:+.0f}/{b:+.0f}")
    print(f" {k:14s} {n} | {up} | {dn} | " + " · ".join(out))
