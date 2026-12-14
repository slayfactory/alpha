#!/usr/bin/env python3
"""TK-1086: where the tokens go. Streams Claude Code transcripts (stdlib only), prints COUNTS only.

Never prints or stores transcript text: per entry it keeps lengths (chars), token usage, tool names,
file paths of Read calls, a hash of tool inputs. The brief of a child is reduced to numbers.

Units (labelled "модель" in the card): weighted units = input-token equivalents with the public
prompt-cache ratios: fresh input 1.0, cache read 0.1, cache write 1h 2.0 / 5m 1.25, output 5.0.
Prices per model are not in the transcript, so no money is computed.

Attribution of context (measured): the growth of the context between two API calls
(input + cache_create + cache_read) is the output of the previous call plus what arrived in between
(tool results, attachments, user text); the part that is not the previous output is split over the
arrivals by their char length. An arrival is then paid once as cache write and re-read (0.1) at every
later call of the same transcript. Whatever the billed usage has beyond that model is a cache re-write
("cache miss") bucket.

usage: python tokens_breakdown.py --root <projects/C--visual-projects-alpha> --since 2026-12-12T00:00:00Z \
           --cards <repo>/kb/task --out <dir>
"""
import argparse
import collections
import glob
import hashlib
import json
import os
import re
import statistics
import sys

# USD per million tokens at list price, global inference, standard speed. Source: Anthropic pricing page
# https://platform.claude.com/docs/en/about-claude/pricing (model pricing table; read 2026-12-14). Cache read is 0.05x input for
# Sonnet 5.5 and Opus 5.5 and 0.025x for Fable 5.2 (not 0.1x). The page states: Claude 4.6 and later models except Haiku 5.5 include the
# full 1M context at standard pricing (no surcharge above 200k). Haiku 5.5 is priced higher for prompts over 100k tokens.
PRICES = {
    "claude-sonnet-5-5": dict(inp=2.0, cc5=2.5, cc1=4.0, cr=0.10, out=10.0),
    "claude-opus-5-5": dict(inp=4.0, cc5=5.0, cc1=8.0, cr=0.20, out=20.0),
    "claude-fable-5-2": dict(inp=8.0, cc5=10.0, cc1=16.0, cr=0.20, out=40.0),
    "claude-haiku-5-5": dict(inp=0.10, cc5=0.125, cc1=0.20, cr=0.01, out=0.50),
}
HAIKU_OVER_100K = dict(inp=0.50, cc5=0.625, cc1=1.0, cr=0.05, out=2.5)
# the first meter of this card (one price for every model, public cache ratios of older models); kept for the sensitivity line
LEGACY = dict(inp=1.0, cc5=1.25, cc1=2.0, cr=0.1, out=5.0)
METER = {"name": "usd"}
UNPRICED = set()


def rate(c):
    """price per token of one call under the active meter (USD, or legacy input-token equivalents)."""
    if METER["name"] == "legacy":
        return {k: v for k, v in LEGACY.items()}
    m = c.get("model", "")
    p = PRICES.get(m)
    if p is None:
        UNPRICED.add(m)
        p = PRICES["claude-opus-5-5"]
    if m == "claude-haiku-5-5" and c["inp"] + c["cc1"] + c["cc5"] + c["cr"] > 100000:
        p = HAIKU_OVER_100K
    return {k: v / 1e6 for k, v in p.items()}
TK_RE = re.compile(r"TK-\d+")
PATH_RE = re.compile(r"(?<![\w/.-])((?:kb|docs|tools|src|data|\.claude|tests|scripts)/[\w./+-]*[\w/])")
TYPE_RE = re.compile(r"(?im)^\W*Type:\s*(read|edit|run)\b")
HOOK_RE = re.compile(r"hook", re.I)


def tlen(x):
    """chars of a tool-result content (str | list of blocks)."""
    if x is None:
        return 0
    if isinstance(x, str):
        return len(x)
    n = 0
    for b in x:
        if isinstance(b, dict):
            if b.get("type") == "text":
                n += len(b.get("text", ""))
            elif b.get("type") == "image":
                n += 1500  # an image: flat guess in chars, counted separately below
            else:
                n += len(json.dumps(b, ensure_ascii=False))
        else:
            n += len(str(b))
    return n


