# Glue: two last numbers over stored lots (the wave's lots: OPEN HALF ONLY); no tape, no book, no rule rests on it.
from base import *
G=pd.read_pickle(P+"lots4.pkl"); h=G[(G.hc>=20)&(G.day==B0+22)]; print("23 Oct, crowded hour:",h.groupby("coin").usd.agg(["size","sum"]).div(4).round(1).to_dict())
D=pd.read_csv("/data/tk1125/mark-fade/out/lots.tsv",sep="\t"); D=D[(D.half==0)&(D.rule==1)&(D.fine_step==1)]; i=-D.way_of_lot*D.in_pct; e=np.maximum(D.push_pct,i)
for k in (1.25,1.5,2,3): s=k*e-i; print("stop",k-1,"pushes beyond: from the entry, %",s.quantile([.1,.5,.9]).round(2).tolist(),"at the 500 $ limit %.2f"%((5*(s+.07)<5).mean()))
