# Glue: turns stored lots, stored orders and the stored blow list into a list of moments; no tape, no book, computes nothing.
import pandas as pd
O="/data/tk1125/critic-recheck/"; X="/data/tk1125/critic-mark/x/x1"; k=["phase","coin","sd","t_blow_ms"]
g=pd.read_pickle(O+"g954.pkl").reset_index(drop=True); g["phase"]=g.phase.astype(int); g["t_blow_ms"]=g.t_blow_ms.astype("int64")
o=pd.concat([pd.read_csv(f"{X}/p{p}/blow-orders.tsv",sep="\t") for p in (0,250,500,750)])
g=g.merge(o[k+["t_bounce_ms","t_order_ms","rejected"]].rename(columns={"t_order_ms":"t_arr"}),on=k,how="left").reset_index(drop=True); g["id"]=["L%d"%i for i in g.index]
g.to_pickle("/data/tk1125/critic-mark/lots.pkl")
r=[]
for c,n in (("t_blow_ms","blow"),("t_bounce_ms","send"),("t_arr","arr"),("t_in_ms","fill"),("t_out_ms","out")):
    r.append(pd.DataFrame({"id":g.id,"kind":n,"coin":g.coin,"way":-g.sd,"t":g[c].astype("int64")}))
b=pd.read_csv("/data/tk1125/who-blow/marks25.tsv",sep="\t"); b=b[b.status=="ok"].reset_index(drop=True); b["id"]=["B%d"%i for i in b.index]; b["way"]=-b.sd
b.to_pickle("/data/tk1125/critic-mark/blows.pkl")
for c,n in (("t0","t0"),("t_e","te")): r.append(pd.DataFrame({"id":b.id,"kind":n,"coin":b.coin,"way":b.way,"t":b[c].astype("int64")}))
e=pd.concat(r); e["way"]=e.way.astype(int); e.to_csv("/data/tk1125/critic-mark/ev.tsv",sep="\t",header=False,index=False); print(len(e),len(g),len(b), g.usd.sum()/4)
