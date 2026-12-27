use clap::error::ErrorKind;
use clap::Parser;
use embedded_graphics::prelude::Size;
use kdk_sim::{parse_size, Cli, CliError};

fn parse(list: &[&str]) -> Result<Cli, clap::Error> {
    Cli::try_parse_from(std::iter::once("kdk-sim").chain(list.iter().copied()))
}

fn kind(list: &[&str]) -> Option<ErrorKind> {
    parse(list).err().map(|e| e.kind())
}

#[test]
fn defaults_without_arguments() {
    let cli = parse(&[]).unwrap();
    assert_eq!(cli.size, Size::new(320, 240));
    assert_eq!(cli.scale, 2);
}

#[test]
fn size_and_scale_flags() {
    assert_eq!(
        parse(&["--size", "640x480", "--scale", "1"]).unwrap(),
        Cli {
            size: Size::new(640, 480),
            scale: 1,
        }
    );
    assert_eq!(
        parse(&["-S", "640x480", "-s", "3"]).unwrap(),
        Cli {
            size: Size::new(640, 480),
            scale: 3,
        }
    );
}

#[test]
fn parse_size_accepts_width_x_height() {
    assert_eq!(parse_size("640x480"), Ok(Size::new(640, 480)));
}

#[test]
fn parse_size_rejects_malformed() {
    for bad in [
        "", "640", "640x", "x480", "0x480", "640x0", "640*480", "-1x5",
    ] {
        assert_eq!(parse_size(bad), Err(CliError::BadSize), "{bad}");
    }
}

#[test]
fn parse_size_rejects_other_ratios() {
    for (w, h) in [(240, 320), (320, 480), (640, 481)] {
        assert_eq!(
            parse_size(&format!("{w}x{h}")),
            Err(CliError::BadRatio(Size::new(w, h))),
        );
    }
}

#[test]
fn bad_size_is_a_validation_error() {
    assert_eq!(kind(&["--size", "640x"]), Some(ErrorKind::ValueValidation));
    assert_eq!(
        kind(&["--size", "240x320"]),
        Some(ErrorKind::ValueValidation)
    );
}

#[test]
fn scale_out_of_range_is_rejected() {
    for bad in ["0", "9", "two"] {
        assert_eq!(
            kind(&["--scale", bad]),
            Some(ErrorKind::ValueValidation),
            "{bad}"
        );
    }
}

#[test]
fn flag_without_value() {
    assert_eq!(kind(&["--size"]), Some(ErrorKind::InvalidValue));
    assert_eq!(kind(&["--scale"]), Some(ErrorKind::InvalidValue));
}

#[test]
fn unknown_argument() {
    assert_eq!(kind(&["--fullscreen"]), Some(ErrorKind::UnknownArgument));
}
