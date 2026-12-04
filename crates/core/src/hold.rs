//! A signal that counts once it has been held.

use crate::Level;

/// Tuning for [`HoldDetector`]. Every threshold is a field with a documented default, so
/// that a recording can be replayed with other values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HoldConfig {
    /// The signal is raised at or above this level. Default 0.6.
    pub on: f32,
    /// The signal is at rest below this level. Default 0.4.
    pub off: f32,
    /// How long it must stay raised to count. Default 400 ms.
    pub hold_ms: u64,
}

impl Default for HoldConfig {
    fn default() -> Self {
        Self {
            on: 0.6,
            off: 0.4,
            hold_ms: 400,
        }
    }
}

/// Counts a raised signal once it has been held for [`HoldConfig::hold_ms`]. The signal
/// must come back to rest before it can count again, and nothing counts until it has
/// been at rest once.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HoldDetector {
    config: HoldConfig,
    raised_since_ms: Option<u64>,
    armed: bool,
}

impl HoldDetector {
    /// A detector that waits for the signal to be at rest.
    #[must_use]
    pub const fn new(config: HoldConfig) -> Self {
        Self {
            config,
            raised_since_ms: None,
            armed: false,
        }
    }

    /// The tuning in use.
    #[must_use]
    pub const fn config(&self) -> &HoldConfig {
        &self.config
    }

    /// How much of the hold time has passed, 0 to 1, for showing progress.
    #[must_use]
    #[expect(clippy::cast_precision_loss, reason = "durations far below 2^24 ms")]
    pub fn progress(&self, now_ms: u64) -> f32 {
        self.raised_since_ms.map_or(0.0, |since| {
            let held = now_ms.saturating_sub(since) as f32;
            (held / self.config.hold_ms.max(1) as f32).min(1.0)
        })
    }

    /// Feeds one reading taken at `now_ms`. Returns whether the signal counted now.
    pub fn update(&mut self, now_ms: u64, level: Level) -> bool {
        let Some(level) = level.filter(|level| level.is_finite()) else {
            // Unreadable: whatever was in progress is dropped.
            self.raised_since_ms = None;
            return false;
        };
        if level < self.config.off {
            self.armed = true;
            self.raised_since_ms = None;
            return false;
        }
        if !self.armed {
            return false;
        }
        if level >= self.config.on && self.raised_since_ms.is_none() {
            self.raised_since_ms = Some(now_ms);
        }
        let held = self
            .raised_since_ms
            .is_some_and(|since| now_ms.saturating_sub(since) >= self.config.hold_ms);
        if held {
            self.raised_since_ms = None;
            self.armed = false;
        }
        held
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The times at which the detector counts, fed `levels` 100 ms apart from 0.
    fn counted(levels: &[Level]) -> Vec<u64> {
        let mut detector = HoldDetector::new(HoldConfig::default());
        (0_u64..)
            .step_by(100)
            .zip(levels)
            .filter_map(|(t, level)| detector.update(t, *level).then_some(t))
            .collect()
    }

    const REST: Level = Some(0.0);
    const UP: Level = Some(1.0);

    #[test]
    fn a_held_signal_counts_once() {
        assert_eq!(counted(&[REST, UP, UP, UP, UP, UP, UP, UP, UP, UP]), [500]);
    }

    #[test]
    fn a_short_one_does_not_count() {
        assert_eq!(counted(&[REST, UP, UP, UP, REST, REST]), [0_u64; 0]);
    }

    #[test]
    fn it_must_come_back_to_rest_to_count_again() {
        let levels = [REST, UP, UP, UP, UP, UP, REST, UP, UP, UP, UP, UP];
        assert_eq!(counted(&levels), [500, 1100]);
    }

    #[test]
    fn nothing_counts_until_it_has_been_at_rest() {
        assert_eq!(counted(&[UP, UP, UP, UP, UP, UP, UP]), [0_u64; 0]);
    }

    #[test]
    fn between_the_thresholds_a_hold_goes_on_but_does_not_start() {
        let between = Some(0.5);
        assert_eq!(
            counted(&[REST, UP, between, between, between, between]),
            [500]
        );
        assert_eq!(
            counted(&[REST, between, between, between, between, between]),
            [0_u64; 0]
        );
    }

    #[test]
    fn an_unreadable_frame_drops_the_hold() {
        let levels = [
            REST,
            UP,
            UP,
            UP,
            None,
            UP,
            UP,
            UP,
            Some(f32::NAN),
            UP,
            UP,
            UP,
            UP,
            UP,
        ];
        assert_eq!(counted(&levels), [1300]);
    }

    #[test]
    fn progress_grows_to_one() {
        let mut detector = HoldDetector::new(HoldConfig::default());
        assert!(detector.progress(0).abs() < 1e-6);
        detector.update(0, REST);
        detector.update(100, UP);
        assert!((detector.progress(300) - 0.5).abs() < 1e-6);
        assert!((detector.progress(5000) - 1.0).abs() < 1e-6);
        assert_eq!(detector.config().hold_ms, 400);
    }
}
