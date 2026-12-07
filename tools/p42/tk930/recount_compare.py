"""TK-937: old (TK-930) vs new events-book.csv — per arrival-dependent table: outcome × class, old -> new (expected new), $ new."""
import collections, csv, sys
old = {(r["sym"], int(r["t"])): r for r in csv.DictReader(open(sys.argv[1]))}
new = {(r["sym"], int(r["t_win"])): r for r in csv.DictReader(open(sys.argv[2]))}
assert old.keys() == new.keys(), (len(old), len(new))
OUTS = ["win", "loss", "stop", "touch"]; NM = {"win": "win", "loss": "small minus", "stop": "stop", "touch": "held touch"}
T = [("arrival", ["yes", "no"]), ("cls_A", ["wall", "normal", "thin", "L > 1 % away"]), ("before", ["no wall", "stayed", "eaten", "pulled"]),
     ("at_arrival", ["no wall", "held", "eaten", "pulled", "no arrival"]), ("refill", ["not depleted", "refilled", "not refilled", "empty zone", "no arrival"]),
     ("cls_asks1_A", ["wall", "normal", "thin"]), ("askwall_A", ["ask wall", "none"]),
     ("cls_t60", ["wall", "normal", "thin", "L > 1 % away"]), ("cls_sig", ["wall", "normal", "thin", "L > 1 % away"]), ("cls_bids1_t", ["wall", "normal", "thin"])]
ch = collections.Counter(); moved_t = collections.Counter(); amove = collections.Counter()
for k in old:
    o, n = old[k], new[k]
    if int(n["t"]) != int(n["t_win"]): moved_t[n["out"]] += 1
    if o["A_rel_s"] != n["A_rel_s"] or int(n["t"]) != int(n["t_win"]): amove[n["out"]] += 1
    for key, _ in T:
        if o[key] != n[key]: ch[(key, n["out"])] += 1
print("event moment moved (touches):", dict(moved_t)); print("arrival moment moved (any):", dict(amove), sum(amove.values()))
print("changed cells per table:", {key: {NM[x]: ch[(key, x)] for x in OUTS if ch[(key, x)]} for key, _ in T})
def tab(rows, key, cols):
    d = [r for r in rows if r[key] not in ("no data", "")]
    nc = collections.Counter(r[key] for r in d); nd = collections.Counter(r["out"] for r in d)
    cnt = collections.Counter((r["out"], r[key]) for r in rows); usd = collections.defaultdict(float)
    for r in rows:
        if r["out"] != "touch": usd[(r["out"], r[key])] += float(r["pnl"])
    return cnt, nc, nd, usd, len(d), len(rows)
for key, cols in T:
    for lab, flt in (("all", lambda r: True), ("trades", lambda r: r["ev"] == "trade")):
        O = [r for r in old.values() if flt(r)]; N = [r for r in new.values() if flt(r)]
        a, b = tab(O, key, cols), tab(N, key, cols)
        if all(a[0][(x, c)] == b[0][(x, c)] for x in OUTS for c in cols + ["no data"]):
            print(f"\n### {key} · {lab}: unchanged"); continue
        print(f"\n### {key} · {lab}\n| outcome | " + " | ".join(cols) + " | no data |\n|---|" + "---|" * (len(cols) + 1))
        for x in OUTS:
            cells = []
            for c in cols:
                e = b[2][x] * b[1][c] / b[4] if b[4] else 0
                m = f" · {a[3][(x, c)]:+.0f} → {b[3][(x, c)]:+.0f} $" if x != "touch" and (a[0][(x, c)] or b[0][(x, c)]) else ""
                cells.append(f"{a[0][(x, c)]} → **{b[0][(x, c)]}** ({e:.1f}){m}")
            if b[2][x] or a[2][x]:
                print(f"| {NM[x]} | " + " | ".join(cells) + f" | {a[0][(x, 'no data')]} → {b[0][(x, 'no data')]} |")
