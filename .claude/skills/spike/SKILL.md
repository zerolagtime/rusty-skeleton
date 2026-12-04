---
name: spike
description: Test one risky assumption with the smallest thing a real person can run, before building on it. Use before starting a feature that depends on hardware, a sensor, a person's ability to produce an input, or the timing of an external call, and whenever docs/RISKS.md has an open line at the top.
---

# Spike

A spike answers one yes/no question from `docs/RISKS.md` with real-world numbers. It is
not a prototype of the feature.

## Steps

1. **Name the question.** Take the first open line of `docs/RISKS.md`, or add the
   assumption the requested work rests on. Phrase it so that a number answers it
   ("can the device tell left from right at least 18 times in 20?").
2. **Decide what counts as yes before running anything**, and write it down.
3. **Write the least code that measures it** in `spikes/<name>/` (outside the workspace;
   see `spikes/README.md`). No tests, no polish. It must:
   - run with one command,
   - take the person under ten minutes,
   - write what it measures to a file, as numbers.
4. **If you cannot run it yourself** (no device access), say so and ask the person to run
   it, using the request format in `docs/templates/field-test.md`: one command, three
   steps or fewer, what to send back.
5. **Ask what happened** before reading the file.
6. **Write the note** in `docs/spikes/` from `docs/templates/spike.md`, and update the line
   in `docs/RISKS.md` to holds or false, with the link.
7. **If false, stop.** Revise `docs/PLAN.md` with the person before building anything.

## Do not

- Build the feature "while we are here".
- Move spike code into `crates/`. If the answer is yes, write it again, test first.
- Treat a simulated input as an answer.