def err_text(x):
    if isinstance(x, str):
        return x
    if isinstance(x, list):
        return " ".join(b.get("text", "") for b in x if isinstance(b, dict))
    return ""


def norm_path(p, cwd):
    """repo-relative form; worktree roots collapse so the same file read from two worktrees is one path."""
    if not p:
        return ""
    p = p.replace("\\", "/")
    c = (cwd or "").replace("\\", "/").rstrip("/")
    if c and p.lower().startswith(c.lower() + "/"):
        return p[len(c) + 1:]
    m = re.search(r"/(?:\.claude/worktrees/[^/]+|worktrees/[^/]+/[^/]+)/(.*)$", p)
    if m:
        return m.group(1)
    m = re.match(r"(?i)^[a-z]:/visual projects/alpha/(.*)$", p)
    if m:
        return m.group(1)
    return p



READ_VERBS = {"cat", "head", "tail", "sed", "nl", "less", "more", "bat", "awk"}
SEARCH_VERBS = {"grep", "rg", "egrep"}
PATHISH = re.compile(r"(?:^|/)[\w.@-]+\.(?:py|md|rs|sh|json|jsonl|csv|toml|txt|yml|yaml|log|rs|c|h)$|^(?:kb|docs|tools|src|data|\.claude|tests)/")
LIMIT_HEADS = {"tail", "head", "grep", "rg", "wc", "awk", "cut", "sed", "sort", "uniq", "jq"}
DOC_EXT = (".md", ".json", ".csv", ".txt", ".yml", ".yaml")
CODE_EXT = (".py", ".rs", ".sh", ".toml", ".js", ".ts", ".c", ".h")


def path_class(rel):
    r = rel.lower()
    if r.startswith(("kb/", "docs/", ".claude/")) or r.endswith(DOC_EXT):
        return "doc"
    if r.endswith(CODE_EXT):
        return "code"
    return "other"


def bash_info(cmd):
    """verbs of a shell command (no arguments except a python / bash script base name), a limiter flag,
    and the heredoc (body chars, target class). Never keeps argument text."""
    hd = re.search(r"<<-?\s*['\"]?\w+", cmd)
    pre = cmd[:hd.start()] if hd else cmd
    heads = []
    segs = re.split(r"&&|\|\||;|\|", pre)
    for i, seg in enumerate(segs):
        w = seg.strip().split()
        while w and re.match(r"^\w+=", w[0]):
            w = w[1:]
        if not w:
            continue
        h = os.path.basename(w[0].strip("\"'")).lower() or "?"
        if h in ("python", "python3", "py") and len(w) > 1:
            a1 = [x for x in w[1:] if not x.startswith("-")][:1]
            h = "py:" + (os.path.basename(a1[0].strip("\"'")) if a1 else "stdin")
            if len(w) > 1 and w[1] == "-c":
                h = "py:-c"
        elif h in ("bash", "sh") and len(w) > 1:
            h = "sh:" + os.path.basename(w[1].strip("\"'"))
        elif h == "git" and len(w) > 1:
            h = "git " + w[1]
        heads.append(h)
    # a "cd x && cmd" is not a limiter; limiter = pipe into head / tail / grep ...
    limited = bool(re.search(r"\|\s*(?:%s)\b" % "|".join(LIMIT_HEADS), pre)) or bool(re.search(r"\s(?:-n\s*\d|--max-count|-m\s*\d)", pre))
    redirect = bool(re.search(r">\s*/dev/null|>\s*\S", pre))
    reads, searches = [], []
    for seg in segs:
        w = seg.strip().split()
        if not w:
            continue
        h = os.path.basename(w[0].strip("\"'")).lower()
        gh = h == "git" and len(w) > 1 and w[1] in ("show", "diff", "log", "blame")
        if h in READ_VERBS or gh or h in SEARCH_VERBS:
            for x in w[1:]:
                x = x.strip("\"'")
                if x.startswith("-") or x.startswith("http"):
                    continue
                if ":" in x and not re.match(r"^[A-Za-z]:[/\\]", x):
                    x = x.split(":", 1)[1]
                if PATHISH.search(x):
                    (searches if h in SEARCH_VERBS else reads).append(x.replace("\\", "/"))
    reads, searches = reads[:6], searches[:6]
    hdoc = None
    if hd:
        tgt = re.search(r"(?:>>?|tee(?:\s+-a)?)\s+[\"']?([^\s\"'|;&<]+)", pre)
        if tgt:
            cls = "file-" + path_class(tgt.group(1))
        elif any(h.startswith("py:") for h in heads) or any(h in ("python", "python3") for h in heads):
            cls = "script"
        else:
            cls = "other"
        hdoc = (len(cmd) - hd.start(), cls)
    return heads[:6], limited, redirect, hdoc, reads, searches


