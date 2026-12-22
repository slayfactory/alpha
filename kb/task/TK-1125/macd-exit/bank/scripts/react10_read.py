# reading of batch 30: the ladder that keeps its distance; model price of the exit
import pandas as pd,numpy as np,sys
B=pd.read_pickle("/data/tk1125/top-loss/react10.pkl"); D0=lambda t:((t+14400000)//86400000)//3; g=np.arange(D0(B.t0.min()),D0(B.t0.max())+1); I=np.random.default_rng(1).integers(0,len(g),(4000,len(g))); J=sorted(B.job.unique())
def keep(z):
    z=z.sort_values(["phase","coin","sd","tf","t0"]); a=z[["phase","coin","sd"]].ne(z[["phase","coin","sd"]].shift()).any(axis=1).values; f,x=z.tf.values,z.te.values; k=np.ones(len(z),bool); e=0
    for i in range(len(z)):
        if a[i]: e=0
        if f[i]<=e+100: k[i]=False
        else: e=x[i]
    return z[k]
def vec(z,u="usd"): return z.groupby(D0(z.t0))[u].sum().reindex(g,fill_value=0).values/4
def bd(v): q=np.percentile(v[I].sum(1),[2.5,97.5]); return f"{v.sum():+.0f} [{q[0]:+.0f}..{q[1]:+.0f}]"
for ce in (4034,4220,4350):
    for ex in ("p6","p12"):
        if ce==4350 and ex=="p6": continue
        Q=B[(B.cell==ce)&(B.ex==ex)]; s=keep(Q[(Q.X==0)&(Q.N==99)]); r=vec(s); print(f"\n## book {ce}, exit {'6/52/21' if ex=='p6' else '12/104/42'}")
        for W,X,N in [(200,0,99),(200,.3,99),(200,.5,99),(200,.75,99),(200,1,99),(200,1.5,99),(200,2,99),(50,.75,99),(500,.75,99),(200,0,1),(200,.75,1),(200,1,1),(200,0,3),(200,.75,3),(200,1,3),(200,.75,5)]:
            z=keep(Q[(Q.W==W)&(Q.X==X)&(Q.N==N)]); v=vec(z); m=(z.groupby("job").usd.sum()/4).reindex(J,fill_value=0).round().astype(int).tolist(); b=z[z.lots>=6]
            print(f"W {W:3d} X {X:4.2f} N {N:2d}: pos {len(z)/4:4.0f} lots {z.n.sum()/4:4.0f} {bd(v)} a lot {z.usd.sum()/z.n.sum():.2f} {m} L {z.usd[z.sd==1].sum()/4:+.0f} S {z.usd[z.sd==-1].sum()/4:+.0f} | vs all {bd(v-r)} | was 6+: {b.usd.sum()/4:+.0f} | <= -50$: {(z.usd<=-50).sum()/4:.0f} worst {z.usd.min():.0f}")
