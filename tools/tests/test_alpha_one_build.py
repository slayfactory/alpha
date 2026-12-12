"""TK-1027: the global cargo guard `tools/hooks/alpha_one_build.py` (copy of ~/.claude/hooks/alpha_one_build.py) acts only inside
the alpha tree; a build in another project whose path or command merely contains the word «alpha» passes."""
import json
import os
import subprocess
import sys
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


class Scope(unittest.TestCase):
    def test_denied_inside_alpha(self):
        self.assertTrue(run("C:/visual projects/alpha", BUILD))
        self.assertTrue(run("C:\\visual projects\\alpha\\.claude\\worktrees\\x", BUILD))
        self.assertTrue(run("C:/visual projects/alpha/tools", "time " + BUILD))
        self.assertTrue(run("C:/elsewhere", "cd \"C:/visual projects/alpha\" && " + BUILD))
        self.assertTrue(run("C:/elsewhere", BUILD, project="C:/visual projects/alpha"))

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
