import csv, collections as C
F = {(r['set'], r['coin'], r['t_in']): r for r in csv.DictReader(open("feat_out.csv",encoding="utf-8"))}
rows = [r for r in csv.DictReader(open("fills_in.csv",encoding="utf-8")) if r['set']=='all']
g = C.Counter((r['coin'], r['sd'], r['rung'], r['D']) for r in rows)
print("re-entries total", sum(n-1 for n in g.values()))
for r in rows:
    r['sh']=float(F[(r['set'],r['coin'],r['t_in'])]['sh10_60'] or 'nan'); r['t']=float(r['t_in']); r['u']=float(r['usd'])
by=C.defaultdict(list)
for r in rows: by[(r['coin'],r['sd'])].append(r)
pc=C.defaultdict(float); n=C.Counter(); EP=[]
for k,L in list(by.items()):
    L.sort(key=lambda r:r['t']); cur=None
    for r in L:
        if cur is None or r['t']-cur['last']>60000: cur={'sh':r['sh'],'u':0.0,'c':k[0]}; cur['last']=r['t']; EP.append(cur)
        cur['u']+=r['u']; cur['last']=r['t']
for e in EP:
    if e['sh']==e['sh'] and e['sh']<0.33: pc[e['c']]+=e['u']; n[e['c']]+=1
neg={c:v for c,v in pc.items() if v<-0.5}
print("<0.33: losing coins", len(neg), "their $", round(sum(neg.values())), "top3", round(pc['UAIUSDT']+pc['QUSDT']+pc['SIRENUSDT']), "share", round((pc['UAIUSDT']+pc['QUSDT']+pc['SIRENUSDT'])/sum(neg.values()),3), "episodes", sum(n.values()), "UAI n", n['UAIUSDT'])
