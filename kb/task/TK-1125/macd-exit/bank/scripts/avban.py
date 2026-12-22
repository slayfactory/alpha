# TK-1125, owner: «тут надо конкретно разобраться как убрать лавины». Not taking part: (a) the coin is off for D days after its own avalanche (known when the position closed), (b) thresholds on what is known before the blow, the threshold taken on the OTHER two months, (c) all marks together, a logistic fitted on the other two months.
import numpy as np,pandas as pd
def fit(X,y,lam=10.):      # ridge logistic, Newton steps
    A=np.c_[np.ones(len(X)),X]; w=np.zeros(A.shape[1]); R=lam*np.eye(len(w)); R[0,0]=0
    for _ in range(30):
        p=1/(1+np.exp(-A@w)); st=np.linalg.solve((A*(p*(1-p))[:,None]).T@A+R,A.T@(y-p)-R@w); w+=st
        if np.abs(st).max()<1e-8: break
    return w
H=3600000; k=["cell","phase","job","coin","pos"]; L=[]
for src,ces in (("/data/tk1125/two-set",(4034,4005)),("/data/tk1125/ladder",(4351,))):
    for p in (0,250,500,750):
        d=pd.read_csv(f"{src}/p{p}/fills.tsv",sep="\t"); d=d[d.cell.isin(ces)&~d.coin.str.startswith("LYN")]; d["phase"]=p; L.append(d)
d=pd.concat(L,ignore_index=True); g=d.groupby(k); d["t0"]=g.t_in_ms.transform("min"); d["n1"]=((d.t_in_ms-d.t0)<=1000).groupby([d[c] for c in k]).transform("sum")
P=d.groupby(k).agg(sd=("sd","first"),t0=("t0","first"),te=("t_out_ms","max"),n1=("n1","first"),n=("net_usd","size"),net=("net_usd","sum")).reset_index(); P["b"]=(P.t0+4*H)//(24*H)//3; bs=sorted(P.b.unique()); ix=np.random.default_rng(1).integers(0,len(bs),(3000,len(bs))); J=sorted(P.job.unique())
def row(nm,x,m):   # m = positions NOT taken
    D=-x.net.where(m,0); f=D.groupby(x.b).sum().reindex(bs,fill_value=0).values/4; q=np.quantile(f[ix].sum(1),(.025,.975)); s=lambda z:D[z].sum()/4; a=x.n1>=6; lots=x.n[m].sum()/x.n.sum()
    print(f"  {nm:40s} cut {100*lots:3.0f} % of lots | book {x.net[~m].sum()/4:+6.0f} gain {D.sum()/4:+6.0f} [{q[0]:+.0f}..{q[1]:+.0f}], random cut of the same size {-lots*x.net.sum()/4:+.0f} | "+" ".join(f"{s(x.job==j):+.0f}" for j in J)+f" | L {s(x.sd>0):+.0f} S {s(x.sd<0):+.0f} | phases "+" ".join(f"{D[x.phase==p].sum():+.0f}" for p in (0,250,500,750))+f" | avalanches left {(a&~m).sum()/4:.0f}, {x.net[a&~m].sum()/4:+.0f}")
o=pd.read_pickle("ava.pkl"); F=["imp5m","imp1h","imp24h","max1s1h","max1s24h","n2pct24h","usd1pct","v24","v60"]; o=o[["coin","sd","t0"]+F].drop_duplicates(["coin","sd","t0"])
for ce in (4034,4005,4351):
    x=P[P.cell==ce].reset_index(drop=True); a=x.n1>=6; print(f"\n#### cell {ce}: book {x.net.sum()/4:+.0f}, avalanches {a.sum()/4:.0f}, {x.net[a].sum()/4:+.0f} $")
    for N in (4,6):
        for ls in (0,1):
            ev=x[(x.n1>=N)&((x.net<0)|(ls==0))]
            for D_ in (1,3,7,30,99):
                m=pd.Series(False,index=x.index)
                for (ph,j,c),z in ev.groupby(["phase","job","coin"]):
                    q=x[(x.phase==ph)&(x.job==j)&(x.coin==c)]; w=q.t0.values[:,None]; m[q.index]=((w>z.te.values)&(w<=z.te.values+D_*24*H)).any(1)
                row(f"off {D_} d after {'a lost' if ls else 'any'} {N}+ blow",x,m)
    y=x.merge(o,on=["coin","sd","t0"],how="left"); ok=y[F].notna().all(axis=1); print("  marks known for",round(ok.mean(),3))
    for f in F:       # threshold from the other two months: the tail (either side, 5..50 %) with the best gain there
        m=pd.Series(False,index=x.index)
        for j in J:
            tr=ok&(y.job!=j); te=ok&(y.job==j); best=(0,None)
            for q in (.05,.1,.2,.3,.5):
                for sg in (1,-1):
                    th=np.quantile(sg*y[f][tr],1-q); G=-y.net[tr&(sg*y[f]>=th)].sum()
                    if G>best[0]: best=(G,(sg,th))
            if best[1]: m[te&(best[1][0]*y[f]>=best[1][1])]=True
        row(f"{f}, threshold of the other months",x,m)
    Z=np.log(y[F].clip(lower=1e-3)); Z=(Z-Z[ok].mean())/Z[ok].std()
    for nm,t in (("avalanche",a),("loss of 100 $ or more",x.net<=-100)):
        s=pd.Series(np.nan,index=x.index)
        for j in J:
            tr=ok&(y.job!=j); te=ok&(y.job==j); s[te]=np.c_[np.ones(te.sum()),Z[te].values]@fit(Z[tr].values,t[tr].values.astype(float))
            s[te]=s[te].rank(pct=True)
        r=s[ok].rank(); u=t[ok]; auc=(r[u].sum()-u.sum()*(u.sum()+1)/2)/(u.sum()*(~u).sum())
        for q in (.05,.1,.2,.3): row(f"all marks -> {nm} (AUC {auc:.2f}), top {q:.0%}",x,s>1-q)
