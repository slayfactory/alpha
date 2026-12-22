# TK-1125: moments of the state-exit live book (cells B1 .. B2L, 4 phases) for the vendor's book: the exit order's time
import pandas as pd
x=pd.concat([pd.read_csv(f"/data/tk1125/state-exit/p{p}/fills.tsv",sep="\t",usecols=["cell","coin","t_out_ms"]) for p in (0,250,500,750)]); x=x[(x.cell>=4220)&~x.coin.str.startswith("LYN")]
q=x[["coin","t_out_ms"]].drop_duplicates().rename(columns={"t_out_ms":"T"}); q["T"]=q["T"].astype("int64"); b=pd.read_pickle("obq-out.pkl")[["coin","T"]].drop_duplicates(); m=q.merge(b,how="left",on=["coin","T"],indicator=True); n=m[m._merge=="left_only"][["coin","T"]].reset_index(drop=True); n.to_pickle("obqs-list.pkl"); print("moments",len(q),"known",len(q)-len(n),"new",len(n),"coin-hours",len(set(zip(n.coin,n["T"]//3600000))))