def err_class(txt):
    t = txt[:800]
    if HOOK_RE.search(t):
        return "hook"
    for name, pat in (("not read first", r"has not been read|not been read"), ("no such file", r"No such file|does not exist|not found|ENOENT"),
                      ("edit mismatch", r"String to replace|old_string|not unique"), ("timeout", r"timed out|Timeout"),
                      ("denied", r"denied|permission|not allowed|Permission"), ("too large", r"too large|exceeds|too long"),
                      ("exit code", r"Exit code|exit code|returned non-zero")):
        if re.search(pat, t):
            return name
    return "other"


def utag(txt):
    m = re.match(r"\s*<([A-Za-z][\w-]{0,40})", txt)
    return m.group(1) if m else "plain"


def brief_features(txt):
    n = len(txt)
    fenced = sum(len(m.group(0)) for m in re.finditer(r"```.*?```", txt, re.S))
    quoted = sum(len(l) for l in txt.splitlines() if l.lstrip().startswith(">"))
    table = sum(len(l) for l in txt.splitlines() if l.lstrip().startswith("|"))
    paths = set(PATH_RE.findall(txt))
    taskfile = bool(re.search(r"kb/task/TK-\d+", txt))
    tm = TYPE_RE.search(txt)
    return dict(chars=n, fenced=fenced, quoted=quoted, table=table, n_paths=len(paths),
                taskfile=taskfile, ttype=(tm.group(1).lower() if tm else "none"))


