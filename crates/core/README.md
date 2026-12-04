# skeleton-core

The example of how logic is written in this template. Replace its contents; keep its shape.

- **Pure.** No files, no devices, no clock. Time is an argument (`now_ms`), so every
  behaviour is tested directly and deterministically.
- **`Source`** is the seam to the outside world: a real device implements it in a thin crate
  of its own, and `Scripted` stands in for it in tests.
- **`record`** turns every sample into a line of CSV and back. Anything read from hardware
  or from a person is recorded, so that a change can be judged by replaying real data.
- **`HoldDetector`** is the worked example: a signal counts once it has been held for a
  time, and must drop before it can count again.

```rust
use skeleton_core::{HoldConfig, HoldDetector};

let mut detector = HoldDetector::new(HoldConfig::default());
assert!(!detector.update(0, Some(0.0))); // at rest: armed
assert!(!detector.update(100, Some(1.0))); // raised
assert!(detector.update(500, Some(1.0))); // held for 400 ms: counts once
assert!(!detector.update(900, Some(1.0))); // still raised: does not repeat
```
