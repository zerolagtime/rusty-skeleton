# skeleton-app

The program. It is the only composition root: it picks the real implementations and hands
them to the logic in `crates/`. It holds no logic of its own worth testing by hand.

```sh
cargo run -p skeleton-app -- --help
cargo run -p skeleton-app -- --smoke-test
cargo run -p skeleton-app -- --data-dir /tmp/skeleton-data
```

Three things here are part of the template and should survive whatever the program becomes:

- **`--smoke-test`** runs the whole program with a scripted input and no window, device or
  user data, and exits 0 when it worked. CI runs it, and so can an agent that has no access
  to the hardware.
- **`--data-dir`** exists from the first commit. Anything the program saves goes under one
  directory that can be pointed somewhere else.
- **`tests/cli.rs`** runs the real binary with the home directory pointed at a temporary
  directory and fails if anything is written outside it. Tests and smoke runs must never
  touch a real person's data.