def scan(path, since):
    """One transcript -> compact table. Returns None if no assistant call at all."""
    calls = []            # one per distinct API message id
    pending = []          # arrivals since the last call: [kind, chars, extra]
    cur_id = None
    tool_map = {}         # tool_use_id -> (name, sig, call_idx, rel_path, offlim)
    tool_uses = []        # per tool_use: dict(name, sig, call, rel, key, id)
    results = {}          # tool_use_id -> dict(is_error, hook, chars)
    brief = None
    first_user_seen = False
    spawns = []           # Agent tool_uses (coordinator): id, call, prompt chars, desc
    cwd = None
    kinds_err = collections.Counter()
    att_hooks = collections.Counter()
    with open(path, encoding="utf8", errors="replace") as fh:
        for line in fh:
            try:
                d = json.loads(line)
            except ValueError:
                continue
            t = d.get("type")
            if cwd is None and d.get("cwd"):
                cwd = d["cwd"]
            if t == "assistant":
                m = d.get("message") or {}
                u = m.get("usage") or {}
                mid = m.get("id") or d.get("requestId") or d.get("uuid")
                if m.get("model") in (None, "<synthetic>"):
                    continue
                if mid != cur_id:
                    cur_id = mid
                    cc = u.get("cache_creation") or {}
                    cc1 = cc.get("ephemeral_1h_input_tokens", 0) or 0
                    cc5 = cc.get("ephemeral_5m_input_tokens", 0) or 0
                    ccall = u.get("cache_creation_input_tokens", 0) or 0
                    if ccall > cc1 + cc5:
                        cc5 += ccall - cc1 - cc5
                    calls.append(dict(
                        ts=d.get("timestamp", ""), model=m.get("model", ""),
                        inp=u.get("input_tokens", 0) or 0, cc1=cc1, cc5=cc5,
                        cr=u.get("cache_read_input_tokens", 0) or 0,
                        out=u.get("output_tokens", 0) or 0,
                        think=((u.get("output_tokens_details") or {}).get("thinking_tokens", 0) or 0),
                        items=pending, ochars=collections.Counter(), ntool=0))
                    pending = []
                else:
                    c0 = calls[-1]
                    c0["out"] = max(c0["out"], u.get("output_tokens", 0) or 0)
                    c0["think"] = max(c0["think"], (u.get("output_tokens_details") or {}).get("thinking_tokens", 0) or 0)
                cl = calls[-1]
                for b in (m.get("content") or []):
                    bt = b.get("type")
                    if bt == "text":
                        cl["ochars"]["text"] += len(b.get("text", ""))
                    elif bt == "thinking":
                        cl["ochars"]["thinking"] += len(b.get("thinking", ""))
                    elif bt == "tool_use":
                        inp = b.get("input") or {}
                        name = b.get("name", "?")
                        js = json.dumps(inp, ensure_ascii=False, sort_keys=True)
                        rel = ""
                        key = None
                        info = {}
                        okey = "tu:" + name
                        if name == "Read":
                            rel = norm_path(inp.get("file_path", ""), cwd)
                            key = (rel, inp.get("offset"), inp.get("limit"))
                            info["partial"] = inp.get("offset") is not None or inp.get("limit") is not None
                        elif name in ("Write", "Edit", "NotebookEdit", "MultiEdit"):
                            rel = norm_path(inp.get("file_path", "") or inp.get("notebook_path", ""), cwd)
                            okey = "tu:%s:%s" % (name, path_class(rel))
                        elif name == "Bash":
                            heads, limited, redirect, hdoc, rds, srs = bash_info(str(inp.get("command", "")))
                            info.update(heads=heads, limited=limited, redirect=redirect, chars=len(str(inp.get("command", ""))),
                                        reads=[norm_path(x, cwd) for x in rds], searches=[norm_path(x, cwd) for x in srs])
                            if hdoc:
                                cl["ochars"]["tu:Bash-heredoc:" + hdoc[1]] += hdoc[0]
                                cl["ochars"]["tu:Bash"] += max(len(js) - hdoc[0], 1)
                                okey = None
                            info["heredoc"] = hdoc
                        if okey:
                            cl["ochars"][okey] += len(js)
                        cl["ntool"] += 1
                        sig = hashlib.md5(js.encode("utf8", "replace")).hexdigest()[:12]
                        tool_map[b.get("id")] = (name, len(calls) - 1)
                        tool_uses.append(dict(name=name, sig=sig, call=len(calls) - 1, rel=rel, key=key, id=b.get("id"), info=info))
                        if name in ("Agent", "Task"):
                            spawns.append(dict(id=b.get("id"), call=len(calls) - 1,
                                               chars=len(str(inp.get("prompt", ""))),
                                               desc=str(inp.get("description", ""))[:120],
                                               keys=sorted(inp.keys())))
            elif t == "user":
                c = (d.get("message") or {}).get("content")
                if isinstance(c, str):
                    if not first_user_seen and not calls:
                        brief = c
                        first_user_seen = True
                        pending.append(["brief", len(c), None])
                    else:
                        pending.append(["user_text", len(c), utag(c)])
                elif isinstance(c, list):
                    for x in c:
                        xt = x.get("type")
                        if xt == "tool_result":
                            tid = x.get("tool_use_id")
                            nm = tool_map.get(tid, ("?", -1))[0]
                            ch = tlen(x.get("content"))
                            iserr = bool(x.get("is_error"))
                            hk = False
                            ek = None
                            if iserr:
                                ek = err_class(err_text(x.get("content")))
                                hk = ek == "hook"
                            results[tid] = dict(is_error=iserr, hook=hk, chars=ch, ek=ek)
                            pending.append(["tool_result", ch, (nm, tid, iserr, hk)])
                        elif xt == "text":
                            if not first_user_seen and not calls:
                                brief = x.get("text", "")
                                first_user_seen = True
                                pending.append(["brief", len(brief), None])
                            else:
                                pending.append(["user_text", len(x.get("text", "")), utag(x.get("text", ""))])
            elif t == "attachment":
                a = d.get("attachment") or {}
                at = a.get("type", "?")
                r = d.get("rendered")
                ch = len(json.dumps(r, ensure_ascii=False)) if r is not None else 0
                hk_extra = None
                if at in ("hook_blocking_error", "hook_cancelled", "hook_additional_context"):
                    att_hooks[(at, a.get("hookEvent", "?"))] += 1
                    hk_extra = (a.get("hookEvent", "?"), str(a.get("hookName", "?"))[:60])
                if ch:
                    pending.append(["att:" + at, ch, hk_extra])
    if not calls:
        return None
    return dict(path=path, calls=calls, tool_uses=tool_uses, results=results, brief=brief,
                spawns=spawns, cwd=cwd, att_hooks=att_hooks)


