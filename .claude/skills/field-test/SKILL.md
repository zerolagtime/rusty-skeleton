---
name: field-test
description: Ask a person to test the software on real hardware and turn the result into evidence. Use when a phase's work is built and has only been tested in simulation, and after the person reports on a test run or sends a recording.
---

# Field test

Each real test costs the person time and effort. Make it cheap for them and complete for
you.

## Before asking

1. Confirm the build passes the hooks and `--smoke-test`.
2. Say what the test settles (a line in `docs/RISKS.md` or a phase test in
   `docs/PLAN.md`) and what would count as success.
3. Make sure the run records what you will need (`--record` or the project's equivalent).
   You will not get a second run for free.
4. Send a request in exactly this shape:
   - the one command to run;
   - what to do, in three steps or fewer, and how long it takes;
   - what to send back: the recording, and a sentence on how it went.
5. State plainly what has only been tested in simulation.

## After the run

1. **Read what the person said first.** If they sent only a file, ask one open question
   ("what got in the way?") and carry on with what you can do meanwhile.
2. Summarise the recording with `tools/replay` or a script: counts and rates.
3. Keep three lists apart: what they said, what the numbers show, where the two disagree.
   A disagreement is a question for the person, not a conclusion.
4. Write the note in `docs/field-tests/` from `docs/templates/field-test.md`. Update
   `docs/RISKS.md` and `docs/STATUS.md`.
5. Fix the smallest thing that the evidence supports. Change thresholds only after
   replaying the recording with the new value.

## Stop rule

If two tests in a row fail on the same assumption, do not send a third build. Say that the
assumption looks false, and lay out the alternatives, including ones outside this codebase.
