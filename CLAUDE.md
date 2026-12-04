# Rules for the agent

Read [docs/STATUS.md](docs/STATUS.md) and [docs/RISKS.md](docs/RISKS.md) at the start of
every session. The reasons for these rules are in [docs/LESSONS.md](docs/LESSONS.md).

## Order of work

1. **Risk first.** Before building a feature, name the assumption it rests on that is least
   certain. If no real-world evidence supports it, run a spike (`/spike`) and stop until
   the result is in. Add the assumption and the result to `docs/RISKS.md`.
2. **A new signal is tested alone.** Anything read from hardware or from a person (a
   sensor, a gesture, a timing) gets a real-world test by itself before anything is built
   on it.
3. **Smallest step to the next real test.** Prefer one commit and a test run over five
   commits and a test run.

## What counts as done

- A feature is done when a real person has used it, not when it is merged. Until then say
  "built, tested in simulation only" in every report and in `docs/STATUS.md`.
- Update `docs/STATUS.md` in the same commit as any change to what a person can do.
- Never state that something works on real hardware unless a recording or the person's
  own words say so.

## Working with the person

- Build what was asked. Propose anything else; do not add it.
- Each real test costs them time and effort. Before asking for one, use
  `/field-test`: say exactly what to run, how long it takes, and what to send back.
- After a test, ask what happened before interpreting recordings or logs. In reports, keep
  "the numbers show" apart from "you said".
- When a stand-in input (keys for a sensor) makes a task easy in tests, count what the same
  task costs with the real input.

## Code

- Red, green, refactor. A failing test first.
- Logic is pure: no clock, files or devices. Time is an argument. Devices sit behind a small
  trait in a thin crate of their own, with a scripted stand-in for tests.
- Every threshold is a documented config field with its default. Say in the comment whether
  the default came from a recording or is a guess.
- Anything read from the outside world is recorded (`skeleton_core::record` is the
  pattern), and thresholds are changed by replaying recordings (`tools/replay`).
- Tests and smoke runs never read or write real user data. Anything saved goes under the
  data directory, which tests point at a temporary directory. Keep the guard tests in
  `app/skeleton-app/tests/cli.rs` passing.
- Measure the latency of any external call (speech, sound, network, a child process)
  before the design depends on its timing.
- Check the licence of every dataset and model before using it, and record it in an ADR.
- Dependencies are exact-pinned (`=x.y.z`) in `[workspace.dependencies]`.

## Commits

- Conventional Commits with the crate as scope. Hooks must pass; never `--no-verify`.
- Commit when asked. Push only when asked.
- Delegated commits follow `/delegate-commit`: a narrow brief, then a review of the diff
  itself. At most two subagents at once; remove each worktree as soon as it is merged.

## Stopping

If two real tests in a row fail on the same assumption, stop building and say so. Offer the
alternatives, including ones outside this codebase (other hardware, existing software).
