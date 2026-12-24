"""TK-1057: tools/rbuild-cache.sh — the srv build cache keyed by the content of the build inputs (key, hit / miss, damaged entry, pruning),
The guard of the key's input list over the real `src/` is `test_rbuild_cache_inputs.py`. Needs bash + sha256sum + md5sum (Git Bash on Windows)."""
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

import pytest

REPO = Path(__file__).resolve().parents[2]
HELPER = REPO / "tools" / "rbuild-cache.sh"


def find_bash():
    """Git Bash next to git (on Windows `bash` on PATH may be WSL)."""
    try:
        ep = os.path.normpath(subprocess.run(["git", "--exec-path"], capture_output=True, text=True).stdout.strip())
    except OSError:
        ep = ""
    for up in range(1, 5) if ep else ():
        base = ep
        for _ in range(up):
            base = os.path.dirname(base)
        for sub in ("bin/bash.exe", "usr/bin/bash.exe", "bin/bash"):
            if os.path.isfile(os.path.join(base, sub)):
                return os.path.join(base, sub)
    return shutil.which("bash")


BASH = find_bash()
needs_bash = pytest.mark.skipif(BASH is None or shutil.which("sha256sum") is None, reason="bash + sha256sum needed")


class Box:
    """A fake source tree + a fake rustc / cc on PATH + a cache directory; every call runs a bash snippet with the helper sourced, under pipefail like the runner command file."""

    def __init__(self, root: Path):
        self.root = root
        self.tree = root / "tree"
        self.shim = root / "shim"
        self.cache = root / "cache"
        self.shim.mkdir()
        for name, text in (("rustc", 'echo "rustc ${FAKE_RUSTC_V:-1.93.1} (fake)"'), ("cc", 'echo "fakecc 1"')):
            p = self.shim / name
            p.write_text("#!/bin/sh\n" + text + "\n", newline="\n")
            p.chmod(0o755)
        for rel, text in (
            ("Cargo.toml", '[package]\nname = "alpha"\n'), ("Cargo.lock", "# lock 1\n"), ("rust-toolchain.toml", 'channel = "1.93.1"\n'),
            ("src/main.rs", "fn main() {}\n"), ("src/bin/alpha-x.rs", "fn main() {}\n"), ("looks/src/main.rs", "fn main() {}\n"),
            ("docs/a.md", "doc\n"), ("kb/task/TK-1.md", "card\n"), ("tools/t.sh", "echo t\n"), (".claude/x.md", "x\n"),
        ):
            self.write(rel, text)

    def write(self, rel: str, text: str):
        p = self.tree / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, newline="\n")

    def sh(self, script: str, **env):
        e = dict(os.environ)
        e.pop("RUSTFLAGS", None)
        e.update(PATH=str(self.shim) + os.pathsep + e.get("PATH", ""), RB_CACHE_DIR=self.cache.as_posix(), CC="cc")
        e.update({k: str(v) for k, v in env.items()})
        r = subprocess.run([BASH, "-c", f'set -o pipefail; . "{HELPER.as_posix()}"; cd "{self.tree.as_posix()}"; {script}'], env=e, capture_output=True, text=True)
        return r

    def key(self, *tags, **env) -> str:
        r = self.sh("rb_cache_key " + " ".join(tags or ("release", "alpha-x", "unknown")), **env)
        assert r.returncode == 0, r.stderr
        k = r.stdout.strip()
        assert re.fullmatch(r"[0-9a-f]{32}", k), r.stdout
        return k


@pytest.fixture()
def box(tmp_path):
    return Box(tmp_path)


def test_helper_has_no_single_quote():
    """The text is pasted into a command file that may run inside bash -c '...' (as tools/rbuild-install.sh)."""
    assert "'" not in HELPER.read_text(encoding="utf-8")


@needs_bash
def test_key_is_stable_and_ignores_mtime(box):
    k = box.key()
    assert box.key() == k
    os.utime(box.tree / "src" / "main.rs", (1_000_000_000, 1_000_000_000))   # mtime only, same bytes
    assert box.key() == k


@needs_bash
def test_key_ignores_files_that_are_not_build_inputs(box):
    k = box.key()
    box.write("docs/a.md", "another doc\n")
    box.write("kb/task/TK-2.md", "new card\n")
    box.write("tools/t.sh", "echo changed\n")
    box.write(".claude/x.md", "changed\n")
    assert box.key() == k


