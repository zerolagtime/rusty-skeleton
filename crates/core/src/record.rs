//! Recordings: every reading as a line of CSV, and back again.
//!
//! Record numbers only, never raw pictures or sound. A recording made during real use is
//! the only evidence of how the software behaves outside its tests, so every threshold
//! is chosen by replaying recordings (see `tools/replay`), not by guessing.

use std::fmt;

use crate::{HoldConfig, HoldDetector, Level};

/// The first line of a recording.
pub const HEADER: &str = "t_ms,level";

/// One line of a recording.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    /// When the reading was taken.
    pub t_ms: u64,
    /// What was read. An empty cell when it could not be read.
    pub level: Level,
}

/// The CSV line for `sample` (no line ending).
#[must_use]
pub fn line(sample: &Sample) -> String {
    let level = sample
        .level
        .map_or_else(String::new, |level| format!("{level:.5}"));
    format!("{},{level}", sample.t_ms)
}

/// Why a recording could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// The line, counted from 1.
    pub line: usize,
    /// What is wrong with it.
    pub reason: &'static str,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.reason)
    }
}

impl std::error::Error for ParseError {}

/// Reads a recording written with [`HEADER`] and [`line()`].
///
/// # Errors
///
/// A [`ParseError`] naming the first line that is not a header or a sample.
pub fn parse(text: &str) -> Result<Vec<Sample>, ParseError> {
    let mut lines = text.lines().enumerate();
    let wrong = |index: usize, reason| ParseError {
        line: index + 1,
        reason,
    };
    match lines.next() {
        Some((_, HEADER)) => {}
        _ => return Err(wrong(0, "the first line must be the header")),
    }
    lines
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(index, line)| {
            let (time, level) = line
                .split_once(',')
                .ok_or_else(|| wrong(index, "expected two cells"))?;
            let t_ms = time
                .trim()
                .parse()
                .map_err(|_| wrong(index, "the time is not a whole number"))?;
            let level = match level.trim() {
                "" => None,
                cell => Some(
                    cell.parse()
                        .map_err(|_| wrong(index, "the level is not a number"))?,
                ),
            };
            Ok(Sample { t_ms, level })
        })
        .collect()
}

/// Runs `samples` through a [`HoldDetector`] with `config`. Returns the times at which
/// the signal counted.
#[must_use]
pub fn replay(samples: &[Sample], config: HoldConfig) -> Vec<u64> {
    let mut detector = HoldDetector::new(config);
    samples
        .iter()
        .filter_map(|sample| {
            detector
                .update(sample.t_ms, sample.level)
                .then_some(sample.t_ms)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recording() -> String {
        let mut text = format!("{HEADER}\n");
        // Rest, a hold of 600 ms, an unreadable frame, rest.
        let levels = [Some(0.1), Some(0.9), Some(0.9), Some(0.9), None, Some(0.1)];
        for (t_ms, level) in (0_u64..).step_by(300).zip(levels) {
            text.push_str(&line(&Sample { t_ms, level }));
            text.push('\n');
        }
        text
    }

    #[test]
    fn a_recording_reads_back_as_it_was_written() {
        let text = recording();
        assert!(text.contains("\n300,0.90000\n"));
        assert!(text.contains("\n1200,\n"));
        let samples = parse(&text).unwrap();
        assert_eq!(samples.len(), 6);
        assert_eq!(
            samples[4],
            Sample {
                t_ms: 1200,
                level: None
            }
        );
        assert_eq!(samples[1].t_ms, 300);
        assert!((samples[1].level.unwrap() - 0.9).abs() < 1e-5);
        // Blank lines are skipped.
        assert_eq!(parse(&format!("{text}\n\n")).unwrap().len(), 6);
    }

    #[test]
    fn replaying_shows_what_a_change_of_tuning_would_have_done() {
        let samples = parse(&recording()).unwrap();
        assert_eq!(replay(&samples, HoldConfig::default()), [900]);
        let patient = HoldConfig {
            hold_ms: 700,
            ..HoldConfig::default()
        };
        assert_eq!(replay(&samples, patient), [0_u64; 0]);
    }

    #[test]
    fn a_bad_recording_names_the_line() {
        let bad = |text: &str| parse(text).unwrap_err();
        assert_eq!(bad("").line, 1);
        assert_eq!(
            bad("time,level\n").reason,
            "the first line must be the header"
        );
        assert_eq!(bad(&format!("{HEADER}\n12\n")).reason, "expected two cells");
        let error = bad(&format!("{HEADER}\n0,0.1\nsoon,0.2\n"));
        assert_eq!(error.line, 3);
        assert_eq!(error.to_string(), "line 3: the time is not a whole number");
        assert_eq!(
            bad(&format!("{HEADER}\n0,high\n")).reason,
            "the level is not a number"
        );
    }
}
