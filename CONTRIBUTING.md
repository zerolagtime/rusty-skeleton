# Contributing

## Policy

This project does not accept outside contributions. Pull requests, issues and patches
from anyone other than the maintainers are closed without review. Report security
problems privately through the repository's Security tab ("Report a vulnerability").

The rest of this file is for the maintainers.

## Before you start

Read [docs/STATUS.md](docs/STATUS.md), [docs/RISKS.md](docs/RISKS.md) and
[docs/architecture.md](docs/architecture.md) first. The reasons behind the rules are in
[docs/LESSONS.md](docs/LESSONS.md).

## Setup

You need `rustup` and [`uv`](https://docs.astral.sh/uv/). Then:

```sh
scripts/bootstrap.sh
```

It installs the pinned toolchain, `cargo-deny`, `cargo-llvm-cov`, `typos` and `pre-commit`,
then the git hooks. It is safe to re-run.

## The loop

1. Pick the first open line in `docs/RISKS.md`, or the next commit in `docs/PLAN.md`.
2. If it rests on something unmeasured, write a spike (`spikes/`), not a feature.
3. Otherwise: a failing test, the least code that passes it, then tidy.
4. Commit. Update `docs/STATUS.md` if what a person can do has changed.
5. When a phase's work is in, run its field test before starting the next phase.

## Tests

- Unit tests sit beside the code. Tests of the binary are in `app/*/tests/`.
- Tests never open a device, make sound, use the network or touch real user data.
- A device is tested through its scripted stand-in. The thin real implementation gets one
  test at most: that constructing it does not panic.
- Line coverage must stay at or above 90% (`scripts/coverage.sh 90`, in the pre-push hook).
- When you change a threshold, replay the recordings with the old and new value
  (`tools/replay`) and put the numbers in the commit message.

## Documentation

`missing_docs` is denied. Each crate has a `README.md` that is also its crate-level
documentation. Decisions go in `docs/adr/` from
[the template](docs/adr/0000-template.md).

## Commit messages

[Conventional Commits](https://www.conventionalcommits.org/) with the crate as scope:

```
feat(core): count a signal once it has been held
fix(app): keep smoke runs out of the data directory
docs: record the spike on input latency
```

## Adding a dependency

1. Find the latest stable version (`cargo search <crate>`).
2. Add it to `[workspace.dependencies]` with an exact pin (`name = "=1.2.3"`), features
   trimmed, and refer to it from the crate with `name.workspace = true`.
3. Commit the updated `Cargo.lock`.
4. `cargo deny check` must pass. If it fails on a licence or an advisory, stop and decide
   in an ADR; do not widen `deny.toml` in passing.

Datasets and model files are dependencies too: check the licence inside the download, not
only on the web page, pin the file by size and SHA-256, and record it in an ADR.

## Delegating a commit to a subagent

Use [docs/templates/subagent-brief.md](docs/templates/subagent-brief.md), then
[docs/templates/review-checklist.md](docs/templates/review-checklist.md). At most two
agents at once, each in its own worktree; never two in one worktree. Remove the worktree
as soon as its commit is merged.
