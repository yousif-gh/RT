mod camera;
mod ray;
mod render;
mod scenes;
mod shapes;
mod vec3;

use std::io::{self, BufWriter};
use std::process::ExitCode;

const USAGE: &str = "\
Usage: rt [--scene N] [--width W] [--height H] > image.ppm

  --scene N   scene to render, 1-4 (default 1)
                1 = sphere
                2 = plane + cube, dimmer light
                3 = sphere, cube, cylinder, plane
                4 = scene 3 from another camera angle
  --width W   image width in pixels (default 800)
  --height H  image height in pixels (default 600)
  --help      show this help";

#[derive(Debug, PartialEq)]
struct Args {
    scene: u8,
    width: usize,
    height: usize,
}

/// Parses CLI flags. `Ok(None)` means `--help` was requested.
fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Option<Args>, String> {
    let mut a = Args { scene: 1, width: 800, height: 600 };
    let mut it = args.into_iter();
    while let Some(flag) = it.next() {
        if flag == "--help" || flag == "-h" {
            return Ok(None);
        }
        let value = it.next().ok_or_else(|| format!("missing value for {flag}"))?;
        let bad = || format!("invalid value for {flag}: {value}");
        match flag.as_str() {
            "--scene" => a.scene = value.parse().ok().filter(|n| (1..=4).contains(n)).ok_or_else(bad)?,
            "--width" => a.width = value.parse().ok().filter(|&n| n > 0).ok_or_else(bad)?,
            "--height" => a.height = value.parse().ok().filter(|&n| n > 0).ok_or_else(bad)?,
            _ => return Err(format!("unknown flag: {flag}")),
        }
    }
    Ok(Some(a))
}

fn main() -> ExitCode {
    let args = match parse_args(std::env::args().skip(1)) {
        Ok(Some(a)) => a,
        Ok(None) => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Err(e) => {
            eprintln!("error: {e}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };

    let aspect = args.width as f64 / args.height as f64;
    let (cam, scene) = scenes::build(args.scene, aspect).expect("scene validated by parse_args");
    let mut out = BufWriter::new(io::stdout().lock());
    match scene.render(&cam, args.width, args.height, &mut out) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error writing image: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(s: &str) -> Result<Option<Args>, String> {
        parse_args(s.split_whitespace().map(String::from))
    }

    #[test]
    fn defaults_and_flags() {
        assert_eq!(parse(""), Ok(Some(Args { scene: 1, width: 800, height: 600 })));
        assert_eq!(parse("--scene 3 --width 200 --height 150"), Ok(Some(Args { scene: 3, width: 200, height: 150 })));
        assert_eq!(parse("--help"), Ok(None));
    }

    #[test]
    fn rejects_bad_input() {
        assert!(parse("--scene 5").is_err());
        assert!(parse("--width 0").is_err());
        assert!(parse("--width abc").is_err());
        assert!(parse("--height").is_err());
        assert!(parse("--bogus 1").is_err());
    }
}
