#!/usr/bin/env python3
"""TK-1086 report: tables from tokens_breakdown (counts only, no transcript text). Meter = USD at the list price per model.

python tokens_report.py --root <projects dir> --since 2026-12-12T00:00:00Z --until 2026-12-14T09:25:00Z \
    --cards <repo>/kb/task --hooklog ~/.claude/alpha-hook-blocks.jsonl --out <dir> [--cache scan.pkl]
"""
import argparse
import collections
import datetime
import json
import os
import re
import statistics
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tokens_breakdown as tb  # noqa: E402
from tokens_breakdown import ctx_of, actual_units, rate  # noqa: E402

# characters of each instruction file in a child's boot context (median of the 40 newest children, `instructions` attachment)
INSTR_DEFAULT = "user_claude_md=7807,agents_md=10292,memory_md=1270,project_claude_md=10"
# share of the user-level ~/.claude/CLAUDE.md that its own headings mark coordinator-only (5734 of 8418 characters on disk)
USER_MD_COORD_ONLY = 5734 / 8418.0


def usd(x, d=2):
    return "$" + format(x, ",.%df" % d)


def pct(x, tot):
    return "%.1f%%" % (100.0 * x / tot) if tot else "n/a"


def md(headers, rows):
    out = ["| " + " | ".join(headers) + " |", "|" + "|".join("---" for _ in headers) + "|"]
    for r in rows:
        out.append("| " + " | ".join(str(c) for c in r) + " |")
    return "\n".join(out) + "\n"


def cat_of(k):
    if k.startswith("boot:"):
        if "system+tools" in k:
            return "boot: system prompt + tool schemas (not visible in transcript)"
        if "instructions" in k:
            return "boot: AGENTS.md / CLAUDE.md files"
        if "skill_listing" in k:
            return "boot: skill listing"
        if k == "boot:brief":
            return "boot: the brief"
        return "boot: other (environment, session context, MCP / deferred tools, hook context)"
    if k in ("out:thinking", "in:assistant_out:thinking"):
        return "thinking (produced + carried)"
    if k in ("out:text", "in:assistant_out:text"):
        return "visible text (produced + carried)"
    if k.startswith("out:tu:") or k.startswith("in:assistant_out:tu:"):
        nm = k.split("tu:", 1)[1]
        if nm == "Bash":
            return "tool calls written: shell commands"
        if nm.startswith("Bash-heredoc:script"):
            return "tool calls written: inline scripts (python - <<EOF)"
        if nm.startswith("Bash-heredoc:file-doc") or nm.endswith(":doc"):
            return "tool calls written: cards / docs (heredoc, Write, Edit)"
        if nm.startswith("Bash-heredoc:file-code") or nm.endswith(":code"):
            return "tool calls written: code files (heredoc, Write, Edit)"
        if nm.startswith("Bash-heredoc") or nm.endswith(":other"):
            return "tool calls written: other files (heredoc, Write, Edit)"
        if nm == "Agent":
            return "tool calls written: Agent briefs"
        if nm == "SendMessage":
            return "tool calls written: SendMessage"
        return "tool calls written: other tools"
    if k.startswith("in:tool_result:"):
        nm = k.split(":", 2)[2]
        if nm in ("Bash", "Read", "Agent", "SendMessage"):
            return "tool results: " + nm
        return "tool results: other tools"
    if k.startswith("in:att:"):
        return "attachments mid-run (reminders, hook context, queued)"
    if k.startswith("in:user_text"):
        tag = k.split(":", 2)[2] if k.count(":") >= 2 else "?"
        return "user-side text mid-run: " + ("child reports (task-notification)" if tag == "task-notification" else "other")
    if k == "cache_rewrite_excess":
        return "cache re-write (context written again after a cache miss)"
    return k


def role_of(tr):
    return tr["meta"].get("agentType", "?") if tr["is_sub"] else "coordinator"


def task_of(tr):
    m = tb.TK_RE.search(tr["meta"].get("description", "") or "")
    return m.group(0) if m else "(no TK id)"


def version_of(tr):
    m = re.search(r"\bv(\d+)\s*$", tr["meta"].get("description", "") or "")
    return int(m.group(1)) if m else 1


def hook_log_counts(path, since, until):
    """rows of the hook block log in [since, until); also per session id and mode."""
    c = collections.Counter()
    by_sess = collections.Counter()
    n = 0
    if not path or not os.path.exists(path):
        return c, by_sess, 0
    lo = datetime.datetime.fromisoformat(since.replace("Z", "+00:00"))
    hi = datetime.datetime.fromisoformat(until.replace("Z", "+00:00"))
    with open(path, encoding="utf8", errors="replace") as fh:
        for line in fh:
            try:
                d = json.loads(line)
                t = datetime.datetime.fromisoformat(d["t"])
                if t.tzinfo is None:
                    t = t.replace(tzinfo=datetime.timezone.utc)
            except Exception:
                continue
            if lo <= t < hi:
                c[(d.get("hook", "?"), d.get("event", "?"), d.get("mode", "?"))] += 1
                by_sess[(d.get("session", "?"), d.get("event", "?"), d.get("mode", "?"))] += 1
                n += 1
    return c, by_sess, n


def read_paths(x):
    if x["name"] == "Read" and x["rel"]:
        return [x["rel"]]
    if x["name"] == "Bash":
        return x["info"].get("reads", [])
    return []


def avg_rate(ts):
    """call-weighted mean price per token of a group (USD)."""
    cs = [c for t in ts for c in t["calls"]]
    out = {}
    for k in ("inp", "cc5", "cc1", "cr", "out"):
        out[k] = sum(rate(c)[k] for c in cs) / max(len(cs), 1)
    return out


def input_side(c):
    r = rate(c)
    return c["inp"] * r["inp"] + c["cr"] * r["cr"] + c["cc5"] * r["cc5"] + c["cc1"] * r["cc1"]


def forced_rounds(t):
    """rounds that exist because a hook refused: the call that issued a refused tool call, and the call after a blocking
    hook result attached to the transcript (Stop / SubagentStop returns). Cost = the full price of that call (модель)."""
    out = []
    cs = t["calls"]
    for x in t["tool_uses"]:
        if x["call"] >= len(cs):
            continue  # a coordinator call after the cut
        res = t["results"].get(x["id"], {})
        if res.get("hook"):
            out.append(("tool call refused by a hook", x["call"], tb.units_of(cs[x["call"]])))
    for k, c in enumerate(cs):
        for kind, ch, ex_ in c["items"]:
            if kind == "att:hook_blocking_error":
                out.append(("blocking hook result (%s)" % (ex_[0] if ex_ else "?"), k, tb.units_of(c)))
                break
    return out


