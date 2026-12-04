# Assumptions and risks

Fill this in before [PLAN.md](PLAN.md). List every assumption the project rests on, most
doubtful first. An assumption is "open" until real-world evidence settles it; tests against
a simulation are not evidence.

The first open line decides what is worked on next.

| # | Assumption | If it is false | Evidence so far | How to test it cheaply | State |
|---|---|---|---|---|---|
| 1 | *Example: the sensor can tell the N things apart that the design needs, for this person, in their room* | *The whole design changes* | *None* | *Spike: record ten minutes, count how often each is told apart* | open |
| 2 | *Example: the person can produce the input signal reliably (a held blink, a key, a voice command)* | *No way to confirm a choice* | *None* | *Spike: twenty attempts, count successes* | open |
| 3 | *Example: the system call we time against (speech, sound) starts within 100 ms* | *Prompts arrive late* | *None* | *Measure it ten times in a script* | open |

## States

- **open**: no real-world evidence.
- **holds**: a spike or field test supports it. Link the note in `docs/spikes/` or
  `docs/field-tests/`.
- **false**: evidence against it. Link the note, and the ADR that changed the design.

## Rules

- Add a line whenever a design choice rests on something nobody has measured.
- A line may only move to **holds** with a link to evidence from real use.
- When a line turns **false**, stop and revise the plan before building further.
