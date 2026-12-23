import pandas as pd,numpy as np
d=pd.read_pickle("/data/tk1125/top-loss/storm.pkl"); K=["phase","job","coin","pos","sd"]
A=[]
for p in (0,250,500,750):
    for c in pd.read_csv(f"/data/tk1125/two-set/p{p}/fills.tsv",sep="\t",usecols=["cell"]+K+["t_in_ms","p_in","net_usd"],chunksize=300000): A.append(c[c.cell==4034])
f=pd.concat(A).sort_values(K+["t_in_ms"]); f["i"]=f.groupby(K).cumcount()+1
for k in (2,3,4):
    q=f[f.i==k].set_index(K); d=d.join(q[["t_in_ms","p_in"]].rename(columns={"t_in_ms":f"t{k}","p_in":f"p{k}"}),on=K)
    d[f"sec{k}"]=(d[f"t{k}"]-d.t0)/1e3; d[f"go{k}"]=1e4*abs(d[f"p{k}"]/d.p0-1)
auc=lambda x,y:(lambda r,n1,n0:(r[y].sum()-n1*(n1+1)/2)/(n1*n0))(x.rank().values,y.sum(),(~y).sum())
def cmp(q,F,name):
    y=(q.n>5).values; print("\n",name,"n",len(q)/4,"avalanche",y.sum()/4,"net %.0f"%(q.net.sum()/4)); R=[]
    for c in F:
        v=q[c]; ok=v.notna().values
        R.append((abs(auc(v[ok],y[ok])-.5),c,auc(v[ok],y[ok]),v[ok&~y].median(),v[ok&y].median(),[round(auc(v[ok&(q.job==j)],y[ok&(q.job==j)]),2) for j in sorted(q.job.unique())]))
    for r in sorted(R,reverse=True)[:9]: print("%-8s auc %.2f  usual %.2f  avalanche %.2f  by month %s"%(r[1:]))
d["v5r"]=d.v5s/d.v60; d["v1mr"]=d.v1m/d.v60; d["v60r"]=d.v60/d.v24; d["m5n"]=d.m5/d.sig10; d["dpn"]=d.depth/d.sig10
F=["m1","m5","m30","m60","m300","m1800","m3600","m14400","day","sig10","rng60","v24","v60","v1m","v5s","v5r","v1mr","v60r","agg5","ntr1","maxtr1","gap1","btc5","btc60","depth","m5n","dpn","n1h","mkt10"]
cmp(d,F,"all, known at the first fill")
q=d[d.n>=3]; cmp(q,F+["sec2","sec3","go3"],"3+ fills, known at the third")
q=d[d.n>=4]; cmp(q,F+["sec2","sec3","sec4","go3","go4"],"4+ fills, known at the fourth")
print("\nposition reaches k fills: its final net, and time to k"); 
for k in (2,3,4): 
    q=d[d.n>=k]; b=pd.cut(q[f"sec{k}"],[-1,.05,.25,1,2,5,1e9])
    print(k,q.groupby(b,observed=True).agg(pos=("net",lambda s:round(len(s)/4)),net=("net",lambda s:round(s.sum()/4)),aval=("n",lambda s:round(100*(s>5).mean()))).to_string())
h=(d.m3600<=300)
for nm,g in (("hour quiet to the wick",d[h]),("hour already ran >3%",d[~h]),("both filters",d[h&(d.m5>=187)])):
    print(nm,"pos",round(len(g)/4),"net",round(g.net.sum()/4),"avalanches",round((g.n>5).sum()/4),"their net",round(g.net[g.n>5].sum()/4),"rest",round(g.net[g.n<=5].sum()/4))
