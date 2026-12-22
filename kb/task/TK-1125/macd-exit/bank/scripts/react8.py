# TK-1125 batch 26 (from batch 20): the exit by state (6/52/21 breaks: net <= 0 after taker 3.5 bps + 2 ticks -> leave, > 0 -> led on by a second signal read from that bar on) on the entry without a ladder; one order or a second 0.5 % lower; stops 3 / 5 % from the average price awake at once, none. Header of batch 20: order at the extreme 300 ms after the blow, life by EVENT (the highest bounce before the fill is stored, any limit is read from it), a second order D lower 100 ms after the first fill, stop Y from the average price awake at once. Old header: the second prick with an HONEST stop (Y % from our own price, awake from the fill) and without clocks: the order goes to the extreme when the price has bounced Z % from it (arrives 50 ms later) and lives until the price has come H of the way back; kind T = the clock version (300 ms, 5 s) for reference. Exits: P 12/104/42, P 6/52/21, flow MACD 16/64/21 (cumulated signed $), 6/52/21 three weaker bars in a row; controls: hold 10 s, 20 s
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
                ja=np.searchsorted(T,t0+300); px=sd*V[:np.searchsorted(T,t0+250,"right")].min()
                if V[ja-1]<sd*px*(1-sd*1e-9): continue
                g=np.flatnonzero(V[ja:]<sd*px*(1-sd*1e-9))
                if not len(g) or T[ja+g[0]]>=E[-1]-60000: continue
                kf=ja+g[0]; tf=int(T[kf]); top=V[ja:kf].max() if kf>ja else V[ja-1]; base=(c,job,sd,t0,X,tf-t0-300,1e4*(top/(sd*px)-1)*sd, (top-sd*px)/max(sd*p0-sd*px,1e-12),px)
                def leave(tf0,avg,k):
                    if "+" not in k: return sig(tf0,k),0
                    f,g=k.split("+"); h=sig(tf0,f)
                    if h>=E[-1] or 1e4*(sd*((at(h)-sd*2*tk)/avg-1))-4.9<=0: return h,0
                    return sig(h,g),1
                for D in (0,.005):
                    p2=px*(1-sd*D); a2=np.searchsorted(T,tf+100)
                    for k in ("p6","p12","flow","w3","p6+flow","p6+w3","p6+p12","w3+flow","h10","h20"):
                        for Y in (.03,.05,9.):
                            te,ho=leave(tf,px,k); z=np.flatnonzero(V[kf+1:np.searchsorted(T,te)]<=sd*px*(1-sd*Y)); tx=int(T[kf+1+z[0]]) if len(z) else te; two=0; avg=px; w=1/px
                            if D:
                                h=np.flatnonzero(V[a2:np.searchsorted(T,tx)]<sd*p2*(1-sd*1e-9))
                                if len(h) and V[a2-1]>=sd*p2:
                                    k2=a2+h[0]; two=1; w=1/px+1/p2; avg=2/w; te,ho=leave(int(T[k2]),avg,k); z=np.flatnonzero(V[k2+1:np.searchsorted(T,te)]<=sd*avg*(1-sd*Y)); tx=int(T[k2+1+z[0]]) if len(z) else te
                            x=at(tx+100)-sd*2*tk; n=1+two; sl=V[kf:max(np.searchsorted(T,tx),kf+1)]; O.append((*base,D,k,Y,two,ho,sd*(x*w*500-500*n)-500*n*4.9e-4,tx,1e4*(sl.min()/avg-sd),1e4*(sl.max()/avg-sd)))
    return O
if __name__=="__main__":
    d0=(dt.date(2026,10,1)-dt.date(1970,1,1)).days; K=[(c,d,str(dt.date(1970,1,1)+dt.timedelta(days=d))[:7]) for c in sorted(os.listdir(S.TS)) if not c.startswith("LYN") and c in wn for d in range(d0,d0+79) if os.path.exists(f"{S.TS}/{c}/{c}-{dt.date(1970,1,1)+dt.timedelta(days=d)}.tk") and ((wn[c][:,0]<(d+1)*DAY)&(wn[c][:,1]>d*DAY)).any()]; O=[]; print("coin-days",len(K),flush=True)
    with Pool(int(sys.argv[1]) if len(sys.argv)>1 else 4) as P:
        for o in P.imap_unordered(one,K,chunksize=2): O+=o
    pd.DataFrame(O,columns=["coin","job","sd","t0","X","wt","top","back","px","D","ex","Y","two","ho","usd","te","mae","mfe"]).to_pickle("react8.pkl"); print("done",len(O),flush=True)
