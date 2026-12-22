exec(open("/data/tk1125/top-loss/exw.py").read())
# «the MACD reads the jumps between bid and ask as movement»: the same rule on other price series. s = last sell print (the bid: where a long leaves), b = last buy print (the ask), own / other by our side, mid = their mean, vw = size-weighted mean of the bar
Z=np.load(R+"gside.npy",mmap_mode="r"); s,b,vw=[np.array(Z[:,k]) for k in range(3)]; vw=pd.DataFrame(vw).ffill(axis=1).bfill(axis=1).values; own=np.where(sd>0,s,b); oth=np.where(sd>0,b,s); mid=(s+b)/2; sp=sd*(oth/own-1)*1e4
print("spread of the last prints, bps, median [90 %]:"," ".join(f"{(k)*.25:.2f}s {np.median(sp[:,A+k]):.0f} [{np.quantile(sp[:,A+k],.9):.0f}]" for k in (-41,-1,0,1,2,4,8,20,40,120)))
med3=pd.DataFrame(pr).T.rolling(3,min_periods=1).median().T.values; hl=(hi+lo)/2
S_={"last print (the book's)":pr,"own side":own,"other side":oth,"mid of the sides":mid,"size-weighted mean":vw,"middle of the bar":hl,"median of 3 bars":med3}
B3=(o.t0.values+4*3600000)//86400000//3; rng=np.random.default_rng(1)
def band(v): t=pd.Series(v).groupby(B3).sum().values/4; return np.quantile(t[rng.integers(0,len(t),(2000,len(t)))].sum(1),(.025,.975))
s1=o.sd.values
for f,sl,g in ((6,52,21),(12,104,42),(20,170,70)):
    print(f"\nMACD {f}/{sl}/{g}"); base=None
    for nm,x in S_.items():
        y,h=out(P(hist(x,f,sl,g))); rep(nm,y,h)
        if base is None: base=y
        else: q=band(y-base); d=y-base; print(f"      against the last print {d.sum()/4:+.0f} [{q[0]:+.0f}..{q[1]:+.0f}] | L {d[s1>0].sum()/4:+.0f} S {d[s1<0].sum()/4:+.0f} | 6+ {d[n>5].sum()/4:+.0f}")
