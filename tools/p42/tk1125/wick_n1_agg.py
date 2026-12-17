#!/usr/bin/env python3
"""TK-1125 N1: tables of the guards (per coin, month 14.10-13.11.2026, entries by UTC date as every K8 table), the class catalogue of the stored layers, the two owner episodes under every variant. pandas + numpy; run on srv.
Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» · «причем тут 9 месяцев если я говорил вообще про один?» · «Какая просадка на каждой монете … Макс убыток … Сколько лоссов подряд» · «почему некоторые сделки задвоены некоторые затроены?»
  python wick_n1_agg.py agg <run dir> <kb out dir> <ref dir (stored layers)>   |   python wick_n1_agg.py catalogue <ref dir> <kb out dir>   |   python wick_n1_agg.py layer <run dir> <variant label> <windows.csv.gz> <layer run dir>"""
import os
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import wick_h6_agg as ha
import wick_h9_risk as rk
import wick_n1_classes as nc

PER = ("2026-10-14", "2026-11-13")
LO, HI = ha.ms(PER[0]), ha.ms(PER[1], True)
TZ4 = 4 * 3600 * 1000
HOW_NAME = {0: "0 maker at the live centre", 1: "1 taker at arrival (target already through)", 2: "2 time-out taker", 3: "3 end-of-tape taker", 7: "7 maker take", 8: "8 stop taker", 9: "9 stack leaves with a stopped position"}
BASES = {"h6c": ["h6c", "h6c+Ga", "h6c+Gb", "h6c+Gc", "h6c+Gd", "h6c+Gall", "h6c+Ga cap1", "h6c+Ga cap3", "h6c+stop"],
         "k8b": ["k8b", "k8b+Ga", "k8b+Gb", "k8b+Gc", "k8b+Gd", "k8b+Gall", "k8b+Ga cap1", "k8b+Ga cap3"],
         "h6n": ["h6n", "h6n+Ga", "h6n+Gb", "h6n+Gc", "h6n+Gd", "h6n+Gall"]}
KEYCOINS = ["UAIUSDT", "IRYSUSDT", "PTBUSDT", "QUSDT", "AINUSDT", "BRUSDT", "BULLAUSDT", "AGTUSDT", "ICNTUSDT", "ARIAUSDT", "EPICUSDT", "TRUTHUSDT"]
EPIS = {"A": ("IRYSUSDT", "2026-10-23 23:00:00", "2026-10-23 23:30:00", "IRYS 23.10 23:10 (GMT+4)"), "B": ("UAIUSDT", "2026-11-08 05:15:00", "2026-11-08 05:45:00", "UAI 08.11 05:20 (GMT+4)")}


