#!/usr/bin/env python3
"""Hook launch cost per tool call (TK-1099; owner: «скорость аксиома»). Runs the hook commands of a settings pair the way the harness does and prints medians.

    python tools/hook_bench.py calls  [--project-settings F] [--user-settings F] [-n 10] [--cases a,b]   # per case: the hooks the settings start for it, in parallel; wall of the slowest, CPU of all
    python tools/hook_bench.py cell   --cmd '<hook command>' --case "pre Bash quiet" [-n 10]            # one command, one event: median / min wall + CPU
    python tools/hook_bench.py mix    [--files 60]                                                      # tool names of the newest transcripts + the share of Bash calls the hook leaves early
    python tools/hook_bench.py report [--project-settings F] [--user-settings F] [-n 10]                # calls x mix: the mean hook cost of one tool call

What it models: Claude Code starts every matching hook of an event at once as `bash -c "<command>"` (measured 14.12 with a process poll: `C:\\Program Files\\Git\\usr\\bin\\bash.exe -c "python -S ..."`,
no login shell), waits for all of them, then runs the tool. So a tool call costs max(PreToolUse hooks) + max(PostToolUse hooks). A matcher is tested like the harness does: only letters / digits / `_` / `|`
= exact names, anything else = a regex search. Wall time depends on the load of the PC (idle 31 ms for `python -S -c pass`, 0.41 s under the load of five agents), so the CPU time of the whole process tree
(a Windows job object; `os.times` children elsewhere) is printed too: it moves little with the load. CLAUDE_PROJECT_DIR is this checkout. Nothing here writes outside the temp folder."""
import argparse
import glob
import json
import os
import re
import shutil
import statistics
import subprocess
import sys
import time

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
BASH = next((p for p in (r"C:\Program Files\Git\usr\bin\bash.exe", shutil.which("bash")) if p and os.path.exists(p)), "bash")
CWD = ROOT.replace("\\", "/")
_COMMIT = "git commit -m 'bench' && git merge --no-edit x"  # a payload with words of the early-exit lists
CASES = {  # name -> (event, tool, tool_input, extra fields of the event)
    "pre Bash quiet": ("PreToolUse", "Bash", {"command": "ls -la kb/task | head -5"}, {}),
    "pre Bash trigger": ("PreToolUse", "Bash", {"command": _COMMIT}, {}),
    "pre Write quiet": ("PreToolUse", "Write", {"file_path": CWD + "/kb/task/TK-1.md", "content": "# card\nstatus: done\n"}, {}),
    "pre Write trigger": ("PreToolUse", "Write", {"file_path": CWD + "/kb/task/TK-1.md", "content": "# card\nthe branch was merged, see commit abc\n"}, {}),
    "pre Agent": ("PreToolUse", "Agent", {"description": "исп · TK-1 · bench · v1", "subagent_type": "executor", "prompt": "Type: read\nSplit: none\nSpeed: n/a\nbench"}, {}),
    "pre send_to_user": ("PreToolUse", "mcp__t3-code__send_to_user", {"message": "Готово: 5 из 5."}, {}),
    "pre Read": ("PreToolUse", "Read", {"file_path": CWD + "/README.md"}, {}),
    "post Agent": ("PostToolUse", "Agent", {"description": "bench", "prompt": "x"}, {"tool_response": {"status": "async_launched", "agentId": "a1"}}),
    "post SendMessage": ("PostToolUse", "SendMessage", {"to": "a1", "message": "x"}, {}),
    "post Bash": ("PostToolUse", "Bash", {"command": "ls"}, {}),
    "SessionStart": ("SessionStart", None, None, {"source": "startup"}),
    "UserPromptSubmit": ("UserPromptSubmit", None, None, {"prompt": "привет"}),
    "Stop": ("Stop", None, None, {"stop_hook_active": False}),
    "SubagentStop": ("SubagentStop", None, None, {"agent_type": "executor", "last_assistant_message": "done"}),
}
TOOL_CASE = {  # (event, tool) -> case name, quiet flag decides between the two Bash / Write flavours
    ("PreToolUse", "Bash"): ("pre Bash quiet", "pre Bash trigger"), ("PreToolUse", "PowerShell"): ("pre Bash quiet", "pre Bash trigger"),
    ("PreToolUse", "Write"): ("pre Write quiet", "pre Write trigger"), ("PreToolUse", "Edit"): ("pre Write quiet", "pre Write trigger"),
    ("PreToolUse", "MultiEdit"): ("pre Write quiet", "pre Write trigger"), ("PreToolUse", "NotebookEdit"): ("pre Write quiet", "pre Write trigger"),
    ("PreToolUse", "Agent"): ("pre Agent",) * 2, ("PreToolUse", "Task"): ("pre Agent",) * 2,
    ("PreToolUse", "mcp__t3-code__send_to_user"): ("pre send_to_user",) * 2,
    ("PostToolUse", "Agent"): ("post Agent",) * 2, ("PostToolUse", "Task"): ("post Agent",) * 2, ("PostToolUse", "SendMessage"): ("post SendMessage",) * 2,
}


