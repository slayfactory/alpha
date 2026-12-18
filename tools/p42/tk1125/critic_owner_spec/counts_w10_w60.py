import csv, gzip, datetime as dt, collections as C
R = "C:/visual projects/alpha/kb/task/TK-1125/data/wick-only/"
M0 = int(dt.datetime(2026,10,14,tzinfo=dt.timezone.utc).timestamp()*1000)
M1 = int(dt.datetime(2026,11,14,tzinfo=dt.timezone.utc).timestamp()*1000)
o = gzip.open(R+"v3-rungs-burst/fills.csv.gz",'rt',encoding='utf-8'); rd = csv.DictReader(o)
print(rd.fieldnames)
pc = C.defaultdict(lambda: C.defaultdict(lambda: [0,0.0]))
for r in rd:
    if M0 <= float(r['t_in']) < M1:
        s = int(float(r['setting'])); k = r.get('sym') or r['coin']
        pc[s][k][0]+=1; pc[s][k][1]+=float(r['usd'])
print(open(R+"v3-rungs-burst/settings.csv",encoding='utf-8').read()[:1800])
def cmp(a,b):
    ks = set(pc[a])|set(pc[b]); up=dn=eq=0
    for k in ks:
        d = pc[a][k][1]-pc[b][k][1]
        up += d>0.5; dn += d<-0.5; eq += abs(d)<=0.5
    return f"coins {len(ks)}: {a} above {b} on {up}, below {dn}, equal {eq}"
for a,b in ((9,11),(10,12),(5,7),(1,3)): print(cmp(a,b))
print("\nV W10 g1 (9) vs V W60 g1 (11) per coin, month: fills/$")
ks = sorted(set(pc[9])|set(pc[11]), key=lambda k:-(pc[9][k][0]+pc[11][k][0]))
for k in ks[:22]: print(f"{k:13s} W10 {pc[9][k][0]:4d} {pc[9][k][1]:+8.0f} | W60 {pc[11][k][0]:4d} {pc[11][k][1]:+8.0f}")
