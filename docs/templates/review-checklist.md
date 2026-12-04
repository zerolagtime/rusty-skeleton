# Reviewing a delegated commit

Read the diff. The agent's report is a claim, not evidence. Each line below is something
that went wrong at least once.

## Read

- [ ] `git show --stat`: only the files the brief named? Are the documentation files there?
- [ ] The changed lines of the source, in full.
- [ ] The changed lines of the tests, in full. For each requested test: is it there, and
      would it fail if the behaviour were wrong?

## Look for

- [ ] **Loosened assertions**: `assert_eq!(x, [A])` turned into `assert_eq!(x.len(), 1)`,
      a tolerance widened, a case removed.
- [ ] **Tests that encode a bug**: a test whose expected value was changed to match what the
      code now does. Work out what the value should be.
- [ ] **Missing requested tests**, especially the awkward ones (timing, animation, a retry).
- [ ] **New `#[allow]` attributes** or lint configuration changes.
- [ ] **Skipped documentation**: README, ADR, doc comments that still describe the old
      behaviour.
- [ ] **Things not asked for**: new options, new files, refactors outside the scope.
- [ ] **Edge cases the brief did not spell out**: the first run, the retry, the empty input.
- [ ] **Changed dependencies**: pinned exactly? `Cargo.lock` committed? `deny.toml`
      untouched?

## Run again, on the rebased tree

- [ ] `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] the pre-push stage: `pre-commit run --hook-stage pre-push --all-files`
- [ ] `--smoke-test`
- [ ] the real user-data location is untouched (check its modification time)

## Then

- [ ] Fix small things yourself and amend; send large things back to a **fresh** agent
      with a more exact brief.
- [ ] Fast-forward main, remove the worktree and its branch.
- [ ] Update `docs/STATUS.md` if what a person can do has changed. It usually has not: the
      change is "built, tested in simulation only" until a field test.
