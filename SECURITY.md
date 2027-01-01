# Security policy

## Reporting a vulnerability

Please **do not open a public issue** for security problems. Report them privately
through GitHub: **Security → Report a vulnerability** on this repository
([direct link](https://github.com/mariamikv/sudoku/security/advisories/new)).

Include what you found, how to reproduce it, and the affected platform (Android, iOS
or the Rust core, or the play counter). You can expect a first reply within a week.

## Scope

The game works offline and has no accounts. It stores the current game and the theme
choice in the app's private storage. Only if the player turns on "Share anonymous play
counts" does it also keep a few waiting counts there and send them, over HTTPS, to the
counter in `server/`, which keeps daily totals only. Reports are most useful about:

- crashes or memory-safety issues in the Rust core or the FFI layer
  (`core/sudoku-ffi`), for example from a malformed save file;
- anything sent while sharing is off, or anything sent or kept beyond what
  [the spec](openspec/changes/add-play-counts/specs/play-counts/spec.md) lists;
- vulnerable dependencies (Cargo, Gradle, Swift, npm) or CI workflow weaknesses.

## Supported versions

Only the latest commit on `develop` (the default branch) is supported.
