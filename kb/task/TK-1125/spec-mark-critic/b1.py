# Glue: stored lots against the stored mark rows and a stored snapshot of the exchange's bounds; no tape, no book, no rule rests on it.
from base import *
import json
G=pd.read_pickle(P+"lots4.pkl"); N=pd.read_csv(P+"near.tsv",sep="\t"); 
for k in ("arr","fill","out"): G[k+"_mark"]=G.id.map(N[N.kind==k].set_index("id").mark)
j=json.load(open(O+"/exinfo.json")); s=j["symbols"] if isinstance(j,dict) and "symbols" in j else j
bd={}; 
for x in (s if isinstance(s,list) else s.values()):
    f={q["filterType"]:q for q in x.get("filters",[])}; pp=f.get("PERCENT_PRICE",{}); bd[x["symbol"]]=(float(x.get("marketTakeBound","nan")),float(pp.get("multiplierUp","nan")),float(pp.get("multiplierDown","nan")))
G["mb"]=[bd.get(c,(np.nan,)*3)[0] for c in G.coin]; G["up"]=[bd.get(c,(np.nan,)*3)[1] for c in G.coin]; G["dn"]=[bd.get(c,(np.nan,)*3)[2] for c in G.coin]; print("bounds known",G.mb.notna().sum()/4,G.mb.value_counts().div(4).to_dict())
e=G.p_in/G.arr_mark-1; o=G.tape_px.fillna(G.p_out)/G.out_mark-1; G["e"]=e; G["o"]=o
print("entry against the mark at the arrival, % (short up, long down)",(np.where(G.sd<0,e,-e)*100).__array__().mean().round(2),pd.Series(np.where(G.sd<0,e,-e)*100).quantile([.1,.5,.9,.95,.99,1]).round(2).tolist())
bad=((G.sd<0)&(e>G.up-1))|((G.sd>0)&(e<G.dn-1)); print("limit beyond the limit-price bound at the arrival",mb(G[bad])); print("within 1 % of it",mb(G[~bad&(((G.sd<0)&(e>G.up-1.01))|((G.sd>0)&(e<G.dn-.99)))]))
st=G.how==4; b2=((G.sd<0)&(o>G.mb))|((G.sd>0)&(o<-G.mb)); print("market way out beyond marketTakeBound of the mark known at that ms",mb(G[b2])); print(G[b2].groupby(["coin","how"]).size().to_dict()); print("stops: distance from the mark, %",pd.Series(np.where(G.sd<0,o,-o)*100)[st.values].quantile([.1,.5,.9,.95,.99,1]).round(2).tolist())
print("stale mark (the row before) for the entry: not counted")
