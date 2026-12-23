import numpy as np,pandas as pd
r=pd.read_pickle("hole.pkl"); F=pd.read_pickle("feat3.pkl"); x=r.merge(F,on=["coin","sd","t0"]); J=sorted(x.job.unique())
for ce in (4034,4005):
    y=x[x.cell==ce]; print("\ncell",ce,"share of $ on the blow's side in -200..+300 ms: book | leave at +350 ms | leave at +600 ms | 6+ book")
    q=pd.cut(y.a_share,[0,.5,.6,.7,.75,.8,.85,.9,1.01])
    for i,v in y.groupby(q,observed=True): print(f"  {i}: {len(v)/4:4.0f} | {v.base.sum()/4:+6.0f} ("+" ".join(f"{v.base[v.job==j].sum()/4:+.0f}" for j in J)+f"; L {v.base[v.sd>0].sum()/4:+.0f} S {v.base[v.sd<0].sum()/4:+.0f}) | {v.lv250.sum()/4:+6.0f} | {v.lv500.sum()/4:+6.0f} | {v.base[v.n1>=6].sum()/4:+.0f}")
    m=((y.t0//60000)%60); print("  minute of the hour, 5-min bins, book $ (6+ $):"," ".join(f"{k*5}:{v.base.sum()/4:+.0f}({v.base[v.n1>=6].sum()/4:+.0f}/{(v.n1>=6).sum()/4:.0f})" for k,v in y.groupby(m//5)))
    s=((y.t0//1000)%60); print("  second of the minute, 10-s bins:"," ".join(f"{k*10}:{len(v)/4:.0f} {v.base.sum()/4:+.0f}({v.base[v.n1>=6].sum()/4:+.0f})" for k,v in y.groupby(s//10)))
    h=((y.t0//3600000+4)%24); print("  hour GMT+4, 4-h bins:"," ".join(f"{k*4}:{len(v)/4:.0f} {v.base.sum()/4:+.0f}({v.base[v.n1>=6].sum()/4:+.0f})" for k,v in y.groupby(h//4)))
