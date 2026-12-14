"""TK-1081 item 1: how many coordinator Stop events ended with plain text over 1 line / 60 characters while send_to_user was in the session's tool list,
and how many of those were refused at Stop (a refusal after shown text = a repeated reply in the owner's chat).
Reads Claude Code transcripts (`~/.claude/projects/*/*.jsonl`) and the block log. Read-only. Usage: python measure_replies.py [--since=<UTC ts>] [--until=<UTC ts>] [--hours] [--rows]
(--until pins the window: the coordinator's own transcript keeps growing, a rerun without it moves the numbers; v2 adds the span and the per-hour rates.)"""
import collections
import glob
import json
import os
import re
import sys

TOOL = "mcp__t3-code__send_to_user"
FROM_AGENT = re.compile(r"^\s*\[T3 Code: the agent in T3 thread", re.I)
HOME = os.path.expanduser("~")


def tools_of(e):
    t = e.get("type")
    if t == "api-request-shape":
        return [x.get("name") for x in (e.get("shape") or {}).get("tools") or [] if isinstance(x, dict)]
    if t == "attachment" and (e.get("attachment") or {}).get("type") == "prompt_snapshot":
        return [x.get("name") for x in e["attachment"].get("tools") or [] if isinstance(x, dict)]
    return None


def user_text(e):
    c = (e.get("message") or {}).get("content")
    if isinstance(c, str):
        return c
    return "".join(p.get("text", "") for p in c or [] if isinstance(p, dict) and p.get("type") == "text")


def scan(path):
    """-> (kind, events). kind: 'main' | 'child' (the first prompt came from another agent). events: one dict per Stop event."""
    ents = []
    for ln in open(path, encoding="utf-8", errors="replace"):
        try:
            ents.append(json.loads(ln))
        except ValueError:
            pass
    first = next((user_text(e) for e in ents if e.get("type") == "user" and not e.get("isSidechain") and user_text(e).strip()), "")
    kind = "child" if FROM_AGENT.search(first) else "main"
    has_tool, snap, out, since_sent, prev_refused = False, False, [], False, False
    for i, e in enumerate(ents):
        tl = tools_of(e)
        if tl is not None:
            snap = True
            has_tool = has_tool or TOOL in tl
        if e.get("isSidechain") or e.get("type") != "assistant":
            continue
        m = e.get("message") or {}
        cs = [c for c in m.get("content") or [] if isinstance(c, dict)]
        if any(c.get("type") == "tool_use" and c.get("name") == TOOL for c in cs):
            has_tool = True
            since_sent = True
        txt = "\n".join(c.get("text", "") for c in cs if c.get("type") == "text").strip()
        if not (m.get("stop_reason") == "end_turn" and txt):
            continue
        refused = None
        for e2 in ents[i + 1:i + 12]:  # the Stop block is written right after the message (a `user` entry with the hook text, then the attachment)
            a = e2.get("attachment") or {}
            if e2.get("type") == "attachment" and a.get("type") == "hook_blocking_error" and a.get("hookEvent") == "Stop":
                refused = str(a.get("blockingError"))[:120]
                break
            if e2.get("type") == "assistant":
                break
        out.append({"file": os.path.basename(path), "ts": e.get("timestamp"), "chars": len(txt), "lines": len(txt.splitlines()), "has_tool": has_tool,
                    "snapshot_seen": snap, "sent_in_window": since_sent, "retry": prev_refused, "refused": refused, "text": txt[:80]})
        prev_refused, since_sent = bool(refused), False
    return kind, out