@needs_bash
def test_key_follows_every_build_input(box):
    """One bash call: the key before and after one appended line, for each input file."""
    rels = ["src/main.rs", "src/bin/alpha-x.rs", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "looks/src/main.rs"]
    loop = "; ".join(f'a=$(rb_cache_key release alpha-x unknown); echo "// one line" >> {r}; b=$(rb_cache_key release alpha-x unknown); echo "{r} $a $b"' for r in rels)
    r = box.sh(loop)
    assert r.returncode == 0, r.stderr
    rows = [ln.split() for ln in r.stdout.strip().splitlines()]
    assert [x[0] for x in rows] == rels
    assert all(len(x[1]) == 32 and x[1] != x[2] and len(x[2]) == 32 for x in rows), rows


@needs_bash
def test_key_follows_a_new_input_file_and_build_rs(box):
    r = box.sh('a=$(rb_cache_key release alpha-x unknown); echo "pub fn f() {}" > src/new_mod.rs; b=$(rb_cache_key release alpha-x unknown); '
               'echo "fn main() {}" > build.rs; c=$(rb_cache_key release alpha-x unknown); echo "$a $b $c"')
    a, b, c = r.stdout.split()
    assert len({a, b, c}) == 3


@needs_bash
def test_key_follows_tags_toolchain_and_flags(box):
    r = box.sh(
        'echo "base $(rb_cache_key release alpha-x unknown)"; echo "bin $(rb_cache_key release alpha-y unknown)"; echo "profile $(rb_cache_key p42 alpha-x unknown)"; '
        'echo "commit $(rb_cache_key release alpha-x abc123)"; '
        'echo "rustc $(FAKE_RUSTC_V=1.94.0 rb_cache_key release alpha-x unknown)"; echo "rustflags $(RUSTFLAGS=-Ctarget-cpu=native rb_cache_key release alpha-x unknown)"; '
        'echo "lto $(CARGO_PROFILE_RELEASE_LTO=fat rb_cache_key release alpha-x unknown)"; echo "incr $(CARGO_INCREMENTAL=1 rb_cache_key release alpha-x unknown)"; '
        'echo "home $(CARGO_HOME=/somewhere/else FAKE_OTHER=1 rb_cache_key release alpha-x unknown)"')
    k = dict(ln.split() for ln in r.stdout.strip().splitlines())
    assert all(len(v) == 32 for v in k.values()), r.stderr
    for name in ("bin", "profile", "commit", "rustc", "rustflags", "lto", "incr"):
        assert k[name] != k["base"], name
    assert len({k[n] for n in ("base", "bin", "profile", "commit", "rustc", "rustflags", "lto", "incr")}) == 8
    assert k["home"] == k["base"]   # unrelated environment is not in the key


@needs_bash
def test_key_fails_without_rustc(box):
    r = box.sh("PATH=/nonexistent; rb_cache_key release a b")
    assert r.returncode == 1 and r.stdout.strip() == ""


@needs_bash
def test_put_then_hit_then_damaged(box):
    k = box.key()
    binf = box.root / "built"
    binf.write_bytes(b"ELF-binary-1" * 100)
    assert box.sh(f"rb_cache_path {k}").returncode == 1                     # miss
    r = box.sh(f'rb_cache_put {k} "{binf.as_posix()}"')
    assert r.returncode == 0 and f"cache store {k}" in r.stderr
    r = box.sh(f"P=$(rb_cache_path {k}) && cmp \"$P\" \"{binf.as_posix()}\" && echo SAME")
    assert r.returncode == 0 and "SAME" in r.stdout and f"cache hit {k}" in r.stderr
    # a damaged entry (bytes differ from the md5 file) is a miss and is dropped
    (box.cache / k).write_bytes(b"truncated")
    r = box.sh(f"rb_cache_path {k}")
    assert r.returncode == 1 and "damaged" in r.stderr
    assert not (box.cache / k).exists() and not (box.cache / (k + ".md5")).exists()


@needs_bash
def test_half_written_entry_is_a_miss(box):
    k = box.key()
    box.cache.mkdir()
    (box.cache / k).write_bytes(b"binary without md5")
    assert box.sh(f"rb_cache_path {k}").returncode == 1


