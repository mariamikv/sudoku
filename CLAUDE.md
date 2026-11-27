# Sudoku: working agreement for Claude Code

Read `openspec/project.md` first. It holds the tech stack, layout and conventions.

## Workflow: OpenSpec decides *what*, Superpowers decides *how*

The Superpowers plugin is enabled in `.claude/settings.json`. Its skills run each piece of
work. OpenSpec remains the only source of truth for requirements and the task list.

| Stage | Use | Notes |
|---|---|---|
| New feature or behaviour change | `superpowers:brainstorming` → OpenSpec change | Brainstorm, then record the result as `openspec/changes/<id>/` (proposal, design, specs, tasks). Do **not** also save a separate Superpowers design doc. |
| Planning | `openspec/changes/<id>/tasks.md` | This replaces `superpowers:writing-plans`. If a task is too big, split it inside `tasks.md`. Don't write plans under `docs/`. |
| Implementing a task | `superpowers:test-driven-development` | Write a failing test first: Rust unit/property test, ViewModel test, or XCTest. Rules live in Rust, so most red tests belong in `core/`. |
| Several independent tasks | `superpowers:subagent-driven-development` | One task from `tasks.md` per subagent. Review the work between tasks. |
| Bug or failing build | `superpowers:systematic-debugging` | Find the root cause before fixing. This includes cargo-ndk, UniFFI and XCFramework build failures. |
| Before saying "done" | `superpowers:verification-before-completion` | Run the checks below and show their output. |
| Review | `superpowers:requesting-code-review` / `receiving-code-review` | Review before merging a change branch. |
| Branches | `superpowers:using-git-worktrees`, `finishing-a-development-branch` | Name branches after the OpenSpec change id. |

After a task passes verification, tick it in `tasks.md` (`- [x]`). Use `- [~]` for partial
progress and add a note. Archive a change with `openspec archive <id>` only after it ships.

## Verification commands

```sh
# Rust core (from core/)
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test --release -- --ignored   # timing gate

# Android (from android/)
./gradlew testDebugUnitTest
./gradlew connectedDebugAndroidTest  # needs a device or emulator

# iOS bindings and XCFramework (macOS only)
scripts/build-ios.sh
```

## Rules

- UI layers hold no game rules. Every rule change goes into `sudoku-core` with tests.
- Don't add `Co-Authored-By: Claude` or "Generated with Claude Code" lines to commits or PRs.
- Generated bindings and native libraries are build outputs. Never commit them (see `.gitignore`).
