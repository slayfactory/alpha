import csv, collections, datetime as dt
import numpy as np
R = "/data/tk875"
cand = list(csv.DictReader(open(R + "/cand.csv")))
tr = list(csv.DictReader(open(R + "/in/trades.csv")))
for r in tr:
    r["sig"] = int(r["sig_ms"]); r["ent"] = int(r["ent_ms"]); r["ext"] = int(r["ext_ms"]); r["usd"] = float(r["usd5"]); r["Lp"] = float(r["L"])
A1_HI = int(dt.datetime(2026, 7, 1, tzinfo=dt.timezone.utc).timestamp() * 1000)
F_LO = int(dt.datetime(2026, 11, 25, tzinfo=dt.timezone.utc).timestamp() * 1000)
half = lambda t: "A1" if t < A1_HI else ("A2" if t < F_LO else "F")
byc = collections.defaultdict(list)
for r in tr: byc[r["sym"]].append(r)
def open_at(t, excl=None):
    return [r for r in tr if r["ent"] <= t < r["ext"] and r["sym"] != excl]
cnt = collections.Counter(); cnth = collections.Counter()
for c in cand:
    c["t"] = int(c["sig_ms"]); c["lp"] = float(c["level_px"])
    if int(c["taken"]):
        c["why"] = "taken"
    else:
        t = c["t"]; s = c["sym"]
        inpos = [r for r in byc[s] if r["ent"] <= t < r["ext"]]
        prev_same_lvl = [r for r in byc[s] if r["sig"] < t and abs(r["Lp"] - c["lp"]) < 1e-9 * max(1, c["lp"]) * 1e3]
        if inpos: c["why"] = "coin in position"
        elif len(open_at(t)) >= 3: c["why"] = "portfolio full (3 open)"
        elif c["rej"]: c["why"] = "entry rejected: " + c["rej"]
        elif prev_same_lvl: c["why"] = "level already traded (no coin position)"
        else: c["why"] = "other"
    cnt[c["why"]] += 1; cnth[(half(c["t"]), c["why"])] += 1
print(cnt.most_common())
for h in ("A1", "A2", "F"): print(h, {k[1]: v for k, v in cnth.items() if k[0] == h})
# gap between consecutive candidate signals of same coin+level
ep = 0
bykey = collections.defaultdict(list)
for c in cand: bykey[(c["sym"], c["level"], c["w"])].append(c)
print("coin-level groups", len(bykey))
gaps = []
for k, v in bykey.items():
    v.sort(key=lambda x: x["t"])
    for a, b in zip(v, v[1:]): gaps.append((b["t"] - a["t"]) / 60000)
print("gap min between consecutive signals same coin-level: p10 %.1f p50 %.1f p90 %.1f max %.1f n %d" % (*np.percentile(gaps, [10, 50, 90]), max(gaps), len(gaps)))
print("not taken per why with distinct levels:")
nt = [c for c in cand if c["why"] != "taken"]
print(len(nt), "distinct coin-level groups among not-taken", len({(c["sym"], c["level"], c["w"]) for c in nt}))
print("groups with a taken trade", len({(c["sym"], c["level"], c["w"]) for c in cand if c["why"] == "taken"}))
print("not-taken groups with NO taken trade", len({(c["sym"], c["level"], c["w"]) for c in nt} - {(c["sym"], c["level"], c["w"]) for c in cand if c["why"] == "taken"}))
