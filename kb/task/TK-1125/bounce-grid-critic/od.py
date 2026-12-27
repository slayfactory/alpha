# October - 18 December, stored lots of PS-1515 (usual clock): live 1504 and the limits 0.1 / 0.3 / 0.5 % short (1731 - 1733). No tape, no engine
import sys; sys.path.insert(0, sys.argv[1])
from lib import *
import pickle
S = "../../short/run"; lots = load(SEEN, S, "../../short/walk.tsv", {1504, 1731, 1732, 1733}, 1504)
orders = {}
for g in GRIDS:
    for r in table(f"/data/tk1125/short/run/p{g}/blow-orders.tsv"):
        if r["cell"] in ("1504", "1731"): orders[(int(r["cell"]), int(r["phase"]), r["coin"], int(r["sd"]), int(r["t_blow_ms"]))] = r
pickle.dump((lots, orders), open(sys.argv[1] + "/od.pkl", "wb"))
key = lambda l: (l["g"], l["coin"], l["sd"], l["tb"])
C = {c: [l for l in lots if l["cell"] == c] for c in (1504, 1731, 1732, 1733)}
for c, v in C.items():
    for f in (1, 0): b = grant([l for l in v if l["fine"] or not f]); print(c, "fine" if f else "every", round(s(b), 1), "$ fall", round(fall(b), 1), "lots", len(b) / 4, "L", round(s([l for l in b if l["sd"] > 0])), "S", round(s([l for l in b if l["sd"] < 0])))
live = {key(l): l for l in C[1504]}
def cls(l):  # a new lot of the nearer limit: what the price did against live's order
    o = orders.get((1504,) + key(l))
    if key(l) in live: return "shared"
    if not o or o["gone"] == "not sent": return "live sent nothing"
    ext = float(o["price"]); need = l["sd"] * (ext - l["p_in"]) / l["p_in"] * 1e4; half = l["tk"] / l["p_in"] * 5e3; l["ltouch"] = -need
    if abs(ext - l["p_in"]) < l["tk"] / 2: return "same price"
    if l["mae"] < need - half: return "went beyond after live's order was gone"
    if l["mae"] <= need + half: return "touch"
    return "between, near out before live's order ended" if l["t_out"] < int(o["t_gone_ms"]) else "between"
for f in (1, 0):
    N = [l for l in C[1731] if l["fine"] or not f]; L = [l for l in C[1504] if l["fine"] or not f]; gn, gl = grant(N), grant(L); print("\n== 0.1 short,", "fine" if f else "every", "D", round(s(gn) - s(gl), 1))
    t = collections.defaultdict(list); [t[cls(l)].append(l) for l in gn]; kn = {key(l) for l in gn}; kl = {key(l): l for l in gl}
    for k, v in sorted(t.items()):
        print(f"  {k:46} n {len(v)/4:6.1f} $ {s(v):7.1f} R {s(v)*4/len(v)/5:+.2f} L/S {s([l for l in v if l['sd']>0]):.0f}/{s([l for l in v if l['sd']<0]):.0f} | filled within 1/4/8 ms of arrival: {[round(s([l for l in v if l['t_in']-l['to']<=x]),1) for x in (1,4,8)]} n {[sum(l['t_in']-l['to']<=x for l in v)/4 for x in (1,4,8)]} | after a refusal n {sum(l['rej']>0 for l in v)/4} $ {s([l for l in v if l['rej']>0]):.1f}")
    lost = [l for l in gl if key(l) not in kn]; sh = [l for l in gl if key(l) in kn]; print("  live's $ on the shared", round(s(sh), 1), "lost", len(lost) / 4, round(s(lost), 1))
    to = [l for l in N if cls(l) == "touch"]
    def as_live(l): m = dict(l); m["usd"] = l["usd"] + l["size"] * l["ltouch"] * 1e-4; return m
    al = grant(L + [as_live(l) for l in to]); rnd = random.Random(1); hv = []
    sk = sorted({(l["coin"], l["sd"], l["tb"]) for l in to})
    for _ in range(200): on = {k for k in sk if rnd.random() < .5}; hv.append(s(grant(L + [as_live(l) for l in to if (l["coin"], l["sd"], l["tb"]) in on])))
    print(f"  a touch fills live: never D {s(gn)-s(gl):.0f}, half {s(gn)-sum(hv)/200:.0f}, always {s(gn)-s(al):.0f} (live then {s(al):.0f} $ fall {fall(al):.0f})")
    for x in (0, 1, 4, 8, 20, 50):
        a, b = ([l for l in q if l["t_in"] - l["to"] > x or x == 0] for q in (N, L)); a, b = grant(a), grant(b); print(f"  fills in the first {x} ms after the arrival gone from both: near {s(a):.0f}/{fall(a):.0f}, live {s(b):.0f}/{fall(b):.0f}, D {s(a)-s(b):+.0f}")
    n0 = [l for l in N if l["rej"] == 0]; l0 = [l for l in L if l["rej"] == 0]; print("  no second send after a refusal: near", round(s(grant(n0))), "live", round(s(grant(l0))), "D", round(s(grant(n0)) - s(grant(l0))))
    for c in (1504, 1731):
        o = [r for k, r in orders.items() if k[0] == c and r["gone"] != "not sent" and r["coin"] != "LYNUSDT"]; print("  ", c, "every contract, sends refused a grid", sum(int(r["rejected"]) for r in o) / 4, "orders with one", sum(int(r["rejected"]) > 0 for r in o) / 4, "of", len(o) / 4)