@needs_bash
def test_prune_keeps_the_newest_n_and_a_hit_refreshes(box):
    binf = box.root / "built"
    binf.write_bytes(b"x" * 64)
    keys = [f"{i:032x}" for i in range(1, 6)]
    puts = "; ".join(f'rb_cache_put {k} "{binf.as_posix()}" 2>/dev/null; touch -d @{1_000_000_000 + i * 100} "$(rb_cache_dir)/{k}.md5"' for i, k in enumerate(keys))   # k0 oldest ... k4 newest
    r = box.sh(f"{puts}; rb_cache_path {keys[0]} 2>/dev/null; RB_CACHE_MAX=3 rb_cache_prune", RB_CACHE_MAX=100)   # a hit on k0 makes it the newest (LRU)
    assert r.returncode == 0, r.stderr
    left = sorted(p.name for p in box.cache.iterdir())
    want = sorted([keys[0], keys[3], keys[4]] + [k + ".md5" for k in (keys[0], keys[3], keys[4])])
    assert left == want


@needs_bash
def test_prune_default_is_forty(box):
    binf = box.root / "built"
    binf.write_bytes(b"y" * 64)
    r = box.sh(f'for i in $(seq 1 42); do k=$(printf "%032x" $i); rb_cache_put $k "{binf.as_posix()}" 2>/dev/null; touch -d @$((1000000000 + i)) "$(rb_cache_dir)/$k.md5"; done; rb_cache_prune')
    assert r.returncode == 0, r.stderr
    assert len(list(box.cache.glob("*.md5"))) == 40 and len([p for p in box.cache.iterdir() if p.suffix != ".md5"]) == 40
    assert not (box.cache / f"{1:032x}").exists() and not (box.cache / f"{2:032x}.md5").exists() and (box.cache / f"{42:032x}").exists()   # the two oldest are gone


@needs_bash
def test_put_refuses_a_missing_or_empty_file(box):
    k = box.key()
    assert box.sh(f'rb_cache_put {k} "{(box.root / "nope").as_posix()}"').returncode == 1
    empty = box.root / "empty"
    empty.write_bytes(b"")
    assert box.sh(f'rb_cache_put {k} "{empty.as_posix()}"').returncode == 1
    assert box.sh(f"rb_cache_path {k}").returncode == 1


# ---- the generated command files, run locally with a fake ssh / cargo / rustc ---------------------------------------------------

# BASH_ENV file: shell functions beat PATH (Git Bash puts /usr/bin first, so a fake `ssh` file on PATH would lose to the real one).
# It keeps the command file that a client (tools/p42/build-srv.sh, tools/vps-check.sh) sends to the runner; every other ssh / scp call is a no-op.
FAKE_SSH = """ssh() { case "$*" in *"cat > "*/in/*cmd*) cat > "$FAKE_OUT" ;; *) cat > /dev/null ;; esac; return 0; }
scp() { return 0; }
"""
FAKE_CARGO = """#!/bin/bash
echo "$*" >> "$FAKE_CARGO_LOG"
[ -n "$FAKE_CARGO_FAIL" ] && { echo "error: boom"; exit 101; }
bin=alpha; t=
while [ $# -gt 0 ]; do [ "$1" = --bin ] && bin=$2; [ "$1" = --target-dir ] && t=$2; shift; done
mkdir -p "$t/release" && echo "binary built $(date +%s%N) $RANDOM" > "$t/release/$bin"
"""


def gen_cmd(box, which, bin_out):
    """Runs the real client script with a fake ssh and returns the command file it would have sent to the runner."""
    fake = box.root / "fakebin"
    fake.mkdir(exist_ok=True)
    (fake / "cargo").write_text(FAKE_CARGO, newline="\n")
    (fake / "cargo").chmod(0o755)
    (fake / "ssh.env").write_text(FAKE_SSH, newline="\n")
    out = box.root / f"cmd-{which}.sh"
    env = dict(os.environ, FAKE_OUT=out.as_posix(), BASH_ENV=(fake / "ssh.env").as_posix(), BIN_NAME="alpha-wickentry", BIN_OUT=bin_out.as_posix(), BUILD_ON="srv")
    if which == "build":
        args = ["tools/p42/build-srv.sh", bin_out.as_posix(), "build"]
    else:
        env["CHECK_HOST"] = "srv"
        args = ["tools/vps-check.sh", ".", "binrel"]
    r = subprocess.run([BASH, *args], cwd=REPO, env=env, capture_output=True, text=True)
    assert r.returncode == 0 and out.exists(), r.stdout[-1500:] + r.stderr[-1500:]
    # the command puts the runner's own toolchain first; on srv that directory exists, so the real cargo would win over the fake one
    text, n = re.subn(r"^export PATH=\S+/cargo/bin:\$PATH ", "export PATH=$PATH ", out.read_text(encoding="utf-8"), flags=re.M)
    assert n == 1, "the toolchain line of the generated command has changed"
    out.write_text(text, encoding="utf-8", newline="\n")
    return out


