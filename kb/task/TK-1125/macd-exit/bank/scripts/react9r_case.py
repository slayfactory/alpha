# TK-1125: the owner's own bad trades (AKE long 28 Nov, POWER short 12 Dec) and the 20 worst stored positions under limits that wait for a bounce
import pandas as pd
B=pd.read_pickle("react9rb.pkl"); B["day"]=pd.to_datetime(B.t0+14400000,unit="ms").dt.strftime("%d.%m %H:%M:%S")
for ce,ex in ((4034,"p6"),(4350,"p12")):
    q=B[(B.cell==ce)&(B.ex==ex)]; K=["phase","coin","job","pos","sd","t0","day","lots","base"]; t=q.pivot_table(index=K,columns=["kind","Z","N"],values="usd").reset_index(); t.columns=[" ".join(str(x) for x in c if x!="") if isinstance(c,tuple) else c for c in t.columns]
    c=[x for x in ("static 0.0 99","static 0.0 3","static 0.0 1","bounce 0.01 3","bounce 0.02 3","bounce 0.03 3","first too 0.01 1","first too 0.02 1","first too 0.02 3","first too 0.03 1") if x in t.columns]
    m=t[((t.coin=="AKEUSDT")&t.day.str.startswith("28.11")&(t.base<-50))|((t.coin=="POWERUSDT")&t.day.str.startswith("12.12 13:5"))]; print(ce); print(m[["phase","coin","sd","day","lots","base"]+c].round(0).to_string(index=False)); w=t.sort_values("base").head(80); print("80 worst stored:",len(w),"stored",round(w.base.sum()/4),{x:round(w[x].sum()/4) for x in c}); g=t.sort_values("base").tail(80); print("80 best stored: stored",round(g.base.sum()/4),{x:round(g[x].sum()/4) for x in c})
