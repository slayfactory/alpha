import csv, collections as C
F = [r for r in csv.DictReader(open("fills_in.csv",encoding="utf-8")) if r['set']=='all']
for r in F:
    for k in ("sd","t_in","t_out","usd"): r[k]=float(r[k])
g = C.defaultdict(list)
for r in F: g[(r['coin'], r['sd'], r['rung'], r['D'])].append(r)
o = C.defaultdict(lambda:[0,0.0,0,0.0])
for k,L in g.items():
    L.sort(key=lambda r:r['t_in'])
    for i in range(1,len(L)):
        j = 0 if L[i-1]['usd']>=0 else 2
        o[k[0]][j]+=1; o[k[0]][j+1]+=L[i]['usd']
print("re-entry of a rung (same side, same window) after its previous fill WON / LOST: coin | after a win n/$ | after a loss n/$")
for c,v in sorted(o.items(), key=lambda x:-(x[1][0]+x[1][2]))[:16]: print(f" {c:13s} {v[0]:4d} {v[1]:+7.0f} | {v[2]:4d} {v[3]:+7.0f}")
print("after a win: $>0 on", sum(v[1]>0.5 for v in o.values()), "coins, $<0 on", sum(v[1]<-0.5 for v in o.values()), "| after a loss: $>0 on", sum(v[3]>0.5 for v in o.values()), "$<0 on", sum(v[3]<-0.5 for v in o.values()))
# side-level: any same-side fill entered after an earlier same-side exit within 60 s / 600 s
by = C.defaultdict(list)
for r in F: by[(r['coin'], r['sd'])].append(r)
for T in (10, 60, 600):
    pc = C.defaultdict(lambda:[0,0.0])
    for k,L in by.items():
        L.sort(key=lambda r:r['t_in'])
        outs = sorted(q['t_out'] for q in L)
        import bisect
        for r in L:
            i = bisect.bisect_right(outs, r['t_in'])
            if i>0 and r['t_in']-outs[i-1] <= T*1000 and outs[i-1] > 0:
                # exclude its own exit
                pc[k[0]][0]+=1; pc[k[0]][1]+=r['usd']
    print(f"same-side entry within {T} s after a same-side exit of the coin: fills {sum(v[0] for v in pc.values())}, coins {len(pc)}, $>0 on {sum(v[1]>0.5 for v in pc.values())}, $<0 on {sum(v[1]<-0.5 for v in pc.values())}; named:", {c[:-4]:(pc[c][0], round(pc[c][1])) for c in ("AINUSDT","AGTUSDT","BULLAUSDT","QUSDT","UAIUSDT","IDOLUSDT","SIRENUSDT") if c in pc})
