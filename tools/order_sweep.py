"""The sweep behind the owner-order hook (TK-1022): the owner's own messages of a session transcript that are newer than the
newest decision card, numbered, one short line each. A reader agent (or the coordinator before a handoff) walks the list and
turns every owner decision that has no card into a card — words alone catch 0 of 26 decisions (hook `order_hit`), so this
is the net for the rest.

    python tools/order_sweep.py [transcript.jsonl] [--since YYYY-MM-DD] [--width 200]

Default transcript: the newest *.jsonl in the two coordinator project directories under ~/.claude/projects/. Dropped: tool
results, system / hook / skill text, interrupted / attached-image markers (the owner's «[Image #1] text» stays), agent and Orca mail, child briefs, side-chain turns,
pasted text (a table, a heading, > 3000 chars). Kept: everything else the owner typed, even «да» (an approval is a decision).
`--since` default = the date of the newest card in kb/decision (inclusive: cards carry a day, not a time)."""
import argparse
import datetime
import glob
import importlib.util
import json
import os
import re
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
PROJECTS = os.path.join(os.path.expanduser("~"), ".claude", "projects")
DIRS = ("C--Users---------orca-workspaces-alpha-grouper", "C--visual-projects-alpha")  # the coordinator's two project dirs
WIDTH = 200
SHORT = 25  # an owner message shorter than this is printed with the assistant line it answers
_spec = importlib.util.spec_from_file_location("alpha_hooks", os.path.join(ROOT, ".claude", "hooks", "alpha_hooks.py"))
H = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(H)  # one codebase: the hook's own text extraction, agent-event and paste rules

SKIP = re.compile(r"^\s*(?:Stop hook feedback|\[Request interrupted|\[Attached image|\[Image:|Base directory for this skill|<command-|"
                  r"<local-command|<system-reminder>|<task-notification>|Context cleared|Caveat:|This session is being continued|"
                  r"Another Claude session|You are the (?:executor|verifier|critic|light)|You are «|GOAL\b)")
CARD_DATE = re.compile(r"^date:\s*(\d{4}-\d{2}-\d{2})", re.M)


def newest_card(root=ROOT):
    """(date, id) of the newest card in kb/decision by its front-matter date; (None, None) when there are none."""
    best = (None, None, None)
    for p in glob.glob(os.path.join(root, "kb", "decision", "*.md")):
        with open(p, encoding="utf-8", errors="ignore") as f:
            m = CARD_DATE.search(f.read(600))
        cid = os.path.basename(p)[:-3]
        key = (m.group(1), int("".join(ch for ch in cid if ch.isdigit()) or 0)) if m else None
        if key and (best[0] is None or key > best[2]):
            best = (m.group(1), cid, key)
    return best[:2] if best[0] else (None, None)


def newest_transcript(dirs=DIRS, base=PROJECTS):
    files = [p for d in dirs for p in glob.glob(os.path.join(base, d, "*.jsonl"))]
    return max(files, key=os.path.getmtime) if files else None


def keep(text):
    return bool(text and text.strip() and len(text) <= H.ORDER_MAX and not SKIP.match(text) and not H.AGENT_EVENT.search(text)
                and not H.WORKER_PREAMBLE.search(text) and not H.ORDER_PASTED.search(text))


def assistant_text(e):
    parts = [c.get("text", "") for c in (e.get("message") or {}).get("content") or [] if isinstance(c, dict) and c.get("type") == "text"]
    return "\n".join(parts)


def owner_turns(path):
    """([(local datetime, text, after)], n_user_entries): the owner's messages in file order; `after` = the last line of the
    assistant's message just before it (a bare «да» / «делай» is a decision only relative to that question)."""
    out, seen, last, said = [], 0, None, ""
    with open(path, encoding="utf-8", errors="ignore") as f:
        for line in f:
            try:
                e = json.loads(line)
            except ValueError:
                continue
            if e.get("isSidechain") or e.get("isMeta"):
                continue
            if e.get("type") == "assistant":
                lines = [x.strip() for x in assistant_text(e).splitlines() if x.strip()]
                said = lines[-1] if lines else said
                continue
            if e.get("type") == "user":
                seen += 1
                text = H._user_text(e)
            elif e.get("type") == "attachment" and (e.get("attachment") or {}).get("type") == "queued_command":
                text = H._user_text({"message": {"content": e["attachment"].get("prompt")}})  # typed while the model worked
            else:
                continue
            if not keep(text) or text == last:
                continue
            last = text
            try:
                ts = datetime.datetime.fromisoformat((e.get("timestamp") or "").replace("Z", "+00:00")).astimezone()
            except ValueError:
                ts = None
            out.append((ts, text.strip(), said))
    return out, seen


def render(turns, since, width=WIDTH):
    lines = []
    for ts, text, after in turns:
        if since and ts and ts.date().isoformat() < since:
            continue
        flat = " ".join(text.split())
        if len(flat) < SHORT and after:  # «да» alone says nothing: show what it answers
            room = max(0, width - len(flat) - 10)
            flat += " ← после: " + " ".join(after.split())[-room:] if room > 20 else ""
        if len(flat) > width:
            flat = flat[:width - 1].rstrip() + "…"
        lines.append(f"{len(lines) + 1}. {ts.strftime('%d.%m %H:%M') if ts else '??.?? ??:??'} | {flat}")
    return lines


def main(argv=None):
    ap = argparse.ArgumentParser(description="the owner's messages newer than the newest decision card")
    ap.add_argument("transcript", nargs="?")
    ap.add_argument("--since", help="YYYY-MM-DD (default: the newest decision card's date, inclusive)")
    ap.add_argument("--width", type=int, default=WIDTH)
    a = ap.parse_args(argv)
    path = a.transcript or newest_transcript()
    if not path or not os.path.exists(path):
        sys.exit("order_sweep: no transcript (give a path)")
    card_date, card_id = newest_card()
    since = a.since or card_date
    turns, seen = owner_turns(path)
    lines = render(turns, since, a.width)
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")
    print(f"order_sweep: {os.path.basename(path)} · newest card {card_id} ({card_date}) · since {since} · "
          f"{len(lines)} owner messages kept of {seen} user entries ({len(turns)} owner turns in the file)")
    print("\n".join(lines))


if __name__ == "__main__":
    main()
