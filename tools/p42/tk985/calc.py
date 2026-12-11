"""TK-985 thought-experiment calculator (PS-1335 item 1): «remove vessel X entirely / by k %» → the budget it frees and how far the other vessels may move
before the month % falls to a target. Basis: whole deposit, L1, first-come, simple month % (exact: month % = Σ over classes of n_class × signed avg).

  PYTHONUTF8=1 python tools/p42/tk985/calc.py data/tk985/calc.md data/tk985/calc.json
  as a function:  budget(v, remove="stops", k=1.0, target=5.0) with v = vessels(line, year)
"""
import json
import sys

sys.path.insert(0, "tools/p42/tk985")
import lib as L  # noqa: E402

TARGETS = (3.0, 4.0, 5.0, 7.0)


def vessels(rows, y):
    """per month: n and avg size (% of deposit, absolute) of wins / small losses / stops; month % simple."""
    Y = L.Year(rows, y)
    nm = len(Y.mos)
    x = Y.x * 100
    v = dict(months=nm)
    for k, c in (("w", 0), ("sm", 1), ("st", 2)):
        s = x[Y.c == c]
        v["n_" + k] = len(s) / nm
        v["a_" + k] = abs(s.mean()) if len(s) else 0.0
    v["month"] = x.sum() / nm
    return v


def budget(v, remove="stops", k=1.0, target=5.0):
    """remove k × (the class) at zero P&L → ceiling; then what each other vessel may give back before month % = target."""
    c = {"stops": "st", "small": "sm"}[remove]
    freed = k * v["n_" + c] * v["a_" + c]
    ceil = v["month"] + freed
    room = ceil - target
    out = dict(freed=freed, ceiling=ceil, room=room, reachable=room >= 0)
    if room < 0:
        return out
    out["extra_small"] = room / v["a_sm"]
    out["extra_stops"] = room / v["a_st"]
    out["wins_lost"] = room / v["a_w"]
    out["avg_win_smaller_pct"] = 100 * room / (v["n_w"] * v["a_w"])
    removed = k * v["n_" + c]
    if removed:
        out["per_removed"] = dict(small=out["extra_small"] / removed, wins=out["wins_lost"] / removed)
        out["ex_loss_allowed"] = room / removed     # average loss an ex-X trade may have if the count stays
    return out


def main():
    out_md, out_js = sys.argv[1], sys.argv[2]
    R = {}
    W = []
    o = W.append
    o("### Thought-experiment calculator — whole deposit, no leverage, simple month % (the arithmetic price, not a lever)\n")
    o("Now per month: wins n · avg %, small losses n · avg %, stops n · avg %, month %.\n")
    o("| line · year | wins | small losses | stops | month % |")
    o("|---|---|---|---|---|")
    V = {}
    for name, cell in L.LINES:
        rows = L.load(cell)
        for y in L.YEARS:
            v = vessels(rows, y)
            V[f"{name} {y}"] = v
            o(f"| {name} {y} | {L.u(v['n_w'])} · +{L.u(v['a_w'], 2)} | {L.u(v['n_sm'])} · −{L.u(v['a_sm'], 2)} | {L.u(v['n_st'])} · −{L.u(v['a_st'], 2)} | {L.f(v['month'])} |")
    for remove in ("stops", "small"):
        for k in (1.0, 0.5, 0.25):
            o(f"\n**Remove {int(k * 100)} % of the {'stops' if remove == 'stops' else 'small losses'} (at zero P&L)** — budget, then how far the others may move before the month falls to the target\n")
            o("| line · year | freed % / month | ceiling % / month | target | extra small losses / month (per removed) | extra stops / month | wins lost / month (per removed) | avg win smaller by | avg loss allowed per ex-trade (now) |")
            o("|---|---|---|---|---|---|---|---|---|")
            for key, v in V.items():
                for t in TARGETS:
                    b = budget(v, remove, k, t)
                    R[f"{key}|{remove}|{k}|{t}"] = b
                    now = v["a_st"] if remove == "stops" else v["a_sm"]
                    if not b["reachable"]:
                        o(f"| {key} | {L.f(b['freed'])} | {L.f(b['ceiling'])} | {L.u(t, 0)} % | not reachable | — | — | — | — |")
                        continue
                    pr = b.get("per_removed", {})
                    o(f"| {key} | {L.f(b['freed'])} | {L.f(b['ceiling'])} | {L.u(t, 0)} % | {L.u(b['extra_small'], 1)} ({L.u(pr.get('small', 0), 1)}) | {L.u(b['extra_stops'], 1)} | "
                      f"{L.u(b['wins_lost'], 1)} ({L.u(pr.get('wins', 0), 2)}) | {L.u(b['avg_win_smaller_pct'], 0)} % | {L.u(b.get('ex_loss_allowed', 0), 2)} % ({L.u(now, 2)} %) |")
    json.dump(dict(vessels=V, budgets=R), open(out_js, "w", encoding="utf-8"), indent=1, default=lambda z: z.item() if hasattr(z, "item") else str(z))
    open(out_md, "w", encoding="utf-8").write("\n".join(W) + "\n")


if __name__ == "__main__":
    main()
