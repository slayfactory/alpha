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
    return subprocess.run([sys.executable, os.path.join(HERE, "publish_guard.py"), *paths, code], capture_output=True)


def passes(*a, **k):
    return run(*a, **k).returncode == 0


def refused(*a, **k):
    p = run(*a, **k)
    return p.returncode == 2 and "PUBLISH REFUSED" in p.stdout.decode("utf-8", "replace")


def test_the_layout_of_today_passes(tmp_path):
    assert passes(tmp_path)
    assert passes(tmp_path, old="", code="404")


def test_refusals(tmp_path):
    assert refused(tmp_path, builder=BUILDER.replace("/old.html", "/index.html"))
    assert refused(tmp_path, root=OLD)
    assert refused(tmp_path, old=STICK)
    assert refused(tmp_path, old="", code="500")


def test_publish_runs_the_guard_before_the_first_upload():
    script = read("publish.sh")
    code = [x.strip() for x in script.splitlines() if not x.lstrip().startswith("#")]
    calls = [i for i, x in enumerate(code) if x.startswith("python publish_guard.py")]
    uploads = [i for i, x in enumerate(code) if '| ssh "${KEY[@]}"' in x]
    assert len(calls) == 1 and code[calls[0]].endswith("|| exit 2")
    assert uploads and calls[0] < uploads[0]
    assert "index.html" not in script.split("<<REMOTE\n")[1].split("\nREMOTE\n")[0]
