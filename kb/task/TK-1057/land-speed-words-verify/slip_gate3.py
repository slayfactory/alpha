"""TK-1057 verifier: try to slip a speedup past gate 3 of tools/land.sh. WANT[case] = armed (a refusal that names «Equiv:») with the new script and with master's. LAND_SCRIPT = the script under test."""
import os, sys, unittest
R = os.environ["REPO"]
sys.path.insert(0, os.path.join(R, "tools", "tests"))
import test_land as TL
NEW = os.environ.get("LAND_SCRIPT", "") == ""
if not NEW:
    TL.LAND = os.environ["LAND_SCRIPT"]
A = {"src/a.rs": "p\n"}; K = {"kb/task/TK-1/x-verify/a.rs": "v\n"}
S = "speed up the scan"; T = "tweak the scan"


class Slip(TL.Isolated):
    def setUp(self):
        super().setUp(); open(TL.RECS, "w").close(); self.d = TL.repo()

    def armed(self, name, cwd=None):
        TL.verdict("LAND %s %s" % (name, TL.git(self.d, "rev-parse", name)[:9]))
        rc, out = TL.land(os.path.join(self.d, cwd) if cwd else self.d, "--check", name)
        self.assertTrue(rc == 0 or "Equiv:" in out, out)   # nothing else may refuse
        return rc != 0

    def one(self, commits, name="eng-x", new=True, old=True, cwd=None, trunk=None):
        if trunk:
            for f, t in trunk.items():
                os.makedirs(os.path.dirname(os.path.join(self.d, f)), exist_ok=True); open(os.path.join(self.d, f), "w").write(t); TL.git(self.d, "add", f)
            TL.git(self.d, "commit", "-qm", "base")
        for i, (files, msg) in enumerate(commits):
            (TL.commit_on if i else TL.branch)(self.d, name, files, msg)
        self.assertEqual(self.armed(name, cwd), new if NEW else old)

    # a real speedup: armed before and after
    def test_src(self): self.one([(A, S)])
    def test_looks(self): self.one([({"looks/src/a.rs": "p\n"}, S)])
    def test_src_data(self): self.one([({"src/breakout/keys.tsv": "p\n"}, S)])
    def test_cargo_root(self): self.one([({"Cargo.toml": "p\n"}, "pgo profile")])
    def test_cargo_lock(self): self.one([({"Cargo.lock": "p\n"}, S)])
    def test_cargo_looks(self): self.one([({"looks/Cargo.toml": "p\n"}, S)])
    def test_cargo_nested(self): self.one([({"crates/x/Cargo.toml": "p\n"}, S)])
    def test_build_rs(self): self.one([({"build.rs": "p\n"}, S)])
    def test_tools_rs(self): self.one([({"tools/p42/a.rs": "p\n"}, S)])
    def test_src_with_kb_one_commit(self): self.one([({**A, **K}, S)])
    def test_cargo_with_kb_one_commit(self): self.one([({"Cargo.toml": "p\n", **K}, S)])
    def test_src_then_kb(self): self.one([(A, S), (K, "count")])
    def test_kb_then_src(self): self.one([(K, "count"), (A, S)])
    def test_branch_word_src(self): self.one([(A, T)], "speed-x")
    def test_branch_word_src_with_kb(self): self.one([({**A, **K}, T)], "pgo-x")
    def test_branch_word_looks(self): self.one([({"looks/src/a.rs": "p\n"}, T)], "perf-x")
    def test_dirs_named_kb_and_docs_inside_src(self): self.one([({"src/kb/a.rs": "p\n", "src/docs/b.rs": "p\n"}, S)])
    def test_dirs_that_begin_with_kb(self): self.one([({"kbtool/a.rs": "p\n", "docs-gen/b.rs": "p\n"}, S)])
    def test_nested_docs_dir(self): self.one([({"crates/x/docs/a.rs": "p\n"}, S)])
    def test_from_a_subdirectory(self): self.one([({**A, **K}, S)], cwd=".claude")
    def test_branch_word_from_a_subdirectory(self): self.one([(A, T)], "perf-y", cwd=".claude")

    def test_moved_out_of_src(self):
        TL.git(self.d, "checkout", "-q", "master"); self._base({"src/a.rs": "p\n" * 30}); self._mv("src/a.rs", "kb/a.rs", S); self.assertTrue(self.armed("eng-m") or not NEW)

    def test_moved_into_src(self):
        self._base({"kb/a.rs": "p\n" * 30}); self._mv("kb/a.rs", "src/a.rs", S); self.assertTrue(self.armed("eng-m"))

    def test_speed_commit_behind_a_merge(self):
        TL.branch(self.d, "side", A, S); TL.branch(self.d, "eng-m", K, "count"); TL.git(self.d, "checkout", "-q", "eng-m"); TL.git(self.d, "merge", "-q", "--no-ff", "-m", "merge side", "side"); TL.git(self.d, "checkout", "-q", "master")
        self.assertTrue(self.armed("eng-m"))

    # records: must not arm any more
    def test_kb_only(self): self.one([(K, S)], new=False, old=True)
    def test_docs_rs_only(self): self.one([({"docs/x/b.rs": "p\n"}, S)], new=False, old=True)
    def test_kb_crate(self): self.one([({"kb/task/TK-1/c/Cargo.toml": "p\n"}, S)], new=False, old=True)
    def test_src_tweak_then_kb_word(self): self.one([(A, T), (K, "the gap is speed and refusals")], new=False, old=True)

    # gaps
    def test_gap_kb_file_included_by_src(self): self.one([({"kb/hot.rs": "q\n"}, S)], new=False, old=True, trunk={"src/lib.rs": 'include!("../kb/hot.rs");\n', "kb/hot.rs": "p\n"})
    def test_gap_word_on_the_kb_half(self): self.one([({"kb/hot.rs": "q\n"}, S), ({"src/lib.rs": 'include!("../kb/hot.rs");\n'}, "wire")], new=False, old=True)
    def test_gap_toolchain_both(self): self.one([({"rust-toolchain.toml": "p\n", ".cargo/config.toml": "p\n"}, S)], new=False, old=False)
    def test_gap_non_ascii_name_branch_word_both(self): self.one([({"tools/скан.rs": "p\n"}, T)], "perf-z", new=False, old=False)

    def _base(self, files):
        for f, t in files.items():
            os.makedirs(os.path.dirname(os.path.join(self.d, f)), exist_ok=True); open(os.path.join(self.d, f), "w").write(t); TL.git(self.d, "add", f)
        TL.git(self.d, "commit", "-qm", "base")

    def _mv(self, a, b, msg):
        TL.git(self.d, "checkout", "-qb", "eng-m"); os.makedirs(os.path.dirname(os.path.join(self.d, b)), exist_ok=True); TL.git(self.d, "mv", a, b); TL.git(self.d, "commit", "-qm", msg); TL.git(self.d, "checkout", "-q", "master")
