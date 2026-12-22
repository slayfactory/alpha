import pandas as pd,heapq
R="/data/tk1125/top-loss/"; l=pd.read_csv(R+"lots.csv"); p=pd.read_csv(R+"pos.csv")
l=l.merge(p[["job","coin","pos","sd","te"]],on=["job","coin","pos","sd"]).sort_values("t_in")
print("traded through the limit, $",l.thru.quantile([.05,.25,.5,.75]).round().to_dict(),"size check",(l.net/l.bps*1e4).describe()[["min","50%","max"]].round().to_dict())
for k in (1,4):
  for cap in (None,1.,.25):
    h=[];E=500.;pk=500.;dd=0;ddd=0;C=[];n=0;M={};sz=[]
    def close(x):
        global E,pk,dd,ddd
        E+=x[1]; pk=max(pk,E); dd=max(dd,1-E/pk); ddd=max(ddd,pk-E); M[x[2]]=E
    for i,a in enumerate(l.itertuples()):
        while h and h[0][0]<=a.t_in: close(heapq.heappop(h))
        if len(h)<k:
            s=E/k if cap is None else min(E/k,a.thru*cap); sz.append(s); n+=1; heapq.heappush(h,(a.te,s*a.bps/1e4,a.job,i))
    while h: close(heapq.heappop(h))
    q=500; o=[]
    for m in sorted(M): o.append(round(100*(M[m]/q-1))); q=M[m]
    print(k,"cap",cap,"n",n,"end $",round(E),"x%.1f"%(E/500),"%+.0f%%"%(E/5-100),"by month %",o,"max dd %.0f%%"%(100*dd),"$",round(ddd),"last sizes median",round(pd.Series(sz[-300:]).median()))
