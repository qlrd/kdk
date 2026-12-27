use core::fmt;

use embedded_graphics::prelude::Size;

use crate::config::SIZE_RATIO;

/// Errors returned by [`parse_size`]
#[derive(Debug, PartialEq, Eq)]
pub enum CliError {
    /// `--size` was not `WIDTHxHEIGHT` with both sides non-zero.
    BadSize,

    /// `--size` was not in the `4:3` ratio.
    BadRatio(Size),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (w, h) = SIZE_RATIO;
        match self {
            CliError::BadSize => write!(f, "--size must be WIDTHxHEIGHT, e.g. 640x480"),
            CliError::BadRatio(size) => {
                write!(f, "--size must have a ratio of {w}:{h}, got {size}")
            }
        }
    }
}

impl std::error::Error for CliError {}
