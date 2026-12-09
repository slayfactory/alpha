#!/usr/bin/env python3
"""TK-975 V1 / V3 / V2 tables → markdown.   python3 vrender.py <v1.json> <v2.json> > out.md"""
import json
import sys


def f(x, k=1):
    if x is None:
        return "–"
    return f"{x:,.{k}f}".replace(",", " ").replace(".", ",")


def sd(s):
    """stat dict of v1 → row cells."""
    if not s or not s.get("n"):
        return "0 | – | – | – | – | – | – | –"
    return (f"{s['n']} | {f(100 * s['win'], 0)} % | {f(s['avg_win'])} | {f(s['avg_loss'])} | {s['stop_n']} · {f(s['stop_usd'], 0)} | "
            f"{s['small_n']} · {f(s['small_usd'], 0)} | {f(s['rr'], 2)} | {f(s['per'], 2)}")


def v1(r):
    a = r["v1a_v3"]
    print(f"### V1 (a) — aged-extreme tag on P-42 base trades (n {a['n']}, no level {a['no_level']}; 5-min speed terciles {f(a['speed_terciles_bps'][0])} / {f(a['speed_terciles_bps'][1])} bps)\n")
    H = "| tag | set | period | n | win | avg win $ | avg loss $ | stops n · $ | small losses n · $ | R:R | $ / trade |\n|---|---|---|---|---|---|---|---|---|---|---|"
    print(H)
    for tg, o in a["tags"].items():
        for per in ("all", "2025", "2026", "p42_window_25.09-24.11"):
            for s in ("tagged", "untagged"):
                print(f"| {tg} | {s} | {per} | {sd(o[per][s])} |")
    print()
    for tg, o in a["tags"].items():
        ci = o["all"]["d_per_trade_ci"]
        print(f"- {tg} Δ $/trade tagged − untagged, day bootstrap 95 %: all [{f(ci[0], 2)}; {f(ci[1], 2)}]"
              + "".join(f", {y} [{f(o[y]['d_per_trade_ci'][0], 2)}; {f(o[y]['d_per_trade_ci'][1], 2)}]" for y in ("2025", "2026") if o[y]["d_per_trade_ci"])
              + f"; runs tagged {o['tagged_runs']} untagged {o['untagged_runs']}")
    print()
    for tg, o in a["tags"].items():
        print(f"\n{tg} by month (tagged | untagged): n · win · $/trade · stops n·$ · small n·$\n")
        print("| month | tagged n | win | $/tr | stops | small | untagged n | win | $/tr | stops | small |\n|---|---|---|---|---|---|---|---|---|---|---|")
        for m, x in o["by_month"].items():
            c = []
            for s in ("tagged", "untagged"):
                y = x[s]
                c.append(f"{y['n']} | {f(100 * y['win'], 0)} % | {f(y['per'], 2)} | {y['stop_n']} · {f(y['stop_usd'], 0)} | {y['small_n']} · {f(y['small_usd'], 0)}"
                         if y.get("n") else "0 | – | – | – | –")
            print(f"| {m} | {' | '.join(c)} |")
        print(f"\n{tg} by 5-min speed tercile (0 slow … 2 fast):\n")
        print(H.replace("| period |", "| tercile |"))
        for k, x in o["by_speed"].items():
            for s in ("tagged", "untagged"):
                print(f"| {tg} | {s} | {k} | {sd(x[s])} |")
    print("\n### V3 — hard stop (2,5 %) within ± 10 bps of an aged high at entry vs the rest\n")
    print("| tag | set | year | n | stop rate | stops n · $ | $ / trade |\n|---|---|---|---|---|---|---|")
    for tg, o in a["v3"].items():
        for y, x in [("all", dict(stop_behind_aged=o["stop_behind_aged"], rest=o["rest"]))] + list(o["by_year"].items()):
            for s in ("stop_behind_aged", "rest"):
                z = x[s]
                if not z.get("n"):
                    print(f"| {tg} | {s} | {y} | 0 | – | – | – |")
                    continue
                print(f"| {tg} | {s} | {y} | {z['n']} | {f(100 * z['stop_n'] / z['n'], 1)} % | {z['stop_n']} · {f(z['stop_usd'], 0)} | {f(z['per'], 2)} |")
    print("\n### V1 (b) — tag on detector-level touches (tick era, top-50, E5, take o 0, no stop, τ 300; bps per trade)\n")
    b = r["v1b"]
    print("| Z | tag | n | reach | gross | **VIP 3** | VIP 0 | F3 |\n|---|---|---|---|---|---|---|---|")
    for k in sorted(b):
        z, tg, mo = k.split("|")
        if mo == "all":
            x = b[k]
            print(f"| {z} | {tg} | {x['n']} | {f(100 * x['reach'], 0)} % | {f(x['gross'], 2)} | **{f(x['gross'] - 3.5 - (x['reach'] * 1.4 + (1 - x['reach']) * 3.5), 2)}** | {f(x['gross'] - 5.5 - (x['reach'] * 2.0 + (1 - x['reach']) * 5.5), 2)} | {f(x['F3'], 2)} |")
    print("\nZ10 by month, gross bps (n): none / T24 / T168\n")
    mos = sorted({k.split("|")[2] for k in b if k.split("|")[2] != "all"})
    print("| month | none | T24 | T168 |\n|---|---|---|---|")
    for m in mos:
        c = []
        for tg in ("none", "T24", "T168"):
            x = b.get(f"Z10|{tg}|{m}")
            c.append(f"{f(x['gross'], 1)} ({x['n']})" if x else "–")
        print(f"| {m} | {' | '.join(c)} |")


