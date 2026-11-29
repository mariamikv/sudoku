# Contributing

Thanks for your interest! This is a small personal project, so please open an issue
to discuss a change before sending a large pull request.

## How changes are made

1. **Spec first.** New behaviour starts as an [OpenSpec](openspec/) change under
   `openspec/changes/<id>/`: a proposal, a design, spec deltas and a `tasks.md`.
2. **Rules live in Rust.** The apps hold no game rules; every rule change goes into
   `core/sudoku-core` with tests. The Android and iOS code only renders snapshots.
3. **Test first.** Write a failing test (Rust unit or property test, Android ViewModel
   or UI test, XCTest or XCUITest), then make it pass.
4. **One task, one commit.** Tick the task in `tasks.md` in the same commit.

## Checks before a pull request

```sh
cd core
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test --release -- --ignored   # level checks and timing gate

cd ../android
./gradlew testDebugUnitTest
```

iOS tests need macOS (see [`ios/README.md`](ios/README.md)); CI runs them on every
pull request that touches `ios/` or `core/`.

Generated files (UniFFI bindings, `.so` libraries, the XCFramework, the Xcode project)
are build outputs and must not be committed.

## Security

Please report vulnerabilities privately, as described in [SECURITY.md](SECURITY.md).