def ctx_of(c):
    return c["inp"] + c["cc1"] + c["cc5"] + c["cr"]


def units_of(c):
    r = rate(c)
    return c["inp"] * r["inp"] + c["cr"] * r["cr"] + c["cc5"] * r["cc5"] + c["cc1"] * r["cc1"] + c["out"] * r["out"]


def calibrate(trs):
    """tokens per char by arrival kind, from steps with ONE arrival and no thinking in the previous call."""
    by = collections.defaultdict(list)
    thk = collections.defaultdict(list)
    for tr in trs:
        cs = tr["calls"]
        for k in range(1, len(cs)):
            it = cs[k]["items"]
            if len(it) != 1 or it[0][1] < 200:
                continue
            g = ctx_of(cs[k]) - ctx_of(cs[k - 1]) - cs[k - 1]["out"]
            g2 = ctx_of(cs[k]) - ctx_of(cs[k - 1]) - (cs[k - 1]["out"] - cs[k - 1]["think"])
            if g <= 0 and g2 <= 0:
                continue
            kind = it[0][0] + (":" + it[0][2][0] if it[0][0] == "tool_result" else "")
            if cs[k - 1]["think"] == 0:
                by[kind].append(g / it[0][1])
            else:
                thk[kind].append((g / it[0][1], g2 / it[0][1]))
    return by, thk


def attribute(tr, r_default, r_kind):
    """Per call k>=1: arrivals = [(kind, extra, tokens)] summing to the context growth since call k-1.
    The previous output is its own arrival (assistant_out); the rest is split over the arrivals by chars."""
    cs = tr["calls"]
    n = len(cs)
    tr["boot_ctx"] = ctx_of(cs[0])
    tr["neg_growth"] = 0
    tr["boot_est"] = [(kind, extra, ch * r_kind.get(kind, r_default)) for kind, ch, extra in cs[0]["items"]]
    for k in range(1, n):
        raw = ctx_of(cs[k]) - ctx_of(cs[k - 1])
        if raw < 0:
            tr["neg_growth"] += 1
        G = max(raw, 0)
        ao = min(cs[k - 1]["out"], G)
        its = cs[k]["items"]
        tot = sum(i[1] for i in its)
        arr = [("assistant_out", None, ao)]
        rem = G - ao
        if rem > 0:
            if tot > 0:
                arr += [(kind, extra, rem * ch / tot) for kind, ch, extra in its]
            else:
                arr.append(("unattributed", None, rem))
        cs[k]["arr"] = arr
        cs[k]["G"] = G


def cut_coordinator(trs, since, until):
    """coordinator sessions are cut call by call at BOTH ends of the window, [since, until), before attribution (TK-1093: a session that began before `since`
    but kept working inside the window used to drop out whole, so a late-start window had no coordinator and the report died); children are left whole and
    judged by select_window. The call indexes of `tool_uses` / `spawns` are shifted by the calls dropped before `since`; entries of dropped calls go.
    `dropped_before` = the calls before `since` (their context is carried into the first kept call: decompose labels it, it is not «system + tools»)."""
    for tr in trs:
        if not tr["is_sub"]:
            n0 = sum(1 for c in tr["calls"] if c["ts"] < since)
            tr["calls"] = [c for c in tr["calls"] if since <= c["ts"] < until]
            tr["dropped_before"] = tr.get("dropped_before", 0) + n0
            if n0:
                for key in ("tool_uses", "spawns"):
                    tr[key] = [dict(x, call=x["call"] - n0) for x in tr[key] if x["call"] >= n0]
    return [tr for tr in trs if tr["calls"]]


