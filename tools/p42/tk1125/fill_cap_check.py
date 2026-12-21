#!/usr/bin/env python
"""TK-1125 fill cap, acceptance check of the ENTRY side on the cap-100 % cells (glue: reads finished tables, nothing of the engine is recomputed from ticks).

Two checks per book on the cells 200000 + {0, 1001, 26, 52} of the pass:
  A. Hall's condition on the entries: for every entry i, the $ granted to the entries of the same (cell, coin, side) whose fill time is in [t_i, t_i + 1 s)
     and whose price is as deep or deeper than i's (buy: <=, sell: >=), the entry i itself included, is <= the matching $ M_i the engine measured for i (`m_in_usd`). A violation is a lot over the cap.
  B. The matching $ against the fill-realism measure (`mkt_in_fill` of kb/task/TK-1125/fill-realism/liquidity-lots.tsv, the Rust measure that an independent aggTrades recount confirmed): for the lots both books hold
     (same book, coin, side, entry time) the two numbers must be the same; and the confusion table of «the measure says ours / market > 100 %» against «the engine granted less than the whole lot».
  B2. The same confusion table with the measure re-run on the CAPPED book (the critic's false positives / negatives): the stored-book measure counts every neighbour of a lot's window at its full 500 $; the engine cuts the later or deeper
     neighbour instead, so the lot that stays whole is flagged and the one that is cut is not. On the capped book a whole lot's pool (the granted $ of the entries of its window, as deep or deeper) is <= its matching $ (A), and a
     cut lot is cut by the window of an EARLIER lot whose pool is exactly full. Counted per lot: whole lots the stored measure flags (> 100 %) with their capped-book participation, cut lots the stored measure does not flag with the
     fullest window that holds them.
  C. Where the engine's cap-100 net and the fill-realism scaled-net model part (the model scales a lot's net by `share_maker_fill` = min(1, 1 / participation of its maker fills) and values the unfilled part at 0; the engine
     grants a share of the entry and walks the rest of a split exit on, each following second capped by the $ that traded, until it is filled): the matched lots in three groups (entry capped: w < 1; exit split only: w = 1 and
     parts > 0; untouched), the lots only the engine holds (re-armed after a refusal) and the lots only the stored book holds (refused), the net of each in the stored book, in the engine and in the model.
  D. How the lots end (the critic's F1): the lots with a split exit by the `how` of the last piece (maker 0, taker at a centre already through 1, the rest) with the net of each; the lots without a split by `how` (what no cap sees:
     a taker exit of the first walk, the stop, the signal, the end of the tape); the most pieces of a lot.
Exit pieces are not in the dump (a blended row): A and B are by entries; the exit side is covered by the hand-tape tests and by D.

  python -I tools/p42/tk1125/fill_cap_check.py --fills cap100-fills.tsv --cap cap100-cap.tsv --none none-fills.tsv --lots kb/task/TK-1125/fill-realism/liquidity-lots.tsv [--out check.txt]
The lots of the two books are joined by (book, coin, side, entry ms, entry price): several rungs fill on one print, so the entry time alone is not a key.
"""
import argparse
import csv
import sys
from collections import defaultdict

BOOK = {0: "off", 1001: "stop", 26: "c2", 52: "c4"}


