# TK-1125 batch 19: the sleeping stop in the LADDER books: the stored positions, their own exit, plus a stop awake from the first fill: (a) Y % below the running average price of the lots, (b) 0.1 % beyond the extreme seen up to the last fill, awake D s after the last fill. Lots that would come later than the stop are not taken
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import storm as S,numpy as np,pandas as pd
from multiprocessing import Pool
from sim2 import DAY
KK=["cell","phase","job","coin","pos"]; YS=(.01,.02,.03,.05,.08); DS=(0,1000,3000,5000)
def one(a):
    (c,d),G=a; O=[]; parts=[x for x in (S.rd(c,d-1),S.rd(c,d),S.rd(c,d+1)) if x is not None]; t,p=[np.concatenate([x[i] for x in parts]) for i in (0,1)]; m=(t>=d*DAY-300000)&(t<(d+1)*DAY+900000); t,p=t[m],p[m]; tk=np.diff(np.unique(p[:200000])); tk=tk[tk>1e-12].min(); at=lambda m:p[max(np.searchsorted(t,m,"right")-1,0)]
    for k,g in G.groupby(KK):
        g=g.sort_values("t_in_ms"); ti,pi=g.t_in_ms.values,g.p_in.values; sd=g.sd.iloc[0]; te=int(g.t_out_ms.max()); i0=np.searchsorted(t,ti[0]); i1=np.searchsorted(t,te-100); T=t[i0:i1]; V=sd*p[i0:i1]; base=g.net_usd.sum(); row=[*k,sd,int(ti[0]),len(g),base]
        if not len(T): O.append((*row,*[base]*(len(YS)+len(DS)))); continue
        n=np.searchsorted(ti,T,"right"); w=np.cumsum(1/pi); avg=np.arange(1,len(pi)+1)/w; av=avg[np.maximum(n,1)-1]
        def out(z):
            if not len(z): return base
            tx=T[z[0]]; q=ti<=tx; x=at(tx+100)-sd*2*tk; return float((500*(sd*(x/pi[q]-1)-4.9e-4)).sum())
        R=[out(np.flatnonzero(V<=sd*av*(1-sd*Y))) for Y in YS]
        run=np.minimum.accumulate(np.minimum(V,sd*pi[0])); L=np.searchsorted(T,ti[np.maximum(n,1)-1],"right")-1; ext=np.minimum(run[np.maximum(L,0)],sd*pi[np.maximum(n,1)-1]); tl=ti[np.maximum(n,1)-1]
        R+=[out(np.flatnonzero((V<=ext-1e-3*pi[0])&(T>=tl+D)&(T>tl))) for D in DS]; O.append((*row,*R))
    return O
if __name__=="__main__":
    L=[]
    for nm,cells in (("two-set",[4034,4005]),("ladder",[4350,4351])):
        for ph in (0,250,500,750): x=pd.read_csv(f"/data/tk1125/{nm}/p{ph}/fills.tsv",sep="\t",usecols=KK[:1]+["job","coin","pos","sd","t_in_ms","p_in","t_out_ms","net_usd"]); L.append(x[x.cell.isin(cells)&~x.coin.str.startswith("LYN")].assign(phase=ph))
    x=pd.concat(L,ignore_index=True); x["d"]=x.groupby(KK).t_in_ms.transform("min")//DAY; K=[((c,int(d)),g) for (c,d),g in x.groupby(["coin","d"])]; O=[]; print("coin-days",len(K),flush=True)
    with Pool(3) as P:
        for o in P.imap_unordered(one,K): O+=o
    C=[f"{Y:.0%} from the average, at once" for Y in YS]+[f"0.1 % beyond the extreme, awake {D//1000} s after the last fill" for D in DS]; R=pd.DataFrame(O,columns=KK+["sd","t0","lots","base"]+C); R.to_pickle("lstop.pkl"); J=sorted(R.job.unique()); rng=np.random.default_rng(1)
    for ce,z in R.groupby("cell"):
        print(f"\n## {ce}: {len(z)/4:.0f} positions")
        for c in ["base"]+C: y=z[c]; b=y.groupby(((z.t0+14400000)//86400000)//3).sum().values/4; lo,hi=np.percentile(rng.choice(b,(2000,len(b))).sum(1),[2.5,97.5]); print(f"  {c:62s} {y.sum()/4:+6.0f} [{lo:+.0f}..{hi:+.0f}] "+" ".join(f"{y[z.job==j].sum()/4:+.0f}" for j in J)+f" | L {y[z.sd==1].sum()/4:+.0f} S {y[z.sd==-1].sum()/4:+.0f} | 6+ lots {y[z.lots>=6].sum()/4:+.0f} | worst {y.min():+.0f}, -100 $ and worse {(y<=-100).sum()/4:.0f}")