def select_window(trs, since, until):
    """State at the cut `until` (ISO UTC strings; they compare as text). Independent of the live state of any meta.json:
    - coordinator session: counted when it has a call in [since, until) (its calls are already cut at both ends by cut_coordinator, so its first one lies there);
    - child: counted when its first call lies in [since, until) AND its last call lies before `until` AND meta says finished
      ('finished at the cut'; a child whose last call is at or after the cut was still running at the cut, whatever its
      meta says now); a started-but-not-finished child goes to `open_at_cut` with the units it had spent before the cut.
    Returns dict(co=[...], kids=[...], open_at_cut=[...])."""
    co, kids, op = [], [], []
    for t in trs:
        cs = t["calls"]
        if not cs or not (since <= cs[0]["ts"] < until):
            continue
        if not t["is_sub"]:
            co.append(t)
        elif cs[-1]["ts"] < until and t["meta"].get("finished") is True:
            kids.append(t)
        else:
            op.append(t)
    return dict(co=co, kids=kids, open_at_cut=op)


def load_scan(a):
    """scan (or load the cache), calibrate, attribute."""
    import pickle
    if a.cache and os.path.exists(a.cache):
        with open(a.cache, "rb") as fh:
            trs = pickle.load(fh)["trs"]
        for tr in trs:
            tr.setdefault("aid", os.path.basename(tr["path"])[:-6])
    else:
        top = sorted(glob.glob(os.path.join(a.root, "*.jsonl")))
        subs = sorted(glob.glob(os.path.join(a.root, "*", "subagents", "agent-*.jsonl")))
        trs = []
        if getattr(a, "kids_only", False):
            top = []
        for p in top + subs:
            tr = scan(p, a.since)
            if tr is None:
                continue
            first = tr["calls"][0]["ts"]
            last = tr["calls"][-1]["ts"]
            is_sub = p in subs
            lo = getattr(a, "scan_since", "") or a.since
            if is_sub:
                if not (lo <= first < a.until):
                    continue
            else:
                if last < lo or first >= a.until:
                    continue
            tr["is_sub"] = is_sub
            tr["sid"] = os.path.basename(os.path.dirname(os.path.dirname(p))) if is_sub else os.path.basename(p)[:-6]
            tr["aid"] = os.path.basename(p)[:-6] if is_sub else tr["sid"]
            tr["meta"] = {}
            if is_sub:
                try:
                    tr["meta"] = json.load(open(p[:-6] + ".meta.json", encoding="utf8"))
                except Exception:
                    pass
            trs.append(tr)
        if a.cache:
            with open(a.cache, "wb") as fh:
                pickle.dump(dict(trs=trs), fh)
    sys.stderr.write("transcripts in window: %d (coordinator %d, children %d)\n" % (
        len(trs), sum(1 for t in trs if not t["is_sub"]), sum(1 for t in trs if t["is_sub"])))
    trs = cut_coordinator(trs, a.since, a.until)
    by, thk = calibrate(trs)
    r_kind = {k: statistics.median(v) for k, v in by.items() if len(v) >= 5}
    allr = [x for v in by.values() for x in v]
    r_default = statistics.median(allr) if allr else 0.3
    th_a = [x[0] for v in thk.values() for x in v]
    th_b = [x[1] for v in thk.values() for x in v]
    calib = dict(r_default=r_default, n_steps_nothink=len(allr),
                 r_kind={k: round(v, 4) for k, v in r_kind.items()},
                 think_steps=len(th_a),
                 r_think_subtract_all_out=(statistics.median(th_a) if th_a else None),
                 r_think_subtract_visible_out=(statistics.median(th_b) if th_b else None))
    for tr in trs:
        attribute(tr, r_default, r_kind)
    return trs, calib


# ----------------------------------------------------------------------------- analysis


def wcc_eff(c):
    r = rate(c)
    cc = c["cc1"] + c["cc5"]
    return (c["cc1"] * r["cc1"] + c["cc5"] * r["cc5"]) / cc if cc else r["cc1"]


def actual_units(cs, lo=0, hi=None):
    return sum(units_of(c) for c in cs[lo:hi])


def split_out(c):
    """output tokens of one call split: thinking (measured) / text / tool_use by name (by char share)."""
    th = min(c["think"], c["out"])
    vis = max(c["out"] - th, 0)
    ch = c["ochars"]
    den = sum(v for k, v in ch.items() if k == "text" or k.startswith("tu:"))
    parts = {"thinking": th}
    if den > 0:
        for k, v in ch.items():
            if k == "text" or k.startswith("tu:"):
                parts[k] = parts.get(k, 0) + vis * v / den
    else:
        parts["text"] = vis
    return parts


