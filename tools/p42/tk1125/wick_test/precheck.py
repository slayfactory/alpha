#!/usr/bin/env python3
"""TK-1125 wick page pre-check: the trades the PAGE shows for some episodes (result.json of page_check.js) against casebook-fills.csv, to the cent (stdlib only).
usage: python precheck.py <result.json> <casebook-fills.csv>"""
import csv
import datetime as dt
import json
import sys

KIND = {"maker at the target": "лимит на цели", "taker at arming": "тейкер: цель уже пройдена", "time-out taker": "тейкер: тайм-аут"}


def close(a, b):
    """the page shows the price as 10 significant digits; the csv holds float noise (0.018435999999999998)"""
    return abs(float(a) - float(b)) <= 1e-12 * max(abs(float(a)), 1e-12)


def main(res_path, csv_path):
    res = json.load(open(res_path, encoding="utf-8"))
    rows = list(csv.DictReader(open(csv_path, encoding="utf-8")))
    by_ep = {}
    for r in rows:
        by_ep.setdefault((r["coin"], r["episode_start"]), []).append(r)
    bad = n = 0
    for e in res["eps"]:
        coin = e["title"].split(" · ")[0]
        start = dt.datetime.strptime(e["title"].split("с ")[1], "%d.%m.%Y %H:%M:%S").strftime("%d.%m.%Y %H:%M:%S")
        ref = by_ep[(coin, start)]
        assert len(ref) == len(e["table"]), (coin, start, len(ref), len(e["table"]))
        used = set()
        for cells in e["table"]:
            ent, side, rung, pin, pct, ext, pout, kind, usd = cells[:9]
            k = None
            for i, r in enumerate(ref):
                if i in used:
                    continue
                ms = int(float(r["t_in_ms"])) % 1000
                if r["fill_time"][:5] == ent[:5] and r["fill_time"][11:] == ent[6:14] and ms == int(ent[15:18]) and int(r["rung"]) == int(rung):
                    k = i
                    break
            n += 1
            if k is None:
                bad += 1
                print("NO MATCH", coin, cells)
                continue
            used.add(k)
            r = ref[k]
            ok = [("price_in", close(r["price_in"], pin)), ("price_out", close(r["price_out"], pout)),
                  ("usd", abs(round(float(r["usd"]), 2) - float(usd.replace("−", "-").replace("+", ""))) < 1e-9), ("exit_time", r["exit_time"][11:19] == ext[6:14] and r["exit_time"][:5] == ext[:5] and int(float(r["t_out_ms"])) % 1000 == int(ext[15:18])),
                  ("side", (r["side"] == "buy") == (side == "покупка")), ("kind", KIND.get(r["exit_kind"], r["exit_kind"]) == kind)]
            for name, v in ok:
                if not v:
                    bad += 1
                    print("DIFF", coin, name, r["fill_time"], cells[:9], {x: r[x] for x in ("price_in", "price_out", "usd", "exit_time", "exit_kind")})
    print(f"checked {n} rows of {len(res['eps'])} episodes (ids {[e['id'] for e in res['eps']]}): {bad} differences")
    return bad


def index_vs_csv(index_path, csv_path):
    """Every trade of the layer index (what the page shows) against the csv: time to the ms, both prices, $ to the full digits, exit kind, side, rung."""
    ix = json.load(open(index_path, encoding="utf-8"))
    cols = ix["fill_cols"]
    ref = {}
    for r in csv.DictReader(open(csv_path, encoding="utf-8")):
        ref[(r["coin"], int(float(r["t_in_ms"])), int(r["rung"]), 1 if r["side"] == "buy" else -1)] = r
    bad = n = 0
    for row in ix["fills"]:
        f = dict(zip(cols, row))
        coin = ix["coins"][ix["eps"][f["ep"]][0]]
        r = ref.get((coin, f["t_in"], f["rung"], f["side"]))
        n += 1
        if r is None:
            bad += 1
            print("NO MATCH", coin, f)
            continue
        ok = close(r["price_in"], f["p_in"]) and close(r["price_out"], f["p_out"]) and float(r["usd"]) == f["usd"] and int(float(r["t_out_ms"])) == f["t_out"] and ix["kinds"][f["kind"]] == r["exit_kind"]
        if not ok:
            bad += 1
            print("DIFF", coin, f, r)
    print(f"index {index_path}: {n} trades against the csv, {bad} differences; csv rows in the months not matched: {len(ref) - n if len(ref) >= n else 0} (the csv holds more months)")
    return bad


if __name__ == "__main__":
    if sys.argv[1] == "--index":
        sys.exit(1 if index_vs_csv(sys.argv[2], sys.argv[3]) else 0)
    sys.exit(1 if main(sys.argv[1], sys.argv[2]) else 0)
