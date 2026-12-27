use clap::Parser;
use embedded_graphics::prelude::Size;

use crate::err::CliError;

/// Display ratio accepted by `--size`, as `(width, height)`.
pub const SIZE_RATIO: (u32, u32) = (4, 3);

/// Simulator settings from the command line.
#[derive(Parser, Clone, Copy, Debug, PartialEq, Eq)]
#[command(version, about)]
pub struct Cli {
    /// Display size in pixels, WIDTHxHEIGHT (R36S: 640x480).
    #[arg(short = 'S', long, default_value = "320x240", value_parser = parse_size)]
    pub size: Size,

    /// Window zoom factor.
    #[arg(short, long, default_value_t = 2, value_parser = clap::value_parser!(u32).range(1..=8))]
    pub scale: u32,
}

/// Parses `WIDTHxHEIGHT` into a [`Size`] in the [`SIZE_RATIO`].
pub fn parse_size(text: &str) -> Result<Size, CliError> {
    let (w, h) = text.split_once('x').ok_or(CliError::BadSize)?;
    let w: u32 = w.parse().map_err(|_| CliError::BadSize)?;
    let h: u32 = h.parse().map_err(|_| CliError::BadSize)?;
    if w == 0 || h == 0 {
        return Err(CliError::BadSize);
    }

    let size = Size::new(w, h);
    let (rw, rh) = SIZE_RATIO;

    if u64::from(w) * u64::from(rh) != u64::from(h) * u64::from(rw) {
        return Err(CliError::BadRatio(size));
    }

    Ok(size)
}
