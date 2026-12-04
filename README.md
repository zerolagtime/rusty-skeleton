# skeleton

A starting point for a Rust project that is built mostly by coding agents, with a person
directing and testing. It was distilled from one project that produced clean, well-tested
software which did not do its job: see [docs/LESSONS.md](docs/LESSONS.md). The tooling here
keeps code quality high. The process documents exist to stop that from being mistaken for
progress.

## What is in it

```
crates/core/          example of pure logic: time passed in, a trait seam, record and replay
app/skeleton-app/     the program; --smoke-test, --data-dir, and a user-data guard test
tools/replay/         replays a recording through the logic to judge a change
docs/                 LESSONS, PLAN, RISKS, STATUS, architecture, adr/, templates/
.claude/skills/       spike, delegate-commit, field-test
CLAUDE.md             standing rules for the agent
scripts/              bootstrap.sh (tools and hooks), coverage.sh (the gate)
```

## Starting a project from it

1. Copy this folder to a new repository and run `git init`.
2. Rename: replace `skeleton` in `Cargo.toml` files, `APP_DIR`, the CI smoke step and this
   README. Put the copyright holder in `LICENSE-MIT`.
3. Run `scripts/bootstrap.sh` (needs `rustup` and [`uv`](https://docs.astral.sh/uv/)). It
   installs the pinned toolchain, `cargo-deny`, `cargo-llvm-cov`, `typos`, `pre-commit` and
   the git hooks.
4. Run `cargo generate-lockfile` after renaming and commit `Cargo.lock` (CI builds with
   `--locked`).
5. Pin the GitHub actions in `.github/workflows/ci.yml` to commit SHAs.
6. **Before writing any feature**, fill in [docs/RISKS.md](docs/RISKS.md) and run a spike on
   the first line of it. Then write [docs/PLAN.md](docs/PLAN.md).

## Everyday commands

```sh
cargo test --workspace
cargo run -p skeleton-app -- --smoke-test
pre-commit run --all-files                          # what a commit checks
pre-commit run --hook-stage pre-push --all-files    # coverage gate and docs
```

## Rules the hooks enforce

| Stage | Enforces |
|---|---|
| pre-commit | whitespace and file hygiene, `typos`, `cargo fmt --check`, `cargo clippy -D warnings` (pedantic), `cargo test`, `cargo deny check` |
| commit-msg | Conventional Commits, with the crate as scope |
| pre-push | line coverage of at least 90% (`scripts/coverage.sh 90`), `cargo doc` with warnings denied |

`missing_docs` is denied and `unsafe_code` is forbidden workspace-wide. Dependencies are
exact-pinned. There is no NodeJS tooling.

## Rules the hooks cannot enforce

These are in [CLAUDE.md](CLAUDE.md) and [CONTRIBUTING.md](CONTRIBUTING.md). The three that
matter most:

1. **Prove the riskiest assumption first**, with the smallest thing a real person can run.
2. **Record real use and replay it.** Thresholds come from recordings, not from guesses.
3. **Keep [docs/STATUS.md](docs/STATUS.md) true.** It says what a real person can do with the
   software today, not what has been merged.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT), at your option.
