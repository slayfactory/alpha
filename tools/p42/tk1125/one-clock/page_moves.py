# Glue: TK-1125, the served page's worst and best move of every lot whose way out moved, against the raw tick store over fill .. new exit.
#   PYTHONPATH=<site code>/tk1125 /data/tk592/venv/bin/python page_moves.py
import json, urllib.request, numpy as np, pandas as pd
exec(open("/data/tk1125/one-clock/hand.py").read().split("new, old = lots")[0])
j=json.load(urllib.request.urlopen("http://127.0.0.1:8090/data/runs/wk-step/trades/index.json"))
T=[dict(zip(j["cols"],r)) for r in j["trades"]]
F={(t["sym"],1 if t["lg"] else -1,int(t["entry_ms"])):t for t in T}
rd=lambda d: pd.read_csv(d+"/lots.tsv",sep="\t",float_precision="round_trip",na_values=["-"]).query("phase==0")
new,old=rd("/data/tk1125/one-clock/out/f1"),rd("/data/tk1125/lev2/out-site/f1")
m=new.merge(old,on=["coin","sd","t_in_ms"],suffixes=("","_o")); mv=m[m.t_out_ms!=m.t_out_ms_o]
P={k:{r[0]:dict(zip(j["pairs"]["cols"],r)) for r in v} for k,v in j["pairs"]["rows"].items()}
print("page trades",len(T),"moved lots on grid 0 (fixed 1x)",len(mv), "later",int((mv.t_out_ms>mv.t_out_ms_o).sum()))
res={k:[0,0,0] for k in P}
for x in mv.itertuples():
    t=F[(x.coin,int(x.sd),int(x.t_in_ms))]; sd=int(x.sd); pin=t["entry_px"]; a,b,c=t["entry_ms"],t["exit_ms"],int(x.t_out_ms_o)
    tt,p,_,_=tape(x.coin,a,b)
    r=sd*(p-pin)/pin*1e4; whole=r[(tt>=a)&(tt<=b)]; after=r[(tt>c)&(tt<b)]
    for k,rows in P.items():
        f=rows.get(t["i"])
        if f is None: continue
        own=sd*(f["exit_px"]-pin)/pin*f["size"]-f["pnl"]
        best,worst=(f["mfe"]+own)/f["size"]*1e4,(f["mae"]+own)/f["size"]*1e4
        res[k][0]+=1
        res[k][1]+=int(abs(best-whole.max())>0.05 or abs(worst-whole.min())>0.05)
        res[k][2]+=int(len(after)>0 and (after.max()>best+0.05 or after.min()<worst-0.05))
for k,v in res.items(): print(k,"moved trades",v[0],"| page differs from tape over fill..new exit",v[1],"| a print between the old and the new exit beyond the shown move",v[2])