def run_cmd(box, cmd, **extra):
    env = {**os.environ, "SLOT_TGT": (box.root / "slot").as_posix(), "JOBS": "2", "FAKE_CARGO_LOG": (box.root / "cargo.log").as_posix(), "FAKE_CARGO_FAIL": "",
           "PATH": str(box.root / "fakebin") + os.pathsep + str(box.shim) + os.pathsep + os.environ.get("PATH", ""), "RB_CACHE_DIR": box.cache.as_posix(), "CC": "cc"}
    env.update(extra)
    return subprocess.run([BASH, cmd.as_posix()], cwd=box.tree, env=env, capture_output=True, text=True)


def cargo_calls(box):
    log = box.root / "cargo.log"
    return log.read_text().count("--release") if log.exists() else 0


@needs_bash
@pytest.mark.parametrize("which", ["build", "binrel"])
def test_generated_command_file_probe_miss_build_store_probe_hit(box, which):
    """The command file of each entry: probe on an empty cache = rc 99 and no compiler; a normal run builds once and stores; the next probe = rc 0, `cache hit`, same bytes, no compiler."""
    cmd = gen_cmd(box, which, box.root / "out" / "alpha-wickentry")
    assert "\n# rbuild-cache-probe\n" in cmd.read_text(encoding="utf-8")           # the line the runner greps (tools/srv-build-run.sh)
    r = run_cmd(box, cmd, RBUILD_CACHE_PROBE="1")
    assert r.returncode == 99 and cargo_calls(box) == 0, r.stdout + r.stderr          # a miss in the probe
    r = run_cmd(box, cmd)
    assert cargo_calls(box) == 1 and "cache store" in r.stderr + r.stdout, r.stdout + r.stderr
    built = list((box.root / "out").glob("alpha-wickentry.*")) or list((box.root / "out").glob("alpha-wickentry"))
    assert len(built) >= 1 and len(list(box.cache.glob("*.md5"))) == 1
    first = sorted(p.read_bytes() for p in built)
    r = run_cmd(box, cmd, RBUILD_CACHE_PROBE="1")
    assert r.returncode == 0 and "cache hit" in r.stderr + r.stdout and cargo_calls(box) == 1, r.stdout + r.stderr
    assert sorted(p.read_bytes() for p in (list((box.root / "out").glob("alpha-wickentry.*")) or list((box.root / "out").glob("alpha-wickentry")))) == first   # the cached bytes
    # a docs-only change is still a hit; new code (src changed) is a miss again
    box.write("docs/a.md", "docs changed\n")
    assert run_cmd(box, cmd, RBUILD_CACHE_PROBE="1").returncode == 0
    box.write("src/main.rs", 'fn main() { println!("x"); }\n')
    assert run_cmd(box, cmd, RBUILD_CACHE_PROBE="1").returncode == 99
    run_cmd(box, cmd)
    assert cargo_calls(box) == 2 and len(list(box.cache.glob("*.md5"))) == 2


@needs_bash
@pytest.mark.parametrize("which", ["build", "binrel"])
def test_failed_compile_stores_nothing(box, which):
    cmd = gen_cmd(box, which, box.root / "out" / "alpha-wickentry")
    r = run_cmd(box, cmd, FAKE_CARGO_FAIL="1")
    assert r.returncode != 0, r.stdout + r.stderr
    assert not box.cache.exists() or not list(box.cache.iterdir())
    assert not (box.root / "out").exists() or not list((box.root / "out").iterdir())


