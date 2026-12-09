#!/usr/bin/env python3
"""TK-955: classify the old-window mismatches of validate955 old (win-old-*.csv) -> stdout."""
import sys, csv, glob, json, collections, numpy as np
sys.path[:0]=["/data/tk955/code/tk930","/data/tk955/code/tk955"]
import validate955 as V
M={}
for l in open("/data/tk955/win/meta.jsonl"):
    m=json.loads(l); M[(m["sym"],int(m["anchor"]))]=m
roots={"tk930":"/data/tk930/run","tk943":"/data/tk943/win"}
tot=collections.Counter(); cls=collections.Counter()
for f in sorted(glob.glob("/data/tk955/win-old-*.csv")):
    for r in csv.DictReader(open(f)):
        tot[(r["kind"], r["result"])]+=1
        if r["result"]!="mismatch": continue
        m=M[(r["sym"],int(r["anchor"]))]; t=int(r["t"]); w0=int(m["w0"])
        sp=[(w0+a, w0+b) for a,b in m["cov"].get("unverified_spans_rel_w0",[])]
        unv=any(a<=x<=b for a,b in sp for x in (t-60000,t,t+60000))
        p=f"{roots[r['kind']]}/w/{r['sym']}-{r['t']}.npz"
        z=dict(np.load(p)) if glob.glob(p) else None
        oc=None
        if z is not None:
            rep=V.OldReplay(z); oc=0
            for T in range(t-60000,t+60001,1000):
                b,a=rep.apply(T)
                oc+= bool(b and a and max(b)>=min(a))
        c="old book crossed (phantom levels after a break kept by the old replay)" if oc else ("new window unverified (book restarted after a break)" if unv else "other")
        cls[c]+=1
        print(r["kind"], r["sym"], r["anchor"], "t", r["t"], "| best_diff", r["best_diff"], "missing", r["missing_in_new"], "extra", r["extra_in_new"], "| old crossed seconds", oc, "| new unverified", unv, "| new status", m["status"], "->", c)
print("TOTAL", dict(tot)); print("CLASSES", dict(cls))
