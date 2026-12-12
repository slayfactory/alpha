"""TK-1027: the global cargo guard `tools/hooks/alpha_one_build.py` (copy of ~/.claude/hooks/alpha_one_build.py) acts only inside
the alpha tree; a build in another project whose path or command merely contains the word «alpha» passes."""
import json
import os
import subprocess
import sys
import tempfile
import unittest

HOOK = os.path.join(os.path.dirname(__file__), "..", "hooks", "alpha_one_build.py")
BUILD = "car" + "go build"  # keeps this file's own text out of the guard's command matcher


def run(cwd, cmd, project=None):
    env = {k: v for k, v in os.environ.items() if k != "CLAUDE_PROJECT_DIR"}
    if project:
        env["CLAUDE_PROJECT_DIR"] = project
    p = subprocess.run([sys.executable, HOOK], input=json.dumps({"tool_name": "Bash", "cwd": cwd, "tool_input": {"command": cmd}}),
                       capture_output=True, text=True, env=env, timeout=30)
    return "deny" in p.stdout


def tree(*parts, marker=True):
    """A real directory below a fresh temp root; with the alpha marker `.claude/hooks/alpha_hooks.py` at its top (or not)."""
    root = os.path.join(tempfile.mkdtemp(), *parts)
    os.makedirs(os.path.join(root, ".claude", "hooks"))
    if marker:
        open(os.path.join(root, ".claude", "hooks", "alpha_hooks.py"), "w").write("")
    return root


class Marker(unittest.TestCase):
    """The alpha root is found by its marker file, wherever the checkout lives (Orca workspace, .bb worktree, a sibling folder)."""
    def test_orca_workspace_and_bb_worktree_denied(self):
        orca = tree("orca", "workspaces", "alpha", "grouper")
        bb = tree(".bb", "worktrees", "tk-1", "alpha")
        for root in (orca, bb):
            self.assertTrue(run(root, BUILD), root)
            sub = os.path.join(root, "tools")
            os.makedirs(sub)
            self.assertTrue(run(sub, BUILD), sub)  # a subdirectory of the checkout
            self.assertTrue(run("C:/elsewhere", BUILD, project=root), root)  # CLAUDE_PROJECT_DIR

    def test_old_checkout_with_vps_check_only_denied(self):
        """The old `.bb/.../thr_*/alpha` branches predate alpha_hooks.py: `tools/vps-check.sh` is the second marker."""
        old = tree(".bb", "worktrees", "thr_1", "alpha", marker=False)
        os.makedirs(os.path.join(old, "tools"))
        open(os.path.join(old, "tools", "vps-check.sh"), "w").write("")
        self.assertTrue(run(old, BUILD))
        sub = os.path.join(old, "src")
        os.makedirs(sub)
        self.assertTrue(run(sub, BUILD))

    def test_non_alpha_path_passes(self):
        other = tree("orca", "workspaces", "other", "app", marker=False)
        self.assertFalse(run(other, BUILD))
        self.assertFalse(run(other, BUILD + " -p alphabet", project=other))


class Scope(unittest.TestCase):
    def test_denied_inside_alpha(self):
        self.assertTrue(run("C:/visual projects/alpha", BUILD))
        self.assertTrue(run("C:\\visual projects\\alpha\\.claude\\worktrees\\x", BUILD))
        self.assertTrue(run("C:/visual projects/alpha/tools", "time " + BUILD))
        self.assertTrue(run("C:/elsewhere", "cd \"C:/visual projects/alpha\" && " + BUILD))
        self.assertTrue(run("C:/elsewhere", BUILD, project="C:/visual projects/alpha"))
        self.assertTrue(run("C:\\Users\\x\\orca\\workspaces\\alpha\\grouper", BUILD))  # an Orca workspace path, no marker on disk

    def test_passes_outside_alpha(self):
        self.assertFalse(run("C:/projects/other", BUILD + " -p alphabet"))
        self.assertFalse(run("C:/work/alphabet-app", BUILD))
        self.assertFalse(run("C:/visual projects/alphabet", BUILD))
        self.assertFalse(run("C:/projects/other", BUILD))

    def test_remote_and_other_commands_pass_in_alpha(self):
        self.assertFalse(run("C:/visual projects/alpha", "ssh srv " + BUILD))
        self.assertFalse(run("C:/visual projects/alpha", "git status"))


if __name__ == "__main__":
    unittest.main()
