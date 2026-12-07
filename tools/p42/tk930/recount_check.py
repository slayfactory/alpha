"""TK-937: checks of the recount — clean windows unchanged field by field, touch moments moved, pictures whose arrival marker moved (srv paths)."""
import csv, datetime as dt, os, numpy as np, collections
old = {(r["sym"], int(r["t"])): r for r in csv.DictReader(open("/data/tk930/out/events-book.csv"))}
new = {(r["sym"], int(r["t_win"])): r for r in csv.DictReader(open("/data/tk937/out/events-book.csv"))}
zero = set()
for k in new:
    z = np.load(f"/data/tk930/run/w/{k[0]}-{k[1]}.npz")
    if ((z["tr_px"] <= 0) | (z["tr_qty"] <= 0)).any(): zero.add(k)
diff = collections.Counter()
for k in new:
    if k in zero: continue
    for c in old[k]:
        if old[k][c] != new[k].get(c): diff[c] += 1
print("windows with zero rows", len(zero), "; clean windows with any changed field:", dict(diff))
cut = [float(r["win_cut_s"]) for r in new.values() if float(r["win_cut_s"]) != 0]
print("touch t moved:", len(cut), "earlier", sum(c < 0 for c in cut), "later", sum(c > 0 for c in cut), "abs p50/max", np.median(np.abs(cut)), max(np.abs(cut)))
# after-arrival 10 s / 30+30 s beyond the kept window end
n10 = sum(1 for r in new.values() if r["arrival"] == "yes" and int(r["t"]) + float(r["A_rel_s"]) * 1000 + 10_000 > int(r["t_win"]) + 60_000)
n10o = sum(1 for r in old.values() if r["arrival"] == "yes" and int(r["t"]) + float(r["A_rel_s"]) * 1000 + 10_000 > int(r["t"]) + 60_000)
print("arrival + 10 s beyond window end: old", n10o, "new", n10)
g = lambda t: (dt.datetime.fromtimestamp(t / 1000, dt.timezone.utc) + dt.timedelta(hours=4)).strftime("%Y%m%d-%H%M%S")
idx = {(k[0], g(k[1])): k for k in new}
for f in sorted(os.listdir("/data/tk930/out")):
    if not f.endswith(".png"): continue
    p = f[:-4].split("-"); sym, d = p[3], p[4] + "-" + p[5]
    k = idx[(sym, d)]; o, n = old[k], new[k]
    if o["A_rel_s"] != n["A_rel_s"] or n["win_cut_s"] not in ("0", "0.0"):
        print("MOVED", f, "A", o["A_rel_s"], "->", n["A_rel_s"], "t shift", n["win_cut_s"], o["arrival"], "->", n["arrival"], o["cls_A"], "->", n["cls_A"], o["before"], "->", n["before"], f"KEY {k[0]}:{k[1]}")
