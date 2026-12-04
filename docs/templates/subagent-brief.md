# Brief for one delegated commit

Copy, fill in, and send as the whole prompt. The agent knows nothing else.

```
You are making ONE commit in a Rust workspace, on your own worktree branch. Do not push.

## Why
<Two or three sentences: the problem, with the evidence (a number from a recording, what
the person said). An agent that knows why makes better small decisions.>

## Files
<Exact paths to read and to change. Name any file it must NOT change because another
change is in progress there.>

## Behaviour (exact)
<Numbered, testable statements. Name the functions and types. State defaults as numbers.
State what must stay unchanged.>

## Tests to write first
<The cases, by name or description. Say: update existing tests that assumed the old
behaviour; do not delete or loosen them; if you change a threshold or remove a test,
report it and why.>

## Documentation
<The exact files and sections to update. Agents skip this unless it is listed.>

## Rules
- Red, green, refactor: write each test first and see it fail.
- Tests never open a device, make sound, use the network, or touch real user data.
- Fix lint findings; do not add `#[allow]`. If one is truly needed use
  `#[expect(..., reason = "...")]`.

## Checks to run and pass before committing
cargo fmt --all
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
typos
cargo llvm-cov -p <crate> --summary-only     (report the line coverage)
<cargo deny check, if dependencies change: on failure STOP and report; do not edit deny.toml>

## Commit
Plain `git commit` (hooks run; never --no-verify). Conventional commit:
`<type>(<crate>): <what changed>`, with a short body on why.

## Report back
Commit hash, branch, worktree path, coverage, every test changed or removed and why, and
anything not done or done differently from this brief. Be exact: the diff will be read
and every check rerun.
```
