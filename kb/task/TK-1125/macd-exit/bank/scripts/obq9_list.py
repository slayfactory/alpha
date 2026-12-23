# TK-1125: exit moments of batch 27 (bounce lots against static rungs, both exits, stop 5 %; entry on a blow by a bounce) for the vendor's book
import pandas as pd
b=pd.read_pickle("react9b.pkl"); b=b[b.usd.notna()&(((b.kind=="static")&b.N.isin([99,5,3]))|((b.kind=="bounce")&b.Z.isin([.005,.01])&b.N.isin([3,5]))|((b.kind=="first too")&b.Z.isin([.005,.01])&(b.N==3)))]
a=pd.read_pickle("react9a.pkl"); a=a[a.Z.isin([.005,.01,.02,.03])&a.life.isin(["5.3s","e6"])]
q=pd.concat([b[["coin","te"]],a[["coin","te"]]]); q["T"]=q.te.astype("int64")+100; q=q[["coin","T"]].drop_duplicates(); k=pd.concat([pd.read_pickle(f)[["coin","T"]] for f in ("obq-out.pkl","obq5-out.pkl","obqs-out.pkl")]).drop_duplicates(); n=q.merge(k,how="left",on=["coin","T"],indicator=True); n=n[n._merge=="left_only"][["coin","T"]].reset_index(drop=True); n.to_pickle("obq9-list.pkl"); print("moments",len(q),"new",len(n),"coin-hours",len(set(zip(n.coin,n["T"]//3600000))),flush=True)