def min_med_max(xs):
    """«min 3 / median 5 / max 9» of a list; «none» for an empty group (TK-1093)."""
    return "min %d / median %d / max %d" % (min(xs), statistics.median(xs), max(xs)) if xs else "none"


def coordinator_context(P, co, CU, ca):
    """Section 7. A window with no coordinator call prints «none» (TK-1093: it used to die on the median of an empty list)."""
    P("\n## 7. Coordinator context\n")
    ctxs = [ctx_of(c) for t in co for c in t["calls"]]
    if not ctxs:
        P("none: no coordinator call in the window.\n")
        return
    P(md(["bucket", "share of coordinator USD", "USD"], [[c, pct(v, CU), usd(v)] for c, v in ca.most_common(12)]))
    co_cr = sum(c["cr"] * rate(c)["cr"] for t in co for c in t["calls"])
    P("Coordinator calls %d; context per call: median %d tokens, p90 %d, max %d; cache read is %s of its USD (the whole context is re-read at every call).\n" % (
        len(ctxs), statistics.median(ctxs), sorted(ctxs)[int(.9 * len(ctxs))], max(ctxs), pct(co_cr, CU)))
    nt = sum(1 for t in co for c in t["calls"] for k, ch, e in c["items"] if k == "user_text" and e == "task-notification")
    P("Child reports arrive as `task-notification` user text: %d of them in the window.\n" % nt)


def write_outputs(out, calib, a):
    with open(os.path.join(a.out, "tables.md"), "w", encoding="utf8") as fh:
        fh.write("\n".join(out))
    with open(os.path.join(a.out, "calib.json"), "w", encoding="utf8") as fh:
        json.dump(calib, fh, indent=1)
    sys.stdout.write("\n".join(out) + "\n")


def report_without_children(co, open_at_cut, calib, a):
    """TK-1093: a window with no finished child (or no call at all) prints the coordinator part and «none» for the children's tables, exit 0."""
    out = []
    P = out.append
    A = {id(t): actual_units(t["calls"]) for t in co}
    CU = sum(A.values())
    dec = {id(t): tb.decompose(t) for t in co}
    P("# TK-1086 tables (generated by tools/p42/tk1086/tokens_report.py; counts only, no transcript text)\n")
    P("## 0. Window, coverage, meter\n")
    P("- Window [%s, %s): %d coordinator session(s) with %d call(s), %s at the list price; children finished in the window: **none**; children started and still running at the cut: %d." % (
        a.since, a.until, len(co), sum(len(t["calls"]) for t in co), usd(CU), len(open_at_cut)))
    if any(t.get("dropped_before") for t in co):
        P("- A coordinator session cut at `since`: %d earlier call(s) are outside the window; their context is carried into its first call and shows as one `carried_in` bucket." % sum(t.get("dropped_before", 0) for t in co))
    P("\n## 1-6, 8-9. Children\n")
    P("none: no child finished in the window.\n")
    ca = collections.Counter()
    for t in co:
        for k, v in dec[id(t)][0].items():
            ca[cat_of(k)] += v
    coordinator_context(P, co, CU, ca)
    write_outputs(out, calib, a)


