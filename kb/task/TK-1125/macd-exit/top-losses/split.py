import pandas as pd, numpy as np
o="/data/tk1125/top-loss/"; p=pd.read_csv(o+"pos.csv"); l=pd.read_csv(o+"lots.csv"); K=["job","coin","pos","sd"]
pd.set_option("display.width",200)
def S(x): x=np.asarray(x,float); x=x[~np.isnan(x)]; return f"n {len(x):5d} net {x.sum():8.0f} win {x[x>0].sum():7.0f} loss {x[x<0].sum():7.0f} worst50 {np.sort(x)[:50].sum():7.0f}"
print("BOOK",S(p.net)); s=p.net.sort_values(); print("worst10/20/50/100",[round(s.head(k).sum()) for k in(10,20,50,100)],"best",[round(s.tail(k).sum()) for k in(10,20,50,100)])
# --- the grid
print("\nBY ORDER OF FILL (0 = first group)"); l["r"]=l.rung.clip(upper=9); g=l.groupby("r").agg(n=("net","size"),net=("net","sum"),bps=("bps","mean"),med=("bps","median"),win=("net",lambda s:s[s>0].sum()),loss=("net",lambda s:s[s<0].sum())); print(g.round(1).to_string())
p["nb"]=pd.cut(p.n,[0,1,2,3,5,99],labels=["1","2","3","4-5","6+"]); print("\nBY LOTS"); print(p.groupby("nb",observed=True).agg(n=("net","size"),net=("net","sum"),win=("net",lambda s:s[s>0].sum()),loss=("net",lambda s:s[s<0].sum()),bps=("bps_mean","mean"),sdv=("bps_mean","std"),wr=("net",lambda s:(s>0).mean())).round(2).to_string())
f=l.sort_values(["t_in","lot"]).groupby(K); one=f.first().net; last=f.last().net
a=p.set_index(K); eq=a.bps_mean*0.05
print("one lot, first rung ",S(one)); print("one lot, last filled*",S(last)); print("500$ spread evenly   ",S(eq)); tot=p.n.sum()/len(p); print("same money as grid, even:",S(eq*tot)," mean lots",round(tot,2)); print("cap 3 lots",S(l.sort_values(["t_in","lot"]).groupby(K).head(3).groupby(K).net.sum()),"cap 5",S(l.sort_values(["t_in","lot"]).groupby(K).head(5).groupby(K).net.sum()))
w=p.sort_values("net"); W=w.head(100);B=w.tail(100)
print("lots of worst100/best100/all",W.n.mean(),B.n.mean(),p.n.mean()," loss of worst100 if one lot each:",round((W.net/W.n).sum()),"best100",round((B.net/B.n).sum()))
p["burst"]=pd.cut((p.tl-p.t0)/1e3,[-1,.1,1,99999],labels=["<=0.1s","0.1-1s",">1s"]); q=p[p.n>=2]; print("\nn>=2 BY FILL SPAN"); print(q.groupby("burst",observed=True).net.apply(S).to_string())
# --- volume
print("\nVOLUME (known before the entry)")
p["hr"]=p.v60/(p.v24/24); p["mr"]=p.v5/(p.v60/12); p["v60share_pos"]=p.v1
for c in("v24","v60","hr","mr","v1"):
    b=pd.qcut(p[c],5); z=p.groupby(b,observed=True); print(c); print(z.agg(n=("net","size"),net=("net","sum"),win=("net",lambda s:s[s>0].sum()),loss=("net",lambda s:s[s<0].sum()),w100=("net",lambda s:s.index.isin(W.index).sum()),b100=("net",lambda s:s.index.isin(B.index).sum()),bps=("bps_mean","mean")).round(1).to_string())
# --- tape in the wick
print("\nTAPE medians worst100 / best100 / all"); 
p["depth"]=1e4*p.sd*(p.centre/p.p0-1)
for c in["depth","pre1_move","pre10_move","ext250","ext1000","ext3000","bounce250","bounce1000","bounce3000","usd1000","adv1000","pre10_usd"]: print(f"{c:12s}",W.assign(depth=1e4*W.sd*(W.centre/W.p0-1))[c].agg(lambda s: round(float(s.median()),2)),B.assign(depth=1e4*B.sd*(B.centre/B.p0-1))[c].agg(lambda s: round(float(s.median()),2)),p[c].agg(lambda s: round(float(s.median()),2)))
