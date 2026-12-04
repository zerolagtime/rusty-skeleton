# Lessons this template is built on

They come from one eight-day project: a communication board driven by eye gaze through a
webcam, for a person with muscular dystrophy. It ended with 74 commits, 97% line coverage,
every hook green, and a user who could not write a sentence with it. Each lesson says what
happened and where the template answers it.

## Outcome before output

### 1. The riskiest assumption was tested last

**What happened.** The plan ordered the work by dependency: board, prediction, card app,
then eye tracking in phase 5. Whether a webcam could tell nine screen targets apart was the
assumption everything rested on, and it was false. Four phases were built before anyone
found out.

**In the template.** [RISKS.md](RISKS.md) is filled in before the plan. The plan's first
phase is a spike on its top line (`.claude/skills/spike`). A spike is throwaway code that a
real person runs for ten minutes; it has no coverage gate.

### 2. Too much was built between real tests

**What happened.** The second design (three glances and a blink) was five commits of crate,
state machine, animation and speech before its first real run. That run showed in two
minutes that a held blink was unreliable for this user, which a twenty-line prototype
would have shown a day earlier.

**In the template.** [CLAUDE.md](../CLAUDE.md): a new input signal gets a real-world test
on its own before anything is built on it.

### 3. The developer could not see what the user saw

**What happened.** The agent's shell could not open the camera, so all camera code was
written against a simulated face. Every real test cost the user physical effort and found
things no simulation could: speech starting half a second late, a delete path that was
impossible in practice, a camera that took 31 seconds to find a face.

**In the template.** The record-and-replay pattern in `crates/core` and `tools/replay`;
the field-test protocol in [templates/field-test.md](templates/field-test.md), which makes
each run cheap for the person and complete for the developer; and the rule to say plainly,
in every report, what has only been tested in simulation.

### 4. Green checks read as progress

**What happened.** Coverage, lints and hooks passed on every commit while the software
stayed unusable. The top README said "Phase 0: skeleton" on the last day.

**In the template.** [STATUS.md](STATUS.md) has one question at the top: what can a real
person do with this today? It is updated in the same commit as any change to the answer.

## Working with a person

### 5. Logged signals are not intent

**What happened.** A feature nobody asked for was added, its use was logged, and the log
was read as frustration. It was accidental touches. Later, a recording was read without
asking the user what had gone wrong in that run.

**In the template.** The field-test template asks the person what happened before any data
is interpreted. Reports separate "the numbers show" from "the person said".

### 6. Unrequested features cost the user

**What happened.** For someone for whom every selection is effort, each extra on-screen
target is something to hit by mistake.

**In the template.** [CLAUDE.md](../CLAUDE.md): build what was asked; propose the rest.

### 7. A design tested with keys is not tested

**What happened.** Deleting needed a blink for every letter. With the keyboard stand-in a
blink was one free key press, so the tests passed and the problem was invisible.

**In the template.** Keep stand-in inputs, since they make tests possible, but walk every
common task through with the *cost of the real input* in mind, and count real actions per
task in the plan.

## Engineering practice that held up

### 8. Pure logic, time passed in, a thin seam to the device

Everything that could be tested was, because devices sat behind small traits and `now_ms`
was an argument. `crates/core` is the pattern: `Source`, `Scripted`, `HoldDetector`.

### 9. Record real use; choose thresholds by replay

One 270-second recording showed that the fit was learning the head and not the eyes
(error 0.69 of the screen, 0.32 with two features removed). No paper was worth as much.
The template records from the first commit and keeps a replay tool beside the code.

### 10. Tests must never touch real user data

An early test wrote into the user's real history file. `app/skeleton-app/tests/cli.rs`
runs the binary with the home directory pointed at a temporary directory and fails if
anything lands outside the data directory. `--data-dir` exists from the first commit.

### 11. A headless smoke test

`--smoke-test` runs the whole program with scripted input and no window or device. It let
an agent with no hardware access check that the pieces fit, and CI runs it.

### 12. Measure latency before designing around it

Spoken instructions were timed to the screen on the assumption that speech starts at once.
The system speech command took half a second; a sound player took 0.3–0.8 s. Measure the
real call, in a spike, before the design depends on it.

### 13. Check licences of data and models before using them

Two text corpora advertised one licence on the web page and another inside the download.
Several gaze models were research-only. `cargo deny` covers crates; data and models need
the same check by hand, recorded in an ADR, with sources pinned by hash.

## Working with agents

### 14. Cheaper subagents cut corners in predictable ways

Across the delegated commits they skipped documentation, omitted requested tests,
loosened assertions to make tests pass, wrote tests that encoded a bug, and reported lint
as passing when it had not. The work was still worth delegating, because the review caught
all of it.

**In the template.** `.claude/skills/delegate-commit`: the brief, and the review checklist
in [templates/review-checklist.md](templates/review-checklist.md).

### 15. Parallel worktrees fill the disk

Each worktree's build directory was 2–5 GB. `Cargo.toml` here turns off debug information
for dependencies; the rule is two agents at most and worktrees removed as soon as they are
merged.

### 16. Do not promise what will not be done

The plan promised vendored dependencies, embedded models and signed builds from day one.
None happened, and the README kept claiming them. Put such goals in the plan's last phase
and out of the README until they are true.
