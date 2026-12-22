# TK-1125: the vendor's book in the last second before the first fill of a stored position: is an avalanche (6+ lots) seen there? Marks at -50 ms and -200 ms; thresholds of a fifth from the other two months
import pandas as pd,numpy as np
o=pd.read_pickle("/data/tk1125/top-loss/obq-out.pkl").drop_duplicates(["coin","T"]).set_index(["coin","T"]); R=np.random.default_rng(7)
def pos(p,cell):
    L=[]
    for ph in (0,250,500,750): x=pd.read_csv(p%ph,sep="\t",usecols=["cell","job","coin","pos","sd","t_in_ms","p_in","net_usd"]); L.append(x[(x.cell==cell)&~x.coin.str.startswith("LYN")].assign(phase=ph))
    x=pd.concat(L); x["o"]=-x.sd*x.p_in; x=x.sort_values(["t_in_ms","o"]); g=x.groupby(["phase","job","coin","pos","sd"]); return g.agg(t=("t_in_ms","first"),p1=("p_in","first"),pl=("p_in","last"),n=("p_in","size"),usd=("net_usd","sum")).reset_index()
def feats(f,at):
    def B(d): return o.reindex(pd.MultiIndex.from_arrays([f.coin,f.t+d])).reset_index(drop=True)
    b,b1,b5=B(at),B(-1000),B(-5000); lo=(f.sd==1).values; ok=(b.age<=2000)&(b1.age<=2000)&(b5.age<=2000)&b.bid.notna(); F=pd.DataFrame(index=f.index)
    S=lambda q,k:np.where(lo,q["b"+k],q["a"+k]); O=lambda q,k:np.where(lo,q["a"+k],q["b"+k])
    best=np.where(lo,b.bid,b.ask); way=f.sd*(best/f.p1-1)*100; X=np.array([0,.05,.1,.2,.3,.5,.75,1,1.5,2,3,4,5,7,10]); M=np.column_stack([np.zeros(len(f))]+[S(b,f"{x:g}") for x in X[1:]])
    front=np.array([np.interp(max(w,0),X,m) if np.isfinite(w) else np.nan for w,m in zip(way,M)]); far=np.array([np.interp(max(w,0)+2,X,m) if np.isfinite(w) else np.nan for w,m in zip(way,M)])
    F["way to the limit, %"]=way; F["$ in front of the limit"]=front; F["$ behind it, 2 % deep"]=far-front; F["behind / front"]=(far-front)/np.maximum(front,1)
    for k in ("1","3"): F[f"our side {k} %, $"]=S(b,k); F[f"our side {k} %, now / 1 s ago"]=S(b,k)/S(b1,k); F[f"our side {k} %, now / 5 s ago"]=S(b,k)/S(b5,k); F[f"other side {k} %, now / 5 s ago"]=O(b,k)/O(b5,k); F[f"our / other side {k} %"]=S(b,k)/O(b,k)
    F["spread, %"]=(b.ask/b.bid-1)*100
    F.loc[~ok.values]=np.nan; return F,ok
def band(x,d): u,i=np.unique(d,return_inverse=True); g=np.bincount(i,x,len(u)); s=g[R.integers(0,len(u),(3000,len(u)))].sum(1)/4; return f"{x.sum()/4:+.0f} [{np.percentile(s,2.5):+.0f}..{np.percentile(s,97.5):+.0f}]"
for nm,p,cell in (("4034","/data/tk1125/two-set/p%d/fills.tsv",4034),("4350","/data/tk1125/ladder/p%d/fills.tsv",4350)):
    f=pos(p,cell); d=(f.t//86400000//3).values; c=np.where(f.n>=6,"6+",np.where(f.n>=3,"3-5","1-2")); big=f.n.values>=6
    for at in (-50,-200):
        F,ok=feats(f,at); print(f"\n## {nm}, {at} ms before the first fill: positions a phase {len(f)/4:.0f}, book known {ok.mean():.1%}, 6+ lots {big.sum()/4:.0f} ({f.usd[big].sum()/4:+.0f} $)")
        print(f"{'mark':34s} | median 1-2 / 3-5 / 6+ lots | AUC of 6+ | lowest fifth not traded: positions, $ avoided all, on 6+ | highest fifth: the same")
        for m in F:
            x=F[m].values; v=np.isfinite(x); r=pd.Series(x[v]).rank().values; a=big[v]; auc=(r[a].mean()-(a.sum()+1)/2)/(v.sum()-a.sum()); s=[]
            for side in (0,1):
                cut=np.zeros(len(f),bool)
                for j in f.job.unique(): w=(f.job==j).values; q=np.nanquantile(x[~w],.8 if side else .2); cut|=w&v&((x>=q) if side else (x<=q))
                s.append(f"{cut.sum()/4:4.0f} {band(np.where(cut,-f.usd.values,0),d)} 6+ {-f.usd.values[cut&big].sum()/4:+.0f} ({(cut&big).sum()/4:.0f})")
            print(f"{m:34s} | "+" / ".join(f"{np.nanmedian(x[c==k]):.3g}" for k in ("1-2","3-5","6+"))+f" | {auc:.2f} | "+" | ".join(s))
