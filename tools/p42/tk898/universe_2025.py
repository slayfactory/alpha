import collections, datetime as D, json
F="/data/tk898/list/files.tsv"
tradfi=set(open("/data/p42-tk695/tradfi.txt").read().split())
agg=collections.defaultdict(dict); kl=collections.defaultdict(dict)
for l in open(F):
    k,s,p,z,e=l.rstrip("\n").split("\t")
    if k=="aggTrades": agg[s][p]=int(z)
    elif k=="klines1m": kl[s][p]=int(z)
d0,d1="2024-12-12","2025-12-11"   # download window (warm-up .. day before m01 T0)
W0,W1="2025-01-01","2025-12-31"
print("tradfi among 2025 agg coins:", sorted(s for s in agg if s in tradfi and any(W0<=d<=W1 for d in agg[s])))
crypto=[s for s in agg if s not in tradfi]
def inw(d,a,b): return a<=d<=b
# 2025 crypto universe by rule TK-621 (aggTrades >=1 day in 2025)
u=[s for s in crypto if any(inw(d,W0,W1) for d in agg[s])]
print("crypto contracts with aggTrades in 2025:", len(u), "of all", len(agg))
first={s:min(d for d in agg[s] if d>="2024-12-01") for s in u}; last={s:max(agg[s]) for s in u}
new=[s for s in u if first[s]>W0]; print("listed during 2025 (first day > 01.01):", len(new))
print("on 2024-12-12 (warm-up start) alive:", sum(1 for s in u if first[s]<=d0))
dl=[s for s in u if last[s]<"2025-12-31"]; print("last aggTrades day < 31.12.2025 (delisted/stopped):", len(dl), "within 2025-12-11 end:",sum(1 for s in u if last[s]<d1))
print("last-day examples", sorted((last[s],s) for s in dl)[:8], sorted((last[s],s) for s in dl)[-5:])
# holes inside life
holes=0; hs=[]
for s in u:
    a=D.date.fromisoformat(first[s]); b=D.date.fromisoformat(min(last[s],W1))
    have={d for d in agg[s] if first[s]<=d<=W1}
    n=(b-a).days+1
    if len(have)<n:
        miss=[(a+D.timedelta(i)).isoformat() for i in range(n) if (a+D.timedelta(i)).isoformat() not in have]
        holes+=len(miss); hs.append((s,len(miss),miss[:3]))
print("missing agg days inside life:", holes, "coins", len(hs), sorted(hs,key=lambda x:-x[1])[:6])
# download window sums (crypto only)
a=sum(z for s in u for d,z in agg[s].items() if inw(d,d0,d1)); n=sum(1 for s in u for d in agg[s] if inw(d,d0,d1))
k=sum(z for s in u for d,z in kl[s].items() if inw(d,d0,d1)); kn=sum(1 for s in u for d in kl[s] if inw(d,d0,d1))
print(f"download window {d0}..{d1} crypto: agg files {n} GB {a/1e9:.2f}; klines files {kn} GB {k/1e9:.2f}")
a2=sum(z for s in u for d,z in agg[s].items() if inw(d,W0,W1)); print(f"2025 calendar only agg GB {a2/1e9:.2f}")
# per coin-day average sizes
print("avg MB per agg coin-day", a/n/1e6, "klines KB", k/kn/1e3)
# universe size per month
for m in range(1,13):
    ms=f"2025-{m:02d}"; print(ms, "coins", len({s for s in u if any(d.startswith(ms) for d in agg[s])}), end=" | ")
print()
# top-10 coin days size / biggest file
big=sorted(((z,s,d) for s in u for d,z in agg[s].items() if inw(d,d0,d1)),reverse=True)[:3]; print("largest agg files", big)
# klines without agg days or vice versa within window
mm=sum(1 for s in u for d in agg[s] if inw(d,d0,d1) and d not in kl[s]); print("agg days w/o klines day", mm)
json.dump(sorted(u),open("/data/tk898/universe-2025.json","w"))
