# Portable workflow (TK-1027, В-294)

The generic half of the alpha workflow, kept at the user level so a new project gets it too. alpha-research, RULEBOOK, VESSELS, kb and the Chronicle stay in alpha.

    python tools/portable-workflow/install.py [--home DIR] [--dry-run]
    python tools/portable-workflow/install.py --check     # writes nothing; exit 1 when ~/.claude differs from this folder

| source | installed to | what |
|---|---|---|
| `agents/*.md` | `~/.claude/agents/` | executor, verifier, critic, turbo-critic, reader, light (same model and effort as `.claude/agents/`) |
| `skills/poteto-portable/` | `~/.claude/skills/poteto-portable/` | poteto-mode without alpha paths (named differently on purpose: a user-level skill beats a project one of the same name) |
| `hooks/workflow_hooks.py` | `~/.claude/hooks/` | answer length 5/1/10, go-question, agree-opener, child report ≤ 5 lines in English, child title, handoff at 265k; spawn gate (agent-file role, owner words, Split, effort, brief size, Replan from v3, T3 spawn tools, children do not spawn); force-push of the default branch; artifact only on request; SubagentStop: item parity, record lines, reader 15 / light 3 |
| `hooks/shared_checks.py`, `child_limit.py`, `owner_lexicon.py` | `~/.claude/hooks/` | shared with the alpha hook: numbered items of a brief, the six record lines, the shell parser / default branch; the child limit; first line, hashes, dead-end words, /clear, event-turn silence |
| `CLAUDE.md` | `~/.claude/CLAUDE.md` | the core owner rules, between two marker lines; the rest of the file is kept |
| — | `~/.claude/settings.json` | four hook entries (UserPromptSubmit, Stop, SubagentStop, PreToolUse Agent\|Task); every other entry kept |

Every overwritten file is first copied to `~/.claude/backups/workflow-portable-<time>/`; a second run changes nothing. The hook is silent where `<project>/.claude/hooks/alpha_hooks.py` exists (alpha), where `<project>/.claude/no-workflow-hooks` exists, or with `WORKFLOW_HOOKS=off`. Tests: `python -m pytest tools/tests/test_workflow_hooks.py`.

**Sync rule (preferences 51):** a change to a generic workflow rule in alpha is mirrored here and installed in the same commit; run `--check` before a commit that touches either side. The copy cannot silently fall behind: `--check` names every missing or differing file, the `CLAUDE.md` block and the four hook entries.
