# TK-1125: real price of the exit for the entry without a ladder (one lot): real best bid / ask walked for 500 $ against the model's last print - 2 ticks
import pandas as pd,numpy as np; from bookpx import book,px
R=pd.read_pickle("react.pkl")
for X in (.03,.04,.05):
    z=R[(R["X"]==X)&(R.la==50)&(R.dp==.005)&(R.wait<=1000)].reset_index(drop=True); T=(z["12|te"]+100).astype("int64"); b=book(z.coin,T); e=px(b,z.sd.values,500/z.px.values); real=500*(z.sd*(e/z.px-1)-4.9e-4); print(f"X {X:.0%}: {len(z)} trades, model {z['12|usd'].sum():+.0f} $, through the real book {real.sum():+.0f} $ (known {np.isfinite(real).mean():.0%}); months",real.groupby(z.job).sum().round(0).to_dict(),"L",round(real[z.sd==1].sum()),"S",round(real[z.sd==-1].sum()))
