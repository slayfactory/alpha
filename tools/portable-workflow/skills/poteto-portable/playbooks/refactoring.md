### Refactoring

**You own the contract. The structure changes. The behavior does not.** Distinct from a feature, which adds behavior, and a bug fix, which corrects it. A refactor cuts code: less code, less reading.

If the cleanup reveals a missing feature or a real bug, split it out and ship the structural change first against the pinned contract. Large cross-cutting restructuring is its own task with a written plan.

1. Pin the behavior first: write a characterization test, snapshot or equivalence harness that captures current behavior before any structure moves. Type check and lint are not a pin.
2. Name the structure the code is missing (the domain shape) and the target shape: module layout, types, call graph if built today. Boring code stays when the shape is already clear and local; the reshape must delete branches or invalid states, not add indirection.
3. Subtract before you add: delete dead code, collapse one-caller wrappers, drop redundant validators, remove orphan references, then introduce the new shape. A speculative cleanup that «might help» is reverted.
4. Move in small behavior-preserving steps, each keeping the pin green. For an API reshape migrate every caller and delete the old API in the same wave; no compatibility shims. Spot-check every rename against the actual files. Delegate mechanical edits to an `executor` with a specific scope.
5. Prove behavior is unchanged on the real artifact, not «it compiles»: a script that diffs old and new outputs, or a recorded baseline replayed against the new code.
6. Confirm the change cuts code and reading; if it does not, revert it.
7. Order the commits: a subtraction commit, then the reshape, then any follow-on cleanup, each green before the next. Run **Landing**.

**Reply:** the structure that changed, the pin held against, the equivalence proof, line counts before and after, what shipped and what got reverted. No new behavior.
