import csv, collections as C
F = list(csv.DictReader(open("fills_in.csv",encoding="utf-8")))
F = [r for r in F if r['set']=='all']
for r in F:
    for k in ("sd","t_in","t_out","usd","level","centre","sigma","unit","p_in","mult"): r[k]=float(r[k])
    r['dV'] = r['sd']*(r['centre']-r['level'])/r['unit']; r['hold']=(r['t_out']-r['t_in'])/1000
by = C.defaultdict(list)
for r in F: by[r['coin']].append(r)
# (a) dup price groups
g = C.Counter((r['coin'], r['sd'], r['p_in'], int(r['t_in']//1000)) for r in F)
dup = {k:n for k,n in g.items() if n>1}
print("(a) h6c-all month: same coin/side/price/second groups", len(dup), "fills in them", sum(dup.values()), "by coin", C.Counter(k[0] for k in dup).most_common(8))
# (b) same-side open count at entry
print("\n(b) fills by same-side positions already open at entry (0 / 1 / 2+): coin | n $ | n $ | n $")
res = {}
for c, L in by.items():
    L.sort(key=lambda r: r['t_in'])
    o = [[0,0.0],[0,0.0],[0,0.0]]
    for i, r in enumerate(L):
        n = sum(1 for q in L[:i] if q['sd']==r['sd'] and q['t_out'] > r['t_in'])
        j = min(n,2); o[j][0]+=1; o[j][1]+=r['usd']
    res[c]=o
for c in sorted(res, key=lambda c:-len(by[c]))[:26]:
    o=res[c]; print(f"{c:13s} {o[0][0]:4d} {o[0][1]:+8.0f} | {o[1][0]:4d} {o[1][1]:+8.0f} | {o[2][0]:4d} {o[2][1]:+8.0f}")
for j,nm in ((1,"1 open"),(2,"2+ open")):
    print(nm, "coins with such fills", sum(1 for o in res.values() if o[j][0]), "$>0 on", sum(1 for o in res.values() if o[j][1]>0.5), "$<0 on", sum(1 for o in res.values() if o[j][1]<-0.5))
cap1 = {c: res[c][1][1]+res[c][2][1] for c in res if res[c][1][0]+res[c][2][0]}
print("cap 1 refuses (model, no re-arm): coins", len(cap1), "refused $>0 on", sum(v>0.5 for v in cap1.values()), "<0 on", sum(v<-0.5 for v in cap1.values()))
print("  biggest refused +:", sorted(cap1.items(), key=lambda x:-x[1])[:8]); print("  biggest refused -:", sorted(cap1.items(), key=lambda x:x[1])[:6])
# (c) entry gate in V
print("\n(c) fills refused by an entry gate depth >= k V (model): k | coins touched | refused $<0 coins | refused $>0 coins | UAI | AGT | AIN | BULLA | SIREN | LYN | PTB | Q")
for k in (4,6,8,10,12,15,20):
    pc = C.defaultdict(lambda:[0,0.0])
    for r in F:
        if r['dV']>=k: pc[r['coin']][0]+=1; pc[r['coin']][1]+=r['usd']
    f = lambda c: f"{pc[c][0]}/{pc[c][1]:+.0f}"
    print(f"{k:3d} | {len(pc):2d} | {sum(v[1]<-0.5 for v in pc.values()):2d} | {sum(v[1]>0.5 for v in pc.values()):2d} | " + " | ".join(f(c) for c in ("UAIUSDT","AGTUSDT","AINUSDT","BULLAUSDT","SIRENUSDT","LYNUSDT","PTBUSDT","QUSDT")))
pc = C.defaultdict(lambda:[0,0.0])
for r in F:
    if r['dV']>=10: pc[r['coin']][0]+=1; pc[r['coin']][1]+=r['usd']
print("10 V per coin:", sorted([(c,v[0],round(v[1])) for c,v in pc.items()], key=lambda x:x[2]))
# (f) hold
print("\n(f) fills open longer than 120 s: coins with $<0:", sum(1 for c,L in by.items() if sum(r['usd'] for r in L if r['hold']>120) < -0.5), "with $>0:", sum(1 for c,L in by.items() if sum(r['usd'] for r in L if r['hold']>120) > 0.5), "| within 120 s: $>0 on", sum(1 for c,L in by.items() if sum(r['usd'] for r in L if r['hold']<=120) > 0.5), "$<0 on", sum(1 for c,L in by.items() if sum(r['usd'] for r in L if r['hold']<=120) < -0.5))
for T in (30,60,120,300,600):
    print(f" T={T:4d}s: later-than-T fills lose on", sum(1 for c,L in by.items() if sum(r['usd'] for r in L if r['hold']>T) < -0.5), "coins, earn on", sum(1 for c,L in by.items() if sum(r['usd'] for r in L if r['hold']>T) > 0.5))