def ms4(s):
    return float(pd.Timestamp(s, tz="UTC").value // 10**6) - TZ4          # a GMT+4 wall time -> epoch ms


def hm4(ms, frac=False):
    return (pd.to_datetime(ms + TZ4, unit="ms")).strftime("%d.%m %H:%M:%S" + (".%f" if frac else ""))[:-3 if frac else None]


def load(outd):
    z = np.load(f"{outd}/run.npz", allow_pickle=False)
    F = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    F["sym"] = [str(z["syms"][int(c)]) for c in F["coin"]]
    F["usd"] = F["net"] * rk.BPS_USD
    names = {}
    for v, nm in zip([int(x) for x in z["vids"]], [str(x) for x in z["names"]]):
        names[200 + v] = nm
    F["variant"] = F["setting"].astype(int).map(names)
    W = pd.DataFrame(z["W"], columns=[str(c) for c in z["wcols"]])
    W["sym"] = [str(z["syms"][int(c)]) for c in W["coin"]]
    return F, W


def month(F):
    return F[(F.t_in >= LO) & (F.t_in <= HI)]


def classes_of(g):
    return nc.per_coin(g["sym"].to_numpy(), g["sd"].to_numpy(), g["rung"].to_numpy(), g["t_in"].to_numpy(float), g["t_out"].to_numpy(float), g["p_in"].to_numpy(float), g["net"].to_numpy(float), g["usd"].to_numpy(float))


def risk_rows(F):
    """one row per (coin, variant): risk metrics + the class episodes left (a b c d f episodes, e fills, dup extras, b0 fills, same-rung groups)."""
    G = month(F)
    rows = []
    for v, gv in G.groupby("variant"):
        cl = classes_of(gv)
        for sym, g in gv.groupby("sym"):
            r = rk.coin_risk(g)
            r["worst_usd"] = float(g["usd"].min())
            r["worst_pct"] = float(g["net"].min() / 100.0)
            c = cl[sym]
            for k in ("a", "b", "c", "d", "f", "e"):
                r["n_" + k], r["f_" + k], r["usd_" + k] = c[k]
            r["dup"], r["usd_dup"] = c["dup"]
            r["b0"], r["usd_b0"] = c["b0"]
            r["same_groups"], r["same_fills"], r["usd_same"] = c["same"]
            r.update(sym=sym, variant=v)
            rows.append(r)
    return pd.DataFrame(rows)


def with_base(R):
    """capital and net / drawdown in % of the BASE variant's capital of the coin (the guard cuts the loss and the capital together)."""
    out = []
    for b, vs in BASES.items():
        base = R[R.variant == b].set_index("sym")
        x = R[R.variant.isin(vs)].copy()
        x["base"] = b
        x["cap_base"] = x.sym.map(base.capital)
        x["net_pct_base_cap"] = x.usd / x.cap_base * 100.0
        x["dd_pct_base_cap"] = x.dd_usd / x.cap_base * 100.0
        x["d_usd_vs_base"] = x.usd - x.sym.map(base.usd)
        out.append(x)
    X = pd.concat(out)
    X["variant"] = pd.Categorical(X["variant"], sum(BASES.values(), []), ordered=True)
    return X.sort_values(["base", "sym", "variant"]).reset_index(drop=True)


def md_tables(X, coins=None, only=None):
    head = ["| coin | variant | fills | net $ | capital $ | net % own cap | net % base cap | drawdown $ | dd % own cap | dd % base cap | worst trade % | losses in a row | a | b | c | d (groups / extra fills) | e | f |", "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"]
    out = []
    for b in BASES:
        if only and b not in only:
            continue
        out.append(f"### base {b}\n")
        out += head
        for c, x in X[X.base == b].groupby("sym", sort=False):
            if coins is not None and c not in coins:
                continue
            for _, r in x.iterrows():
                out.append(f"| {c} | {r['variant']} | {int(r['fills'])} | {r['usd']:+.0f} | {r['capital']:.0f} | {r['net_pct']:+.1f} | {r['net_pct_base_cap']:+.1f} | {r['dd_usd']:.0f} | {r['dd_pct']:.1f} | {r['dd_pct_base_cap']:.1f} | {r['worst_pct']:.1f} | {int(r['max_loss_run'])} | {int(r['n_a'])} | {int(r['n_b'])} | {int(r['n_c'])} | {int(r['n_d'])} / {int(r['dup'])} | {int(r['n_e'])} | {int(r['n_f'])} |")
        out.append("")
    return "\n".join(out) + "\n"


def counts_md(X):
    """per base and guard: over the coins with a fill in the base, how many coin rows are above / equal / below the base in net $ ($ 1 band), the drawdown $ lower / equal / higher, and the class episodes of the coin rows (counts of rows, not sums of $)."""
    out = ["| base | variant | coins | net $ higher / equal / lower | drawdown $ lower / equal / higher | coins with no fill left | episodes a | b | c | d | e | f (sum over coin rows of the counts) |", "|---|---|---|---|---|---|---|---|---|---|---|---|"]
    for b, vs in BASES.items():
        base = X[(X.base == b) & (X.variant == b)].set_index("sym")
        for v in vs:
            x = X[(X.base == b) & (X.variant == v)].set_index("sym").reindex(base.index)
            dn = x.usd.fillna(0.0) - base.usd
            dd = x.dd_usd.fillna(0.0) - base.dd_usd
            tot = {k: int(x["n_" + k].fillna(0).sum()) for k in "abcdef"}
            out.append(f"| {b} | {v} | {len(base)} | {int((dn > 1).sum())} / {int((dn.abs() <= 1).sum())} / {int((dn < -1).sum())} | {int((dd < -1).sum())} / {int((dd.abs() <= 1).sum())} / {int((dd > 1).sum())} | {int(x.fills.isna().sum())} | " + " | ".join(str(tot[k]) for k in "abcdef") + " |")
    return "\n".join(out) + "\n"


def episode_md(F, key):
    sym, a, b, title = EPIS[key]
    lo, hi = ms4(a), ms4(b)
    G = F[(F.sym == sym) & (F.t_in >= lo) & (F.t_in < hi)].sort_values(["t_in", "rung"])
    out = [f"# Episode {key}: {title}: every fill entered 23:00-23:30 / 05:15-05:45 GMT+4, under every variant\n",
           "how: 0 = maker limit at the live centre, 1 = taker at arrival (the target was already through when the exit order reached the book, 4 ms after the fill), 2 = time-out, 7 = maker take, 8 = stop (taker), 9 = the stack leaves with a stopped position. $ after fees, 500 $ a fill.\n",
           "| variant | fills | $ | worst fill $ | same-second in-out (held < 1 s) | rungs on a shared price (extra fills) | first / last exit |", "|---|---|---|---|---|---|---|"]
    names = sum(BASES.values(), [])
    for v in names:
        g = G[G.variant == v]
        if g.empty:
            out.append(f"| {v} | 0 | 0 | 0 | 0 | 0 | - |")
            continue
        cl = nc.classify(g.sym.to_numpy(), g.sd.to_numpy(), g.rung.to_numpy(), g.t_in.to_numpy(float), g.t_out.to_numpy(float), g.p_in.to_numpy(float), g.net.to_numpy(float), g.usd.to_numpy(float))
        out.append(f"| {v} | {len(g)} | {g.usd.sum():+.0f} | {g.usd.min():.0f} | {int(((g.t_out - g.t_in) < 1000).sum())} | {int(cl['dup'].sum())} | {hm4(g.t_out.min())} / {hm4(g.t_out.max())} |")
    out.append("")
    for v in names:
        g = G[G.variant == v]
        if g.empty or len(g) > 60:
            if len(g) > 60:
                out.append(f"## {v}: {len(g)} fills, {g.usd.sum():+.0f} $ (the list is cut: more than 60 fills; first 40 below)\n")
                g = g.head(40)
            else:
                continue
        else:
            out.append(f"## {v}: {len(g)} fills, {g.usd.sum():+.0f} $ (worst {g.usd.min():.0f} $)\n")
        out += ["| # | rung | side | entry GMT+4 | entry price | exit GMT+4 | exit price | how | hold s | $ |", "|---|---|---|---|---|---|---|---|---|---|"]
        for i, (_, r) in enumerate(g.iterrows(), 1):
            out.append(f"| {i} | {int(r.rung)} | {'long' if r.sd > 0 else 'short'} | {hm4(r.t_in, True)} | {r.p_in:.5f} | {hm4(r.t_out, True)} | {r.p_out:.5f} | {HOW_NAME.get(int(r.how), int(r.how))} | {(r.t_out - r.t_in) / 1000:.3f} | {r.usd:+.1f} |")
        out.append("")
    return "\n".join(out) + "\n"


def reconcile(F, ref):
    """no-guard variants against the stored fills: h6c (K8 180), h6c+stop (183), k8b (184), h6n (stored setting 14), fill by fill (coin, window, rung, side, entry ms)."""
    KEY = ["sym", "D", "rung", "sd", "t_in"]
    rows = []
    z = np.load(f"{ref}/k8-run.npz", allow_pickle=False)
    K = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    K["sym"] = [str(z["syms"][int(c)]) for c in K["coin"]]
    N = pd.read_csv(f"{ref}/h6n-fills.csv.gz", float_precision="round_trip")
    for v, S, stored in (("h6c", 180, K), ("h6c+stop", 183, K), ("k8b", 184, K), ("h6n", 14, N)):
        a = F[F.variant == v][KEY + ["net", "t_out"]]
        b = stored[stored.setting == S][KEY + ["net", "t_out"]]
        m = a.merge(b, on=KEY, how="outer", suffixes=("_run", "_stored"), indicator=True)
        both = m[m["_merge"] == "both"]
        rows.append(dict(variant=v, stored_setting=S, fills_run=len(a), fills_stored=len(b), only_in_run=int((m["_merge"] == "left_only").sum()), only_in_stored=int((m["_merge"] == "right_only").sum()),
                         max_abs_net_diff_bps=float((both.net_run - both.net_stored).abs().max()) if len(both) else float("nan"), max_abs_tout_diff_ms=float((both.t_out_run - both.t_out_stored).abs().max()) if len(both) else float("nan")))
    return pd.DataFrame(rows)


def layer_fills(ref):
    """the stored layers for the catalogue: name -> fills (sym, sd, rung, t_in, t_out, p_in, net, usd, how)."""
    z = np.load(f"{ref}/k8-run.npz", allow_pickle=False)
    K = pd.DataFrame(z["F"], columns=[str(c) for c in z["fcols"]])
    K["sym"] = [str(z["syms"][int(c)]) for c in K["coin"]]
    K["usd"] = K["net"] * rk.BPS_USD
    L = {"h6c (K8 variant 180)": K[K.setting == 180], "K8 take 1 V + stop (184)": K[K.setting == 184], "K8 switch-20 (187)": K[K.setting == 187]}
    N = pd.read_csv(f"{ref}/h6n-fills.csv.gz", float_precision="round_trip")
    L["h6n no floor (setting 14)"] = N
    k2 = pd.read_csv(f"{ref}/k2k3-fills.csv.gz", float_precision="round_trip")
    L["K2 floor 0.5 sigma (f0.5)"] = k2[k2.variant == "f0.5"]
    v2 = pd.read_csv(f"{ref}/v2-fills.csv.gz", float_precision="round_trip")
    L["v2 base (600-s exit, setting 0)"] = v2[v2.setting == 0]
    return L


def catalogue(ref, kbout):
    os.makedirs(kbout, exist_ok=True)
    rows = []
    for name, F in layer_fills(ref).items():
        G = F[(F.t_in >= LO) & (F.t_in <= HI)].copy()
        G["usd"] = G["net"] * rk.BPS_USD if "usd" not in G else G["usd"]
        cl = classes_of(G)
        for sym, c in cl.items():
            r = dict(layer=name, sym=sym, fills=c["n"], usd=c["usd"], dup=c["dup"][0], usd_dup=c["dup"][1], b0=c["b0"][0], usd_b0=c["b0"][1], same_groups=c["same"][0], same_fills=c["same"][1], usd_same=c["same"][2])
            for k in ("a", "b", "c", "d", "e", "f"):
                r["n_" + k], r["f_" + k], r["usd_" + k] = c[k]
            rows.append(r)
    C = pd.DataFrame(rows)
    C.to_csv(f"{kbout}/classes-month-by-layer-coin.csv", index=False)
    return C


def catalogue_md(C, coins=None, top=12):
    out = []
    for layer, x in C.groupby("layer", sort=False):
        x = x.copy()
        x["bad"] = x.n_a + x.n_b + x.n_c + x.n_d + x.n_e + x.n_f
        x = x.sort_values("bad", ascending=False)
        out.append(f"### {layer}: month, the {top} coins with the most class episodes (all coins: classes-month-by-layer-coin.csv)\n")
        out.append("| coin | fills | net $ | a: episodes / fills / $ | b: episodes / fills / $ (held <= 10 ms: fills) | c: episodes / fills / $ | d: groups / extra fills / $ | e: fills / $ | f: groups / fills / $ | same-rung re-fill groups / fills |")
        out.append("|---|---|---|---|---|---|---|---|---|---|")
        for _, r in x.head(top).iterrows():
            out.append(f"| {r.sym} | {int(r.fills)} | {r.usd:+.0f} | {int(r.n_a)} / {int(r.f_a)} / {r.usd_a:+.0f} | {int(r.n_b)} / {int(r.f_b)} / {r.usd_b:+.0f} ({int(r.b0)}) | {int(r.n_c)} / {int(r.f_c)} / {r.usd_c:+.0f} | {int(r.n_d)} / {int(r.dup)} / {r.usd_d:+.0f} | {int(r.n_e)} / {r.usd_e:+.0f} | {int(r.n_f)} / {int(r.f_f)} / {r.usd_f:+.0f} | {int(r.same_groups)} / {int(r.same_fills)} |")
        out.append("")
    return "\n".join(out) + "\n"


HOW_PAGE = {0: 0, 1: 1, 2: 2, 3: 3, 7: 7, 8: 5, 9: 5}          # the kernel's exit code -> the page's (wick_page_runs.HOW); 9 (the stack leaves with a stopped position) is a stop taker on the page


def layer(outd, variant, windows, rund):
    """The run directory of the Trades-tab exporter (`wick_page_runs.run_fills`) for ONE variant: fills.csv.gz (setting 4 as the headline of the other runs, `pos` = 500), windows.csv.gz (copied from the K8 layer: the same frozen windows),
    per-coin-last-2-months.csv (column `n1_usd`; the layer holds the month's fills only, the file name is the exporter's)."""
    F, _ = load(outd)
    H = month(F[F.variant == variant]).sort_values(["coin", "t_in"])
    f = pd.DataFrame({"coin": H.coin.astype(int), "D": H.D, "setting": 4, "vid": H.vid, "sd": H.sd, "rung": H.rung, "d_sig": H.mult, "mult": H.mult, "t_in": H.t_in, "p_in": H.p_in, "t_out": H.t_out, "p_out": H.p_out,
                      "how": H.how.astype(int).map(HOW_PAGE).to_numpy(), "net": H.net, "level": H.level, "centre": H.centre, "usd": H.net * rk.POS / 1e4, "sym": H.sym, "k": 0, "pos": rk.POS})
    os.makedirs(rund, exist_ok=True)
    f.to_csv(f"{rund}/fills.csv.gz", index=False)
    pd.read_csv(windows).to_csv(f"{rund}/windows.csv.gz", index=False)
    t = f.groupby("sym").usd.sum().rename("n1_usd").reset_index().rename(columns={"sym": "coin"})
    t.to_csv(f"{rund}/per-coin-last-2-months.csv", index=False)
    print(variant, "layer fills", len(f), "coins", f.sym.nunique(), "usd", round(float(f.usd.sum()), 2))


def main(argv):
    cmd = argv[0]
    if cmd == "layer":
        layer(*argv[1:5])
        return
    if cmd == "catalogue":
        ref, kbout = argv[1:3]
        C = catalogue(ref, kbout)
        with open(f"{kbout}/classes-catalogue-month.md", "w", encoding="utf-8") as fh:
            fh.write(catalogue_md(C))
        print("catalogue rows", len(C))
        return
    outd, kbout, ref = argv[1:4]
    os.makedirs(kbout, exist_ok=True)
    F, W = load(outd)
    rec = reconcile(F, ref)
    rec.to_csv(f"{kbout}/reconcile.csv", index=False)
    print(rec.to_string(), flush=True)
    F.sort_values(["variant", "coin", "t_in"]).to_csv(f"{kbout}/fills.csv.gz", index=False)
    R = risk_rows(F)
    X = with_base(R)
    X.to_csv(f"{kbout}/risk-month.csv", index=False)
    order = X[X.variant == X.base].sort_values("dd_pct", ascending=False)
    with open(f"{kbout}/tables-month.md", "w", encoding="utf-8") as fh:
        fh.write(md_tables(X))
    with open(f"{kbout}/key-coins-month.md", "w", encoding="utf-8") as fh:
        fh.write(md_tables(X, coins=set(KEYCOINS), only=("h6c", "k8b")))
    with open(f"{kbout}/counts-month.md", "w", encoding="utf-8") as fh:
        fh.write(counts_md(X))
    for key in EPIS:
        with open(f"{kbout}/episode-{key}-{EPIS[key][0][:-4].lower()}.md", "w", encoding="utf-8") as fh:
            fh.write(episode_md(F, key))
    Wm = W[(W.D >= LO) & (W.D <= HI) & (W.variant >= 0)]
    Wm.groupby(["sym", "variant"])[["fills", "n_ref_cap", "n_ref_tgt", "n_ref_off", "n_ref_dup"]].sum().reset_index().to_csv(f"{kbout}/refusals-month.csv", index=False)
    print("agg done: variants", sorted(F.variant.unique()), "fills", len(F), "coins", F.sym.nunique(), flush=True)


if __name__ == "__main__":
    main(sys.argv[1:])
