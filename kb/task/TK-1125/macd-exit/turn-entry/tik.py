# TK-1125: enter INSIDE the candle of the blow, by ticks: «можно на этой заходить когда откат пошел». Trigger on a print; the order works at the first print `lat` ms later
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import storm as S,numpy as np,pandas as pd
from multiprocessing import Pool
LAT=(0,20,50,100); Q=(.05,.1,.2,.3); QT=(20,50,100,250); BP=(20,50,100)
NM=[f"rebound {int(q*100)} % of the blow" for q in Q]+[f"no new extreme {k} ms" for k in QT]+[f"rebound {b} bps" for b in BP]+["rebound 10 % and our side pushes (100 ms)","quiet 50 ms and rebound 5 %"]
def one(a):
    (c,d),g=a; d=int(d); ds=[d]+([d-1] if g.t0.min()-d*S.DAY<10000 else [])+([d+1] if g.t0.max()+40000>(d+1)*S.DAY else []); parts=[x for x in (S.rd(c,k) for k in sorted(ds)) if x is not None]
    if not parts: return []
    t,p,q,bm=[np.concatenate(x) for x in zip(*parts)]; u=p*q; O=[]
    for ix,t0,sd in zip(g.index,g.t0,g.sd):
        i0=np.searchsorted(t,t0,"left"); i1=np.searchsorted(t,t0+15000,"right"); z=p[i0:i1]*sd; tt=t[i0:i1]
        if i1-i0<3: continue
        ref=p[max(np.searchsorted(t,t0-1000,"right")-1,0)]*sd; ex=np.minimum.accumulate(z); new=np.concatenate([[True],z[1:]<ex[:-1]]); tl=np.maximum.accumulate(np.where(new,tt,0)); size=np.maximum(ref-ex,1e-15); back=(z-ex)/size; bb=1e4*(z-ex)/abs(ref)
        o=np.where((bm[i0:i1]==0)==(sd>0),u[i0:i1],0); cu=np.concatenate([[0],np.cumsum(u[i0:i1])]); co=np.concatenate([[0],np.cumsum(o)]); k=np.searchsorted(tt,tt-100,"left"); e=np.arange(1,len(tt)+1); sh=(co[e]-co[k])/np.maximum(cu[e]-cu[k],1e-9)
        C=[back>=x for x in Q]; T=[]
        for m in C: T.append(tt[m.argmax()] if m.any() else -1)
        for k_ in QT:       # a clock trigger: k ms pass after an extreme without a newer one (it needs no print)
            ends=np.concatenate([tt[new][1:],[tt[-1]+10**6]]); w=(ends-tt[new])>k_; T.append(tt[new][w.argmax()]+k_)
        for x in BP: m=bb>=x; T.append(tt[m.argmax()] if m.any() else -1)
        m=(back>=.1)&(sh>=.6); T.append(tt[m.argmax()] if m.any() else -1); m=(back>=.05)&(tt-tl>=50); T.append(tt[m.argmax()] if m.any() else -1)
        r=np.full((len(T),len(LAT),2),np.nan); 
        for a_,x in enumerate(T):
            if x>=0:
                for b_,l in enumerate(LAT):
                    j=np.searchsorted(t,x+l,"right" if l==0 else "left"); j=min(j,len(t)-1); r[a_,b_]=(t[j]-t0,p[j])
        O.append((ix,r))
    return O
if __name__=="__main__":
    sys.argv=["imp.py","candle"]; src=open("/data/tk1125/top-loss/imp.py").read(); exec(src[:src.index("import sys; part=")]); exec("\n".join(l for l in src.split("\n") if l.startswith("slow=")))
    o["d"]=o.t0//S.DAY; X=np.full((N,len(NM),len(LAT),2),np.nan)
    with Pool(6) as pool:
        for a in pool.imap_unordered(one,[(x,g[["t0","sd"]]) for x,g in o.groupby(["coin","d"])],chunksize=4):
            for ix,v in a: X[ix]=v
    np.save(R+"tik.npy",X)
    e0=(o.t0.values//50+1)*50
    for a_,nm in enumerate(NM):
        for b_,l in enumerate(LAT):
            dt,e=X[:,a_,b_].T; m=np.isfinite(e)&good&(dt<20000); k=np.where(m,A+((o.t0.values+np.nan_to_num(dt)-e0)//50+1),A).astype(int); e=np.where(m,e,1.)
            g=lambda t:(1e4*s1*(pr[r,np.minimum(k+int(t*20),L-1)]/e-1))[m].mean()
            print(f"\n{nm}, order {l} ms later: events {m.sum()/4:.0f}, wait {np.median(dt[m]):.0f} ms, against the first limit {np.median((1e4*s1*(e/o.p1.values-1))[m]):+.0f} bps | GROSS drift bps "+" ".join(f"{t}s {g(t):+.1f}" for t in (.5,1,2,5,10,30)))
            if l in (0,100):
                k2=k-2; c=2*slip+7
                res("exit 6/52/21",m,k2,leave(k2,q5&armed(k2,slow)&(slow<p5),e),c,e); res("exit 12/104/42",m,k2,leave(k2,q5&armed(k2,wide)&(wide<w5),e),c,e)