def event_json(case):
    ev, tool, inp, extra = CASES[case]
    d = {"session_id": "bench-1", "transcript_path": CWD + "/does-not-exist.jsonl", "cwd": CWD, "permission_mode": "default", "hook_event_name": ev}
    if tool:
        d.update(tool_name=tool, tool_input=inp, tool_use_id="toolu_bench")
    d.update(extra)
    return json.dumps(d, ensure_ascii=False)


def matches(matcher, tool):
    if not matcher or matcher == "*":
        return True
    if tool is None:
        return False
    if re.fullmatch(r"[\w|]+", matcher):
        return tool in matcher.split("|")
    return re.search(matcher, tool) is not None


def commands(settings_path, event, tool):
    """The hook commands one settings file starts for (event, tool)."""
    if not settings_path or not os.path.exists(settings_path):
        return []
    hooks = json.load(open(settings_path, encoding="utf-8")).get("hooks", {})
    return [h["command"] for g in hooks.get(event, []) if matches(g.get("matcher"), tool) for h in g.get("hooks", []) if h.get("type") == "command"]


class Job:
    """CPU time of a process tree: a job object on Windows, the children's `os.times` elsewhere."""
    def __init__(self):
        self.k = None
        if os.name == "nt":
            try:
                import ctypes
                self.k = ctypes.windll.kernel32
                self.k.CreateJobObjectW.restype = ctypes.c_void_p
                self.h = self.k.CreateJobObjectW(None, None)
            except Exception:
                self.k = None

    def add(self, proc):
        if self.k:
            import ctypes
            self.k.AssignProcessToJobObject.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
            self.k.AssignProcessToJobObject(self.h, int(proc._handle))

    def cpu(self):
        if not self.k:
            return None
        import ctypes
        buf = (ctypes.c_longlong * 6)()  # JOBOBJECT_BASIC_ACCOUNTING_INFORMATION (48 bytes, the API wants the exact size): user, kernel (100 ns each), ...
        self.k.QueryInformationJobObject.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_void_p, ctypes.c_ulong, ctypes.c_void_p]
        if not self.k.QueryInformationJobObject(self.h, 1, buf, ctypes.sizeof(buf), None):
            return None
        return (buf[0] + buf[1]) / 1e4  # ms

    def close(self):
        if self.k:
            self.k.CloseHandle.argtypes = [ctypes_void()]
            self.k.CloseHandle(self.h)


def ctypes_void():
    import ctypes
    return ctypes.c_void_p


def run_parallel(cmds, stdin_text, env):
    """Start every command at once (`bash -c`), feed stdin, wait for all. Returns (wall ms of the slowest, CPU ms of all, [(returncode, stdout)])."""
    t0 = time.perf_counter()
    procs = []
    for c in cmds:
        job = Job()
        p = subprocess.Popen([BASH, "-c", c], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env)
        job.add(p)
        procs.append((p, job))
    out, cpu, last = [], 0.0, t0
    for p, job in procs:
        so, _ = p.communicate(stdin_text.encode("utf-8"))
        last = max(last, time.perf_counter())
        out.append((p.returncode, so.decode("utf-8", "replace")))
        cpu += job.cpu() or 0.0
        job.close()
    return (last - t0) * 1000, cpu, out


def measure(cmds, case, n, env):
    """(median wall ms, min wall ms, median CPU ms) of n parallel runs of cmds on the case's event; None when no hook is started."""
    if not cmds:
        return None
    text, walls, cpus = event_json(case), [], []
    for _ in range(n):
        w, c, _o = run_parallel(cmds, text, env)
        walls.append(w)
        cpus.append(c)
    return statistics.median(walls), min(walls), statistics.median(cpus)


def env_for():
    e = dict(os.environ)
    e["CLAUDE_PROJECT_DIR"] = ROOT
    return e


def calls(args, quiet=False):
    rows, env = {}, env_for()
    names = args.cases.split(",") if args.cases else list(CASES)
    for case in names:
        ev, tool, _i, _x = CASES[case]
        target = tool or CASES[case][3].get("source")  # SessionStart matchers test the start kind
        cmds = commands(args.project_settings, ev, target) + commands(args.user_settings, ev, target)
        rows[case] = (len(cmds), measure(cmds, case, args.n, env))
    if not quiet:
        print(f"{'case':20s} hooks  wall med / min ms   cpu med ms")
        for case, (k, m) in rows.items():
            print(f"{case:20s} {k:5d}  " + ("      - (no hook starts)" if m is None else f"{m[0]:9.0f} / {m[1]:5.0f}   {m[2]:9.0f}"))
    return rows


def transcripts(limit):
    base = os.path.expanduser("~/.claude/projects")
    files = [f for d in glob.glob(base + "/*") if "alpha" in os.path.basename(d).lower() for f in glob.glob(d + "/*.jsonl")]
    return sorted(files, key=os.path.getmtime, reverse=True)[:limit]