def st_row(name, s):
    name = name.replace("|", " · ")
    if not s:
        return f"| {name} | 0 | " + " | ".join(["–"] * 14) + " |"
    return (f"| {name} | {s['n']} | {f(s['gross'], 2)} | **{f(s['net_VIP3'], 2)}** | {f(s['net_VIP0'], 2)} | {f(s['net_VIP5'], 2)} | {f(s['net_F3'], 2)} | "
            f"{f(100 * s['win'], 0)} % | {f(s['rr'], 2)} | {s['stop_n']} · {f(s['stop_usd'], 0)} | {s['small_n']} · {f(s['small_usd'], 0)} | "
            f"{s['max_days_to_high']} | {s['max_losses_row']} / {s['max_stops_row']} | {f(s['sharpe_daily'], 2)} | {s['months_pos']} / {s['months_n']} |")


def v2(r):
    print("\n### V2 — slow approach, E5 entry at Z 10, take beyond the level (bps per trade; $ at 500 $ per trade)\n")
    print("| line · universe · pick→read · cell (o / S / τ) | n | gross | **VIP 3** | VIP 0 | VIP 5 | F3 | win | R:R | stops n · $ | small losses n · $ | max days to high | max losses / stops in a row | Sharpe (daily) | months + |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for key, o in r["lines"].items():
        for pr, p in o["picks"].items():
            c = p["cell"]
            nb = ", ".join(f(x, 2) for x in p["neighbours_read_net"])
            print(st_row(f"{key} {pr} o{c['o']} S{c['S'] or '–'} τ{c['tau']} (pick VIP 3 {f(p['pick_net'], 2)}; nb {nb})", p["read"]))
    fk = next(k for k in next(iter(r["lines"].values())) if k.startswith("fixed_"))
    print(f"\nPositive cells at VIP 3 (of {len(r['cells'])}) per era, and the whole-period stats of the fixed cell {fk}:\n")
    print("| line · universe | n A | + A | n B | + B |\n|---|---|---|---|---|")
    for key, o in r["lines"].items():
        print(f"| {key.replace('|', ' · ')} | {o['n_A']} | {o['pos_A']} | {o['n_B']} | {o['pos_B']} |")
    print(f"\n| {fk} | n | gross | **VIP 3** | VIP 0 | VIP 5 | F3 | win | R:R | stops n · $ | small losses n · $ | max days to high | runs L / S | Sharpe | months + |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for key, o in r["lines"].items():
        print(st_row(key, o[fk]))
    print("\nGross bps by cell, whole period (o / S / τ):\n")
    keys = list(r["lines"])
    cells = list(r["lines"][keys[0]]["gross_by_cell_all"])
    print("| cell | " + " | ".join(k.replace("|", " · ") for k in keys) + " |\n|" + "---|" * (len(keys) + 1))
    for c in cells:
        print(f"| {c} | " + " | ".join(f(r["lines"][k]["gross_by_cell_all"][c], 1) for k in keys) + " |")


def v2_month(r, key, pr):
    p = r["lines"][key]["picks"][pr]["whole"]
    print(f"\n{key.replace('|', ' · ')} cell of {pr} — whole period by month (bps per trade; $ at 500 $):\n")
    print("| month | n | win | gross | **VIP 3** | VIP 0 | Σ % VIP 3 | stops n · $ | small losses n · $ |\n|---|---|---|---|---|---|---|---|---|")
    for m, x in p["months"].items():
        print(f"| {m} | {x['n']} | {f(100 * x['win'], 0)} % | {f(x['gross'], 1)} | **{f(x['net_head'], 1)}** | {f(x['net_VIP0'], 1)} | {f(x['pct'], 1)} | "
              f"{x['stop_n']} · {f(x['stop_usd'], 0)} | {x['small_n']} · {f(x['small_usd'], 0)} |")


if __name__ == "__main__":
    if sys.argv[1] != "-":
        v1(json.load(open(sys.argv[1])))
    r2 = json.load(open(sys.argv[2]))
    v2(r2)
    for a in sys.argv[3:]:
        k, pr = a.split("@")
        v2_month(r2, k, pr)
