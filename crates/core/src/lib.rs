#![doc = include_str!("../README.md")]

mod hold;
pub mod record;
mod source;

pub use hold::{HoldConfig, HoldDetector};
pub use source::{Scripted, Source};

/// One reading of the signal: its level, or `None` when it could not be read.
pub type Level = Option<f32>;