def read(path):
    with open(path, newline="", encoding="utf-8") as f:
        return list(csv.DictReader(f, delimiter="\t"))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--fills", required=True)
    ap.add_argument("--cap", required=True)
    ap.add_argument("--lots", required=True)
    ap.add_argument("--none", required=True, help="the fills.tsv rows of the no-key cells (0, 1001, 26, 52): their (job, pos, lot) is the key of liquidity-lots.tsv")
    ap.add_argument("--out", default=None)
    a = ap.parse_args()
    fills, caps = read(a.fills), read(a.cap)
    if len(fills) != len(caps):
        sys.exit("fills.tsv and fills-cap.tsv differ in rows")
    lots = []
    for f, c in zip(fills, caps):
        for k in ("cell", "job", "ep", "coin", "pos", "lot"):
            if f[k] != c[k]:
                sys.exit(f"key mismatch {k}: {f[k]} {c[k]}")
        cell = int(f["cell"])
        lots.append({
            "book": BOOK[cell % 100000],
            "cell": cell,
            "coin": f["coin"],
            "sd": float(f["sd"]),
            "t": int(f["t_in_ms"]),
            "p": float(f["p_in"]),
            "ps": f["p_in"],
            "net": float(f["net_usd"]),
            "w": float(c["w"]),
            "m": float(c["m_in_usd"]),
            "parts": int(c["parts"]),
            "how": int(f["how"]),
        })
    out = []
    p = out.append

    # ---- A: Hall's condition on the entries
    by = defaultdict(list)
    for l in lots:
        by[(l["cell"], l["coin"], l["sd"])].append(l)
    p("A. Hall's condition on the entries (granted $ of the same side, as deep or deeper, in [t, t + 1 s) <= the matching $ of the entry)")
    for b in BOOK.values():
        n = viol = 0
        worst = 0.0
        for (cell, coin, sd), ls in by.items():
            if BOOK[cell % 100000] != b:
                continue
            ls.sort(key=lambda x: x["t"])
            ts = [x["t"] for x in ls]
            for i, li in enumerate(ls):
                if not (li["m"] == li["m"]):  # NaN: no cap view
                    continue
                n += 1
                s = 0.0
                j = i
                while j < len(ls) and ls[j]["t"] < li["t"] + 1000:
                    deeper = ls[j]["p"] <= li["p"] if sd > 0 else ls[j]["p"] >= li["p"]
                    if deeper:
                        s += ls[j]["w"] * 500.0
                    j += 1
                over = s - li["m"]
                if over > 1e-6 * max(1.0, li["m"]):
                    viol += 1
                    worst = max(worst, over)
        p(f"  {b}: entries {n}, over the cap {viol}, worst excess {worst:.4f} $")

    # ---- B: the matching $ and the confusion table against the fill-realism measure
    liq = {(r["book"], r["coin"], r["job"], r["pos"], r["lot"]): r for r in read(a.lots)}
    real = {}
    none_lots = []
    for f in read(a.none):
        b = BOOK[int(f["cell"]) % 100000]
        r = liq.get((b, f["coin"], f["job"], f["pos"], f["lot"]))
        if r is not None:
            real[(b, f["coin"], 1 if float(f["sd"]) > 0 else -1, int(f["t_in_ms"]), f["p_in"])] = r
        none_lots.append((b, (f["coin"], 1 if float(f["sd"]) > 0 else -1, int(f["t_in_ms"]), f["p_in"]), float(f["net_usd"]), r))
    p("\nB. The engine's matching $ (`m_in_usd`) against the fill-realism `mkt_in_fill`, lots both books hold (same book, coin, side, entry ms)")
    for b in BOOK.values():
        n = nm = bad = 0
        worst = 0.0
        conf = {(False, False): 0, (False, True): 0, (True, False): 0, (True, True): 0}
        for l in lots:
            if l["book"] != b:
                continue
            n += 1
            r = real.get((b, l["coin"], 1 if l["sd"] > 0 else -1, l["t"], l["ps"]))
            if r is None:
                continue
            nm += 1
            mk = float(r["mkt_in_fill"])
            rel = abs(l["m"] - mk) / max(1.0, abs(mk))
            if rel > 1e-6:
                bad += 1
                worst = max(worst, rel)
            conf[(float(r["part_in_fill"]) > 1.0, l["w"] < 1.0)] += 1
        p(f"  {b}: engine entries {n}, found in the stored book {nm}, matching $ differs (> 1e-6 rel) {bad}, worst rel {worst:.2e}")
        p(f"      measure ours/market > 100 % x engine granted < whole lot: no/no {conf[(False, False)]}, no/yes {conf[(False, True)]}, yes/no {conf[(True, False)]}, yes/yes {conf[(True, True)]}")

    # ---- B2: the measure re-run on the capped book
    def pool(l, ls):
        """the granted $ of the entries of l's window [t, t + 1 s) that are as deep or deeper than l (l included), on the capped book"""
        s = 0.0
        for x in ls:
            if x["t"] < l["t"]:
                continue
            if x["t"] >= l["t"] + 1000:
                break
            if (x["p"] <= l["p"]) if l["sd"] > 0 else (x["p"] >= l["p"]):
                s += x["w"] * 500.0
        return s

    p("\nB2. The measure re-run on the capped book: the pool of a lot's window (granted $ of the entries as deep or deeper, itself included) / its matching $")
    for b in BOOK.values():
        fn = []   # whole lots the stored measure flags > 100 %: their capped-book participation
        fp = []   # cut lots the stored measure does not flag: the fullest window that holds them
        for (cell, coin, sd), ls in by.items():
            if BOOK[cell % 100000] != b:
                continue
            for l in ls:
                r = real.get((b, l["coin"], 1 if l["sd"] > 0 else -1, l["t"], l["ps"]))
                if r is None or not (l["m"] == l["m"]):
                    continue
                stored_over = float(r["part_in_fill"]) > 1.0
                if stored_over and l["w"] >= 1.0:
                    fn.append(pool(l, ls) / l["m"] if l["m"] > 0 else float("inf"))
                if (not stored_over) and l["w"] < 1.0:
                    best = 0.0
                    for x in ls:
                        if x["t"] <= l["t"] < x["t"] + 1000 and ((l["p"] <= x["p"]) if sd > 0 else (l["p"] >= x["p"])):
                            if x["m"] == x["m"] and x["m"] > 0:
                                best = max(best, pool(x, ls) / x["m"])
                    fp.append(best)
        p(f"  {b}: whole lots the stored measure flags > 100 %: {len(fn)}, on the capped book {sum(1 for v in fn if v > 1.0 + 1e-9)} above 100 % (max {max(fn, default=0.0):.6f}, {sum(1 for v in fn if v >= 1.0 - 1e-9)} exactly full)")
        p(f"      cut lots the stored measure does not flag: {len(fp)}, held in a window that is full (>= 100 %): {sum(1 for v in fp if v >= 1.0 - 1e-9)}, fullest window min {min(fp, default=0.0):.6f}")

    # ---- C: the decomposition of cap100 - none and of model - none, by group of lots
    p("\nC. cap100 against none and against the model, by group of lots (net $ in the stored book / in the engine / in the model; model = net x share_maker_fill)")
    for b in BOOK.values():
        eng = defaultdict(list)
        for l in lots:
            if l["book"] == b:
                eng[(l["coin"], 1 if l["sd"] > 0 else -1, l["t"], l["ps"])].append(l)
        groups = {k: [0, 0.0, 0.0, 0.0] for k in ("entry capped (w<1)", "exit split only (w=1, parts>0)", "untouched", "only in the stored book (refused)")}
        for (bb, key, net0, r) in none_lots:
            if bb != b:
                continue
            share = float(r["share_maker_fill"]) if r is not None and r["share_maker_fill"] not in ("", "NaN", "nan") else 1.0
            model = net0 * share if share == share else net0
            lst = eng.get(key)
            if lst:
                e = lst.pop(0)
                g = "entry capped (w<1)" if e["w"] < 1.0 else ("exit split only (w=1, parts>0)" if e["parts"] > 0 else "untouched")
                en = e["net"]
            else:
                g, en = "only in the stored book (refused)", 0.0
            x = groups[g]
            x[0] += 1
            x[1] += net0
            x[2] += en
            x[3] += model
        left = [e for lst in eng.values() for e in lst]
        p(f"  {b}:")
        tot = [0, 0.0, 0.0, 0.0]
        for g, x in groups.items():
            p(f"    {g}: lots {x[0]}, stored {x[1]:+.0f}, engine {x[2]:+.0f}, model {x[3]:+.0f}")
            for i in range(4):
                tot[i] += x[i]
        p(f"    only in the engine (re-armed): lots {len(left)}, engine {sum(e['net'] for e in left):+.0f}")
        p(f"    total: stored {tot[1]:+.0f}, engine {tot[2] + sum(e['net'] for e in left):+.0f}, model {tot[3]:+.0f}")
    # ---- D: how the lots end
    p("\nD. How the lots end, cap-100 cells (lots, net $ weighted)")
    for b in BOOK.values():
        split, whole = defaultdict(lambda: [0, 0.0]), defaultdict(lambda: [0, 0.0])
        mx = 0
        for l in lots:
            if l["book"] != b:
                continue
            mx = max(mx, l["parts"])
            g = split if l["parts"] > 0 else whole
            g[l["how"]][0] += 1
            g[l["how"]][1] += l["net"]
        fmt = lambda g: ", ".join(f"how {h}: {n} lots {v:+.0f} $" for h, (n, v) in sorted(g.items())) or "none"
        p(f"  {b}: most pieces of a lot {mx}")
        p(f"      split exit, by the last piece: {fmt(split)}")
        p(f"      whole exit, by how: {fmt(whole)}")
    text = "\n".join(out) + "\n"
    if a.out:
        with open(a.out, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
    sys.stdout.write(text)


if __name__ == "__main__":
    main()
