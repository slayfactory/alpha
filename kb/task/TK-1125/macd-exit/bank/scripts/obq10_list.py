# TK-1125: exit moments of the flow-for-all count (batch 28, stop 5 %), books 4030 and 4034, for the vendor's book
import pandas as pd
b=pd.read_pickle("flowall.pkl"); k=pd.concat([pd.read_pickle(f)[["coin","T"]] for f in ("obq-out.pkl","obq5-out.pkl","obqs-out.pkl","obq9-out.pkl")]).drop_duplicates()
q=b[(b.Y<1)&b.cell.isin([4030,4034])&b.ex.isin(["price 6/52/21","price 12/104/42","flow 16/64/21","flow 16/64/14","hold 10 s"])]; q=pd.DataFrame({"coin":q.coin,"T":q.te.astype("int64")+100}).drop_duplicates(); n=q.merge(k,how="left",on=["coin","T"],indicator=True); n=n[n._merge=="left_only"][["coin","T"]].reset_index(drop=True); n.to_pickle("obq10-list.pkl"); print("moments",len(q),"new",len(n),"coin-hours",len(set(zip(n.coin,n["T"]//3600000))),flush=True)
