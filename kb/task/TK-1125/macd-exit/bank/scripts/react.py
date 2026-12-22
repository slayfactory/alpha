# TK-1125 hypothesis bank, batch 5: NO ladder at all. A blow is seen on the tape (price X % beyond the price one second earlier), la ms later ONE post-only 500 $ order stands at the bid of that moment (+1 tick, or deeper), for keep ms; strict fill (a print beyond). Left by rule P of a MACD, stop 0.1 % beyond the live extreme 10 s after the fill, order 100 ms after the bar, taker 3.5 bps + 2 ticks, maker 1.4
# Coin-days: those of the stored book (4034 / 4005). One event per coin and side per 60 s
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import storm as S,numpy as np,pandas as pd
from multiprocessing import Pool
from sim2 import hist,DAY,ST
SETS={"6":(6,52,21),"12":(12,104,42),"20":(20,170,70)}; XS=(.02,.03,.04,.06); LA=(50,100,250,500); DP=(0,.005,.01); KE=(1000,3000)
def one(a):
    c,d,job=a; d=int(d); parts=[x for x in (S.rd(c,k) for k in (d-1,d,d+1)) if x is not None]; O=[]
    if not parts: return O
    t,p,q,b=[np.concatenate([x[i] for x in parts]) for i in range(4)]; m=(t>=d*DAY-300000)&(t<(d+1)*DAY+320000); t,p,q,b=t[m],p[m],q[m],b[m]>0
    if len(t)<1000: return O
    tk=np.diff(np.unique(p[:200000])); tk=tk[tk>1e-12].min(); isl,iby=np.flatnonzero(b),np.flatnonzero(~b); at=lambda m:p[max(np.searchsorted(t,m,"right")-1,0)]
    def side(m,buy): z=iby if buy else isl; k=np.searchsorted(z,np.searchsorted(t,m,"right"))-1; return p[z[max(k,0)]]
    ref=p[np.maximum(np.searchsorted(t,t-1000,"right")-1,0)]; r=p/ref-1; inn=(t>=d*DAY)&(t<(d+1)*DAY)
    cu=np.concatenate([[0],np.cumsum(p*q)])
    for sd in (1,-1):
        ev={}
        for X in XS:
            last=-9e15
            for i in np.flatnonzero(inn&(sd*r<=-X)):
                if t[i]-last>60000: ev.setdefault(i,[]).append(X)
                if t[i]-last>60000: last=t[i]
        for i,xs in ev.items():
            t0=int(t[i]); E=(t0//ST)*ST+ST*np.arange(-800,1200); j=np.searchsorted(t,E,"left"); pr=p[np.maximum(j-1,0)]; p0=ref[i]; a0=max(np.searchsorted(t,t0-1000,"right")-1,0); i1=np.searchsorted(t,E[-1]); T=t[a0:i1]; V=sd*p[a0:i1]; H={k:sd*hist(pr,s) for k,s in SETS.items()}
            def leave(tf,px,ext,h):
                j=np.searchsorted(E,tf,"right"); up=np.flatnonzero(h[j:]>0); te=E[-1]
                if len(up): w=np.flatnonzero(h[j+up[0]+1:]<h[j+up[0]:-1]); te=E[j+up[0]+1+w[0]] if len(w) else te
                k=np.searchsorted(T,tf+10000); st=np.flatnonzero(V[k:np.searchsorted(T,te)]<=ext-1e-3*p0); te=min(te,T[k+st[0]]) if len(st) else te
                pat=V[np.searchsorted(T,tf):max(np.searchsorted(T,te),np.searchsorted(T,tf)+1)]
                return 500*(sd*((at(te+100)-sd*2*tk)/px-1)-4.9e-4),te,sd*1e4*(sd*pat.min()/px-1),sd*1e4*(sd*pat.max()/px-1)
            v24=cu[i]-cu[0]
            for la in LA:
                bidp=side(t0+la-1,sd<0); mv=sd*(bidp/p0-1); ja=np.searchsorted(T,t0+la)
                for dp in DP:
                    px=bidp*(1-sd*dp)+(sd*tk if dp==0 else 0)
                    if V[ja-1]<sd*px*(1-sd*1e-9): continue        # already beyond: post-only is refused
                    h=np.flatnonzero(V[ja:np.searchsorted(T,t0+la+KE[-1],"right")]<sd*px*(1-sd*1e-9))
                    if not len(h): continue
                    tf=T[ja+h[0]]; ext=V[:ja+h[0]+1].min(); z=[x for k in SETS for x in leave(tf,px,ext,H[k])]
                    for X in xs: O.append((c,job,sd,t0,X,la,dp,int(tf-t0-la),px,mv,*z))
    return O
if __name__=="__main__":
    L=[]
    for p_ in (0,250,500,750):
        x=pd.read_csv(f"/data/tk1125/two-set/p{p_}/fills.tsv",sep="\t"); L.append(x[x.cell.isin([4034,4005])&~x.coin.str.startswith("LYN")])
    x=pd.concat(L); x["d"]=x.t_in_ms//DAY; K=sorted(set(x[["coin","d","job"]].itertuples(index=False,name=None))); O=[]
    with Pool(7) as P:
        for i,o in enumerate(P.imap_unordered(one,K,chunksize=2)): O+=o
    D=pd.DataFrame(O,columns=["coin","job","sd","t0","X","la","dp","wait","px","mv"]+[f"{k}|{y}" for k in SETS for y in ("usd","te","mae","mfe")]); D.to_pickle("react.pkl"); print("done",len(K),len(D),flush=True)