def decompose(tr):
    """Distribute the ACTUAL billed units of every call over what is in the context:
    reads (cr) over everything alive, writes (cc, inp) over the arrivals of that step,
    re-written old context (cc beyond the growth) into its own bucket, output over thinking / text / tool_use.
    Returns (units Counter by bucket, tokens Counter, item list [(bucket, tid, tokens_first, units)])."""
    cs = tr["calls"]
    n = len(cs)
    U = collections.Counter()
    T = collections.Counter()
    for c in cs:
        ro = rate(c)["out"]
        for k, v in split_out(c).items():
            U["out:" + k] += v * ro
            T["out:" + k] += v
    items = []          # [bucket, tid, tokens_alive, units, tokens_first]
    c0 = cs[0]
    ctx0 = ctx_of(c0)
    r0 = rate(c0)
    in0 = c0["inp"] * r0["inp"] + c0["cr"] * r0["cr"] + c0["cc1"] * r0["cc1"] + c0["cc5"] * r0["cc5"]
    est_sum = sum(e[2] for e in tr["boot_est"]) or 0
    scale = min(1.0, ctx0 / est_sum) if est_sum else 1.0
    seen = 0.0
    boots = []
    for kind, extra, tok in tr["boot_est"]:
        tk = tok * scale
        seen += tk
        boots.append(("boot:" + kind, tk))
    if tr.get("dropped_before"):  # a coordinator cut at `since` (TK-1093): the rest of the first kept call's context was built BEFORE the window
        boots.append(("carried_in:context built before the window (earlier calls + system + tools)", max(ctx0 - seen, 0)))
    else:
        boots.append(("boot:system+tools (not in transcript)", max(ctx0 - seen, 0)))
    S = 0.0
    for bkt, tk in boots:
        items.append([bkt, None, tk, in0 * tk / ctx0 if ctx0 else 0.0, tk])
        S += tk
    for k in range(1, n):
        c = cs[k]
        # reads: all alive items
        rc = rate(c)
        read_u = c["cr"] * rc["cr"]
        if S > 0:
            f = read_u / S
            for it in items:
                it[3] += it[2] * f
        else:
            U["unattributed_reads"] += read_u
        # writes: arrivals of this step; the part of cc beyond the growth is a re-write of old context
        w = wcc_eff(c)
        G = c["G"]
        cc = c["cc1"] + c["cc5"]
        new_part = min(cc, G)
        excess = cc - new_part
        U["cache_rewrite_excess"] += excess * w
        T["cache_rewrite_excess"] += excess
        write_u = new_part * w + c["inp"] * rc["inp"]
        arr = c["arr"]
        gs = sum(x[2] for x in arr) or 0
        for kind, extra, tok in arr:
            share = write_u * tok / gs if gs else 0.0
            if kind == "assistant_out":
                o = split_out(cs[k - 1])
                so = sum(o.values()) or 1
                for kk, v in o.items():
                    items.append(["in:assistant_out:" + kk, None, tok * v / so, share * v / so, tok * v / so])
                    S += tok * v / so
            elif kind == "tool_result":
                nm, tid, iserr, hk = extra
                items.append(["in:tool_result:" + nm, tid, tok, share, tok]); S += tok
            elif kind == "user_text":
                items.append(["in:user_text:" + str(extra), None, tok, share, tok]); S += tok
            else:
                items.append(["in:" + kind, None, tok, share, tok]); S += tok
        if not arr and write_u:
            U["unattributed_writes"] += write_u
        # eviction (context shrank): scale everything alive proportionally
        if S > ctx_of(c) and S > 0:
            sc = ctx_of(c) / S
            for it in items:
                it[2] *= sc
            S = ctx_of(c)
    for bkt, tid, tk, u, tf in items:
        U[bkt] += u
        T[bkt] += tf
    return U, T, items


