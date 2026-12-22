import pandas as pd
D=pd.read_pickle("react5.pkl"); D=D[(D.kind=="B")&(D.wt<=5000)&(D.X>=.04)&(D.dp<=.005)]; L=[pd.DataFrame({"coin":D.coin,"T":(D.te+100)}),pd.DataFrame({"coin":D.coin,"T":D.t0+D.W}),pd.DataFrame({"coin":D.coin,"T":D.tf-25}),pd.DataFrame({"coin":D.coin,"T":D.tf+50})]
Q=pd.concat(L).drop_duplicates(); Q["T"]=Q["T"].astype("int64"); Q.to_pickle("obq5-list.pkl"); print(len(Q),"coin-hours",len(set(zip(Q.coin,Q["T"]//3600000))))