@needs_bash
def test_prebuilt_binary_is_stored_and_installed_without_a_compiler(box):
    """The Sofia lane of build-srv.sh: the same command file with RBUILD_PREBUILT puts the binary into the srv cache and at BIN_OUT; no cargo."""
    out = box.root / "out" / "alpha-wickentry"
    cmd = gen_cmd(box, "build", out)
    pre = box.root / "from-sofia"
    pre.write_bytes(b"built elsewhere\n")
    r = run_cmd(box, cmd, RBUILD_PREBUILT=pre.as_posix())
    assert r.returncode == 0 and "cache store" in r.stderr + r.stdout and cargo_calls(box) == 0, r.stdout + r.stderr
    assert [p.read_bytes() for p in (box.root / "out").glob("alpha-wickentry.*")] == [b"built elsewhere\n"]
    assert run_cmd(box, cmd, RBUILD_CACHE_PROBE="1").returncode == 0 and cargo_calls(box) == 0


# ssh by host and purpose: srv unpacks (prints a time) and misses the cache (99); the Sofia build returns FAKE_SOFIA_RC; both ends give one md5. Every call is logged as «host what».
FAKE_LANE = r"""ssh() { local h=srv w=other; case "$*" in *root@13.140.29.171*) h=sofia ;; esac
  case "$*" in *RBUILD_CACHE_PROBE=1*) w=probe ;; *RBUILD_PREBUILT=*) w=install ;; *"cargo build"*) w=build ;; *RBUILD_ID=*) w=queue ;; *"date +%s.%N"*) w=unpack ;; *md5sum*) w=md5 ;; esac
  echo "$h $w" >> "$FAKE_LOG"; [ $w = build ] && printf "%s" "${@: -1}" > "$FAKE_LOG.sofia"; [ $w = queue ] && case "$*" in *"RBUILD_T0=1.0 "*) echo "queue keeps the time" >> "$FAKE_LOG" ;; esac
  case "$w" in unpack) echo 1.0 ;; md5) echo "aa  -" ;; probe) return 99 ;; build) return "${FAKE_SOFIA_RC:-0}" ;;
    other) case "$*" in *"cat > "*|*"tar -xzf -"*) cat > /dev/null ;; esac ;; esac
  return 0; }
scp() { return 0; }
"""


@needs_bash
@pytest.mark.parametrize("sofia_rc,rc,queue", [("0", 0, False), ("98", 0, True), ("75", 0, True), ("101", 101, False)])
def test_build_goes_to_sofia_and_falls_back_to_the_srv_queue(tmp_path, sofia_rc, rc, queue):
    """Built there = installed on srv, no queue; Sofia busy (98) or without space (75) = the srv queue; a compile error (101) is final."""
    (tmp_path / "lane.env").write_text(FAKE_LANE, newline="\n")
    log = tmp_path / "log"
    env = dict(os.environ, BASH_ENV=(tmp_path / "lane.env").as_posix(), FAKE_LOG=log.as_posix(), FAKE_SOFIA_RC=sofia_rc, BIN_NAME="alpha-wickentry")
    env.pop("BUILD_ON", None)
    r = subprocess.run([BASH, "tools/p42/build-srv.sh", "/data/x/alpha-wickentry", "build"], cwd=REPO, env=env, capture_output=True, text=True, encoding="utf-8")
    calls = log.read_text().split("\n")
    assert r.returncode == rc and "sofia build" in calls, r.stdout + r.stderr
    assert ("queue keeps the time" in calls) is queue, calls   # else a late fallback replaces a newer binary
    assert ("srv queue" in calls) is queue and ("srv install" in calls) is (sofia_rc == "0"), calls


# ---- alpha-look: the fixed source directory synced by content (tools/rbuild-look.sh) ---------------------------------------------

LOOK = REPO / "tools" / "rbuild-look.sh"


def test_look_helper_has_no_single_quote():
    assert "'" not in LOOK.read_text(encoding="utf-8")   # on Sofia the text lands inside bash -c with single quotes