def spearman(x, y):
    def rk(v):
        o = sorted(range(len(v)), key=lambda i: v[i])
        r = [0.0] * len(v)
        i = 0
        while i < len(o):
            j = i
            while j + 1 < len(o) and v[o[j + 1]] == v[o[i]]:
                j += 1
            for q in range(i, j + 1):
                r[o[q]] = (i + j) / 2 + 1
            i = j + 1
        return r
    if len(x) < 4:
        return None
    a, b = rk(x), rk(y)
    ma, mb = sum(a) / len(a), sum(b) / len(b)
    num = sum((p - ma) * (q - mb) for p, q in zip(a, b))
    den = (sum((p - ma) ** 2 for p in a) * sum((q - mb) ** 2 for q in b)) ** 0.5
    return num / den if den else None


def card_status(cards_dir, tk):
    p = os.path.join(cards_dir, tk + ".md")
    if not os.path.exists(p):
        return "no card"
    with open(p, encoding="utf8", errors="replace") as fh:
        for _ in range(12):
            ln = fh.readline()
            m = re.match(r"status:\s*(\S+)", ln)
            if m:
                return m.group(1)
    return "?"


def bash_verb(heads):
    skip = {"cd", "export", "set", "echo", "true", "source", "pushd", "popd", "?"}
    for h in heads:
        if h not in skip:
            return h
    return heads[0] if heads else "?"


def child_analytics(kids):
    """tool results by tool / by Bash verb, size classes, errors, hook refusals, re-reads, identical repeats."""
    R = dict(tool=collections.defaultdict(lambda: dict(n=0, tok=0.0, units=0.0)),
             bash=collections.defaultdict(lambda: dict(n=0, tok=0.0, units=0.0)),
             bash_lim=collections.defaultdict(lambda: dict(n=0, tok=0.0, units=0.0)),
             sizes=[], err=collections.defaultdict(lambda: dict(n=0, tok=0.0, units=0.0, round_units=0.0)),
             reread=collections.defaultdict(lambda: dict(n=0, tok=0.0, units=0.0)),
             repeat=collections.defaultdict(lambda: dict(n=0, tok=0.0, units=0.0)),
             files=collections.defaultdict(lambda: dict(kids=set(), n=0, tok=0.0)),
             big=[])
    for tr in kids:
        U, T, items = decompose(tr)
        cs = tr["calls"]
        tu = {x["id"]: x for x in tr["tool_uses"]}
        by_tid = {}
        for bkt, tid, tk, u, tf in items:
            if tid:
                by_tid[tid] = (tf, u, bkt)
        seen_paths = collections.Counter()
        seen_keys = set()
        seen_sig = {}
        for x in tr["tool_uses"]:
            tid = x["id"]
            if tid not in by_tid:
                continue
            tf, u, bkt = by_tid[tid]
            res = tr["results"].get(tid, {})
            nm = x["name"]
            d = R["tool"][nm]; d["n"] += 1; d["tok"] += tf; d["units"] += u
            R["sizes"].append((nm, tf))
            if nm == "Bash":
                verb = bash_verb(x["info"].get("heads", []))
                d = R["bash"][verb]; d["n"] += 1; d["tok"] += tf; d["units"] += u
                d = R["bash_lim"]["limited" if x["info"].get("limited") else "unlimited"]; d["n"] += 1; d["tok"] += tf; d["units"] += u
            if res.get("is_error"):
                kind = res.get("ek") or "other"
                d = R["err"][kind]; d["n"] += 1; d["tok"] += tf; d["units"] += u
                d["round_units"] += units_of(cs[x["call"]])
            if nm == "Read" and x["rel"]:
                R["files"][x["rel"]]["kids"].add(tr["aid"]); R["files"][x["rel"]]["n"] += 1; R["files"][x["rel"]]["tok"] += tf
                if seen_paths[x["rel"]] >= 1:
                    kind = "same range again" if x["key"] in seen_keys else "same file, other range"
                    d = R["reread"][kind]; d["n"] += 1; d["tok"] += tf; d["units"] += u
                seen_paths[x["rel"]] += 1
                seen_keys.add(x["key"])
            if nm not in ("Agent", "Task", "SendMessage", "Monitor", "ToolSearch"):
                sg = (nm, x["sig"])
                if sg in seen_sig:
                    kind = "after an error (retry)" if seen_sig[sg] else "after a success (identical)"
                    d = R["repeat"][kind]; d["n"] += 1; d["tok"] += tf; d["units"] += u
                seen_sig[sg] = bool(res.get("is_error"))
            R["big"].append((tf, nm, tr["aid"]))
    return R
