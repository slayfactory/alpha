# 500 $, one order of the whole equity at a time, four phases side by side; no size cap
import pandas as pd,heapq
for x in ("p0","p250","p500","p750"):
    F=pd.concat([c[c.cell.isin([4030,4034])] for c in pd.read_csv(f"/data/tk1125/two-set/{x}/fills.tsv",sep="\t",usecols=["cell","coin","t_in_ms","t_out_ms","net_bps","job"],chunksize=200000)]); F=F[F.coin!="LYNUSDT"]
    for c,g in F.groupby("cell"):
        E=500.;pk=500.;dd=0;out=0;fx=0.;fp=0.;fd=0.;n=0;M={};X={}
        for a in g.sort_values(["t_in_ms","coin"]).itertuples():
            if a.t_in_ms<out: continue
            out=a.t_out_ms;n+=1;E*=1+a.net_bps/1e4;pk=max(pk,E);dd=max(dd,1-E/pk);z=a.net_bps*.05;fx+=z;fp=max(fp,fx);fd=max(fd,fp-fx);M[a.job]=E;X[a.job]=X.get(a.job,0)+z/5
        q=500;o=[]
        for m in sorted(M): o.append(round(100*(M[m]/q-1)));q=M[m]
        print(x,c,"taken",n,"of",len(g),"| fixed 500: %+.0f $"%fx,"dd %.0f $"%fd,{k:round(v) for k,v in X.items()},"| reinvest end",round(E),"dd %.0f%%"%(100*dd),o)
