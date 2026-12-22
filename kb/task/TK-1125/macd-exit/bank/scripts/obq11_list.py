# TK-1125: exit moments of batch 30 (the ladder that keeps its distance) for the vendor's book
import pandas as pd,numpy as np
B=pd.read_pickle("react10.pkl"); m=(B.W==200)&B.X.isin([0,.5,.75,1.,1.5])&B.N.isin([1,3,99])&~((B.cell==4350)&(B.ex=="p6")); x=B[m]; q=pd.DataFrame({"coin":x.coin,"T":x.te.astype("int64")+100}).drop_duplicates()
b=pd.concat([pd.read_pickle(f)[["coin","T"]] for f in ("obq-out.pkl","obq5-out.pkl","obqs-out.pkl","obq9-out.pkl","obq10-out.pkl")]).drop_duplicates(); z=q.merge(b,how="left",on=["coin","T"],indicator=True); n=z[z._merge=="left_only"][["coin","T"]].reset_index(drop=True); n.to_pickle("obq11-list.pkl"); print("moments",len(q),"new",len(n),"coin-hours",len(set(zip(n.coin,n["T"]//3600000))))
