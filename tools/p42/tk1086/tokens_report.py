#!/usr/bin/env python3
"""TK-1086 report: tables from tokens_breakdown (counts only, no transcript text).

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
from tokens_breakdown import W_CC1, W_CR, W_OUT, ctx_of, actual_units  # noqa: E402


def mfmt(x, d=2):
    return ("%." + str(d) + "f") % (x / 1e6)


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
    c = collections.Counter()
    n = 0
    if not path or not os.path.exists(path):
        return c, 0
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
                n += 1
    return c, n


def units_of_call(c):
    return tb.units_of(c)


def read_paths(x):
    if x["name"] == "Read" and x["rel"]:
        return [x["rel"]]
    if x["name"] == "Bash":
        return x["info"].get("reads", [])
    return []


def report(trs, calib, a):
    out = []
    P = out.append
    kids_all = [t for t in trs if t["is_sub"] and a.since <= t["calls"][0]["ts"] < a.until]
    kids = [t for t in kids_all if t["meta"].get("finished")]
    unfinished = len(kids_all) - len(kids)
    co = [t for t in trs if not t["is_sub"] and t["calls"] and t["calls"][-1]["ts"] >= a.since]
    allt = co + kids
    first_ts = min(t["calls"][0]["ts"] for t in allt)
    last_ts = max(t["calls"][-1]["ts"] for t in allt)
    A = {id(t): actual_units(t["calls"]) for t in allt}
    TOT = sum(A.values())
    CU = sum(A[id(t)] for t in co)
    KU = sum(A[id(t)] for t in kids)
    dec = {id(t): tb.decompose(t) for t in allt}

    P("# TK-1086 tables (generated by tools/p42/tk1086/tokens_report.py; counts only, no transcript text)\n")
    P("## 0. Window, coverage, weights\n")
    P("- Requested: last 3 days (12.12-14.12). The transcripts folder holds activity only from **%s** to **%s** UTC: %d coordinator session(s), %d finished children (%d unfinished at the cut, excluded). Cut `until` = %s." % (
        first_ts[:16], last_ts[:16], len(co), len(kids), unfinished, a.until))
    P("- Other project folders (T3 thread worktrees; `orca-workspaces-alpha-grouper` is another project) hold no alpha transcripts of these days; not scanned (the brief names the one folder).")
    P("- Weighted units (модель): input-token equivalents; fresh input 1.0, cache read 0.1, cache write 1h 2.0 / 5m 1.25, output 5.0. Prices per model are not in the transcript: no money. Model mix (API calls): %s." % (
        ", ".join("%s %d" % (m, n) for m, n in collections.Counter(c["model"] for t in allt for c in t["calls"]).most_common())))
    P("- One API message is split over several jsonl entries with the same usage: counted once per message id (измерено). Attribution (измерено + модель): the growth of (input + cache write + cache read) between two calls minus the previous output is split over what arrived (tool results, attachments, user text) by char length; the BILLED reads and writes of each call are then distributed over what is alive in the context, so the buckets sum to the billed total (check, modeled / billed = %.4f)." % (
        sum(sum(dec[id(t)][0].values()) for t in allt) / TOT))
    P("- Tokens per char of tool results, fitted on %d single-arrival steps: tokens = 36 + 0.45 x chars. Thinking tokens stay in the context (fit with all output subtracted %.2f vs visible only %.2f tokens / char)." % (
        calib["n_steps_nothink"], calib["r_think_subtract_all_out"] or 0, calib["r_think_subtract_visible_out"] or 0))

    # ---- 1
    P("\n## 1. Coordinator vs children, per role\n")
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
        rows.append([g, len(ts), len(cs), sum(c["inp"] for c in cs), sum(c["cc1"] + c["cc5"] for c in cs), sum(c["cr"] for c in cs),
                     sum(c["out"] for c in cs), sum(c["think"] for c in cs), mfmt(u), pct(u, TOT),
                     ("%.0fk" % (statistics.median(A[id(t)] for t in ts) / 1e3) if g != "coordinator" else "-"),
                     ("%d" % statistics.median(len(t["calls"]) for t in ts) if g != "coordinator" else "-")])
    cs = [c for t in kids for c in t["calls"]]
    rows.append(["**all children**", len(kids), len(cs), sum(c["inp"] for c in cs), sum(c["cc1"] + c["cc5"] for c in cs), sum(c["cr"] for c in cs),
                 sum(c["out"] for c in cs), sum(c["think"] for c in cs), mfmt(KU), pct(KU, TOT), "%.0fk" % (statistics.median(A[id(t)] for t in kids) / 1e3),
                 "%d" % statistics.median(len(t["calls"]) for t in kids)])
    P(md(["group", "n", "API calls", "fresh input tok", "cache write tok", "cache read tok", "output tok", "of which thinking", "weighted M units", "share of all", "median units / child", "median calls / child"], rows))
    raw_all = sum(c["inp"] + c["cc1"] + c["cc5"] + c["cr"] + c["out"] for t in allt for c in t["calls"])
    P("Raw tokens (sum of the four usage fields, unweighted): coordinator %s M, children %s M; cache read is %s of all raw tokens but %s of weighted units; output is %s of raw tokens and %s of weighted units." % (
        mfmt(sum(c["inp"] + c["cc1"] + c["cc5"] + c["cr"] + c["out"] for t in co for c in t["calls"])),
        mfmt(sum(c["inp"] + c["cc1"] + c["cc5"] + c["cr"] + c["out"] for t in kids for c in t["calls"])),
        pct(sum(c["cr"] for t in allt for c in t["calls"]), raw_all), pct(sum(c["cr"] for t in allt for c in t["calls"]) * W_CR, TOT),
        pct(sum(c["out"] for t in allt for c in t["calls"]), raw_all), pct(sum(c["out"] for t in allt for c in t["calls"]) * W_OUT, TOT)))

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
                      max(version_of(t) for t in ts), sum(len(t["calls"]) for t in ts), mfmt(u), pct(u, KU), u])
    P(md(["task", "card status", "children", "max round v", "calls", "M units", "share of child units"], [r[:7] for r in trows[:18]]))
    n_done = sum(1 for r in trows if r[1] == "done")
    P("%d task ids (%d with card status done, %d other or none); full list in `tasks.csv`. Median units per task: %.2f M; the top 5 tasks hold %s of child units.\n" % (
        len(trows), n_done, len(trows) - n_done, statistics.median(r[7] for r in trows) / 1e6, pct(sum(r[7] for r in trows[:5]), KU)))
    with open(os.path.join(a.out, "tasks.csv"), "w", encoding="utf8") as fh:
        fh.write("task,card_status,children,max_round,calls,units\n")
        for r in trows:
            fh.write("%s,%s,\"%s\",%s,%s,%d\n" % (r[0], r[1], r[2], r[3], r[4], r[7]))
    rw = [t for t in kids if version_of(t) >= 2]
    P("Later rounds (children whose description ends in v2, v3 ...; the earlier round of such a task may lie before the window): %d of %d children, %s M units = %s of child units (a lower bound: a second round launched under a new description is not seen).\n" % (
        len(rw), len(kids), mfmt(sum(A[id(t)] for t in rw)), pct(sum(A[id(t)] for t in rw), KU)))

    # ---- 3
    P("\n## 3. Where the weighted units go (billed units distributed over what sits in the context; output over what was written)\n")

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
    rows = [[c] + [pct(aggs[k][c], sum(aggs[k].values())) for k in cols] for c in cats]
    P(md(["bucket"] + ["%s (%s M)" % (k, mfmt(sum(aggs[k].values()))) for k in cols], rows))

    # ---- 4
    R = tb.child_analytics(kids)
    P("\n## 4. Inside a child: tool results (%d finished children)\n" % len(kids))
    rows = []
    for k, v in sorted(R["tool"].items(), key=lambda kv: -kv[1]["units"])[:8]:
        rows.append([k, v["n"], int(v["tok"]), "%.0f" % (v["tok"] / max(v["n"], 1)), mfmt(v["units"]), pct(v["units"], KU)])
    P(md(["tool", "results", "tokens loaded", "tokens / result", "M units (load + carried reads)", "share of child units"], rows))
    P("A result is loaded once (cache write) and re-read at every later call of the same child; the units column includes that carrying.\n")
    rows = [[k, v["n"], int(v["tok"]), mfmt(v["units"]), pct(v["units"], KU)] for k, v in sorted(R["bash"].items(), key=lambda kv: -kv[1]["units"])[:12]]
    P("Bash results by the first command word (no arguments kept; `py:x` = python script x, `py:stdin` = inline script):\n")
    P(md(["verb", "results", "tokens loaded", "M units", "share of child units"], rows))
    rows = [[k, v["n"], int(v["tok"]), mfmt(v["units"]), pct(v["units"], KU)] for k, v in R["bash_lim"].items()]
    P("Bash results by whether the command limits its output (pipe into head / tail / grep / wc / sed ..., or -n / -m):\n")
    P(md(["command", "results", "tokens loaded", "M units", "share of child units"], rows))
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
    P("What-if: cap one Bash result at N tokens (модель, upper bound: the child never asks again for the cut part):\n")
    P(md(["cap, tokens / result", "Bash results above the cap", "units removed (M)", "share of child units", "share of all units"],
         [[c, nover[c], mfmt(save[c]), pct(save[c], KU), pct(save[c], TOT)] for c in caps]))

    # ---- 5
    P("\n## 5. Hook refusals, tool errors, retries, identical repeats (children)\n")
    rows = []
    for k, v in sorted(R["err"].items(), key=lambda kv: -kv[1]["n"]):
        rows.append([k, v["n"], int(v["tok"]), mfmt(v["units"], 3), mfmt(v["round_units"], 3), pct(v["round_units"], KU)])
    P(md(["error class (is_error result)", "n", "result tokens", "M units of the result (load + carried)", "M units of the call that issued it (one wasted round)", "share of child units"], rows))
    ne = sum(v["n"] for v in R["err"].values())
    err_round = sum(v["round_units"] for v in R["err"].values())
    P("All error rounds together: %d, %s M units = %s of child units (модель: the issuing call is the cost of a round; the result text itself is small). Hook refusals alone: %d.\n" % (
        ne, mfmt(err_round, 3), pct(err_round, KU), R["err"].get("hook", {"n": 0})["n"]))
    rows = [[k, v["n"], int(v["tok"]), mfmt(v["units"], 3), pct(v["units"], KU)] for k, v in R["repeat"].items()] or [["(none)", 0, 0, 0, "0%"]]
    P("Identical tool call (same tool, same input hash) repeated in the same child:\n")
    P(md(["kind", "n", "result tokens", "M units", "share of child units"], rows))
    ah = collections.Counter()
    for t in kids:
        for k, v in t["att_hooks"].items():
            ah[k] += v
    P("Hook attachments seen inside children: %s.\n" % (", ".join("%s / %s %d" % (k[0], k[1], v) for k, v in ah.most_common()) or "none"))
    # rounds forced by a hook that blocked the child's final report (SubagentStop): the call that follows the attachment
    rr_n = collections.Counter(); rr_u = collections.Counter(); rr_after = collections.Counter()
    for t in kids:
        for k, c in enumerate(t["calls"]):
            for kind, ch, ex_ in c["items"]:
                if kind == "att:hook_blocking_error":
                    ev = ex_[0] if ex_ else "?"
                    rr_n[ev] += 1
                    rr_u[ev] += units_of_call(c)
                    break
    for ev in rr_n:
        P("Rounds forced by a blocking hook result (`hook_blocking_error`, event %s): %d call(s), %s M units = %s of child units; children with at least one: %d of %d.\n" % (
            ev, rr_n[ev], mfmt(rr_u[ev], 3), pct(rr_u[ev], KU),
            sum(1 for t in kids if any(k == "att:hook_blocking_error" for c in t["calls"] for k, _, _ in c["items"])), len(kids)))
    hl, hn = hook_log_counts(a.hooklog, a.since, a.until)
    P("Hook block log `alpha-hook-blocks.jsonl` (all sessions, same window): %d rows. By hook / event / mode:\n" % hn)
    P(md(["hook", "event", "mode", "rows"], [[k[0], k[1], k[2], v] for k, v in hl.most_common(14)]))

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
    P("File reads through Read / cat / sed / head / tail / nl load %d tokens in all children. The second and later read of the same path in one child: %d reads, %d tokens, %s M units = %s of child units (upper bound of waste: a later read of another range of a long file is counted too).\n" % (
        int(tot_read_tok), tn, int(tt), mfmt(rr_units), pct(rr_units, KU)))
    P(md(["path (repo-relative)", "re-reads", "tokens", "M units"], [[k[:70], v["n"], int(v["tok"]), mfmt(v["units"], 3)] for k, v in sorted(rr.items(), key=lambda kv: -kv[1]["units"])[:10]]))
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
    vu = sum(A[id(t)] for t in kids if role_of(t) == "verifier")
    P("Verifier reads of files the executor of the same task also read: %d of %d verifier read tokens, %s M units = %s of verifier units (the verifier may need the file again: upper bound).\n" % (
        int(ov_tok), int(vtok), mfmt(ov_units), pct(ov_units, vu)))

    # ---- 7
    P("\n## 7. Coordinator context\n")
    ca = aggs["coordinator"]
    P(md(["bucket", "share of coordinator units", "M units"], [[c, pct(v, CU), mfmt(v)] for c, v in ca.most_common(12)]))
    ctxs = [ctx_of(c) for t in co for c in t["calls"]]
    P("Coordinator calls %d; context per call: median %d tokens, p90 %d, max %d; cache read is %s of its weighted units (the whole context is re-read at every call).\n" % (
        len(ctxs), statistics.median(ctxs), sorted(ctxs)[int(.9 * len(ctxs))], max(ctxs), pct(sum(c["cr"] for t in co for c in t["calls"]) * W_CR, CU)))
    nt = 0
    for t in co:
        for c in t["calls"]:
            for k, ch, e in c["items"]:
                if k == "user_text" and e == "task-notification":
                    nt += 1
    P("Child reports arrive as `task-notification` user text: %d of them in the window.\n" % nt)

    # ---- 8
    P("\n## 8. Pointer vs pasted brief\n")
    ex = [t for t in kids if role_of(t) == "executor"]
    vf = [t for t in kids if role_of(t) == "verifier"]
    feats = {id(t): tb.brief_features(t["brief"] or "") for t in kids}
    P("Executor briefs: %d, characters min %d / median %d / max %d; verifier briefs %d: min %d / median %d / max %d. Briefs with a fenced block, a quote line or a table: %d of %d. Briefs naming a `kb/task/TK-N.md` card: %d of %d executor, %d of %d verifier. **No brief in the window pastes long text, so there is no pasted arm to compare with**; what follows is a slope inside pointer-style briefs and the cost of pointer and text, not a pointer-vs-paste contrast.\n" % (
        len(ex), min(feats[id(t)]["chars"] for t in ex), statistics.median(feats[id(t)]["chars"] for t in ex), max(feats[id(t)]["chars"] for t in ex),
        len(vf), min(feats[id(t)]["chars"] for t in vf), statistics.median(feats[id(t)]["chars"] for t in vf), max(feats[id(t)]["chars"] for t in vf),
        sum(1 for t in kids if feats[id(t)]["fenced"] + feats[id(t)]["quoted"] + feats[id(t)]["table"] > 0), len(kids),
        sum(feats[id(t)]["taskfile"] for t in ex), len(ex), sum(feats[id(t)]["taskfile"] for t in vf), len(vf)))

    def match(r, p):
        return r == p or r.endswith("/" + p) or p.endswith("/" + r) or r.startswith(p.rstrip("/") + "/")
    rows = []
    for role, ts in (("executor", ex), ("verifier", vf)):
        npt, nrd, tokr, share = [], [], [], []
        for t in ts:
            pointed = set(x.replace("\\", "/") for x in tb.PATH_RE.findall(t["brief"] or ""))
            rp = kid_paths.get(t["aid"], {})
            hit = [p for p in pointed if any(match(r, p) for r in rp)]
            tk_hit = sum(tkn for r, tkn in rp.items() if any(match(r, p) for p in pointed))
            npt.append(len(pointed)); nrd.append(len(hit)); tokr.append(tk_hit)
            share.append(tk_hit * (W_CC1 + W_CR * (len(t["calls"]) / 2)) / A[id(t)])
        bt = [feats[id(t)]["chars"] * 0.45 for t in ts]
        rows.append([role, len(ts), "%.0f" % statistics.median(bt), statistics.median(npt), statistics.median(nrd), "%.0f" % statistics.median(tokr),
                     "%.0f" % (sum(tokr) / len(ts)), "%.1f%%" % (100 * statistics.median(share))])
    P("What the pointers make a child load (Read or Bash read of a path named in the brief), per child:\n")
    P(md(["role", "n", "brief text, tokens (chars x 0.45)", "paths named in brief (median)", "of them read by the child (median)", "tokens loaded from them, median", "mean", "their cost, % of child units (median; carry modeled as half the calls)"], rows))
    for role, ts in (("executor", ex), ("verifier", vf)):
        us = [A[id(t)] for t in ts]
        rho = lambda xs: ("%.2f" % tb.spearman(xs, us)) if tb.spearman(xs, us) is not None else "n/a"
        P("%s: Spearman rho of child weighted units vs brief characters = %s; vs paths named = %s; vs API calls = %s (n=%d; a correlation, not a cause; inside short pointer-style briefs).\n" % (
            role, rho([feats[id(t)]["chars"] for t in ts]), rho([feats[id(t)]["n_paths"] for t in ts]), rho([len(t["calls"]) for t in ts]), len(ts)))
    rows = []
    for lab, sel in (("executor Type: edit", [t for t in ex if feats[id(t)]["ttype"] == "edit"]), ("executor Type: run", [t for t in ex if feats[id(t)]["ttype"] == "run"]),
                     ("executor Type: read or none", [t for t in ex if feats[id(t)]["ttype"] in ("read", "none")]),
                     ("executor round v1", [t for t in ex if version_of(t) == 1]), ("executor round v2+", [t for t in ex if version_of(t) >= 2]),
                     ("verifier Type: read", [t for t in vf if feats[id(t)]["ttype"] == "read"]), ("verifier Type: none", [t for t in vf if feats[id(t)]["ttype"] == "none"])):
        if sel:
            rows.append([lab, len(sel), "%.0f" % statistics.median(feats[id(t)]["chars"] for t in sel), "%.0fk" % (statistics.median(A[id(t)] for t in sel) / 1e3),
                         "%d" % statistics.median(len(t["calls"]) for t in sel)])
    P(md(["stratum", "n", "median brief chars", "median units / child", "median calls"], rows))
    sp = [x for t in co for x in t["spawns"]]
    ag_u = sum(v for t in co for k, v in dec[id(t)][0].items() if k in ("out:tu:Agent", "in:assistant_out:tu:Agent"))
    rem = [len(t["calls"]) - x["call"] for t in co for x in t["spawns"]]
    mrem = statistics.median(rem) if rem else 0
    kc = statistics.median(len(t["calls"]) for t in kids)
    P("Coordinator side: %d Agent calls (spawns and resumes), prompt characters median %d. They cost the coordinator %s M units (written at 5.0, then carried through the rest of the session) = %s of coordinator units and %s of all units: %.0fk units per call against %.0fk units per finished child. Median coordinator calls remaining after a spawn: %d; median calls of a child: %d.\n" % (
        len(sp), statistics.median(x["chars"] for x in sp) if sp else 0, mfmt(ag_u), pct(ag_u, CU), pct(ag_u, TOT), ag_u / max(len(sp), 1) / 1e3, KU / len(kids) / 1e3, mrem, kc))
    P("Per token of text (модель from the measured medians): written by the coordinator into a brief = %.1f + %.1f + 0.1 x %d = %.0f units; the same token delivered by a file the child reads = 2.0 + 0.1 x %d = %.1f units, in the child only. The saving exists only when the file already exists: a file the coordinator writes with Write costs the same as the brief text.\n" % (
        W_OUT, W_CC1, mrem, W_OUT + W_CC1 + 0.1 * mrem, kc, W_CC1 + 0.1 * kc))

    with open(os.path.join(a.out, "children.csv"), "w", encoding="utf8") as fh:
        fh.write("agent,role,task,round,calls,wall_min,units,boot_ctx_tokens,brief_chars,brief_paths,brief_type,output_tokens,thinking_tokens\n")
        for t in kids:
            f = feats[id(t)]
            w = (datetime.datetime.fromisoformat(t["calls"][-1]["ts"].replace("Z", "+00:00")) - datetime.datetime.fromisoformat(t["calls"][0]["ts"].replace("Z", "+00:00"))).total_seconds() / 60
            fh.write("%s,%s,%s,%d,%d,%.1f,%d,%d,%d,%d,%s,%d,%d\n" % (t["aid"], role_of(t), task_of(t), version_of(t), len(t["calls"]), w, A[id(t)], t["boot_ctx"], f["chars"], f["n_paths"], f["ttype"],
                                                                 sum(c["out"] for c in t["calls"]), sum(c["think"] for c in t["calls"])))

    # ---- 8b long contexts
    P("\n## 8b. Long contexts and long children\n")
    rows = []
    ctxk = {}
    for th in (60e3, 100e3, 150e3, 200e3):
        sel = [(t, c) for t in kids for c in t["calls"] if ctx_of(c) > th]
        u = sum(tb.units_of(c) for t, c in sel)
        carry = sum(max(c["cr"] - th, 0) * W_CR for t, c in sel) + sum(max(c["cr"] - th, 0) * W_CR for t in co for c in t["calls"] if ctx_of(c) > th and False)
        ctxk[th] = carry
        rows.append(["%dk" % (th / 1e3), len(sel), len(set(id(t) for t, c in sel)), mfmt(u), pct(u, KU), pct(u, TOT), mfmt(carry), pct(carry, TOT)])
    P(md(["context per call above", "child calls", "children", "units billed in those calls (M)", "share of child units", "share of all", "of which cache reads of the part above the threshold (M)", "share of all"], rows))
    rows = []
    byi = collections.defaultdict(list)
    for t in kids:
        for i, c in enumerate(t["calls"]):
            byi[min(i // 20, 7)].append(tb.units_of(c))
    for k in sorted(byi):
        rows.append(["%d-%s" % (k * 20, "end" if k == 7 else k * 20 + 19), len(byi[k]), "%.0fk" % (statistics.mean(byi[k]) / 1e3)])
    P(md(["call index in a child", "calls", "mean units per call"], rows))
    ex2 = [t for t in ex if version_of(t) >= 2]
    ex1 = [t for t in ex if version_of(t) == 1]
    P("Executors by round: v1 %d children, median %.0fk units, median %d calls; v2+ %d children, median %.0fk units, median %d calls, together %s M units = %s of all units.\n" % (
        len(ex1), statistics.median(A[id(t)] for t in ex1) / 1e3, statistics.median(len(t["calls"]) for t in ex1),
        len(ex2), statistics.median(A[id(t)] for t in ex2) / 1e3 if ex2 else 0, statistics.median(len(t["calls"]) for t in ex2) if ex2 else 0,
        mfmt(sum(A[id(t)] for t in ex2)), pct(sum(A[id(t)] for t in ex2), TOT)))
    nskill = sum(1 for t in kids for x in t["tool_uses"] if x["name"] == "Skill")
    P("Skill tool calls in all %d children: %d (the skill listing is loaded into every child's boot context).\n" % (len(kids), nskill))

    # ---- 9
    P("\n## 9. Avoidable candidates (share of ALL units = coordinator + finished children; %s M units)\n" % mfmt(TOT))
    kb = collections.Counter()
    for t in kids:
        for k, v in dec[id(t)][0].items():
            kb[cat_of(k)] += v
    cb = collections.Counter()
    for t in co:
        for k, v in dec[id(t)][0].items():
            cb[k] += v
    cand = [
        ("child: Bash results above a 2k-token cap (upper bound)", save[2000]),
        ("child: Bash results, all", R["tool"]["Bash"]["units"]),
        ("child: Bash commands with no output limiter (results, load + carry)", R["bash_lim"].get("unlimited", {"units": 0})["units"]),
        ("child: boot excluding system prompt + tool schemas", sum(v for k, v in kb.items() if k.startswith("boot:") and "system prompt" not in k)),
        ("child: boot AGENTS.md / CLAUDE.md files", kb["boot: AGENTS.md / CLAUDE.md files"]),
        ("child: boot skill listing", kb["boot: skill listing"]),
        ("child: thinking carried (not produced)", sum(v for t in kids for k, v in dec[id(t)][0].items() if k == "in:assistant_out:thinking")),
        ("child: thinking produced", sum(v for t in kids for k, v in dec[id(t)][0].items() if k == "out:thinking")),
        ("child: inline scripts written (heredoc python), produced + carried", kb["tool calls written: inline scripts (python - <<EOF)"]),
        ("child: cards / docs written, produced + carried", kb["tool calls written: cards / docs (heredoc, Write, Edit)"]),
        ("coordinator: child reports (task-notification) carried", sum(v for k, v in cb.items() if k.startswith("in:user_text:task-notification"))),
        ("coordinator: Agent briefs written + carried", ag_u),
        ("coordinator: per-turn reminders (output_style + hook context)", sum(v for k, v in cb.items() if k in ("in:att:output_style", "in:att:hook_additional_context"))),
        ("coordinator: cache re-writes", cb["cache_rewrite_excess"]),
        ("rework rounds (v2+ children)", sum(A[id(t)] for t in rw)),
        ("error and hook-refusal rounds (issuing call)", err_round),
        ("rounds forced by a blocking hook on the child report (SubagentStop)", sum(rr_u.values())),
        ("hook refusals of a tool call (issuing call)", R["err"].get("hook", {"round_units": 0})["round_units"]),
        ("child calls: cache reads of context above 100k tokens (carry beyond 100k)", ctxk[100e3]),
        ("executor rounds v2+ (all their units)", sum(A[id(t)] for t in ex2)),
        ("re-reads of a path inside a child", rr_units),
        ("verifier reads of files its executor read", ov_units),
    ]
    P("Rows overlap (a Bash result is also part of the carry above 100k and of a v2+ executor round): never add them up. Rows marked upper bound assume the cut removes the whole pool at no side cost; the side cost was not measured.\n")
    P(md(["candidate", "M units", "share of all"], [[c[0], mfmt(c[1]), pct(c[1], TOT)] for c in sorted(cand, key=lambda x: -x[1])]))
    with open(os.path.join(a.out, "tables.md"), "w", encoding="utf8") as fh:
        fh.write("\n".join(out))
    with open(os.path.join(a.out, "calib.json"), "w", encoding="utf8") as fh:
        json.dump(calib, fh, indent=1)
    sys.stdout.write("\n".join(out) + "\n")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("--since", default="2026-12-12T00:00:00Z")
    ap.add_argument("--scan-since", dest="scan_since", default="")
    ap.add_argument("--until", default="2026-12-14T09:25:00Z")
    ap.add_argument("--cards", default="")
    ap.add_argument("--hooklog", default="")
    ap.add_argument("--out", required=True)
    ap.add_argument("--cache", default="", help="pickle of the scan (iteration speed); not committed")
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    trs, calib = tb.load_scan(a)
    report(trs, calib, a)


if __name__ == "__main__":
    main()
