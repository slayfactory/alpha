# TK-1125 batch 28: the order-flow MACD (cumulated signed taker $) as the exit of EVERY position of the stored ladder books against the price MACD and against plain holds; stop 5 % from the average awake at once / none; overlapping later positions dropped. Neighbours of the flow periods
import react9r as R,numpy as np,pandas as pd,sys
from multiprocessing import Pool
PR=((6,52,21),(9,78,32),(12,104,42)); FL=((6,52,21),(12,48,21),(16,64,14),(16,64,21),(16,64,32),(24,96,21),(32,128,42),(12,104,42)); HO=(2,4,6,8,10,15,20)
def one(a):
    c,d,job,G=a; B=[]; r=R.load(c,d)
    if r is None: return B
    t,p,cs,tk=r
    for (ce,ph,pos,sd),g in G.groupby(["cell","phase","pos","sd"]):
        g=g.sort_values("t_in_ms"); ti,pi=g.t_in_ms.values.astype(np.int64),g.p_in.values.astype(float); t0=int(ti[0]); E=(((t0-R.MO[ph])//250)*250+R.MO[ph]+250*np.arange(-800,1200)).astype(np.int64); j=np.searchsorted(t,E,"left"); pr=p[np.maximum(j-1,0)]; cv=cs[j]-cs[j[0]]; k0=np.searchsorted(t,t0); e=np.searchsorted(t,E[-1]); T,V=t[k0:e],sd*p[k0:e]
        if len(T)<2: continue
        X={f"price {a}/{b}/{s}":R.table(sd*R.hist(pr,a,b,s),E) for a,b,s in PR}|{f"flow {a}/{b}/{s}":R.table(sd*R.hist(cv,a,b,s),E) for a,b,s in FL}|{f"hold {h:02d} s":np.r_[np.minimum(E+1000*h,E[-1]),E[-1]] for h in HO}
        for k,nx in X.items():
            for Y in (.05,9.):
                u=R.usd(t,p,tk,sd,R.sim(T,V,0,sd,ti,pi,0,.01,99,Y,E,nx,nx,0,V[0])); B.append((ce,ph,c,job,pos,sd,t0,len(ti),int(ti[-1]),g.net_usd.sum(),k,Y,*u))
    return B
if __name__=="__main__":
    L=[]
    for nm,cells in (("two-set",[4030,4034]),("ladder",[4350,4351])):
        for ph in (0,250,500,750): x=pd.read_csv(f"/data/tk1125/{nm}/p{ph}/fills.tsv",sep="\t",usecols=["cell","job","coin","pos","sd","t_in_ms","p_in","net_usd"]); L.append(x[x.cell.isin(cells)&~x.coin.str.startswith("LYN")].assign(phase=ph))
    x=pd.concat(L,ignore_index=True); x["d"]=x.groupby(["cell","phase","job","coin","pos"]).t_in_ms.transform("min")//R.DAY; K=[(c,int(d),R.J(d) if hasattr(R,"J") else str(pd.Timestamp(int(d)*R.DAY,unit="ms"))[:7],g) for (c,d),g in x.groupby(["coin","d"])]; print("coin-days",len(K),flush=True); B=[]
    with Pool(int(sys.argv[1])) as P:
        for b in P.imap_unordered(one,K,chunksize=2): B+=b
    B=pd.DataFrame(B,columns=["cell","phase","coin","job","pos","sd","t0","lots","tl","base","ex","Y","n","usd","te","mae","mfe","tf","coins","pout"]); B.to_pickle("flowallr.pkl"); rng=np.random.default_rng(1); D0=lambda t:((t+14400000)//86400000)//3; g=np.arange(D0(B.t0).min(),D0(B.t0).max()+1); I=rng.integers(0,len(g),(4000,len(g))); ser=lambda z:z.groupby(D0(z.t0)).usd.sum().reindex(g,fill_value=0).values/4; bd=lambda v:np.percentile(v[I].sum(1),[2.5,97.5]); JJ=sorted(B.job.unique())
    def keep(z):
        z=z.sort_values(["phase","coin","sd","t0"]); k=np.ones(len(z),bool); pk=None; e=0
        for i,(a,b,c,t,x) in enumerate(zip(z.phase,z.coin,z.sd,z.t0,z.te)):
            if (a,b,c)!=pk: pk=(a,b,c); e=0
            if t<=e+100: k[i]=False
            else: e=x
        return z[k]
    for (ce,Y),q in B.groupby(["cell","Y"]):
        print(f"\n## book {ce}, stop {'5 % at once' if Y<1 else 'none'}; stored {q[q.ex=='price 6/52/21'].base.sum()/4:+.0f}"); ref=None
        for k in list(dict.fromkeys(q.ex)):
            z=keep(q[q.ex==k]); v=ser(z); lo,hi=bd(v); ref=v if ref is None else ref; d=v-ref; dl,dh=bd(d); m=z.groupby("job").usd.sum().reindex(JJ,fill_value=0)/4; s=z.groupby("sd").usd.sum()/4; ph=z.groupby("phase").usd.sum()
            print(f"{k:18s} {v.sum():+6.0f} [{lo:+.0f}..{hi:+.0f}] ("+" ".join(f"{x:+.0f}" for x in m)+f") L {s[1]:+.0f} S {s[-1]:+.0f} ph "+"/".join(f"{x:+.0f}" for x in ph)+f" | hold after last fill med {((z.te-z.tl)/1e3).median():.1f} s | MPP {z.mfe.mean()/100:.2f} MPU {z.mae.mean()/100:.2f} w5% {z.mae.quantile(.05)/100:.2f} w1% {z.mae.quantile(.01)/100:.2f} | 6+ {z.usd[z.lots>=6].sum()/4:+.0f} | vs 6/52/21 {d.sum():+.0f} [{dl:+.0f}..{dh:+.0f}]")
