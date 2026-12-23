"""TK-1125, exits tied to the risk: the comparisons of the gate run's tables (glue only; kb/task/TK-1125/risk-reward-keys.md).

usage (on srv): python3 risk_reward_gate.py <out dir of the gate run> <cells-gate.tsv> <stored two-set p0 fills.tsv>
"""
import csv
import sys
from collections import Counter, defaultdict

NETTED, MACD_PLUS, MACD_MINUS = "21", "30", "36"


def table(path):
    with open(path, newline="") as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


def main(out, cells_path, stored):
    ids = {r["name"]: r["cell"] for r in table(cells_path)}
    fills = defaultdict(list)
    for r in table(out + "/fills.tsv"):
        fills[r["cell"]].append(r)

    for c in ("4000", "4030", "4034"):
        old = [l for l in open(stored) if l.split("\t")[:2] == [c, "0"]]
        new = [l for l in open(out + "/fills.tsv") if l.split("\t")[:2] == [c, "0"]]
        diff = sum((Counter(old) - Counter(new)).values()) + sum((Counter(new) - Counter(old)).values())
        print("a cell=%s stored=%d new=%d differing_lines=%d" % (c, len(old), len(new), diff))

    key = lambda r: (r["coin"], r["sd"], r["rung"], r["t_in_ms"])
    val = lambda r: (r["t_out_ms"], r["p_out"], MACD_PLUS if r["how"] == MACD_MINUS else r["how"], r["net_bps"], r["net_usd"])

    netted_rows = []

    def pair(title, rx_name, own_name):
        rx = {key(r): r for r in fills[ids[rx_name]]}
        own = {key(r): r for r in fills[ids[own_name]]}
        both = [k for k in rx if k in own]
        netted = [k for k in both if own[k]["how"] == NETTED]
        if title.startswith("b "):
            netted_rows.extend("\t".join((title,) + k + (rx[k]["t_out_ms"], rx[k]["how"], rx[k]["net_usd"], own[k]["t_out_ms"], own[k]["net_usd"])) for k in netted)
        # a lot netting left alone but whose position holds a lot, netted in the own cell, that the `rx` cell still has open while this one lives: the average differs
        gone = defaultdict(list)
        for k in netted:
            gone[k[:2]].append(k)

        def shares_average(k):
            a = rx[k]
            return any(n != k and int(rx[n]["t_out_ms"]) > int(a["t_in_ms"]) and int(rx[n]["t_in_ms"]) < int(a["t_out_ms"]) for n in gone[k[:2]])

        other = [k for k in both if own[k]["how"] != NETTED and val(rx[k]) != val(own[k])]
        via = [k for k in other if shares_average(k)]
        left = [k for k in other if k not in via]
        how = Counter(rx[k]["how"] for k in both)
        print("%s rx=%d own=%d paired=%d only_rx=%d only_own=%d equal=%d netted=%d differ_by_netted_average=%d unexplained=%d rx_ends=%s"
              % (title, len(rx), len(own), len(both), len(rx) - len(both), len(own) - len(both),
                 sum(1 for k in both if val(rx[k]) == val(own[k])), len(netted), len(via), len(left), dict(sorted(how.items()))))
        for k in left[:5]:
            print("   unexplained", k, "rx", val(rx[k]), "own", val(own[k]))

    netted_rows.append("pair\tcoin\tsd\trung\tt_in_ms\trx_t_out_ms\trx_how\trx_net_usd\town_t_out_ms\town_net_usd")
    for e in ("blow", "site"):
        for tag in ("6/52/21-s5", "12/104/42-s1", "6/52/21-s0.5"):
            pair("b %s %s" % (e, tag), "%s-b-%s-rx" % (e, tag), "%s-b-%s-own" % (e, tag))
        pair("c %s target-out-of-reach" % e, e + "-c-rr", e + "-c-own")

    with open(out + "/gate-netted.tsv", "w", newline="") as f:
        f.write("\n".join(netted_rows) + "\n")

    lots = defaultdict(list)
    for r in table(out + "/rr-lots.tsv"):
        lots[r["cell"]].append(r)
    for e in ("blow", "site"):
        s, b = "%s-p-s2-s1-w0-n0-p0" % e, "%s-p-b2-s1" % e
        if s not in ids or b not in ids:
            continue
        s, b = lots[ids[s]], lots[ids[b]]
        k = lambda r: (r["phase"], r["coin"], r["sd"], r["t_in_ms"])
        ks, kb = {k(r) for r in s}, {k(r) for r in b}
        print("pair s/b %s s=%d b=%d both=%d" % (e, len(ks), len(kb), len(ks & kb)))
        for name, mine, theirs in (("s", s, b), ("b", b, s)):
            only = [r for r in mine if k(r) not in (kb if name == "s" else ks)]
            why = Counter()
            for r in only:
                t = int(r["t_in_ms"])
                open_then = [x for x in theirs if x["coin"] == r["coin"] and int(x["t_in_ms"]) < t < int(x["t_out_ms"])]
                if any(x["sd"] == r["sd"] for x in open_then):
                    why["other form still holds a lot of this coin and side"] += 1
                elif open_then:
                    why["other form holds the opposite side of this coin"] += 1
                else:
                    before = [x for x in theirs if x["coin"] == r["coin"] and x["sd"] == r["sd"] and x["job"] == r["job"] and int(x["t_in_ms"]) < t]
                    why["other form is flat, its last lot of this coin and side ended by " + (max(before, key=lambda x: int(x["t_in_ms"]))["end"] if before else "nothing")] += 1
            print("   only_%s=%d %s" % (name, len(only), dict(why)))

    cells = table(out + "/rr-cells.tsv")
    for name in [n for n in ids if "-q-" in n]:
        p = name.replace("-q-", "-p-")
        strip = lambda r: tuple(v for f, v in r.items() if f not in ("cell", "account"))
        rows = lambda c, acc: {(r["account"].replace("_2q", ""), r["side"], r["month"]): strip(r) for r in cells if r["cell"] == ids[c] and r["account"].endswith("_2q") == acc}
        real, made = rows(name, False), rows(p, True)
        bad = [k for k in real if real[k] != made.get(k)]
        msg = ""
        if bad:
            a, m = real[bad[0]], made.get(bad[0])
            head = [f for f in cells[0] if f not in ("cell", "account")]
            msg = " first %s: %s" % (bad[0], [(f, x, y) for f, x, y in zip(head, a, m or ()) if x != y][:6])
        print("q %s rows=%d differing_from_2q_rows=%d%s" % (name, len(real), len(bad), msg))

    pos = table(out + "/rr-positions.tsv")
    bad = 0
    for r in pos:
        m1, m05 = r["t_m1_ms"], r["t_m05_ms"]
        bad += (r["end"] == "stop" and r["lots"] == "1" and not m1) or bool(m1 and (not m05 or int(m05) > int(m1)))
    seen = {f: sum(1 for r in pos if r[f]) for f in ("t_m1_ms", "t_m05_ms", "t_back0_ms", "t_p05_ms", "t_p1_ms", "t_p2_ms", "t_p3_ms")}
    print("touch positions=%d stop_without_m1_or_disorder=%d seen=%s" % (len(pos), bad, seen))
    for n in [n for n in ids if n.startswith("base-")]:
        print(n, "lots", len(fills[ids[n]]), "net_usd", round(sum(float(r["net_usd"]) for r in fills[ids[n]]), 2))

    replay(fills, ids)

    # the three main cells: size and planned loss at the 1 % stop, targets split by the volume cap
    parts = {(r["cell"], r["job"], r["coin"], r["pos"], r["lot"]): int(r["parts"]) for r in table(out + "/fills-cap.tsv")}
    for n in ("blow-p-s2-s1-w0-n0-p0", "blow-p-b2-s1", "blow-p-t-s1-k2-q1", "site-p-t-s1-k2-q1"):
        sizes = sorted(float(r["size_usd"]) for r in lots[ids[n]])
        top, mid = sizes[-1], sizes[len(sizes) // 2]
        whole = sum(1 for x in sizes if x > top - 0.01)
        targets = [r for r in fills[ids[n]] if r["how"] in ("34", "35")]
        split = [r for r in fills[ids[n]] if parts.get((r["cell"], r["job"], r["coin"], r["pos"], r["lot"]), 0) > 0]
        print("main %s lots=%d size_median=%.2f size_max=%.2f at_max=%d planned_loss_at_max=%.4f target_exits=%d split_by_cap=%d split_then_ended=%s"
              % (n, len(sizes), mid, top, whole, top * (0.01 + 0.00049), len(targets), len(split), dict(Counter(r["how"] for r in split))))


def replay(fills, ids):
    """Lots of the base rows 102 / 104 (and 17) against the critic's stored replay (b4, bounce 2 %, 50 ms; grid 0 = bar offset 125 ms):
    one trade by coin, side and fill; matched = within 100 ms at the same price."""
    import pandas as pd
    d = pd.concat([pd.read_pickle("/data/tk1125/critic-blow/rp-%d.pkl" % k) for k in range(3)])
    q = d[(d.nm == "b4") & (d.Z == 0.02) & (d.fl == 50) & (d.cl == 0) & (d.off == 125) & (d.ex != "none") & (d.coin != "LYNUSDT")]
    q = q.drop_duplicates(["coin", "sd", "tf"])
    theirs = defaultdict(list)
    for c, sd, tf, px in zip(q.coin, q.sd, q.tf, q.px):
        theirs[(c, 1 if sd > 0 else -1)].append((int(tf), float(px)))
    total = sum(len(v) for v in theirs.values())
    for n in ("base-E2-ns", "base-E3-ns", "base-E14"):
        used, hit = set(), 0
        for r in fills[ids[n]]:
            key = (r["coin"], 1 if float(r["sd"]) > 0 else -1)
            t, price = int(r["t_in_ms"]), float(r["p_in"])
            for i, (tf, px) in enumerate(theirs[key]):
                if (key, i) not in used and abs(tf - t) <= 100 and abs(px / price - 1.0) < 1e-6:
                    used.add((key, i))
                    hit += 1
                    break
        mine = len(fills[ids[n]])
        print("replay %s engine=%d replay=%d matched=%d of_engine=%.1f%% of_replay=%.1f%%" % (n, mine, total, hit, 100.0 * hit / max(mine, 1), 100.0 * hit / max(total, 1)))


if __name__ == "__main__":
    main(*sys.argv[1:])
