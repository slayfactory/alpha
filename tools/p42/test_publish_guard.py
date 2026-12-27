"""publish_guard.py on files, no network: publish.sh never writes the root page of :8090 over the stick page."""
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))


def read(*p):
    with open(os.path.join(HERE, *p), encoding="utf-8") as f:
        return f.read()


BUILDER, STICK, OLD = read("tk593_page.py"), read("tk1125", "macd_site", "index.html"), read("tk593_template.html")


def run(tmp_path, builder=BUILDER, root=STICK, old=OLD, code="200"):
    paths = []
    for name, text in (("builder", builder), ("root", root), ("old", old)):
        (tmp_path / name).write_text(text, encoding="utf-8")
        paths.append(str(tmp_path / name))
    return subprocess.run([sys.executable, os.path.join(HERE, "publish_guard.py"), *paths, code], capture_output=True).returncode


def test_the_layout_of_today_passes(tmp_path):
    assert run(tmp_path) == 0
    assert run(tmp_path, old="", code="404") == 0


def test_refusals(tmp_path):
    assert run(tmp_path, builder=BUILDER.replace("/old.html", "/index.html")) == 2
    assert run(tmp_path, root=OLD) == 2
    assert run(tmp_path, old=STICK) == 2
    assert run(tmp_path, old="", code="500") == 2


def test_publish_runs_the_guard_before_the_first_upload():
    script = read("publish.sh")
    assert script.index("publish_guard.py") < script.index('| ssh "${KEY[@]}"')
    assert "index.html" not in script.split("<<REMOTE\n")[1].split("\nREMOTE\n")[0]
