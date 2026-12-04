# spikes

Throwaway code that answers one question from [docs/RISKS.md](../docs/RISKS.md).

- One folder per spike, with its own `Cargo.toml` (it starts with an empty `[workspace]`
  table so that it is not part of the main workspace), or a script.
- No coverage gate, no documentation rule, no review. It must be small enough to write in
  an hour and run in ten minutes.
- It records what it measures to a file, so that the answer is numbers.
- The result goes in `docs/spikes/` using [the template](../docs/templates/spike.md), and
  the line in `docs/RISKS.md` is updated.
- Code from a spike is never moved into `crates/`. If the answer is yes, the real thing is
  written again, test first.
