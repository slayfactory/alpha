# TK-1125 the hole, second look. hole.py cancelled the later limits at the moment the exit filled, which nobody can do; here every lot has its OWN resting exit, live Lat ms after that lot's fill, and all lots stay. Price of the exit = the lot's price + share of the way to the last price 1 s before the blow (known beforehand, so it can hang at the exchange as an order that the fill itself triggers).
# keep = ms the exit stands, 0 = until the book's own exit. Strict fill: a print beyond the price. Maker 1.4 + 1.4 bps
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import storm as S,numpy as np,pandas as pd,avexit as A
from multiprocessing import Pool
DAY=86400000; LA=(1,3,5,8,12,20,50,100); SH=(.25,.5,.75,1.); KP=(50,300,0)
def one(a):
    (c,day),x=a; day=int(day); parts=[y for y in (S.rd(c,day),S.rd(c,day+1) if x.t_out_ms.max()>=(day+1)*DAY-70000 else None) if y is not None]; O=[]
    t,p=[np.concatenate([y[i] for y in parts]) for i in (0,1)]
    for gi,z in x.groupby("g"):
        sd=z.sd.iloc[0]; t0=z.t0.iloc[0]; p0=p[max(np.searchsorted(t,t0-1000,"right")-1,0)]; i0=np.searchsorted(t,t0); ie=np.searchsorted(t,z.t_out_ms.max(),"right"); T=t[i0:ie]; V=sd*p[i0:ie]
        for ti,pi,to,nb,ix in zip(z.t_in_ms.values,z.p_in.values,z.t_out_ms.values,z.net_usd.values,z.index):
            je=np.searchsorted(T,to,"left"); r=[ix]
            for s in SH:
                lv=pi+s*(p0-pi); good=sd*(lv-pi)>0; j0=np.searchsorted(T,ti+LA[0]); hit=j0+np.flatnonzero(V[j0:je]>sd*lv*(1+sd*1e-9)) if good else np.empty(0,int); w=500*(sd*(lv/pi-1)-2.8e-4)
                for la in LA:
                    k=np.searchsorted(hit,np.searchsorted(T,ti+la)); th=T[hit[k]] if k<len(hit) else None
                    for kp in KP: r.append(w if th is not None and (kp==0 or th<=ti+la+kp) else nb)
            O.append(r)
    return O
C=[f"{s}|{la}|{kp}" for s in SH for la in LA for kp in KP]
if __name__=="__main__":
    d=A.load(); d["day"]=(d.t0-2000)//DAY; L=[]
    with Pool(6) as P:
        for o in P.imap_unordered(one,list(d.groupby(["coin","day"])),chunksize=4): L+=o
    r=pd.DataFrame(L,columns=["ix"]+C).set_index("ix"); d=d.join(r); d.to_pickle(f"oto-{sys.argv[2].replace(',','-')}.pkl"); d["b"]=(d.t0+4*3600000)//DAY//3; bs=sorted(d.b.unique()); ix=np.random.default_rng(1).integers(0,len(bs),(3000,len(bs))); J=sorted(d.job.unique())
    for ce in A.CE:
        x=d[d.cell==ce]; print(f"\n#### cell {ce}: book {x.net_usd.sum()/4:+.0f}")
        for c in C:
            D=x[c]-x.net_usd; f=D.groupby(x.b).sum().reindex(bs,fill_value=0).values/4; q=np.quantile(f[ix].sum(1),(.025,.975)); s=lambda m:D[m].sum()/4; h=D!=0; pos=x.groupby("g")[c].sum()
            print(f"  share|lat|keep {c:12s} filled {h.mean():4.0%} | book {x[c].sum()/4:+6.0f} | gain {D.sum()/4:+6.0f} [{q[0]:+.0f}..{q[1]:+.0f}] | "+" ".join(f"{s(x.job==j):+.0f}" for j in J)+f" | L {s(x.sd>0):+.0f} S {s(x.sd<0):+.0f} | 6+ {s(x.n1>=6):+.0f} | ph "+" ".join(f"{D[x.phase==p].sum():+.0f}" for p in (0,250,500,750))+f" | <=-100: {pos[pos<=-100].sum()/4:+.0f}")
