# Architecture

```
crates/   library crates: pure logic, small public APIs, no knowledge of the app
app/      the program: the only place that picks real implementations
tools/    command-line tools that use only the crates' public APIs
spikes/   throwaway experiments, outside the workspace
```

## Rules

- **Dependencies point one way**, from `app/` and `tools/` down to `crates/`. Crates do not
  depend on the app.
- **Logic is pure.** No clock, files, devices or network in `crates/` logic. Time is an
  argument (`now_ms`).
- **One seam per outside thing.** Each device or service sits behind a small trait (see
  `skeleton_core::Source`) with three implementations: the real one in a thin crate of its
  own, a scripted one for tests, and usually a silent one.
- **Everything read from outside is recorded** in a text format the tools can replay.
- **The app holds no logic.** If it needs a test that is hard to write, the logic belongs in
  a crate.
- **Saved data lives under one directory** that every test points somewhere temporary.

## Crates

| Crate | Purpose |
|---|---|
| `skeleton-core` | Example: a held-signal detector, the recording format, replay, the `Source` seam. |
| `skeleton-app` | The program: arguments, the data directory, the smoke test. |
| `skeleton-replay` | Replays a recording with a given tuning. |

Keep this table and the graph current when a crate is added.

```mermaid
graph TD
    app[skeleton-app] --> core[skeleton-core]
    replay[tools/replay] --> core
```
