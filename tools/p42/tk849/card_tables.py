"""TK-849 phase 1, step 4: compact markdown tables for the card and the findings file from /data/p42-tk849/tk849.sqlite (written by summ.py). Runs on srv.
Usage: card_tables.py <out dir>  -> <out>/card_tables.md (AB, compact) and <out>/full_tables.md (every rule, A / B / AB)."""
import sqlite3
import sys

import numpy as np
import pandas as pd

DB = "/data/p42-tk849/tk849.sqlite"
SEL = ["ref_touch03", "touch_Z0.3", "touch_Z0.6", "touch_Z1.0", "act_W5_K3_Z0.3", "act_W5_K8_Z0.3", "act_W10_K8_Z0.3", "act_W5_K3_Z0.6", "act_W5_K5_Z0.6", "act_W5_K3_Z1.0", "act_W5_K5_Z1.0"]


def md(df):
    cols = list(df.columns)
    out = ["| " + " | ".join(cols) + " |", "|" + "---|" * len(cols)]
    for r in df.itertuples(index=False):
        out.append("| " + " | ".join((f"{x:.1f}" if isinstance(x, (float, np.floating)) else str(x)) for x in r) + " |")
    return "\n".join(out)


def order(df):
    """ref, touch-only (Z descending), then activity rules by Z descending, W, K."""
    def key(s):
        if s == "ref_touch03":
            return (0, 0, 0, 0)
        if s.startswith("touch"):
            return (1, -float(s.split("Z")[1]), 0, 0)
        w, k, z = s.split("_")[1:]
        return (2, -float(z[1:]), int(w[1:]), int(k[1:]))
    return df.assign(_o=df.rule.map(key)).sort_values("_o").drop(columns="_o")


def rules_view(r):
    r = r.copy()
    r["dist bp med [p25–p75]"] = r.apply(lambda x: f"{x.dist_med:.0f} [{x.dist_p25:.0f}–{x.dist_p75:.0f}]", axis=1)
    r["adverse bp med / p75 / p90"] = r.apply(lambda x: f"{x.adv_med:.0f} / {x.adv_p75:.0f} / {x.adv_p90:.0f}", axis=1)
    return r.rename(columns={"triggers": "trig", "with_base_trade": "on base trade", "brk30": "brk 30 s %", "brk60": "brk 60 s %", "brk300": "brk 300 s %", "brk_any": "brk any %", "adv_ge_stop": "adv ≥ 4 % stop %"})[
        ["rule", "trig", "on base trade", "brk 30 s %", "brk 60 s %", "brk 300 s %", "brk any %", "dist bp med [p25–p75]", "adverse bp med / p75 / p90", "adv ≥ 4 % stop %"]]


def cross_view(x):
    x = x.copy()
    x["fired / breaking trades"] = x.apply(lambda r: f"{r.c_before + r.c_after}/{r.crossed_n} ({(r.c_before + r.c_after) / r.crossed_n * 100:.0f} %)", axis=1)
    x["fired / non-breaking"] = x.apply(lambda r: f"{r.nc_before + r.nc_after}/{r.notcrossed_n} ({(r.nc_before + r.nc_after) / r.notcrossed_n * 100:.0f} %)", axis=1)
    x["fired / stops"] = x.apply(lambda r: f"{r.stops_fired}/{r.stops_n}", axis=1)
    return x.rename(columns={"c_before": "brk: before touch", "c_after": "brk: after touch", "c_never": "brk: never", "nc_before": "no-brk: before", "nc_after": "no-brk: after (≤ exit)", "nc_never": "no-brk: never"})[
        ["rule", "brk: before touch", "brk: after touch", "brk: never", "fired / breaking trades", "no-brk: before", "no-brk: after (≤ exit)", "no-brk: never", "fired / non-breaking", "fired / stops"]]


