# TK-1125: the vendor's (CryptoHFTData) full order book of Binance futures replayed for every hour of our events; answers a list of (coin, time) queries: best quotes, $ standing within 0.05 .. 10 % on both sides, age of the last message, chain breaks. Hour files are read into memory and not kept
import sys; sys.path.insert(0,"/data/tk1125/top-loss")
import chft,numpy as np,pandas as pd,os,datetime as dt,time,glob,pyarrow as pa,pyarrow.compute as pc
from multiprocessing import Pool
BN=np.array([.05,.1,.2,.3,.5,.75,1,1.5,2,3,4,5,7,10])/100; H=3600000; TMP="/dev/shm/chft"; os.makedirs(TMP,exist_ok=True)
def one(a):
    c,h,qs=a; day=str(dt.date(1970,1,1)+dt.timedelta(days=int(h//24))); f=f"{TMP}/{c}-{h}.parquet"
    for k in range(3):
        st,_=chft.fetch(c,day,int(h%24),"orderbook",f)
        if st in ("ok","404"): break
        time.sleep(2)
    if st!="ok": return (c,h,st,0,0),None
    try: T=chft.read(f,["event_time","transaction_time","event_type","final_update_id","prev_final_update_id","last_update_id","side","price","quantity"])
    except Exception as e: os.remove(f); return (c,h,"bad "+type(e).__name__,0,0),None
    sz=os.path.getsize(f); os.remove(f)
    n=T.num_rows; tx=pc.coalesce(T["transaction_time"],T["event_time"]).to_numpy().astype("int64"); u=pc.fill_null(pc.coalesce(T["final_update_id"],T["last_update_id"]),0).to_numpy().astype("int64"); pu=pc.fill_null(T["prev_final_update_id"],-1).to_numpy().astype("int64"); sn=pc.equal(T["event_type"],"snapshot").to_numpy(zero_copy_only=False); bid=pc.equal(T["side"],"bid").to_numpy(zero_copy_only=False); p=pc.cast(T["price"],pa.float64()).to_numpy(); q=pc.cast(T["quantity"],pa.float64()).to_numpy()
    # state = the last quantity per (side, price); between two queries the rows are written at once (numpy keeps the last of repeated indices)
    del T; ms=np.flatnonzero(np.r_[True,(u[1:]!=u[:-1])|(sn[1:]!=sn[:-1])]); mt=np.maximum.accumulate(tx[ms]); mu,mp,msn=u[ms],pu[ms],sn[ms]; brk=np.r_[False,(~msn[1:])&(mp[1:]>=0)&(mp[1:]!=mu[:-1])&~(msn[:-1]&(mu[1:]>=mu[:-1])&(mp[1:]<=mu[:-1]))]; bt=mt[brk]; gaps=int(brk.sum()); snb=ms[msn&np.r_[True,~msn[:-1]]]
    key=np.where(bid,p,-p); V,idx=np.unique(key,return_inverse=True); S=np.zeros(len(V)); nb=np.searchsorted(V,0); AP=-V[:nb][::-1]; BP=V[nb:][::-1]; qs=np.sort(qs); out=[]; cur=0; ends=np.r_[ms[1:],n]; have=False
    for Q in qs.tolist():
        m=np.searchsorted(mt,Q,"right"); e=int(ends[m-1]) if m else 0
        if e>cur:
            z=snb[(snb>=cur)&(snb<e)]
            if len(z): S[:]=0; cur=int(z[-1]); have=True
            S[idx[cur:e]]=q[cur:e]; cur=e
        if not m or not have: out.append([Q]+[np.nan]*(4+2*len(BN))); continue
        aq=S[:nb][::-1]; bq=S[nb:][::-1]; ia=np.flatnonzero(aq>0); ib=np.flatnonzero(bq>0)
        if not len(ia) or not len(ib): out.append([Q]+[np.nan]*(4+2*len(BN))); continue
        a0,b0=AP[ia[0]],BP[ib[0]]; ca=np.concatenate([[0],np.cumsum(AP[ia]*aq[ia])]); cb=np.concatenate([[0],np.cumsum(BP[ib]*bq[ib])]); g=np.searchsorted(bt,Q,"right")
        out.append([Q,b0,a0,Q-mt[m-1],Q-bt[g-1] if g else -1]+[cb[np.searchsorted(-BP[ib],-b0*(1-x)*(1-1e-12),"right")] for x in BN]+[ca[np.searchsorted(AP[ia],a0*(1+x)*(1+1e-12),"right")] for x in BN])
    return (c,h,"ok" if have else "no snapshot",gaps,sz),np.array(out,float)
if __name__=="__main__":
    Q=pd.read_pickle(sys.argv[1]).drop_duplicates(); Q["h"]=Q["T"]//H; K=[(c,int(h),x["T"].values) for (c,h),x in Q.groupby(["coin","h"])]; print("queries",len(Q),"coin-hours",len(K),flush=True); t0=time.time(); L=[];I=[]
    with Pool(5,maxtasksperchild=25) as P:
        for i,(m,o) in enumerate(P.imap_unordered(one,K)):
            I.append(m)
            if o is not None: x=pd.DataFrame(o,columns=["T","bid","ask","age","sgap"]+[f"b{v*100:g}" for v in BN]+[f"a{v*100:g}" for v in BN]).astype({"T":"int64"}); x["coin"]=m[0]; L.append(x)
            if i%100==0: print(i,round(time.time()-t0),"s",flush=True)
    pd.concat(L,ignore_index=True).to_pickle(sys.argv[2]); I=pd.DataFrame(I,columns=["coin","h","st","gaps","bytes"]); I.to_pickle(sys.argv[2]+".info"); print(I.st.value_counts().to_dict(),"with chain breaks",(I.gaps>0).sum(),"GB",round(I.bytes.sum()/1e9,1),round(time.time()-t0),"s")
