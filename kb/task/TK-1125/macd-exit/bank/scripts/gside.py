# TK-1125 the hole, hypothesis «the MACD reads the jumps between bid and ask as movement»: the same 0.25-s grid as grid.py, but the last print of each side apart (sells = the bid, buys = the ask), and the size-weighted mean of the bar
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import storm as S,numpy as np,pandas as pd
from multiprocessing import Pool
A,B,ST=800,720,250; K=["phase","job","coin","pos","sd"]
def one(a):
    (c,d),g=a; d=int(d); mn,mx=g.t0.min(),g.tl.max(); ds=[d]+([d-1] if mn-d*S.DAY<260000 else [])+([d+1] if mx+200000>(d+1)*S.DAY else []); parts=[x for x in (S.rd(c,k) for k in sorted(ds)) if x is not None]; O=[]
    if not parts: return O
    t,p,q,bm=[np.concatenate(x) for x in zip(*parts)]; u=p*q; cu=np.r_[0,np.cumsum(u)]; cq=np.r_[0,np.cumsum(q)]; isell=np.flatnonzero(bm>0); ibuy=np.flatnonzero(bm==0); ts,tb=t[isell],t[ibuy]
    for ix,e0 in zip(g.index,g.e0):
        E=e0+ST*np.arange(-A,B); i=np.searchsorted(t,E,"left"); i0=np.r_[np.searchsorted(t,E[0]-ST,"left"),i[:-1]]; s=p[isell[np.maximum(np.searchsorted(ts,E,"left")-1,0)]]; b=p[ibuy[np.maximum(np.searchsorted(tb,E,"left")-1,0)]]; dq=cq[i]-cq[i0]; vw=np.where(dq>0,(cu[i]-cu[i0])/np.where(dq>0,dq,1),np.nan)
        O.append((ix,np.stack([s,b,vw])))
    return O
if __name__=="__main__":
    o=pd.read_pickle("gmeta.pkl").reset_index(drop=True); o["d"]=o.t0//S.DAY; G=np.zeros((len(o),3,A+B)); n=0
    with Pool(6) as pool:
        for a in pool.imap_unordered(one,[(x,g[["t0","tl","e0"]]) for x,g in o.groupby(["coin","d"])],chunksize=4):
            for ix,g in a: G[ix]=g; n+=1
    np.save("gside.npy",G); print("done",n,len(o))