def main(out):
    c = sqlite3.connect(DB)
    rules = pd.read_sql("select * from tab_rules", c)
    cross = pd.read_sql("select * from tab_cross", c)
    prox = pd.read_sql("select * from tab_proxy", c)
    nt = pd.read_sql("select * from tab_notrade", c)
    ep = pd.read_sql("select win,sym,level,period,min_dist_bp,brk_ms,capped,own_trade from ep", c)
    T = []
    for per in ("AB", "A", "B"):
        r = rules[rules.period == per]
        T.append(f"### Rules, period {per}: episodes {int(r.episodes.iloc[0])}\n\n" + md(rules_view(order(r))) + "\n")
    cc = []
    for per in ("AB", "A", "B"):
        cc.append(f"### Cross-tab against the base trades, period {per}\n\n" + md(cross_view(order(cross[cross.period == per]))) + "\n")
    pp = []
    for per in ("AB", "A", "B"):
        x = prox[prox.period == per].rename(columns={"fired_ok": "entered", "not_entered": "not entered", "d_entry_only": "Δ entry price only $", "stopped_n": "stopped (4 %)", "d_stop_aware": "Δ stop-aware $",
                                                     "lost_net1": "lot-1 net not entered $", "d_ci_lo": "CI lo", "d_ci_hi": "CI hi"})[
            ["rule", "entered", "not entered", "Δ entry price only $", "stopped (4 %)", "Δ stop-aware $", "lot-1 net not entered $", "CI lo", "CI hi"]]
        pp.append(f"### Lot-1-only proxy on the base trades, period {per} (base lot-1 net {prox[prox.period == per].base_lot1.iloc[0]:.1f} $, lev 1)\n\n" + md(order(x)) + "\n")
    nn = []
    for per in ("AB", "A", "B"):
        x = nt[nt.period == per].rename(columns={"episodes_no_trade": "episodes", "adv_ge_stop": "adv ≥ 4 %", "loss_if_stopped": "loss if stopped $"})
        nn.append(f"### Triggers on episodes without a base trade, period {per}\n\n" + md(order(x.drop(columns="period"))) + "\n")
    far = ep[ep.min_dist_bp > 30]
    t = pd.read_sql("select * from trig", c).merge(far[["win", "sym", "level"]], on=["win", "sym", "level"])
    rows = []
    for rule in ["touch_Z1.0", "touch_Z0.6", "act_W3_K3_Z1.0", "act_W5_K3_Z1.0", "act_W5_K5_Z1.0", "act_W5_K3_Z0.6", "act_W5_K5_Z0.6", "act_W5_K8_Z0.6", "act_W10_K5_Z0.6"]:
        g = t[(t.rule == rule) & t.fired]
        rows.append(dict(rule=rule, episodes=len(far), fired=len(g), **{"brk ≤ 300 s": int((g.gap_s <= 300).sum()), "brk any": int((g.brk_ms >= 0).sum()), "adverse bp med": round(float(g.adv_bp.median()), 0), "adv ≥ 4 %": int((g.adv_bp >= 400).sum())}))
    fa = (f"### Approaches that never came within 0.3 % (min distance of an eligible print > 30 bp): {len(far)} of {len(ep)} episodes; A {int((far.period == 'A').sum())}, B {int((far.period == 'B').sum())}; "
          f"{int((far.brk_ms >= 0).sum())} of them broke the level later (before the level end / 24 h), {int(far.capped.sum())} capped at 24 h\n\n" + md(pd.DataFrame(rows)) + "\n")
    sel = lambda d: d[d.rule.isin(SEL)]  # noqa: E731
    with open(f"{out}/card_tables.md", "w", encoding="utf-8") as f:
        f.write("\n".join([T[0], cc[0], pp[0], nn[0], fa]))
        f.write("\n### Period A / B, selected rules\n\n" + "\n".join(
            [f"#### Rules {p}\n\n" + md(rules_view(order(sel(rules[rules.period == p])))) + "\n" for p in ("A", "B")] + [f"#### Cross-tab {p}\n\n" + md(cross_view(order(sel(cross[cross.period == p])))) + "\n" for p in ("A", "B")]))
    with open(f"{out}/full_tables.md", "w", encoding="utf-8") as f:
        f.write("\n".join(T + cc + pp + nn + [fa]))


if __name__ == "__main__":
    main(sys.argv[1])
