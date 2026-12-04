#![doc = include_str!("../README.md")]

use skeleton_core::HoldConfig;
use skeleton_core::record::{parse, replay};

/// How to call the tool.
pub const USAGE: &str = "usage: replay <recording.csv> [--hold-ms <ms>]";

/// Runs the tool with `args` (without the program name). `read` loads a file. Returns the
/// report to print.
///
/// # Errors
///
/// A message for the person: wrong arguments, a file that cannot be read, or a recording
/// that cannot be parsed.
pub fn run(
    args: &[String],
    read: impl Fn(&str) -> std::io::Result<String>,
) -> Result<String, String> {
    let mut config = HoldConfig::default();
    let mut path = None;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--hold-ms" => {
                config.hold_ms = rest
                    .next()
                    .and_then(|value| value.parse().ok())
                    .ok_or_else(|| format!("--hold-ms needs a whole number\n{USAGE}"))?;
            }
            other if other.starts_with("--") => {
                return Err(format!("unknown option {other}\n{USAGE}"));
            }
            other if path.is_none() => path = Some(other),
            _ => return Err(format!("only one recording at a time\n{USAGE}")),
        }
    }
    let path = path.ok_or_else(|| USAGE.to_owned())?;
    let text = read(path).map_err(|error| format!("cannot read {path}: {error}"))?;
    let samples = parse(&text).map_err(|error| format!("{path}: {error}"))?;
    let counted = replay(&samples, config);
    let unreadable = samples.iter().filter(|s| s.level.is_none()).count();
    Ok(format!(
        "{path}: {} samples ({unreadable} unreadable), hold {} ms\ncounted {} times at ms: {counted:?}\n",
        samples.len(),
        config.hold_ms,
        counted.len(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECORDING: &str = "t_ms,level\n0,0.1\n300,0.9\n600,0.9\n900,0.9\n1200,\n";

    fn call(args: &[&str]) -> Result<String, String> {
        let args: Vec<String> = args.iter().map(|&arg| arg.to_owned()).collect();
        run(&args, |path| match path {
            "run.csv" => Ok(RECORDING.to_owned()),
            "bad.csv" => Ok("nonsense".to_owned()),
            _ => Err(std::io::Error::other("no such file")),
        })
    }

    #[test]
    fn it_reports_what_counted() {
        let report = call(&["run.csv"]).unwrap();
        assert!(report.contains("5 samples (1 unreadable), hold 400 ms"));
        assert!(report.contains("counted 1 times at ms: [900]"));
    }

    #[test]
    fn another_hold_time_gives_another_answer() {
        let report = call(&["run.csv", "--hold-ms", "700"]).unwrap();
        assert!(report.contains("counted 0 times"));
    }

    #[test]
    fn mistakes_are_explained() {
        assert_eq!(call(&[]).unwrap_err(), USAGE);
        assert!(
            call(&["run.csv", "--hold-ms"])
                .unwrap_err()
                .contains("whole number")
        );
        assert!(
            call(&["run.csv", "--fast"])
                .unwrap_err()
                .contains("unknown option --fast")
        );
        assert!(
            call(&["run.csv", "other.csv"])
                .unwrap_err()
                .contains("only one")
        );
        assert!(
            call(&["missing.csv"])
                .unwrap_err()
                .contains("cannot read missing.csv")
        );
        assert!(call(&["bad.csv"]).unwrap_err().contains("bad.csv: line 1"));
    }
}
