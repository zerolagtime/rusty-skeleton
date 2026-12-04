//! The seam between the logic and whatever produces the signal.

use std::collections::VecDeque;

use crate::Level;

/// Something that produces readings: a device, a file, a script.
///
/// The real implementation lives in its own thin crate and is the only code that touches
/// the device. Everything else is written against this trait and tested with [`Scripted`].
pub trait Source {
    /// The newest reading, or `None` when there is nothing new since the last call.
    fn poll(&mut self) -> Option<Level>;
}

/// Plays back readings given in advance, for tests and for `--smoke-test`.
#[derive(Debug, Clone, Default)]
pub struct Scripted {
    readings: VecDeque<Level>,
}

impl Scripted {
    /// A source that gives `readings` in order, then nothing.
    #[must_use]
    pub fn new(readings: impl IntoIterator<Item = Level>) -> Self {
        Self {
            readings: readings.into_iter().collect(),
        }
    }
}

impl Source for Scripted {
    fn poll(&mut self) -> Option<Level> {
        self.readings.pop_front()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_script_plays_in_order_and_then_runs_out() {
        let mut source = Scripted::new([Some(0.5), None]);
        assert_eq!(source.poll(), Some(Some(0.5)));
        assert_eq!(source.poll(), Some(None));
        assert_eq!(source.poll(), None);
    }
}
