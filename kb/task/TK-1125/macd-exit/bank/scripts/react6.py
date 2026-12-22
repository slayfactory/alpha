# TK-1125 batch 18, after the critic: the second prick with an HONEST stop (Y % from our own price, awake from the fill) and without clocks: the order goes to the extreme when the price has bounced Z % from it (arrives 50 ms later) and lives until the price has come H of the way back; kind T = the clock version (300 ms, 5 s) for reference. Exits: P 12/104/42, P 6/52/21, flow MACD 16/64/21 (cumulated signed $), 6/52/21 three weaker bars in a row; controls: hold 10 s, 20 s
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import storm as S,numpy as np,pandas as pd,os,datetime as dt
from multiprocessing import Pool
from sim2 import hist,DAY,ST
from gtag import gate,wn
XS=(.04,.05); ZS=(.0025,.005,.01,.015,.02); HS=(.5,1.); YS=(.01,.02,.03,.05,9.); LAT=50
def one(a):
    c,d,job=a; O=[]
    try: x0=S.rd(c,d)
    except Exception: return O
    if x0 is None or len(x0[0])<200: return O
    t,p=x0[0],x0[1]
    if np.abs(p/p[np.maximum(np.searchsorted(t,t-1000,"right")-1,0)]-1).max()<.0395: return O
    parts=[x for x in (S.rd(c,d-1),x0,S.rd(c,d+1)) if x is not None]; t,p,q,b=[np.concatenate([x[i] for x in parts]) for i in range(4)]; m=(t>=d*DAY-300000)&(t<(d+1)*DAY+320000); t,p,q,b=t[m],p[m],q[m],b[m]>0
    if len(t)<1000: return O
    tk=np.diff(np.unique(p[:200000])); tk=tk[tk>1e-12].min(); at=lambda m:p[max(np.searchsorted(t,m,"right")-1,0)]; cs=np.concatenate([[0],np.cumsum(np.where(b,-1,1)*p*q)])
    ref=p[np.maximum(np.searchsorted(t,t-1000,"right")-1,0)]; r=p/ref-1; inn=(t>=d*DAY)&(t<(d+1)*DAY)
    for sd in (1,-1):
        for X in XS:
            last=-9e15
            for i in np.flatnonzero(inn&(sd*r<=-X)):
                if t[i]-last<=60000: continue
                last=t[i]; t0=int(t[i])
                if not gate(c,t0): continue
                E=(t0//ST)*ST+ST*np.arange(-800,1200); j=np.searchsorted(t,E,"left"); pr=p[np.maximum(j-1,0)]; p0=ref[i]; a0=max(np.searchsorted(t,t0-1000,"right")-1,0); i1=np.searchsorted(t,E[-1]); T=t[a0:i1]; V=sd*p[a0:i1]; i0=i-a0; cv=cs[j]-cs[j[0]]
                f12=sd*hist(pr,(12,104,42)); f6=sd*hist(pr,(6,52,21)); fl=sd*hist(cv,(16,64,21)); wk=lambda f:np.concatenate([[False],f[1:]<f[:-1]]); w6=wk(f6); sh=lambda x,n:np.concatenate([np.zeros(n,bool),x[:-n]]); C={"p12":(f12>0,wk(f12)),"p6":(f6>0,w6),"flow":(fl>0,wk(fl)),"w3":(f6>0,w6&sh(w6,1)&sh(w6,2))}
                def sig(tf,k):
                    if k[0]=="h": return min(tf+1000*int(k[1:]),E[-1])
                    on,off=C[k]; j=np.searchsorted(E,tf,"right"); u=np.flatnonzero(on[j:])
                    if not len(u): return E[-1]
                    w=np.flatnonzero(off[j+u[0]+1:]); return E[j+u[0]+1+w[0]] if len(w) else E[-1]
                def book(kind,Z,H,px,kf,ts):
                    tf=int(T[kf]); row=[c,job,sd,t0,X,kind,Z,H,tf-ts,tf,px]
                    for k in ("p12","p6","flow","w3","h10","h20"):
                        te=sig(tf,k)
                        for Y in YS:
                            z=np.flatnonzero(V[kf+1:np.searchsorted(T,te)]<=sd*px*(1-sd*Y)); tx=int(T[kf+1+z[0]]) if len(z) else te
                            pat=V[kf:max(np.searchsorted(T,tx),kf+1)]; O.append((*row,k,Y,500*(sd*((at(tx+100)-sd*2*tk)/px-1)-4.9e-4),tx,sd*1e4*(pat.min()/px-sd),sd*1e4*(pat.max()/px-sd)))
                # clock version
                ja=np.searchsorted(T,t0+300); px=sd*V[:np.searchsorted(T,t0+250,"right")].min()
                if V[ja-1]>=sd*px*(1-sd*1e-9):
                    g=np.flatnonzero(V[ja:np.searchsorted(T,t0+5300,"right")]<sd*px*(1-sd*1e-9))
                    if len(g): book("T",0,0,px,ja+g[0],t0+300)
                # event version: running extreme, bounce Z from it
                n=np.searchsorted(T,t0+60000); W=V[i0:n]; run=np.minimum.accumulate(np.minimum(W,V[:i0+1].min())); bn=(W-run)/np.abs(run)
                for Z in ZS:
                    g=np.flatnonzero(bn>=Z)
                    if not len(g): continue
                    k0=i0+g[0]; px=sd*run[g[0]]; ts=int(T[k0])+LAT; ja=np.searchsorted(T,ts)
                    if V[k0:ja].size and V[k0:ja].min()<sd*px: continue     # gone below before the order arrived: post-only level already broken, not sent
                    for H in HS:
                        back=sd*px+H*(sd*p0-sd*px); g1=np.flatnonzero(V[ja:]<sd*px*(1-sd*1e-9)); g2=np.flatnonzero(V[ja:]>=back)
                        if len(g1) and (not len(g2) or g1[0]<g2[0]) and T[ja+g1[0]]<E[-1]-60000: book("E",Z,H,px,ja+g1[0],ts)
    return O
if __name__=="__main__":
    d0=(dt.date(2026,10,1)-dt.date(1970,1,1)).days; K=[(c,d,str(dt.date(1970,1,1)+dt.timedelta(days=d))[:7]) for c in sorted(os.listdir(S.TS)) if not c.startswith("LYN") and c in wn for d in range(d0,d0+79) if os.path.exists(f"{S.TS}/{c}/{c}-{dt.date(1970,1,1)+dt.timedelta(days=d)}.tk") and ((wn[c][:,0]<(d+1)*DAY)&(wn[c][:,1]>d*DAY)).any()]; O=[]; print("coin-days",len(K),flush=True)
    with Pool(int(sys.argv[1]) if len(sys.argv)>1 else 4) as P:
        for o in P.imap_unordered(one,K,chunksize=2): O+=o
    pd.DataFrame(O,columns=["coin","job","sd","t0","X","kind","Z","H","wt","tf","px","ex","Y","usd","te","mae","mfe"]).to_pickle("react6.pkl"); print("done",len(O),flush=True)