def main():
    since = next((a.split("=", 1)[1] for a in sys.argv if a.startswith("--since=")), "2026-12-13")  # hooks era: before it no Stop rule ran
    until = next((a.split("=", 1)[1] for a in sys.argv if a.startswith("--until=")), "9999")
    files = glob.glob(os.path.join(HOME, ".claude", "projects", "*", "*.jsonl"))
    ev, nmain, nchild, sess_tool, listing = [], 0, 0, {}, 0
    for p in files:
        with open(p, "rb") as f:  # only a transcript whose head names the tool can hold a tool-listed event (the listing is in the first 300 KB)
            if TOOL.encode() not in f.read(1_500_000):
                continue
        listing += 1
        k, evs = scan(p)
        if k == "child":
            nchild += 1
            continue
        nmain += 1
        sess_tool[os.path.basename(p)[:-6]] = any(x["has_tool"] for x in evs)
        ev += [x for x in evs if since <= (x["ts"] or "") < until]
    ev.sort(key=lambda x: x["ts"] or "")  # events arrive per file: the span and the hours need time order
    print(f"transcripts {len(files)}: head names the tool {listing}: main {nmain} (tool in the list: {sum(sess_tool.values())}), delegated children skipped {nchild}; events {since} .. {until}")
    tool = [x for x in ev if x["has_tool"] and not x["retry"]]
    over = [x for x in tool if x["chars"] > 60 or x["lines"] > 1]
    ref = [x for x in over if x["refused"]]
    sent = [x for x in over if x["sent_in_window"]]
    print(f"main Stop events {len(ev)}; tool listed, not a retry: {len(tool)}; short closing: {len(tool) - len(over)}; over 1 line / 60 chars: {len(over)} "
          f"({100 * len(over) // max(1, len(tool))} %)")
    print(f"over: answer sent through the tool, closing long {len(sent)}; no tool call in the turn window, the whole answer plain {len(over) - len(sent)}")
    print(f"over AND refused at Stop by an existing rule {len(ref)} (duplicates today); over and not refused = {len(over) - len(ref)} (new refusals under the check)")
    print("refusal rules:", dict(collections.Counter((x["refused"] or "")[:60] for x in ref).most_common(8)))
    print("over, by day:", dict(sorted(collections.Counter((x["ts"] or "")[:10] for x in over).items())),
          "| tool events by day:", dict(sorted(collections.Counter((x["ts"] or "")[:10] for x in tool).items())))
    if tool:
        import datetime as dt
        t0, t1 = (dt.datetime.fromisoformat(tool[0]["ts"].replace("Z", "+00:00")), dt.datetime.fromisoformat(tool[-1]["ts"].replace("Z", "+00:00")))
        hrs = (t1 - t0).total_seconds() / 3600
        print(f"span: first turn {tool[0]['ts'][:16]}Z, last {tool[-1]['ts'][:16]}Z = {hrs:.1f} h; over {len(over) / hrs:.1f}/h, refused today {len(ref) / hrs:.1f}/h, "
              f"turns {len(tool) / hrs:.1f}/h (the coordinator's turns only; gaps while it was idle are inside the span)")
    ch = sorted(x["chars"] for x in over)
    if ch:
        print(f"over, chars: median {ch[len(ch) // 2]}, p90 {ch[int(len(ch) * .9)]}, max {ch[-1]}")
    if "--hours" in sys.argv:  # per UTC hour: [events, over, answer sent through the tool in the window]
        b = collections.defaultdict(lambda: [0, 0, 0])
        for x in tool:
            k = (x["ts"] or "")[:13]
            b[k][0] += 1
            b[k][1] += x["chars"] > 60 or x["lines"] > 1
            b[k][2] += x["sent_in_window"]
        print("by UTC hour [events, over, sent via the tool]:", {k: v for k, v in sorted(b.items())})
    if "--rows" in sys.argv:
        for x in over:
            print(x["ts"], x["chars"], x["lines"], x["sent_in_window"], bool(x["refused"]), x["text"].replace("\n", " "))
    log = os.path.join(HOME, ".claude", "alpha-hook-blocks.jsonl")
    rows = [json.loads(ln) for ln in open(log, encoding="utf-8") if ln.strip()]
    stop = [r for r in rows if r.get("event") == "Stop" and r.get("mode", "hard") == "hard" and (r.get("t") or "") >= since]
    mine = [r for r in stop if sess_tool.get(r.get("session"))]
    big = [r for r in mine if len(r.get("text") or "") > 60 or "\n" in (r.get("text") or "").strip()]
    print(f"block log, hard Stop rows from {since}: {len(stop)}; in a session that lists the tool: {len(mine)}; their plain text over 1 line / 60 chars: {len(big)}; "
          f"rows by rule: {dict(collections.Counter(r.get('hook') for r in mine))}")
    soft = [r for r in rows if r.get("event") == "Stop" and r.get("mode") == "soft" and r.get("hook") == "length" and (r.get("t") or "") >= since]
    print(f"block log, soft `length` rows (over the owner limits, shown unblocked): {len(soft)}, in a session with the tool: {sum(1 for r in soft if sess_tool.get(r.get('session')))}")


if __name__ == "__main__":
    main()
