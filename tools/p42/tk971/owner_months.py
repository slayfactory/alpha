#!/usr/bin/env python3
"""TK-971 add-on (owner 09.12 «цель 7-10 в месяц хотя бы да» · «ну ваще без плеча и 5% заебись»): unleveraged % per month, 01.2025 … 11.2026,
for K5N, K5N + e 0,25, K0N, K0N + e 0,25 — read from the stored TK-960 engine lists (no recompute, В-213).

  python owner_months.py <out.md> <out.json> [--put L-N]

Cells (binary alpha-tk903.ecd4e417, gated byte-equal to TK-903 / TK-904 / TK-947 in TK-960): c5n, cn (/data/tk960/b1), k5n_e25 (b3), x_e25_cn (b2).
% = month Σ $ / 5 (lev 1 net) / 1 500 $ (3 positions × 500 $ notional, no leverage) × 100 — the TK-971 critic basis (F1).
Classes: stop = engine stop exit; small loss = non-stop ≤ 0 $; win > 0 $. Year lines: months ≥ 5 %, months < 0, max days to a new high
and Sharpe (daily × √365) from `affected.line` over the year (2026 = 01.01–30.11).
"""
import json
import os
import sys

sys.path.insert(0, "/data/tk960/code")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cmp as C  # noqa: E402
import affected as A  # noqa: E402

BIN = "ecd4e4173b945d3b6adfadd995ea56f1"
BASIS = 1500.0
LINES = [("K5N", "/data/tk960/b1", "c5n"), ("K5N + e 0,25", "/data/tk960/b3", "k5n_e25"),
         ("K0N", "/data/tk960/b1", "cn"), ("K0N + e 0,25", "/data/tk960/b2", "x_e25_cn")]
CELLS = {}
for fn in ("/data/tk960/code/cells1.txt", "/data/tk960/code/cells3.txt", "/data/tk960/out/cells2.txt"):
    for ln in open(fn, encoding="utf-8"):
        p = ln.split()
        if p:
            CELLS[p[0]] = " ".join(sorted(p[1:]))
YEARS = {"2025": ("2025-01-01", "2026-01-01"), "2026": ("2026-01-01", "2026-12-01")}
# TK-961 card, to 04.12.2026 (gate: the lists read here are the same lists)
GATE = {("K5N", "2025"): (44, 167, 100), ("K5N + e 0,25", "2025"): (30, 182, 100), ("K5N", "2026"): (20, 114, 39), ("K5N + e 0,25", "2026"): (16, 118, 39)}


def f(x, d=2):
    return f"{x:+.{d}f}".replace(".", ",").replace("-", "−")


def u(x, d=1):
    return f"{x:.{d}f}".replace(".", ",")


def load(root, cell):
    rows = []
    for w, t0, lo, hi in C.W25 + C.W26:
        rows += C.ld(f"{root}/run/{w}/{cell}", w, t0, lo, hi)
    for r in rows:
        r["y"], r["mo"] = r["day"][:4], r["day"][:7]
    return rows


def months():
    out = []
    for y in (2025, 2026):
        for m in range(1, 13):
            if (y, m) <= (2026, 11):
                out.append(f"{y}-{m:02d}")
    return out


def mstat(rs):
    st = [r["pnl"] for r in rs if r["cl"] == "stop"]
    sm = [r["pnl"] for r in rs if r["cl"] == "small"]
    w = [r["pnl"] for r in rs if r["cl"] == "win"]
    tot = sum(r["pnl"] for r in rs)
    return dict(n=len(rs), usd=tot, pct=100 * tot / 5 / BASIS, st_n=len(st), st_usd=sum(st), sm_n=len(sm), sm_usd=sum(sm), w_n=len(w), w_usd=sum(w),
                wr=100 * len(w) / len(rs) if rs else 0.0)


def yline(rs, lo, hi):
    t = A.Trades({(r["sym"], r["ent"]): dict(r, y="Y") for r in rs if lo <= r["day"] < hi})
    return A.line(t, "Y", A.ms(lo), A.ms(hi))


