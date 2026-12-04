# 1. Tooling and commit conventions

Status: accepted

## Context

The project is built mostly by agents, one commit at a time. Checks must run the same way
locally and in CI, and must be strict enough that an agent's claim "it passes" can be
verified by a hook and not by trust.

## Decision

- Git hooks use the Python **pre-commit** framework. No NodeJS tooling.
  - *pre-commit:* file hygiene, `typos`, `cargo fmt --check`, `cargo clippy -D warnings`
    with pedantic lints, `cargo test`, `cargo deny check`.
  - *commit-msg:* Conventional Commits with the crate as scope.
  - *pre-push:* line coverage of at least 90%, and `cargo doc` with warnings denied.
- `missing_docs` is denied and `unsafe_code` forbidden for the whole workspace.
- The toolchain is pinned in `rust-toolchain.toml`. Dependencies are exact-pinned in
  `[workspace.dependencies]` and `Cargo.lock` is committed.
- Debug information is reduced in the dev profile, because parallel worktrees each have a
  build directory.
- CI runs the same hooks, then the smoke test, then release builds on three platforms.

## Consequences

- A commit cannot land with failing tests, lint findings or undocumented public items.
- These checks say nothing about whether the software does its job. That is what
  `docs/RISKS.md`, `docs/STATUS.md` and field tests are for.
- Hardware and UI glue that cannot be tested must be kept thin, or the coverage gate fails.
