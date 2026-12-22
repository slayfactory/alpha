import pandas as pd,heapq
R="/data/tk1125/top-loss/"; l=pd.read_csv(R+"lots.csv"); p=pd.read_csv(R+"pos.csv")
l=l.merge(p[["job","coin","pos","sd","te"]],on=["job","coin","pos","sd"]).sort_values("t_in")
for k in (1,2,3,4,6,8,10,16):
    h=[];S=[]
    for a in l.itertuples():
        while h and h[0]<=a.t_in: heapq.heappop(h)
        if len(h)<k: heapq.heappush(h,a.te); S.append((a.te,a.net/k,a.job))
    d=pd.DataFrame(S,columns=["t","n","m"]).sort_values("t"); c=d.n.cumsum()
    print(k,"limit $",round(500/k),"taken",len(d),"of",len(l),"net $",round(d.n.sum()),"%.1f%%"%(d.n.sum()/5),"dd $",round((c-c.cummax().clip(lower=0)).min()),"min equity",round(500+c.min()),(d.groupby("m").n.sum()/5).round(1).to_dict())