def main():
    out_md, out_js = sys.argv[1], sys.argv[2]
    put = sys.argv[sys.argv.index("--put") + 1] if "--put" in sys.argv else None
    data = {}
    gate = []
    for name, root, cell in LINES:
        rs = load(root, cell)
        mo = {m: mstat([r for r in rs if r["mo"] == m]) for m in months()}
        yr = {}
        for y, (lo, hi) in YEARS.items():
            ms_ = [mo[m] for m in mo if m.startswith(y)]
            ln = yline(rs, lo, hi)
            s = mstat([r for r in rs if lo <= r["day"] < hi])
            comp = 1.0
            for x in ms_:
                comp *= 1 + x["pct"] / 100
            yr[y] = dict(s, ge5=sum(x["pct"] >= 5 for x in ms_), neg=sum(x["pct"] < 0 for x in ms_), nm=len(ms_), gap=ln["gap"], sharpe=ln["sh"],
                         ss=ln["ss"], mm=ln["mm"], mean_pct=sum(x["pct"] for x in ms_) / len(ms_), comp_pct=100 * (comp - 1),
                         worst=min(x["pct"] for x in ms_), best=max(x["pct"] for x in ms_))
            if (name, y) in GATE:
                full_hi = "2026-12-05" if y == "2026" else hi
                g = mstat([r for r in rs if lo <= r["day"] < full_hi])
                gl = yline(rs, lo, full_hi)
                got = (g["st_n"], g["sm_n"], round(gl["gap"]))
                gate.append((name, y, got, GATE[(name, y)], got == GATE[(name, y)]))
        data[name] = dict(cell=cell, ckey=CELLS[cell], months=mo, years=yr)
    W = []
    o = W.append
    o("## Owner table — unleveraged % per month, 01.2025 … 11.2026\n")
    o("Basis: % = month Σ $ ÷ 5 (no leverage) ÷ 1 500 $ (3 positions × 500 $ notional) × 100; per 500 $ position the % is × 3. Trades from the stored TK-960 engine cells (binary alpha-tk903.ecd4e417, TK-947 universe), no recompute. Stops = engine stop exits; small losses = other exits ≤ 0 $; $ at 500 $ margin, lev 5 (the same $ as all P-42 tables). 2026 ends 30.11 (1–4 Dec not in the table).\n")
    o("Gate (TK-961 card, stops n / small n / max d to a new high, to 04.12): " + "; ".join(f"{n} {y} {g} vs {e} {'PASS' if ok else 'FAIL'}" for n, y, g, e, ok in gate) + "\n")
    o("### Per year\n")
    o("| line | year | % simple / compounded | mean month % | months ≥ 5 % | months < 0 | worst / best month % | max days to a new high | Sharpe | trades | stops n · $ | small losses n · $ | win rate % | max stops / minuses in a row |")
    o("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for y in YEARS:
        for name in data:
            s = data[name]["years"][y]
            o(f"| {name} | {y}{' (to 30.11)' if y == '2026' else ''} | {f(s['pct'], 1)} / {f(s['comp_pct'], 1)} | {f(s['mean_pct'])} | {s['ge5']} of {s['nm']} | {s['neg']} | {f(s['worst'])} / {f(s['best'])} | {u(s['gap'], 0)} | {u(s['sharpe'], 2)} | {s['n']} | {s['st_n']} · {f(s['st_usd'], 0)} | {s['sm_n']} · {f(s['sm_usd'], 0)} | {u(s['wr'])} | {s['ss']} / {s['mm']} |")
    o("\n### Per month — % · trades · stops n · $ · small losses n · $ · win rate %\n")
    names = list(data)
    o("| month | " + " | ".join(names) + " |")
    o("|---|" + "---|" * len(names))
    for m in months():
        cells = []
        for name in names:
            x = data[name]["months"][m]
            cells.append(f"**{f(x['pct'])} %** · {x['n']} · {x['st_n']} · {f(x['st_usd'], 0)} · {x['sm_n']} · {f(x['sm_usd'], 0)} · {u(x['wr'], 0)}")
        o(f"| {m} | " + " | ".join(cells) + " |")
    open(out_md, "w", encoding="utf-8").write("\n".join(W) + "\n")
    json.dump(dict(basis=BASIS, bin=BIN, gate=gate, lines=data), open(out_js, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    if put:
        sys.path.insert(0, "/data/chron")
        import chron
        st = chron.Chron(chron.connect(chron.SRV_DB))
        rows = []
        for name, d in data.items():
            for win, s in list(d["months"].items()) + [(y if y == "2025" else "2026-01..11", d["years"][y]) for y in YEARS]:
                ex = {k: v for k, v in s.items() if k not in ("n", "usd")}
                ex.update(line=name, basis_usd=BASIS, pct_unlev=s["pct"])
                rows.append(dict(side="short", uni="c539-tk947", win=win, ckey=d["ckey"], bin=BIN, cell=f"{name} ({d['cell']}) unlev % month", trades=s["n"],
                                 usd=s["usd"], mean_usd=s["usd"] / s["n"] if s["n"] else None, sharpe=s.get("sharpe"), extra=ex,
                                 src="/data/tk971/owner-months.json", src_ptr=f"lines/{name}/{win}"))
        print("cells_put", put, st.cells_put(put, rows, author="TK-971"))
    print("gate", gate)


if __name__ == "__main__":
    main()
