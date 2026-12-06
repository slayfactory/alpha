import pickle,math,numpy as np,csv
from collections import defaultdict
rows=pickle.load(open("/data/tk914-ver/rows.pkl","rb"))
mins=pickle.load(open("/data/tk914-ver/mins.pkl","rb"))
T={(r["w"],r["cell"],r["sym"],r["sig_min"]):r for r in csv.DictReader(open("/data/tk911/tickf.csv"))}
def bar(sym,m):
    d=mins.get(sym,{}).get(m//1440)
    if d is None: return None
    i=m%1440
    if d[2,i]<=0: return None
    return d[0,i],d[1,i],d[2,i]
def sim(sym,m0,natr,X=10,stop=0.025):
    b=bar(sym,m0)
    if b is None: return None
    p0=b[2]; tk=p0*(1-X*natr); sp=p0*(1+stop); last=p0
    for m in range(m0+1,m0+1441):
        b=bar(sym,m)
        if b is None: continue
        h,l,c=b; last=c
        if h>=sp: return ("stop",-stop)
        if l<=tk: return ("take",X*natr)
    return ("time",1-last/p0)
for base in ("cn","c5n"):
  for y in ("2025","2026"):
    rs=[x for x in rows if x["base"]==base and x["year"]==y]
    out={}
    for sh in (0,-24,-12,12,24):
        res=[]
        for x in rs:
            natr=float(T[(x["w"],base,x["sym"],x["sig"])]["natr"])
            m0=int(x.get("b0",int(x["sig_abs"])))//60000+sh*60
            r=sim(x["sym"],m0,natr)
            if r: res.append(r)
        n=len(res); nt=sum(1 for k,_ in res if k=="take"); ns=sum(1 for k,_ in res if k=="stop")
        out[sh]="n %d take %.0f%% stop %.0f%% reach %.1f%% gross %+.2f%%"%(n,100*nt/n,100*ns/n,100*nt/max(1,nt+ns),100*np.mean([g for _,g in res]))
    print(base,y); [print("   shift %+3dh:"%k,v) for k,v in out.items()]
