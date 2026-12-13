### Refactoring

**You own the contract. The structure changes. The behavior does not.** Distinct from a feature, which adds behavior, and a bug fix, which corrects it. A refactor cuts code: less code, less reading, fewer tokens (S-222); the report gives the lines before and after.

If the cleanup reveals a missing feature or a real bug, split it out and ship the structural change first against the pinned contract. A redesign is allowed, but name it and route it as a feature. Large cross-cutting restructuring is its own task with a written plan, not this playbook.

1. Pin the behavior contract first: learn it from the affected subsystem, then write a characterization test, snapshot or equivalence harness that captures current behavior before any structure moves. If the area has no coverage, write the pin before touching structure. Type check and lint are not a pin.
2. Name the structure the code is missing (the domain shape). Boring code stays when the shape is already clear and local. The reshape must delete branches or invalid states, not add indirection.
3. Name the target shape: what the module layout, types and call graph should be if built today.
4. Subtract before you add: delete dead code, collapse one-caller wrappers, drop redundant validators, remove orphan references, then introduce the new shape. The smallest change that reaches the target ships; a speculative cleanup that "might help" is reverted.
5. Move in small behavior-preserving steps, each keeping the pin green. For an API reshape migrate every caller and delete the old API in the same wave; no compatibility shims, no parallel old-and-new paths. Spot-check every rename against the actual files (strings, prose and back-references are missed silently). Delegate mechanical edits to an `executor` agent with a specific scope (file paths, the names being moved, the behavior to hold).
6. Prove behavior is unchanged on the real artifact, not "it compiles": an equivalence check — a script that diffs old and new outputs, or a recorded baseline replayed against the new code. Moved or rewritten code keeps its verified behavior (`references/owner-rules.md`).
7. Confirm the change cuts code and reading (lines before and after); if it does not, revert it.
8. Order the commits: a subtraction commit, then the reshape, then any follow-on cleanup, each green before the next. Run **Landing**.

**Reply:** the structure that changed, the pin you held it against, the equivalence proof, the line counts before and after, what shipped and what got reverted. No new behavior.
