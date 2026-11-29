# Security policy

## Reporting a vulnerability

Please **do not open a public issue** for security problems. Report them privately
through GitHub: **Security → Report a vulnerability** on this repository
([direct link](https://github.com/mariamikv/sudoku/security/advisories/new)).

Include what you found, how to reproduce it, and the affected platform (Android, iOS
or the Rust core). You can expect a first reply within a week.

## Scope

The app is fully offline: no accounts, no network access, no analytics. The only data
it stores is the current game, in the app's private storage. Reports are most useful
about:

- crashes or memory-safety issues in the Rust core or the FFI layer
  (`core/sudoku-ffi`), for example from a malformed save file;
- vulnerable dependencies (Cargo, Gradle, Swift) or CI workflow weaknesses.

## Supported versions

Only the latest commit on `develop` (the default branch) is supported.
