# replay

Replays a recording through the detector and prints what would have counted.

```sh
cargo run -p skeleton-replay -- recordings/run1.csv
cargo run -p skeleton-replay -- recordings/run1.csv --hold-ms 300
```

Use it before changing a threshold: run the old and the new value over every recording
there is, and put the numbers in the commit message or the ADR. A threshold chosen without
a recording is a guess; say so in its doc comment.
