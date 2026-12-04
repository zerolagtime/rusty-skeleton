# Plan

Write this after [RISKS.md](RISKS.md). Keep it short; it will change.

## Goal

*One or two sentences: who it is for, and what they will be able to do that they cannot do
now. This sentence is what [STATUS.md](STATUS.md) is measured against.*

## How we will know it works

*The real-world test that would show the goal is met: who does what, for how long, with
what result. For example: "the user writes a ten-word sentence in under three minutes,
unaided, in two sessions out of three".*

## Out of scope

*What will not be built. Packaging, signing and other finishing work go here until the goal
above is met.*

## Phases

Order phases by risk, not by dependency. Each phase ends with a real test, and names the
assumption in `RISKS.md` that the test settles.

### Phase 0: spikes

- One spike per open assumption at the top of `RISKS.md`, most doubtful first.
- Throwaway code in `spikes/` (not a workspace member, no coverage gate).
- **Ends when:** the top assumptions are marked holds or false, with notes in
  `docs/spikes/`.

### Phase 1: the thinnest end-to-end path

- The least that lets the person do one real task with the real input, however crude.
- **Settles:** *assumption #*
- **Real test:** *what the person does*

### Phase 2: ...

- **Settles:** *assumption #*
- **Real test:** *what the person does*

## Cost of the common tasks

For each task the person will do often, count the real actions it takes with the real
input, not with a test stand-in.

| Task | Actions with the real input | Notes |
|---|---|---|
| *Enter one letter* | | |
| *Correct a mistake* | | |
| *Finish and send* | | |

## Commits

List the next few commits only. Each is one behaviour with its tests, small enough to
brief in a paragraph (see [templates/subagent-brief.md](templates/subagent-brief.md)).
