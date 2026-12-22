# TK-1125 pause run: loss at the stop, all losers, split by the first -1 % touch. Small side table; the mains come from book read.
import csv, collections
N={l.split("\t")[0]:l.split("\t")[1] for l in open("/data/tk1125/pause/cells-read.tsv").read().split("\n")[1:] if l}
G=["0","250","500","750"]
# first -1 % touch: exit trigger of cell 167 / a1-p0 (how 4): t_out-100 ms
tc={}; 
D=collections.defaultdict(dict)
for r in csv.DictReader(open("/data/tk1125/pause/walk.tsv"),delimiter="\t"):
    if r["coin"]=="LYNUSDT": continue
    n=N[r["cell"]]; k=(r["file"],r["phase"],r["coin"],r["sd"],r["t_in_ms"],r["p_in"])
    D[n][k]=r
def grp(k):
    r=D["a1-p0"].get(k)
    if r is None or r["how"]=="21": return "x"
    if r["how"]!="4": return "never"
    t=int(r["t_out_ms"])-int(r["t_in_ms"])-100
    return "<50ms" if t<50 else "<1s" if t<1000 else "<3s" if t<3000 else ">3s"
g={k:grp(k) for k in set().union(*[set(d) for d in D.values()])}
c=collections.Counter((k[3],v) for k,v in g.items()); print({a:b/4 for a,b in sorted(c.items())})
def pct(v,q): v=sorted(v); return v[min(len(v)-1,int(q*len(v)))] if v else float("nan")
print("name side | stopped n mean p95 worst % | losers mean | usd | per 5$ size f usd | by touch group usd")
for n in D:
    for sd,s in (("1","L"),("-1","S")):
        X=[(k,r) for k,r in D[n].items() if k[3]==sd and not (r["how"]=="21" and abs(float(r["net_bps"]))<0.01)]
        nb=lambda r: float(r["real_net_bps"] or r["net_bps"])
        ud=lambda r: float(r["solo_real_usd"] or r["real_net_usd"] or r["net_usd"])
        st=[-nb(r)/100 for k,r in X if r["how"]=="4"]
        ls=[-nb(r)/100 for k,r in X if nb(r)<0]
        by=collections.defaultdict(float)
        for k,r in X: by[g[k]]+=ud(r)/4
        tot=sum(by.values()); m=sum(st)/len(st) if st else float("nan")
        f=min(1,1/m) if st else 1
        print(n[:10],s,"| %.0f %.2f %.2f %.1f | %.2f | %.0f | %.2f %.0f |"%(len(st)/4,m,pct(st,.95),max(st) if st else 0,sum(ls)/len(ls),tot,f,tot*f)," ".join("%s %.0f"%(a,by[a]) for a in ("never","<50ms","<1s","<3s",">3s","x")))