def early_exit_words():
    """The words after which alpha_hooks.py leaves a PreToolUse call early (tools/hook_prefilter.py reads them from its source)."""
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import hook_prefilter
    return hook_prefilter.words()


def mix(limit):
    """{(tool, quiet): count} over the tool calls of the newest transcripts; quiet = the hook would leave before json / re are imported."""
    words, out, total = early_exit_words(), {}, 0
    for f in transcripts(limit):
        for line in open(f, encoding="utf-8", errors="replace"):
            if '"tool_use"' not in line:
                continue
            try:
                content = (json.loads(line).get("message") or {}).get("content")
            except ValueError:
                continue
            for b in content if isinstance(content, list) else []:
                if isinstance(b, dict) and b.get("type") == "tool_use":
                    stdin = json.dumps({"hook_event_name": "PreToolUse", "tool_name": b.get("name"), "tool_input": b.get("input"), "cwd": CWD}, ensure_ascii=False).lower()
                    k = (b.get("name"), not any(w in stdin for w in words))
                    out[k] = out.get(k, 0) + 1
                    total += 1
    return out, total


def cmd_mix(args):
    out, total = mix(args.files)
    by_tool = {}
    for (t, q), c in out.items():
        by_tool.setdefault(t, [0, 0])[0 if q else 1] += c
    print(f"{total} tool calls in the newest {args.files} transcripts\ntool                          calls   share   quiet(early exit)  trigger")
    for t, (q, g) in sorted(by_tool.items(), key=lambda kv: -sum(kv[1]))[:14]:
        print(f"{t:30s}{q + g:5d}  {100 * (q + g) / total:5.1f}%  {q:9d}  {g:9d}")
    shell = [sum(by_tool.get(t, [0, 0])[i] for t in ("Bash", "PowerShell")) for i in (0, 1)]
    print(f"shell calls: {sum(shell)}, of them the hook leaves early on {shell[0]} ({100 * shell[0] / max(1, sum(shell)):.0f}%)")


def cmd_report(args):
    """The mean hook cost of one tool call: sum over the mix of (slowest PreToolUse hook + slowest PostToolUse hook), the cases measured by `calls` (a tool without a case of its own = a tool no matcher starts)."""
    rows = calls(args, quiet=True)
    out, total = mix(args.files)
    cost = {"wall": 0.0, "cpu": 0.0, "hooks": 0.0}
    detail = []
    for (tool, quiet), c in sorted(out.items(), key=lambda kv: -kv[1]):
        pre = TOOL_CASE.get(("PreToolUse", tool), ("pre Read",) * 2)[0 if quiet else 1]
        post = TOOL_CASE.get(("PostToolUse", tool), ("post Bash",) * 2)[0]
        w = k = n = 0.0
        for case in (pre, post):
            count, m = rows[case]
            if m:
                w, k, n = w + m[0], k + m[2], n + count
        cost["wall"] += w * c
        cost["cpu"] += k * c
        cost["hooks"] += n * c
        detail.append((tool, quiet, c, w, k, n))
    print(f"mean hook cost of one tool call over {total} calls: wall {cost['wall'] / total:.0f} ms (slowest hook of each event), CPU {cost['cpu'] / total:.0f} ms (all hooks), {cost['hooks'] / total:.2f} hook processes")
    for tool, quiet, c, w, k, n in detail[:10]:
        print(f"  {tool:28s} {'quiet  ' if quiet else 'trigger'} x{c:5d}  wall {w:5.0f} ms  cpu {k:5.0f} ms  hooks {n:.0f}")


def cmd_cell(args):
    """Several --cmd are measured interleaved (round robin), so a change of the PC load hits all of them alike."""
    env, text = env_for(), event_json(args.case)
    res = [([], []) for _ in args.cmd]
    for _ in range(args.n):
        for i, c in enumerate(args.cmd):
            w, k, _o = run_parallel([c], text, env)
            res[i][0].append(w)
            res[i][1].append(k)
    print(f"{args.case}: wall median / min ms, CPU median / min ms")
    for i, c in enumerate(args.cmd):
        w, k = res[i]
        print(f"  [{i}] {statistics.median(w):5.0f} / {min(w):4.0f}   {statistics.median(k):5.0f} / {min(k):4.0f}   {c[:110]}")


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("mode", choices=("calls", "cell", "mix", "report"))
    ap.add_argument("--project-settings", default=os.path.join(ROOT, ".claude", "settings.json"))
    ap.add_argument("--user-settings", default=os.path.expanduser("~/.claude/settings.json"))
    ap.add_argument("-n", type=int, default=10)
    ap.add_argument("--cases")
    ap.add_argument("--cmd", action="append")
    ap.add_argument("--case", default="pre Bash quiet")
    ap.add_argument("--files", type=int, default=60)
    a = ap.parse_args()
    {"calls": calls, "cell": cmd_cell, "mix": cmd_mix, "report": cmd_report}[a.mode](a)


if __name__ == "__main__":
    main()
