# TK-1125: how fast an avalanche fills: the time from the 1st / 2nd / 3rd fill of a stored position to the later ones, by stored lots; what a cancel sent at that fill can still catch
import pandas as pd,numpy as np
L=[]
for ph in (0,250,500,750): x=pd.read_csv(f"/data/tk1125/two-set/p{ph}/fills.tsv",sep="\t",usecols=["cell","job","coin","pos","sd","t_in_ms","p_in","net_usd"]); L.append(x[(x.cell==4034)&~x.coin.str.startswith("LYN")].assign(phase=ph))
x=pd.concat(L); x["o"]=-x.sd*x.p_in; x=x.sort_values(["phase","job","coin","pos","sd","t_in_ms","o"]); K=["phase","job","coin","pos","sd"]; x["i"]=x.groupby(K).cumcount(); x["n"]=x.groupby(K).i.transform("size")
for nm,q in (("6+",x[x.n>=6]),("3-5",x[x.n.between(3,5)])):
    P=q.groupby(K).ngroups; print(f"## {nm} lots: positions a phase {P/4:.0f}, lots {len(q)/4:.0f}, {q.net_usd.sum()/4:+.0f} $")
    for k in (1,2,3):
        t=q.merge(q[q.i==k-1][K+["t_in_ms"]].rename(columns={"t_in_ms":"tk"}),on=K); r=t[t.i>=k]; d=r.t_in_ms-r.tk; w=r.net_usd
        print(f"after fill {k}: later lots {len(r)/4:.0f} ({w.sum()/4:+.0f} $) | already filled within 0 / 5 / 10 / 20 / 50 / 200 ms / 1 s: "+" / ".join(f"{(d<=c).mean():.0%}" for c in (0,5,10,20,50,200,1000))+" | $ that a cancel arriving then still avoids: "+" / ".join(f"{-w[d>c].sum()/4:+.0f}" for c in (0,5,10,20,50,200,1000)))
