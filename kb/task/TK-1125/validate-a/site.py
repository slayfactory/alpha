# Glue: the site's rows of version 4 (grid 0, x1, with the take on half) joined with its lots file, as one flat table. Counts nothing.
import json,csv
S="/data/tk1125/assembly/site/4/"
lots={(r["coin"],int(r["sd"]),int(r["t_in_ms"])):r for r in csv.DictReader(open(S+"lots.tsv"),delimiter="\t")}
d=json.load(open("/data/pages/ml/data/runs/wk-v4/sets/0-f10h.json"))
w=open("/tmp/validate-b/site4.tsv","w")
print(*"coin sd fill size usd out_px out take_ms take_usd stop kind arr ord stop_px planned rejected".split(),sep="\t",file=w)
miss=0
for r in d["rows"]:
    sd=1 if r[2] else -1
    l=lots.get((r[0],sd,r[1]))
    if l is None: miss+=1; continue
    t=r[11] or [0,0,0,0]
    print(r[0],sd,r[1],r[3],r[4],r[5],r[10],t[0],t[2],r[12],r[13],l["t_arrive_ms"],l["order_px"],l["stop_px"],l["planned_usd"],l["rejected"],sep="\t",file=w)
print(len(d["rows"]),"rows, no lot",miss,"sum",sum(r[4] for r in d["rows"]),[k for k in d if k!="rows"])
from collections import Counter
print(Counter((r[12],r[13],r[11] is not None) for r in d["rows"]))
print(sum(r[4] for r in d["rows"] if r[1]<1785542400000), sum(r[4] for r in d["rows"] if r[1]>=1785542400000), sum(r[9] for r in d["rows"]))
