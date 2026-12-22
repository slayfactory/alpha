# TK-1125 hypothesis bank, batch 7 (the owner's idea 22.12: «нахождение в конце пробойного сетапа»): where the blow stands inside a breakout. 1-min bars of the coin up to the last full minute before the blow. Breakout of N hours = a minute close beyond the extreme of the N hours before it, the first one in 60 min. w = direction of the blow
# with_*: the last breakout IN the blow's direction (the blow is its last leg); anti_*: the last breakout AGAINST it (the blow shakes it out)
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import storm as S,numpy as np,pandas as pd,glob
from multiprocessing import Pool
DAY=86400000; M=60000
def one(a):
    (c,d),g=a; parts=[S.rd(c,k) for k in (d-2,d-1,d)]; parts=[x for x in parts if x is not None]; O=[]
    if not parts: return O
    t=np.concatenate([x[0] for x in parts]); p=np.concatenate([x[1] for x in parts]); q=np.concatenate([x[2] for x in parts]); m0=int(t[0]//M); n=int((d+1)*DAY//M-m0); k=(t//M-m0).astype(int); s=np.flatnonzero(np.r_[True,k[1:]!=k[:-1]]); e=np.r_[s[1:],len(t)]; hi=np.full(n,np.nan); lo=hi.copy(); cl=hi.copy(); vo=np.zeros(n)
    hi[k[s]]=np.maximum.reduceat(p,s); lo[k[s]]=np.minimum.reduceat(p,s); cl[k[s]]=p[e-1]; vo[k[s]]=np.add.reduceat(p*q,s); cl=pd.Series(cl).ffill(); hi=pd.Series(hi).fillna(cl); lo=pd.Series(lo).fillna(cl); BK={}
    for N in (60,240,1440):
        RH=hi.rolling(N,min_periods=N//2).max().shift(1).values; RL=lo.rolling(N,min_periods=N//2).min().shift(1).values
        for w,br,lv in ((1,cl.values>RH,RH),(-1,cl.values<RL,RL)):
            i=np.flatnonzero(br); f=[]; last=-999
            for z in i:
                if z-last>60: f.append(z)
                last=z
            BK[N,w]=(np.array(f,int),lv,RH-RL)
    C=cl.values; Hh=hi.values; Ll=lo.values; V=np.concatenate([[0],np.cumsum(vo)])
    for ix,t0,sd in zip(g.index,g.t0,g.sd):
        w=-sd; j=int(t0//M-m0)-1; i=np.searchsorted(t,t0); pT=p[max(np.searchsorted(t,t0-1000,"right")-1,0)]; p0=p[min(i,len(p)-1)]; r={}
        if j<70: continue
        for N in (60,240,1440):
            for nm,ww in (("with",w),("anti",-w)):
                f,lv,rg=BK[N,ww]; z=np.searchsorted(f,j,"right")-1
                if z<0 or j-f[z]>480: r[f"{nm}{N}_age"]=np.nan; continue
                b=f[z]; L=lv[b]; ext=(Hh[b:j+1].max() if ww>0 else Ll[b:j+1].min()); r[f"{nm}{N}_age"]=j-b+1; r[f"{nm}{N}_run"]=1e4*ww*(pT/L-1); r[f"{nm}{N}_ext"]=1e4*ww*(ext/L-1); r[f"{nm}{N}_rel"]=ww*(pT/L-1)*L/max(rg[b],1e-12); r[f"{nm}{N}_back"]=1e4*ww*(ext/pT-1); r[f"{nm}{N}_vol"]=(V[j+1]-V[b])/max(V[b]-V[max(b-60,0)],1)*60/(j-b+1)
            a0=max(j-N+1,0); r[f"beyond{N}"]=1e4*(p0/Hh[a0:j+1].max()-1 if w>0 else 1-p0/Ll[a0:j+1].min()); r[f"pos{N}"]=((pT-Ll[a0:j+1].min())/max(Hh[a0:j+1].max()-Ll[a0:j+1].min(),1e-12)) if w>0 else (Hh[a0:j+1].max()-pT)/max(Hh[a0:j+1].max()-Ll[a0:j+1].min(),1e-12)
        O.append((ix,r))
    return O
if __name__=="__main__":
    L=[]
    for nm,cells in (("two-set",[4034,4005]),("ladder",[4301,4350,4351,4352])):
        for ph in (0,250,500,750): x=pd.read_csv(f"/data/tk1125/{nm}/p{ph}/fills.tsv",sep="\t"); x=x[x.cell.isin(cells)&~x.coin.str.startswith("LYN")]; x["phase"]=ph; L.append(x)
    x=pd.concat(L,ignore_index=True); k=["cell","phase","job","coin","pos"]; x["t0"]=x.groupby(k).t_in_ms.transform("min"); x["e1"]=((x.t_in_ms-x.t0)<=1000).astype(int); P_=x.groupby(k).agg(sd=("sd","first"),t0=("t0","first"),n1=("e1","sum"),net=("net_usd","sum")).reset_index(); P_["src"]="book"
    R=pd.read_pickle("react.pkl"); R=R[(R["X"]>=.03)&(R.la==50)&(R.dp==.005)&(R.wait<=1000)]; R=R.rename(columns={"12|usd":"net"}).assign(src="react",cell=lambda z:(z["X"]*100).round().astype(int),phase=0,pos=0,n1=1)[["src","cell","phase","job","coin","pos","sd","t0","n1","net"]]
    A=pd.concat([P_,R],ignore_index=True); U=A[["coin","sd","t0"]].drop_duplicates().reset_index(drop=True); U["d"]=U.t0//DAY; X={}
    with Pool(6) as P:
        for o in P.imap_unordered(one,[(k,g) for k,g in U.groupby(["coin","d"])],chunksize=2):
            for ix,r in o: X[ix]=r
    U=U.join(pd.DataFrame.from_dict(X,orient="index")); A.merge(U.drop(columns="d"),on=["coin","sd","t0"],how="left").to_pickle("brk.pkl"); print("done",len(A),len(U))