@needs_bash
@pytest.mark.skipif(not (BASH and subprocess.run([BASH, "-c", "command -v rsync"], capture_output=True).returncode == 0), reason="no rsync here (a build machine has it)")
@pytest.mark.skipif(os.name == "nt", reason="a Windows rsync reads C:/ as a remote host; the helper runs on Linux build machines only")
def test_look_sync_keeps_the_mtime_of_equal_files_and_renews_the_changed(tmp_path):
    stage, src, tgt = tmp_path / "stage", tmp_path / "look-src", tmp_path / "look-target"
    (stage / "src").mkdir(parents=True)
    (stage / "src" / "same.rs").write_text("same\n")
    (stage / "src" / "other.rs").write_text("aaaa\n")
    (stage / "src" / "gone.rs").write_text("gone\n")
    script = f'cargo() {{ :; }}; . "{LOOK.as_posix()}"; cd "{stage.as_posix()}"; rb_look_build "{src.as_posix()}" "{tgt.as_posix()}" 2'
    run = lambda: subprocess.run([BASH, "-c", script], capture_output=True, text=True)
    assert run().returncode == 0
    for name in ("same.rs", "other.rs"):
        os.utime(src / "src" / name, (1_000_000, 1_000_000))
    (stage / "src" / "other.rs").write_text("bbbb\n")   # the same size: only the content differs
    os.utime(stage / "src" / "other.rs", (500_000, 500_000))   # older than the copy: only the content may decide
    (stage / "src" / "gone.rs").unlink()
    assert run().returncode == 0
    assert (src / "src" / "same.rs").stat().st_mtime == 1_000_000
    assert (src / "src" / "other.rs").read_text() == "bbbb\n" and (src / "src" / "other.rs").stat().st_mtime > 1_000_000
    assert not (src / "src" / "gone.rs").exists()


@needs_bash
def test_alpha_look_goes_to_srv_unless_told_otherwise(tmp_path):
    """TK-1057, 25.12: its warm target on srv is the quicker one; every other binary still tries Sofia first (the test above)."""
    (tmp_path / "lane.env").write_text(FAKE_LANE, newline="\n")
    log = tmp_path / "log"
    env = dict(os.environ, BASH_ENV=(tmp_path / "lane.env").as_posix(), FAKE_LOG=log.as_posix(), FAKE_SOFIA_RC="0", BIN_NAME="alpha-look")
    env.pop("BUILD_ON", None)
    r = subprocess.run([BASH, "tools/p42/build-srv.sh", "/data/x/alpha-look", "build"], cwd=REPO, env=env, capture_output=True, text=True, encoding="utf-8")
    calls = log.read_text().split("\n")
    assert r.returncode == 0 and "srv queue" in calls and "sofia build" not in calls, r.stdout + r.stderr + repr(calls)


@needs_bash
def test_the_alpha_look_command_for_sofia_keeps_its_quoting(tmp_path):
    """The helper lands inside `bash -c` with single quotes: the body Sofia would run is one argument, parses, and builds from the fixed source directory."""
    (tmp_path / "lane.env").write_text(FAKE_LANE, newline="\n")
    log = tmp_path / "log"
    env = dict(os.environ, BASH_ENV=(tmp_path / "lane.env").as_posix(), FAKE_LOG=log.as_posix(), FAKE_SOFIA_RC="0", BIN_NAME="alpha-look", BUILD_ON="auto")
    r = subprocess.run([BASH, "tools/p42/build-srv.sh", "/data/x/alpha-look", "build"], cwd=REPO, env=env, capture_output=True, text=True, encoding="utf-8")
    assert r.returncode == 0, r.stdout + r.stderr
    # run the command with stubs: flock receives the `bash -c` body as its last argument
    stubs = 'cd() { :; }; find() { :; }; rm() { :; }; flock() { printf "%s" "${@: -1}" > "$BODY"; return 0; }\n'
    (tmp_path / "run.sh").write_text(stubs + (tmp_path / "log.sofia").read_text(encoding="utf-8"), newline="\n", encoding="utf-8")
    body = tmp_path / "body.sh"
    r = subprocess.run([BASH, (tmp_path / "run.sh").as_posix()], env=dict(os.environ, BODY=body.as_posix()), capture_output=True, text=True, encoding="utf-8")
    assert r.returncode == 0 and body.exists(), r.stderr
    text = body.read_text(encoding="utf-8")
    assert "\nrb_look_build /opt/alpha-compute/look-src /opt/alpha-compute/look-target 3 > " in text and "cp /opt/alpha-compute/look-target/release/alpha-look " in text, text
    assert subprocess.run([BASH, "-n", body.as_posix()], capture_output=True).returncode == 0


if __name__ == "__main__":
    sys.exit(pytest.main([__file__, "-q"]))
