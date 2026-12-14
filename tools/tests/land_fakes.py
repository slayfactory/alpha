"""Shared by test_land.py and test_portable_land.py: fake interpreters on PATH for the landing scripts' python choice.
TK-1104: also `git` and `ENV`, the throwaway-repo helpers test_land_select.py takes from test_land.py in alpha; the exported tests (no test_land.py there) take them from here."""
import os
import subprocess
import sys
import tempfile

_HOME = tempfile.mkdtemp()
ENV = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@t", GIT_COMMITTER_NAME="t", GIT_COMMITTER_EMAIL="t@t", HOME=_HOME, USERPROFILE=_HOME)


def git(cwd, *a, check=True):
    r = subprocess.run(["git", *a], cwd=cwd, capture_output=True, text=True, env=ENV)
    if check and r.returncode:
        raise RuntimeError(r.stderr)
    return r.stdout.strip()


def fake_pythons(spec):
    """A directory of fake interpreters for PATH: {name: "nopytest" | "good" | "broken"}; every call is appended to calls.log as `name args`.
    good = the real interpreter running the tests (it has pytest), nopytest = runs but `import pytest` fails, broken = exits 1."""
    d = tempfile.mkdtemp()
    log = os.path.join(d, "calls.log").replace("\\", "/")
    real = sys.executable.replace("\\", "/")
    for name, kind in spec.items():
        body = {"good": 'exec "%s" "$@"' % real, "broken": "exit 1",
                "nopytest": 'case "$*" in *"import pytest"*) exit 1;; esac; exec "%s" "$@"' % real}[kind]
        f = os.path.join(d, name)
        open(f, "w", encoding="utf-8", newline="\n").write('#!/bin/sh\necho "%s $*" >> "%s"\n%s\n' % (name, log, body))
        os.chmod(f, 0o755)
    return d, log
