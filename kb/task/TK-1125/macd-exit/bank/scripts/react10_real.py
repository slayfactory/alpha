# batch 30 through the vendor's real book (frozen feed > 2 s or unknown: the model price stays), calendar months
import pandas as pd,numpy as np,bookpx as K,sys
src=open("react10_read.py").read().split("for ce in (4034")[0]; exec(src)
b=pd.concat([pd.read_pickle(f) for f in ("obq-out.pkl","obq5-out.pkl","obqs-out.pkl","obq9-out.pkl","obq10-out.pkl","obq11-out.pkl")]).drop_duplicates(["coin","T"]); s=b.age>2000; b.loc[s,[c for c in b.columns if c not in("coin","T")]]=np.nan; K.B=b.set_index(["coin","T"])
B["mon"]=pd.to_datetime(B.t0+14400000,unit="ms").dt.strftime("%Y-%m"); J=sorted(B.mon.unique())
def real(z):
    z=z.copy(); p=K.px(K.book(z.coin.values,z.te.values.astype("int64")+100),z.sd.values,z.coins.values); ok=np.isfinite(p); z["real"]=np.where(ok,z.usd+z.sd*(p-z.pout)*z.coins,z.usd); z["ok"]=ok; return z
def dep(z):    # one 500 $ order at a time over all coins, each bar grid by itself
    out=[]
    for h,q in z.groupby("phase"):
        q=q.sort_values(["tf","coin"]); e=0; k=[]
        for f,x in zip(q.tf.values,q.te.values):
            k.append(f>e+100); e=x if k[-1] else e
        out.append(q[np.array(k)])
    return pd.concat(out)
for ce,ex in ((4034,"p6"),(4034,"p12"),(4220,"p6"),(4220,"p12"),(4350,"p12")):
    Q=B[(B.cell==ce)&(B.ex==ex)&(B.W==200)]; r0=None; print(f"\n## book {ce}, exit {'6/52/21' if ex=='p6' else '12/104/42'}, real book")
    for N in (99,3,1):
        r=None
        for X in (0,.5,.75,1,1.5):
            z=real(keep(Q[(Q.X==X)&(Q.N==N)])); v=vec(z,"real"); r=v if r is None else r; m=(z.groupby("mon").real.sum()/4).reindex(J,fill_value=0).round().astype(int).tolist(); t=z.nlargest(40,"real").real.sum()/4
            line=f"N {N:2d} X {X:4.2f}: pos {len(z)/4:4.0f} lots {z.n.sum()/4:4.0f} known {z.ok.mean():.1%} model {z.usd.sum()/4:+.0f} real {bd(v)} a lot {z.real.sum()/z.n.sum():+.2f} {m} L {bd(vec(z[z.sd==1],'real'))} S {bd(vec(z[z.sd==-1],'real'))} | vs X 0 {bd(v-r)} | MPU mean {z.mae.mean()/100:.2f} w5% {z.mae.quantile(.05)/100:.2f} MPP {z.mfe.mean()/100:.2f} | no best 10 {z.real.sum()/4-t:+.0f}"
            if N==1: d=dep(z); line+=f" | one 500 $ order: {len(d)/4:.0f} trades {bd(vec(d,'real'))} {(d.groupby('mon').real.sum()/4).reindex(J,fill_value=0).round().astype(int).tolist()}"
            print(line,flush=True)
