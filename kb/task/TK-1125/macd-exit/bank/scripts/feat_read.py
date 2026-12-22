# reading of one feature table against the books: fifths, months, sides; and the honest use of it: a tail cut whose side and size (5..50 %) are taken on the other two months, against a random cut of the same size and against the same search on 200 shuffled copies of the feature (p)
import sys,numpy as np,pandas as pd
P=pd.read_pickle("feat3-pos.pkl"); F=pd.read_pickle(sys.argv[1]); fs=[c for c in F if c not in ("coin","sd","t0") and not (len(sys.argv)>2 and c not in sys.argv[2].split(","))]; P["b"]=(P.t0+4*3600000)//86400000//3; rng=np.random.default_rng(1); J=sorted(P.job.unique())
def auc(y,x):
    k=x.rank(); a=y.sum(); return (k[y].sum()-a*(a+1)/2)/(a*(len(y)-a)) if 0<a<len(y) else np.nan
def cut(v,net,job):      # v filled; returns the mask of positions not taken
    m=np.zeros(len(v),bool)
    for j in J:
        tr=job!=j; te=~tr; best=(0,None)
        for sg in (1,-1):
            o=np.argsort(-sg*v[tr],kind="stable"); cs=np.cumsum(net[tr][o])
            for q in (.05,.1,.2,.3,.4,.5):
                k=int(q*len(o)); g=-cs[k-1]
                if g>best[0]: best=(g,(sg,sg*v[tr][o][k-1]))
        if best[1]: m|=te&(best[1][0]*v>=best[1][1])
    return m
R=[]
for ce in (4034,4005):
    x=P[P.cell==ce].merge(F,on=["coin","sd","t0"],how="left"); bs=sorted(x.b.unique()); ix=rng.integers(0,len(bs),(2000,len(bs))); net=x.net.values; job=x.job.values; ev=x.groupby(["coin","sd","t0"]).ngroup().values; print(f"\n######## cell {ce}: {len(x)/4:.0f} positions, {net.sum()/4:+.0f} $, 6+ {x.net[x.n1>=6].sum()/4:+.0f}")
    for f in fs:
        ok=x[f].notna(); y=x[ok]; 
        if y[f].nunique()<3: continue
        q=pd.qcut(y[f].rank(method="first"),5,labels=False); v=x[f].fillna(x[f].median()).values.astype(float); m=cut(v,net,job)&ok.values; D=np.where(m,-net,0); bb=pd.Series(D).groupby(x.b.values).sum().reindex(bs,fill_value=0).values/4; ci=np.quantile(bb[ix].sum(1),(.025,.975)); per=(m*x.n.values).sum()/x.n.sum(); rnd=-per*net.sum()/4
        sh=[]          # shuffled by event inside a month: the same search on noise
        ue,first=np.unique(ev,return_index=True); uv=v[first]; uj=job[first]
        for _ in range(100):
            w=uv.copy()
            for j in J: z=np.flatnonzero(uj==j); w[z]=w[rng.permutation(z)]
            sh.append(-net[cut(w[ev],net,job)].sum()/4)
        p=(np.array(sh)>=D.sum()/4).mean(); R.append((ce,f,D.sum()/4,p))
        print(f"{f:14s} AUC win {auc(y.net>0,y[f]):.2f} aval {auc(y.n1>=6,y[f]):.2f} | fifths "+" ".join(f"{y[f][q==i].median():.3g}:{y.net[q==i].sum()/4:+.0f}({y.net[(q==i)&(y.n1>=6)].sum()/4:+.0f})" for i in range(5))+f" | cut {per:3.0%} gain {D.sum()/4:+5.0f} [{ci[0]:+.0f}..{ci[1]:+.0f}] rnd {rnd:+.0f} | "+" ".join(f"{D[job==j].sum()/4:+.0f}" for j in J)+f" | L {D[x.sd>0].sum()/4:+.0f} S {D[x.sd<0].sum()/4:+.0f} | 6+ {D[x.n1>=6].sum()/4:+.0f} | noise p {p:.2f}",flush=True)
print("\nbest by p:",sorted([(p,c,f,round(g)) for c,f,g,p in R])[:14])