def report(trs, calib, a):
    out = []
    P = out.append
    sel = tb.select_window(trs, a.since, a.until)
    co, kids, open_at_cut = sel["co"], sel["kids"], sel["open_at_cut"]
    allt = co + kids
    if not kids:
        return report_without_children(co, open_at_cut, calib, a)
    first_ts = min(t["calls"][0]["ts"] for t in allt)
    last_ts = max(t["calls"][-1]["ts"] for t in allt)
    A = {id(t): actual_units(t["calls"]) for t in allt}
    TOT = sum(A.values())
    CU = sum(A[id(t)] for t in co)
    KU = sum(A[id(t)] for t in kids)
    dec = {id(t): tb.decompose(t) for t in allt}
    open_usd = sum(tb.units_of(c) for t in open_at_cut for c in t["calls"] if c["ts"] < a.until)
    open_after = sum(1 for t in open_at_cut if t["calls"][-1]["ts"] >= a.until)
    ex = [t for t in kids if role_of(t) == "executor"]
    vf = [t for t in kids if role_of(t) == "verifier"]

    P("# TK-1086 tables (generated by tools/p42/tk1086/tokens_report.py; counts only, no transcript text)\n")
    P("## 0. Window, coverage, meter\n")
    P("- Requested: the window of `--since` / `--until` (the TK-1086 run asked 12.12-14.12). The transcripts folder holds activity only from **%s** to **%s** UTC. State at the cut `until` = %s: %d coordinator session(s) cut call by call at the cut; %d children finished before the cut (judged by their own last call time, not by the live `meta.json`); %d children still running at the cut left out (%d of them have a call at or after the cut, %d ended before it without a `finished` flag in the meta; together they had spent %s before the cut)." % (
        first_ts[:16], last_ts[:16], a.until, len(co), len(kids), len(open_at_cut), open_after, len(open_at_cut) - open_after, usd(open_usd)))
    P("- Coverage of other folders: checked by file time: no alpha transcript of the window lies outside this folder (T3 thread worktrees end on 27.11; `orca-workspaces-alpha-grouper` is another project and ends 13.12 15:19 UTC; an e2e worktree folder ends 13.12 17:02 UTC, before the window).")
    P("- **Meter = USD at the list price of each model** (global inference, standard speed, no discount): token counts are read from the transcripts (измерено), prices from the Anthropic pricing page `platform.claude.com/docs/en/about-claude/pricing`, model pricing table, read 2026-12-14 (источник; not an invoice). Per million tokens: Sonnet 5.5 input $2 / 5m write $2.50 / 1h write $4 / cache read $0.10 / output $10; Opus 5.5 $4 / $5 / $8 / $0.20 / $20; Fable 5.2 $8 / $10 / $16 / $0.20 / $40; Haiku 5.5 (prompt up to 100k) $0.10 / $0.125 / $0.20 / $0.01 / $0.50, over 100k $0.50 / $0.625 / $1 / $0.05 / $2.50. Cache read is 0.05x input for Sonnet 5.5 and Opus 5.5 and 0.025x for Fable 5.2. **Long-context surcharge: none** for these models: the page says Claude 4.6 and later models except Haiku 5.5 include the full 1M context at standard pricing. Model mix (API calls): %s. Unpriced models: %s." % (
        ", ".join("%s %d" % (m, n) for m, n in collections.Counter(c["model"] for t in allt for c in t["calls"]).most_common()), ", ".join(sorted(tb.UNPRICED)) or "none"))
    P("- A subscription plan or a negotiated discount changes the money, not the shares between models; the plan quota is not visible in the transcripts: не посчитано.")
    P("- One API message is split over several jsonl entries with the same usage: counted once per message id (измерено). Attribution (измерено + модель): the growth of (input + cache write + cache read) between two calls minus the previous output is split over what arrived (tool results, attachments, user text) by char length; the usage of each call (in USD) is then distributed over what is alive in the context. The buckets **conserve the transcript usage** (modeled / transcript total = %.4f); this is an internal check, not a comparison with an invoice." % (
        sum(sum(dec[id(t)][0].values()) for t in allt) / TOT))
    P("- Tokens per char of tool results, fitted on %d single-arrival steps: tokens = 36 + 0.45 x chars. Thinking tokens stay in the context (fit with all output subtracted %.2f vs visible only %.2f tokens / char)." % (
        calib["n_steps_nothink"], calib["r_think_subtract_all_out"] or 0, calib["r_think_subtract_visible_out"] or 0))

    # ---- 1
    P("\n## 1. Coordinator vs children, per role, per model\n")
    groups = collections.OrderedDict()
    groups["coordinator"] = co
    for r in ("executor", "verifier", "critic", "turbo-critic", "light", "reader"):
        g = [t for t in kids if role_of(t) == r]
        if g:
            groups[r] = g
    rows = []
    for g, ts in groups.items():
        cs = [c for t in ts for c in t["calls"]]
        u = sum(A[id(t)] for t in ts)
        mm = collections.Counter(c["model"].replace("claude-", "") for c in cs)
        rows.append([g, len(ts), len(cs), ", ".join("%s %d" % kv for kv in mm.most_common()), sum(c["out"] for c in cs), sum(c["think"] for c in cs),
                     usd(u), pct(u, TOT), ("%s" % usd(statistics.median(A[id(t)] for t in ts), 3) if g != "coordinator" else "-"),
                     ("%d" % statistics.median(len(t["calls"]) for t in ts) if g != "coordinator" else "-")])
    cs = [c for t in kids for c in t["calls"]]
    rows.append(["**all children**", len(kids), len(cs), "", sum(c["out"] for c in cs), sum(c["think"] for c in cs), usd(KU), pct(KU, TOT),
                 usd(statistics.median(A[id(t)] for t in kids), 3), "%d" % statistics.median(len(t["calls"]) for t in kids)])
    P(md(["group", "n", "API calls", "calls by model", "output tok", "of which thinking", "USD", "share of all", "median USD / child", "median calls / child"], rows))
    raw_all = sum(c["inp"] + c["cc1"] + c["cc5"] + c["cr"] + c["out"] for t in allt for c in t["calls"])
    cr_usd = sum(c["cr"] * rate(c)["cr"] for t in allt for c in t["calls"])
    out_usd = sum(c["out"] * rate(c)["out"] for t in allt for c in t["calls"])
    wr_usd = sum(c["cc1"] * rate(c)["cc1"] + c["cc5"] * rate(c)["cc5"] for t in allt for c in t["calls"])
    P("Total in the window: **%s** (coordinator %s, finished children %s). Raw tokens (the four usage fields, unweighted): %.1f M; cache read is %s of raw tokens and %s of USD; cache write %s of USD; output is %s of raw tokens and %s of USD." % (
        usd(TOT), usd(CU), usd(KU), raw_all / 1e6, pct(sum(c["cr"] for t in allt for c in t["calls"]), raw_all), pct(cr_usd, TOT), pct(wr_usd, TOT),
        pct(sum(c["out"] for t in allt for c in t["calls"]), raw_all), pct(out_usd, TOT)))
    # per model
    bym = collections.defaultdict(lambda: dict(n=0, usd=0.0, cr=0, out=0))
    for t in allt:
        for c in t["calls"]:
            d = bym[c["model"]]; d["n"] += 1; d["usd"] += tb.units_of(c); d["cr"] += c["cr"]; d["out"] += c["out"]
    P("\nBy model:\n")
    P(md(["model", "calls", "cache read tok", "output tok", "USD", "share of all"], [[m.replace("claude-", ""), d["n"], d["cr"], d["out"], usd(d["usd"]), pct(d["usd"], TOT)] for m, d in sorted(bym.items(), key=lambda kv: -kv[1]["usd"])]))
    # sensitivity: the first meter (one price for every model, ratios 0.1 / 1.25 / 2 / 5)
    tb.METER["name"] = "legacy"
    A_leg = {id(t): actual_units(t["calls"]) for t in allt}
    tb.METER["name"] = "usd"
    TL = sum(A_leg.values())
    P("\nSensitivity to the meter (share of all): " + md(["meter", "coordinator", "executor", "verifier", "all children"], [
        ["USD at list price per model (this report)", pct(CU, TOT), pct(sum(A[id(t)] for t in ex), TOT), pct(sum(A[id(t)] for t in vf), TOT), pct(KU, TOT)],
        ["one price for every model, cache read 0.1 / write 2.0 / output 5 (first version of this card)", pct(sum(A_leg[id(t)] for t in co), TL), pct(sum(A_leg[id(t)] for t in ex), TL),
         pct(sum(A_leg[id(t)] for t in vf), TL), pct(sum(A_leg[id(t)] for t in kids), TL)]]))

    # ---- 2
    P("\n## 2. Per task id (children only; the coordinator cost is not attributable to a task)\n")
    tasks = collections.defaultdict(list)
    for t in kids:
        tasks[task_of(t)].append(t)
    trows = []
    for tk, ts in sorted(tasks.items(), key=lambda kv: -sum(A[id(t)] for t in kv[1])):
        u = sum(A[id(t)] for t in ts)
        rc = collections.Counter(role_of(t) for t in ts)
        trows.append([tk, tb.card_status(a.cards, tk) if tk.startswith("TK-") else "-", ", ".join("%s %d" % (k, v) for k, v in rc.most_common()),
                      max(version_of(t) for t in ts), sum(len(t["calls"]) for t in ts), usd(u), pct(u, KU), u])
    P(md(["task", "card status", "children", "max round v", "calls", "USD", "share of child USD"], [r[:7] for r in trows[:18]]))
    n_done = sum(1 for r in trows if r[1] == "done")
    P("%d task ids (%d with card status done, %d other or none); full list in `tasks.csv`. Median per task: %s; the top 5 tasks hold %s of child USD.\n" % (
        len(trows), n_done, len(trows) - n_done, usd(statistics.median(r[7] for r in trows), 3), pct(sum(r[7] for r in trows[:5]), KU)))
    with open(os.path.join(a.out, "tasks.csv"), "w", encoding="utf8") as fh:
        fh.write("task,card_status,children,max_round,calls,usd\n")
        for r in trows:
            fh.write("%s,%s,\"%s\",%s,%s,%.4f\n" % (r[0], r[1], r[2], r[3], r[4], r[7]))
    rw = [t for t in kids if version_of(t) >= 2]
    P("Later rounds (children whose description ends in v2, v3 ...; the earlier round of such a task may lie before the window): %d of %d children, %s = **%s of child USD, %s of all USD** (a lower bound: a second round launched under a new description is not seen).\n" % (
        len(rw), len(kids), usd(sum(A[id(t)] for t in rw)), pct(sum(A[id(t)] for t in rw), KU), pct(sum(A[id(t)] for t in rw), TOT)))

    # ---- 3
    P("\n## 3. Where the USD go (usage of each call distributed over what sits in the context; output over what was written)\n")

    def agg(ts):
        U = collections.Counter()
        for t in ts:
            for k, v in dec[id(t)][0].items():
                U[cat_of(k)] += v
        return U
    cols = collections.OrderedDict([("coordinator", co), ("all children", kids)] + [(r, groups[r]) for r in ("executor", "verifier") if r in groups] +
                                   [("critic + turbo + light + reader", [t for t in kids if role_of(t) in ("critic", "turbo-critic", "light", "reader")])])
    aggs = {k: agg(v) for k, v in cols.items()}
    cats = sorted(set(c for v in aggs.values() for c in v), key=lambda c: -(aggs["all children"][c] + aggs["coordinator"][c]))
    P(md(["bucket"] + ["%s (%s)" % (k, usd(sum(aggs[k].values()))) for k in cols], [[c] + [pct(aggs[k][c], sum(aggs[k].values())) for k in cols] for c in cats]))

    # ---- 4
    R = tb.child_analytics(kids)
    P("\n## 4. Inside a child: tool results (%d finished children)\n" % len(kids))
    rows = []
    for k, v in sorted(R["tool"].items(), key=lambda kv: -kv[1]["units"])[:8]:
        rows.append([k, v["n"], int(v["tok"]), "%.0f" % (v["tok"] / max(v["n"], 1)), usd(v["units"]), pct(v["units"], KU)])
    P(md(["tool", "results", "tokens loaded", "tokens / result", "USD (load + carried reads)", "share of child USD"], rows))
    P("A result is loaded once (cache write) and re-read at every later call of the same child; the USD column includes that carrying.\n")
    P("Bash results by the first command word (no arguments kept; `py:x` = python script x, `py:stdin` = inline script):\n")
    P(md(["verb", "results", "tokens loaded", "USD", "share of child USD"], [[k, v["n"], int(v["tok"]), usd(v["units"]), pct(v["units"], KU)] for k, v in sorted(R["bash"].items(), key=lambda kv: -kv[1]["units"])[:12]]))
    P("Bash results by whether the command limits its output (pipe into head / tail / grep / wc / sed ..., or -n / -m); each share is of CHILD USD:\n")
    P(md(["command", "results", "tokens loaded", "USD", "share of child USD"], [[k, v["n"], int(v["tok"]), usd(v["units"]), pct(v["units"], KU)] for k, v in R["bash_lim"].items()]))
    sz = sorted(x[1] for x in R["sizes"])
    P("Size of all %d tool results (tokens): median %d, p90 %d, max %d.\n" % (len(sz), sz[len(sz) // 2], sz[int(.9 * len(sz))], sz[-1]))
    caps = (1000, 2000, 3000, 5000)
    save = {c: 0.0 for c in caps}
    nover = {c: 0 for c in caps}
    for t in kids:
        tu = {x["id"]: x for x in t["tool_uses"]}
        for bkt, tid, tk, u, tf in dec[id(t)][2]:
            if tid and tu.get(tid, {}).get("name") == "Bash":
                for c in caps:
                    if tf > c:
                        save[c] += u * (tf - c) / tf
                        nover[c] += 1
    P("What-if: cap one Bash result at N tokens (модель, upper bound: the child never asks again for the cut part). Both bases are shown:\n")
    P(md(["cap, tokens / result", "Bash results above the cap", "USD removed", "share of CHILD USD", "share of ALL USD"],
         [[c, nover[c], usd(save[c]), pct(save[c], KU), pct(save[c], TOT)] for c in caps]))

    # ---- 5
    P("\n## 5. Hook refusals, tool errors, retries, identical repeats (children)\n")
    rows = []
    for k, v in sorted(R["err"].items(), key=lambda kv: -kv[1]["n"]):
        rows.append([k, v["n"], int(v["tok"]), usd(v["units"], 3), usd(v["round_units"], 3), pct(v["round_units"], KU)])
    P(md(["error class (is_error result)", "n", "result tokens", "USD of the result (load + carried)", "USD of the call that issued it (one wasted round)", "share of child USD"], rows))
    ne = sum(v["n"] for v in R["err"].values())
    err_round = sum(v["round_units"] for v in R["err"].values())
    P("All error rounds together: %d, %s = %s of child USD (модель: the issuing call is the cost of a round; the result text itself is small; test failures and missing files are included, so this is not all avoidable). Hook refusals alone: %d.\n" % (
        ne, usd(err_round, 3), pct(err_round, KU), R["err"].get("hook", {"n": 0})["n"]))
    P("Identical tool call (same tool, same input hash) repeated in the same child:\n")
    P(md(["kind", "n", "result tokens", "USD", "share of child USD"], [[k, v["n"], int(v["tok"]), usd(v["units"], 4), pct(v["units"], KU)] for k, v in R["repeat"].items()] or [["(none)", 0, 0, 0, "0%"]]))
    kf = collections.defaultdict(lambda: [0, 0.0])
    for t in kids:
        for kind, k_, u in forced_rounds(t):
            kf[kind][0] += 1; kf[kind][1] += u
    cf = collections.defaultdict(lambda: [0, 0.0])
    for t in co:
        for kind, k_, u in forced_rounds(t):
            cf[kind][0] += 1; cf[kind][1] += u
    P("Rounds forced by a hook, measured in the transcripts (the full price of the call that issued the refused call, or of the call that followed a blocking hook result):\n")
    rows = [["children", k, v[0], usd(v[1], 3), pct(v[1], TOT)] for k, v in sorted(kf.items(), key=lambda kv: -kv[1][1])]
    rows += [["coordinator", k, v[0], usd(v[1], 3), pct(v[1], TOT)] for k, v in sorted(cf.items(), key=lambda kv: -kv[1][1])]
    P(md(["where", "kind", "rounds", "USD", "share of ALL USD"], rows))
    kids_with = sum(1 for t in kids if any(k == "att:hook_blocking_error" for c in t["calls"] for k, _, _ in c["items"]))
    P("Children with at least one blocking hook result on their report: %d of %d.\n" % (kids_with, len(kids)))
    hl, hs, hn = hook_log_counts(a.hooklog, a.since, a.until)
    P("Hook block log `alpha-hook-blocks.jsonl` (all sessions, same window): %d rows. By hook / event / mode:\n" % hn)
    P(md(["hook", "event", "mode", "rows"], [[k[0], k[1], k[2], v] for k, v in hl.most_common(14)]))
    csid = set(t["sid"] for t in co)
    P("Rows of the coordinator session(s) in that log: %s.\n" % (", ".join("%s %s %d" % (k[1], k[2], v) for k, v in sorted(hs.items(), key=lambda kv: -kv[1]) if k[0] in csid and k[2] == "hard") or "none"))

    # ---- 6
    P("\n## 6. Re-reads of the same file (Read tool + Bash cat / sed / head / tail / nl, same child)\n")
    rr = collections.defaultdict(lambda: dict(n=0, tok=0.0, units=0.0))
    tot_read_tok = 0.0
    kid_paths = {}
    for t in kids:
        tu = {x["id"]: x for x in t["tool_uses"]}
        ev = collections.defaultdict(list)
        for bkt, tid, tkn, u, tf in dec[id(t)][2]:
            x = tu.get(tid)
            if not x:
                continue
            ps = read_paths(x)
            for pth in ps:
                ev[pth].append((tf / len(ps), u / len(ps)))
                tot_read_tok += tf / len(ps)
        kid_paths[t["aid"]] = {k: sum(e[0] for e in v) for k, v in ev.items()}
        for pth, v in ev.items():
            for e in v[1:]:
                d = rr[pth]; d["n"] += 1; d["tok"] += e[0]; d["units"] += e[1]
    tn = sum(v["n"] for v in rr.values()); tt = sum(v["tok"] for v in rr.values()); rr_units = sum(v["units"] for v in rr.values())
    P("File reads through Read / cat / sed / head / tail / nl load %d tokens in all children. The second and later read of the same path in one child: %d reads, %d tokens, %s = %s of child USD (upper bound of waste: a later read of another range of a long file is counted too).\n" % (
        int(tot_read_tok), tn, int(tt), usd(rr_units), pct(rr_units, KU)))
    P(md(["path (repo-relative)", "re-reads", "tokens", "USD"], [[k[:70], v["n"], int(v["tok"]), usd(v["units"], 3)] for k, v in sorted(rr.items(), key=lambda kv: -kv[1]["units"])[:10]]))
    fr = collections.defaultdict(lambda: [set(), 0.0])
    for aid, d in kid_paths.items():
        for pth, tkn in d.items():
            fr[pth][0].add(aid); fr[pth][1] += tkn
    rows = [[k[:64], len(v[0]), int(v[1])] for k, v in sorted(fr.items(), key=lambda kv: -len(kv[1][0]))[:8] if len(v[0]) >= 3]
    P("Files read by 3 or more different children (the same text paid again in each):\n")
    P(md(["path", "children", "tokens loaded in total"], rows or [["(none)", 0, 0]]))
    ov_tok = ov_units = vtok = 0.0
    byt = collections.defaultdict(lambda: dict(ex=set(), vf=[]))
    for t in kids:
        if role_of(t) == "executor":
            byt[task_of(t)]["ex"] |= set(kid_paths.get(t["aid"], {}))
        elif role_of(t) == "verifier":
            byt[task_of(t)]["vf"].append(t)
    for tk, d in byt.items():
        for t in d["vf"]:
            tu = {x["id"]: x for x in t["tool_uses"]}
            for bkt, tid, tkn, u, tf in dec[id(t)][2]:
                x = tu.get(tid)
                if not x:
                    continue
                ps = read_paths(x)
                for pth in ps:
                    vtok += tf / len(ps)
                    if pth in d["ex"]:
                        ov_tok += tf / len(ps); ov_units += u / len(ps)
    vu = sum(A[id(t)] for t in vf)
    P("Verifier reads of files the executor of the same task also read: %d of %d verifier read tokens, %s = %s of verifier USD (the verifier may need the file again: upper bound).\n" % (
        int(ov_tok), int(vtok), usd(ov_units), pct(ov_units, vu)))

    # ---- 7
    coordinator_context(P, co, CU, aggs["coordinator"])

    # ---- 8
    P("\n## 8. Pointer vs pasted brief\n")
    feats = {id(t): tb.brief_features(t["brief"] or "") for t in kids}
    P("Executor briefs: %d, characters %s; verifier briefs %d: %s. Briefs with a fenced block, a quote line or a table: %d of %d. Briefs naming a `kb/task/TK-N.md` card: %d of %d executor, %d of %d verifier. **The briefs are already pointers; no brief in the window pastes long text, so there is no pasted arm to compare with**; what follows is a slope inside pointer-style briefs and the cost of the brief text, not a pointer-vs-paste contrast.\n" % (
        len(ex), min_med_max([feats[id(t)]["chars"] for t in ex]), len(vf), min_med_max([feats[id(t)]["chars"] for t in vf]),
        sum(1 for t in kids if feats[id(t)]["fenced"] + feats[id(t)]["quoted"] + feats[id(t)]["table"] > 0), len(kids),
        sum(feats[id(t)]["taskfile"] for t in ex), len(ex), sum(feats[id(t)]["taskfile"] for t in vf), len(vf)))

    def match(r, p):
        return r == p or r.endswith("/" + p) or p.endswith("/" + r) or r.startswith(p.rstrip("/") + "/")
    rows = []
    for role, ts in (("executor", ex), ("verifier", vf)):
        if not ts:  # TK-1093: a group with no child in the window prints «none»
            rows.append([role, 0] + ["none"] * 6)
            continue
        rt = avg_rate(ts)
        npt, nrd, tokr, share = [], [], [], []
        for t in ts:
            pointed = set(x.replace("\\", "/") for x in tb.PATH_RE.findall(t["brief"] or ""))
            rp = kid_paths.get(t["aid"], {})
            hit = [p for p in pointed if any(match(r, p) for r in rp)]
            tk_hit = sum(tkn for r, tkn in rp.items() if any(match(r, p) for p in pointed))
            npt.append(len(pointed)); nrd.append(len(hit)); tokr.append(tk_hit)
            share.append(tk_hit * (rt["cc1"] + rt["cr"] * (len(t["calls"]) / 2)) / A[id(t)])
        bt = [feats[id(t)]["chars"] * 0.45 for t in ts]
        rows.append([role, len(ts), "%.0f" % statistics.median(bt), statistics.median(npt), statistics.median(nrd), "%.0f" % statistics.median(tokr),
                     "%.0f" % (sum(tokr) / len(ts)), "%.1f%%" % (100 * statistics.median(share))])
    P("What the pointers make a child load (Read or Bash read of a path named in the brief), per child:\n")
    P(md(["role", "n", "brief text, tokens (chars x 0.45)", "paths named in brief (median)", "of them read by the child (median)", "tokens loaded from them, median", "mean", "their cost, % of child USD (median; carry modeled as half the calls)"], rows))
    for role, ts in (("executor", ex), ("verifier", vf)):
        if not ts:
            P("%s: none in the window.\n" % role)
            continue
        us = [A[id(t)] for t in ts]

        def rho(xs, us=us):
            v = tb.spearman(xs, us)
            return "%.2f" % v if v is not None else "n/a"
        P("%s: Spearman rho of child USD vs brief characters = %s; vs paths named = %s; vs API calls = %s (n=%d; a correlation, not a cause; inside short pointer-style briefs).\n" % (
            role, rho([feats[id(t)]["chars"] for t in ts]), rho([feats[id(t)]["n_paths"] for t in ts]), rho([len(t["calls"]) for t in ts]), len(ts)))
    rows = []
    for lab, s_ in (("executor Type: edit", [t for t in ex if feats[id(t)]["ttype"] == "edit"]), ("executor Type: run", [t for t in ex if feats[id(t)]["ttype"] == "run"]),
                    ("executor Type: read or none", [t for t in ex if feats[id(t)]["ttype"] in ("read", "none")]),
                    ("executor round v1", [t for t in ex if version_of(t) == 1]), ("executor round v2+", [t for t in ex if version_of(t) >= 2]),
                    ("verifier Type: read", [t for t in vf if feats[id(t)]["ttype"] == "read"]), ("verifier Type: none", [t for t in vf if feats[id(t)]["ttype"] == "none"])):
        if s_:
            rows.append([lab, len(s_), "%.0f" % statistics.median(feats[id(t)]["chars"] for t in s_), usd(statistics.median(A[id(t)] for t in s_), 3),
                         "%d" % statistics.median(len(t["calls"]) for t in s_)])
    P(md(["stratum", "n", "median brief chars", "median USD / child", "median calls"], rows))
    sp = [x for t in co for x in t["spawns"] if x["call"] < len(t["calls"])]
    ag_u = sum(v for t in co for k, v in dec[id(t)][0].items() if k in ("out:tu:Agent", "in:assistant_out:tu:Agent"))
    rem = [len(t["calls"]) - x["call"] for t in co for x in t["spawns"] if x["call"] < len(t["calls"])]
    mrem = statistics.median(rem) if rem else 0
    kc = statistics.median(len(t["calls"]) for t in kids)
    rco, rex = avg_rate(co), avg_rate(ex)
    P("Coordinator side: %d Agent calls (spawns and resumes), prompt characters median %d. They cost the coordinator %s (written at the output price, then carried through the rest of the session) = %s of coordinator USD and **%s of all USD**: %s per call against %s per finished child. Median coordinator calls remaining after a spawn: %d; median calls of a child: %d.\n" % (
        len(sp), statistics.median(x["chars"] for x in sp) if sp else 0, usd(ag_u), pct(ag_u, CU), pct(ag_u, TOT), usd(ag_u / max(len(sp), 1), 3), usd(KU / len(kids), 3), mrem, kc))
    wc = rco["out"] + rco["cc1"] + rco["cr"] * mrem
    wk = rex["cc1"] + rex["cr"] * kc
    P("Per 1,000 tokens of text (модель from the measured medians and the call-weighted mean prices): written by the coordinator into a brief = %s (output + 1h write + cache read x %d remaining calls); the same text delivered by a file the child reads = %s, in the child only. The saving exists only when the file already exists: a file the coordinator writes with Write costs the same as the brief text.\n" % (
        usd(wc * 1000, 3), mrem, usd(wk * 1000, 3)))

    with open(os.path.join(a.out, "children.csv"), "w", encoding="utf8") as fh:
        fh.write("agent,role,task,round,calls,wall_min,usd,boot_ctx_tokens,brief_chars,brief_paths,brief_type,output_tokens,thinking_tokens\n")
        for t in kids:
            f = feats[id(t)]
            w = (datetime.datetime.fromisoformat(t["calls"][-1]["ts"].replace("Z", "+00:00")) - datetime.datetime.fromisoformat(t["calls"][0]["ts"].replace("Z", "+00:00"))).total_seconds() / 60
            fh.write("%s,%s,%s,%d,%d,%.1f,%.4f,%d,%d,%d,%s,%d,%d\n" % (t["aid"], role_of(t), task_of(t), version_of(t), len(t["calls"]), w, A[id(t)], t["boot_ctx"], f["chars"], f["n_paths"], f["ttype"],
                                                                     sum(c["out"] for c in t["calls"]), sum(c["think"] for c in t["calls"])))

    # ---- 8b
    P("\n## 8b. Long contexts and long children\n")
    rows = []
    ctxk = {}
    ctxk_co = {}
    for lab, ts, base in (("children", kids, KU), ("coordinator", co, CU)):
        for th in (60e3, 100e3, 150e3, 200e3):
            sel_ = [(t, c) for t in ts for c in t["calls"] if ctx_of(c) > th]
            u = sum(tb.units_of(c) for t, c in sel_)
            carry = sum(max(c["cr"] - th, 0) * rate(c)["cr"] for t, c in sel_)
            (ctxk if lab == "children" else ctxk_co)[th] = carry
            rows.append([lab, "%dk" % (th / 1e3), len(sel_), len(set(id(t) for t, c in sel_)), usd(u), pct(u, base), pct(u, TOT), usd(carry), pct(carry, TOT)])
    P(md(["group", "context per call above", "calls", "sessions", "USD billed in those calls", "share of the group's USD", "share of all USD", "of which cache reads of the part above the threshold", "share of all USD"], rows))
    rows = []
    for lab, ts in (("coordinator", co), ("children", kids)):
        for th in (200e3,):
            sel_ = [c for t in ts for c in t["calls"] if ctx_of(c) > th]
            allc = [c for t in ts for c in t["calls"]]
            ui = sum(input_side(c) for c in sel_)
            ut = sum(tb.units_of(c) for c in sel_)
            rows.append([lab, "%dk" % (th / 1e3), len(sel_), "%s of %d" % (pct(len(sel_), len(allc)), len(allc)), usd(ui), usd(ut), pct(ut, TOT)])
    P("Calls with a context above 200k tokens (no price surcharge for these models, so this is plain cost):\n")
    P(md(["group", "above", "calls", "share of the group's calls", "input-side USD", "all USD of those calls", "share of all USD"], rows))
    ctx200_all = sum(tb.units_of(c) for t in allt for c in t["calls"] if ctx_of(c) > 200e3)
    ctx200_in = sum(input_side(c) for t in allt for c in t["calls"] if ctx_of(c) > 200e3)
    byi = collections.defaultdict(list)
    for t in kids:
        for i, c in enumerate(t["calls"]):
            byi[min(i // 20, 7)].append(tb.units_of(c))
    P(md(["call index in a child", "calls", "mean USD per call"], [["%d-%s" % (k * 20, "end" if k == 7 else k * 20 + 19), len(byi[k]), usd(statistics.mean(byi[k]), 4)] for k in sorted(byi)]))
    ex2 = [t for t in ex if version_of(t) >= 2]
    ex1 = [t for t in ex if version_of(t) == 1]
    P("Executors by round: v1 %d children, median %s, median %s calls; v2+ %d children, median %s, median %d calls, together %s = %s of all USD.\n" % (
        len(ex1), usd(statistics.median(A[id(t)] for t in ex1), 3) if ex1 else "none", statistics.median(len(t["calls"]) for t in ex1) if ex1 else "none",
        len(ex2), usd(statistics.median(A[id(t)] for t in ex2), 3) if ex2 else "-", statistics.median(len(t["calls"]) for t in ex2) if ex2 else 0,
        usd(sum(A[id(t)] for t in ex2)), pct(sum(A[id(t)] for t in ex2), TOT)))
    nskill = sum(1 for t in kids for x in t["tool_uses"] if x["name"] == "Skill")
    P("Skill tool calls in all %d children: %d (the skill listing is loaded into every child's boot context).\n" % (len(kids), nskill))

    # ---- 9
    P("\n## 9. Pools, ceilings, ranking (USD at list price; bases stated)\n")
    kb = collections.Counter()
    for t in kids:
        for k, v in dec[id(t)][0].items():
            kb[cat_of(k)] += v
    cb = collections.Counter()
    for t in co:
        for k, v in dec[id(t)][0].items():
            cb[k] += v
    sp_ = dict(kv.split("=") for kv in a.instr.split(","))
    ic = {k: float(v) for k, v in sp_.items()}
    itot = sum(ic.values())
    instr = kb["boot: AGENTS.md / CLAUDE.md files"]
    f_user, f_agents, f_mem = ic["user_claude_md"] / itot, ic["agents_md"] / itot, ic["memory_md"] / itot
    boot_all = sum(v for k, v in kb.items() if k.startswith("boot:"))
    boot_cuttable = sum(v for k, v in kb.items() if k.startswith("boot:") and "system prompt" not in k)
    skill = kb["boot: skill listing"]
    user_coord = instr * f_user * USER_MD_COORD_ONLY
    agents_half = instr * f_agents * 0.5
    thinking_c = sum(v for t in kids for k, v in dec[id(t)][0].items() if k == "in:assistant_out:thinking")
    thinking_p = sum(v for t in kids for k, v in dec[id(t)][0].items() if k == "out:thinking")
    co_forced = sum(u for v in cf.values() for u in [v[1]])
    kid_forced_ret = sum(v[1] for k, v in kf.items() if k.startswith("blocking"))
    kid_forced_tool = sum(v[1] for k, v in kf.items() if k.startswith("tool call"))
    P("Rows overlap (a Bash result is also part of the carry above 100k, of the calls above 200k and of a v2+ executor round): never add them up. A ceiling assumes the named cut removes its whole target at no side cost; the side cost was not measured. Every share names its base.\n")
    rows = [
        ["**Bash results, children** (pool)", usd(R["tool"]["Bash"]["units"]), pct(R["tool"]["Bash"]["units"], TOT) + " of all", "cap 5k tokens: " + usd(save[5000]) + " = " + pct(save[5000], TOT) + " of all; 3k: " + pct(save[3000], TOT) + "; 2k: " + usd(save[2000]) + " = " + pct(save[2000], TOT) + " of all (" + pct(save[2000], KU) + " of child USD)"],
        ["Bash commands with no output limiter (pool, children)", usd(R["bash_lim"].get("unlimited", {"units": 0})["units"]), pct(R["bash_lim"].get("unlimited", {"units": 0})["units"], KU) + " of child USD", "-"],
        ["**Child boot** (pool: system + tools + files + skills + env + brief)", usd(boot_all), pct(boot_all, TOT) + " of all", "all but system + tools: " + usd(boot_cuttable) + " = " + pct(boot_cuttable, TOT) + " of all"],
        ["  skill listing (2 Skill calls in %d children)" % len(kids), usd(skill), pct(skill, TOT) + " of all", "ceiling = pool = " + pct(skill, TOT) + " of all, near-zero side cost"],
        ["  user-level ~/.claude/CLAUDE.md (%.0f%% of the instruction files by characters; %.0f%% of it is coordinator-only by its headings)" % (100 * f_user, 100 * USER_MD_COORD_ONLY), usd(instr * f_user), pct(instr * f_user, TOT) + " of all", "coordinator-only part: " + usd(user_coord) + " = " + pct(user_coord, TOT) + " of all"],
        ["  project AGENTS.md (%.0f%%)" % (100 * f_agents), usd(instr * f_agents), pct(instr * f_agents, TOT) + " of all", "half cut (model): " + usd(agents_half) + " = " + pct(agents_half, TOT) + " of all"],
        ["  MEMORY.md (%.0f%%) + environment + MCP / hook context + the brief" % (100 * f_mem), usd(boot_cuttable - skill - instr), pct(boot_cuttable - skill - instr, TOT) + " of all", "-"],
        ["**Cache reads of context above 100k tokens, children** (pool)", usd(ctxk[100e3]), pct(ctxk[100e3], TOT) + " of all", "not a bound in either direction: a restart drops the carry above 100k and part of the carry below it, but pays a new boot, a new 1h write and repeated discovery; sign unknown"],
        ["Calls above 200k tokens of context, coordinator + children (pool)", usd(ctx200_all), pct(ctx200_all, TOT) + " of all (input side " + usd(ctx200_in) + " = " + pct(ctx200_in, TOT) + ")", "no price surcharge applies; a pool, not a saving"],
        ["Later rounds v2+, children (pool)", usd(sum(A[id(t)] for t in rw)), pct(sum(A[id(t)] for t in rw), TOT) + " of all", "не посчитано: the share caused by a check a child could have run itself; a pool, not a cut"],
        ["  of which executor rounds v2+", usd(sum(A[id(t)] for t in ex2)), pct(sum(A[id(t)] for t in ex2), TOT) + " of all", "-"],
        ["Thinking, children (produced + carried) (pool)", usd(thinking_c + thinking_p), pct(thinking_c + thinking_p, TOT) + " of all", "the effort level is the owner's decision (В-295); no effort A/B exists"],
        ["Hook-forced rounds: children, report returns", usd(kid_forced_ret), pct(kid_forced_ret, TOT) + " of all", "ceiling = pool"],
        ["Hook-forced rounds: children, refused tool calls", usd(kid_forced_tool), pct(kid_forced_tool, TOT) + " of all", "ceiling = pool"],
        ["Hook-forced rounds: coordinator", usd(co_forced), pct(co_forced, TOT) + " of all", "ceiling = pool"],
        ["Re-reads of a path inside a child (inside the Bash pool)", usd(rr_units), pct(rr_units, TOT) + " of all", "-"],
        ["Verifier reads of files its executor read", usd(ov_units), pct(ov_units, TOT) + " of all", "-"],
        ["Coordinator: Agent briefs written + carried", usd(ag_u), pct(ag_u, TOT) + " of all", "<= " + pct(ag_u, TOT) + " of all (brief text is mostly the hook-required lines)"],
        ["Coordinator: child reports carried", usd(sum(v for k, v in cb.items() if k.startswith("in:user_text:task-notification"))), pct(sum(v for k, v in cb.items() if k.startswith("in:user_text:task-notification")), TOT) + " of all", "-"],
        ["Coordinator: per-turn reminders + hook context", usd(sum(v for k, v in cb.items() if k in ("in:att:output_style", "in:att:hook_additional_context"))), pct(sum(v for k, v in cb.items() if k in ("in:att:output_style", "in:att:hook_additional_context")), TOT) + " of all", "-"],
        ["Coordinator: cache re-writes", usd(cb["cache_rewrite_excess"]), pct(cb["cache_rewrite_excess"], TOT) + " of all", "-"],
    ]
    P(md(["pool", "USD", "base", "ceiling of the named cut"], rows))
    # ranking of the cuts by real ceiling (USD)
    hook_all = kid_forced_ret + kid_forced_tool + co_forced
    cuts = [
        ("Boot of children: everything except system + tools (realistic part %s; the firm part, skill listing: %s)" % (pct(skill + user_coord + agents_half, TOT), pct(skill, TOT)), boot_cuttable,
         "skill listing: near zero; coordinator-only text of the user CLAUDE.md and half of AGENTS.md: a document edit, a child may miss a rule"),
        ("Bash result cap, children: 2k tokens (realistic first step, 5k: %s of all)" % pct(save[5000], TOT), save[2000],
         "the verifier needs whole diffs (30% of its USD is Bash results); re-asks after truncation not measured"),
        ("Hook-forced rounds: children %s + coordinator %s" % (pct(kid_forced_ret + kid_forced_tool, TOT), pct(co_forced, TOT)), hook_all,
         "ceiling = pool: part of the refusals protect the trunk and cannot go; cost = full price of the issuing call"),
    ]
    ranked = sorted(cuts, key=lambda x: -x[1])
    P("\nThe three cuts with a bounded ceiling, ranked at real prices (share of ALL USD, base %s). The ceilings lie within %.1f pp of each other, so the order is not robust:\n" % (usd(TOT), 100.0 * (ranked[0][1] - ranked[-1][1]) / TOT))
    P(md(["rank", "cut", "ceiling USD", "share of all", "side cost / confidence"], [[i + 1, c[0], usd(c[1]), pct(c[1], TOT), c[2]] for i, c in enumerate(ranked)]))
    pool_h = ctxk[100e3] + ctxk_co[100e3]
    P("Not ranked (not a bound): context handoff above 100k tokens, pool of the carry %s = %s of all (children %s, coordinator %s); the sign of the saving is unknown: a restart drops the carry above 100k and part of the carry below it, and pays a new boot, a new 1h write and repeated discovery. Calls above 200k tokens in all: %s = %s of all USD (coordinator %s of its own calls).\n" % (
        usd(pool_h), pct(pool_h, TOT), pct(ctxk[100e3], TOT), pct(ctxk_co[100e3], TOT), usd(ctx200_all), pct(ctx200_all, TOT), pct(sum(1 for t in co for c in t["calls"] if ctx_of(c) > 200e3), sum(len(t["calls"]) for t in co))))

    write_outputs(out, calib, a)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("--since", default="2026-12-12T00:00:00Z")
    ap.add_argument("--scan-since", dest="scan_since", default="")
    ap.add_argument("--until", default="2026-12-14T09:25:00Z")
    ap.add_argument("--cards", default="")
    ap.add_argument("--hooklog", default="")
    ap.add_argument("--instr", default=INSTR_DEFAULT, help="characters of each instruction file in a child's boot context")
    ap.add_argument("--out", required=True)
    ap.add_argument("--cache", default="", help="pickle of the scan (iteration speed); not committed")
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    trs, calib = tb.load_scan(a)
    report(trs, calib, a)


if __name__ == "__main__":
    main()
