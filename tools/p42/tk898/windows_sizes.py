import collections, datetime as D, calendar
F="/data/tk898/list/files.tsv"
tradfi=set(open("/data/p42-tk695/tradfi.txt").read().split())
agg=collections.defaultdict(dict); kl=collections.defaultdict(dict)
for l in open(F):
    k,s,p,z,e=l.rstrip("\n").split("\t")
    if s in tradfi: continue
    if k=="aggTrades": agg[s][p]=int(z)
    elif k=="klines1m": kl[s][p]=int(z)
tot_b42=0; seen=set(); tot_new=[0,0]; allb=0
print("month  D0  days coins  b42_GB  new_agg_GB new_kl_GB")
for m in range(1,13):
    ms=f"2025-{m:02d}"; s0=D.date(2025,m,1); e0=D.date(2025,m,calendar.monthrange(2025,m)[1]); d0=s0-D.timedelta(20)
    d1=min(e0,D.date(2025,12,11))
    uni=[s for s in agg if any(d.startswith(ms) for d in agg[s])]
    days=(e0-d0).days+1
    b42=64*1440*days*len(uni)
    tot_b42+=b42
    na=nk=0
    for s in uni:
        for d,z in agg[s].items():
            dd=D.date.fromisoformat(d)
            if d0<=dd<=d1 and (s,d) not in seen: na+=z
        for d,z in kl[s].items():
            dd=D.date.fromisoformat(d)
            if d0<=dd<=d1 and (s,d,'k') not in seen: nk+=z
    for s in agg:
        for d in agg[s]:
            dd=D.date.fromisoformat(d)
            if d0<=dd<=d1: seen.add((s,d))
    for s in kl:
        for d in kl[s]:
            dd=D.date.fromisoformat(d)
            if d0<=dd<=d1: seen.add((s,d,'k'))
    print(ms,d0,days,len(uni),round(b42/1e9,2),round(na/1e9,1),round(nk/1e9,2))
print("total b42 GB",round(tot_b42/1e9,1))
