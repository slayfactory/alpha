"""pytest config of tools/tests: the `serial` marker (tools/portable-workflow/bin/land_pytest.py runs the marked tests in a second, serial pass;
the rest runs in parallel with `-n auto`). A test that fails only in parallel (shared global state) gets @pytest.mark.serial - it is never dropped."""


def pytest_configure(config):
    config.addinivalue_line("markers", "serial: runs alone, outside the xdist workers (land_pytest.py second pass)")


# TK-1074: a test run never writes the owner's live block logs. Both log paths default to a temp dir for every test (a test module may set its own
# later), and at the end of the run the live files are checked: a row appended with a session id that is not a real one fails the run.
import json
import os
import re
import tempfile

LIVE_LOGS = [os.path.join(os.path.expanduser("~"), ".claude", n) for n in ("workflow-hook-blocks.jsonl", "alpha-hook-blocks.jsonl")]
REAL_SESSION = re.compile(r"[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}", re.I)
_SIZES = {}


def pytest_sessionstart(session):
    _SIZES.update({p: os.path.getsize(p) for p in LIVE_LOGS if os.path.exists(p)})
    tmp = tempfile.mkdtemp(prefix="hook-logs-")
    os.environ.setdefault("WORKFLOW_HOOK_LOG", os.path.join(tmp, "workflow.jsonl"))
    os.environ.setdefault("ALPHA_HOOK_LOG", os.path.join(tmp, "alpha.jsonl"))


def live_log_leaks(sizes):
    """[(file, session)] of the rows appended to a live block log since `sizes` whose session id is not a real one."""
    out = []
    for p in LIVE_LOGS:
        if not os.path.exists(p):
            continue
        with open(p, "rb") as f:
            f.seek(sizes.get(p, 0))
            for raw in f.read().decode("utf-8", "replace").splitlines():
                try:
                    s = str(json.loads(raw).get("session"))
                except ValueError:
                    continue
                if not REAL_SESSION.fullmatch(s):
                    out.append((p, s))
    return out


def pytest_sessionfinish(session, exitstatus):
    leaks = live_log_leaks(_SIZES)
    if leaks:
        print("\nTK-1074: this test run left %d row(s) in a live block log: %s" % (len(leaks), leaks[:5]))
        session.exitstatus = 1
