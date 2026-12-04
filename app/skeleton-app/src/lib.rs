#![doc = include_str!("../README.md")]

use std::path::{Path, PathBuf};

use skeleton_core::{HoldConfig, HoldDetector, Scripted, Source};

/// How to call the program.
pub const USAGE: &str = "usage: skeleton [--smoke-test] [--data-dir <dir>] [--help]

  --smoke-test      run with a scripted input and no saved data, then exit
  --data-dir <dir>  where to keep saved data (default: the user's data directory)
  --help            print this";

/// The directory name under the user's data directory.
pub const APP_DIR: &str = "skeleton";

/// What the command line asked for.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Args {
    /// Run the smoke test and exit.
    pub smoke_test: bool,
    /// Where to keep saved data instead of the default place.
    pub data_dir: Option<PathBuf>,
    /// Print the usage and exit.
    pub help: bool,
}

impl Args {
    /// Reads the arguments (without the program name).
    ///
    /// # Errors
    ///
    /// A message naming the argument that is unknown or lacks its value.
    pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let mut parsed = Self::default();
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--smoke-test" => parsed.smoke_test = true,
                "--help" | "-h" => parsed.help = true,
                "--data-dir" => {
                    let dir = args.next().ok_or("--data-dir needs a directory")?;
                    parsed.data_dir = Some(PathBuf::from(dir));
                }
                other => return Err(format!("unknown argument {other}")),
            }
        }
        Ok(parsed)
    }
}

/// The default place for saved data, from the environment (`env` looks a variable up):
/// `XDG_DATA_HOME`, else `APPDATA`, else `HOME/.local/share`, each with [`APP_DIR`] added.
#[must_use]
pub fn default_data_dir(env: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let set = |name: &str| env(name).filter(|value| !value.is_empty());
    let base = set("XDG_DATA_HOME")
        .or_else(|| set("APPDATA"))
        .map(PathBuf::from)
        .or_else(|| set("HOME").map(|home| Path::new(&home).join(".local").join("share")))?;
    Some(base.join(APP_DIR))
}

/// The saved data: here, only how many times the program has run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Store {
    dir: PathBuf,
}

impl Store {
    /// A store under `dir`. Nothing is created until something is saved.
    #[must_use]
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    fn file(&self) -> PathBuf {
        self.dir.join("runs.txt")
    }

    /// How many runs have been saved. A missing or unreadable file counts as none.
    #[must_use]
    pub fn runs(&self) -> u32 {
        std::fs::read_to_string(self.file())
            .ok()
            .and_then(|text| text.trim().parse().ok())
            .unwrap_or(0)
    }

    /// Saves one more run. Returns the new count.
    ///
    /// # Errors
    ///
    /// Any I/O error from creating the directory or writing the file.
    pub fn add_run(&self) -> std::io::Result<u32> {
        let runs = self.runs().saturating_add(1);
        std::fs::create_dir_all(&self.dir)?;
        std::fs::write(self.file(), format!("{runs}\n"))?;
        Ok(runs)
    }
}

/// Feeds everything `source` has to a detector, one reading every `step_ms`. Returns the
/// times at which the signal counted. This is the loop the real program runs with a real
/// source and a real clock.
pub fn drive(source: &mut dyn Source, config: HoldConfig, step_ms: u64) -> Vec<u64> {
    let mut detector = HoldDetector::new(config);
    let mut counted = Vec::new();
    let mut now_ms = 0;
    while let Some(level) = source.poll() {
        if detector.update(now_ms, level) {
            counted.push(now_ms);
        }
        now_ms += step_ms;
    }
    counted
}

/// The smoke test: the whole pipeline on a scripted input. It reads and writes no files.
///
/// # Errors
///
/// A message when the pipeline did not give the expected result.
pub fn smoke_test() -> Result<String, String> {
    // Rest, a held signal, rest, a short one.
    let script = [0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 1.0, 0.0];
    let mut source = Scripted::new(script.map(Some));
    let counted = drive(&mut source, HoldConfig::default(), 100);
    if counted == [600] {
        Ok(format!("smoke test ok\ncounted at ms: {counted:?}\n"))
    } else {
        Err(format!(
            "smoke test failed: counted at {counted:?}, expected [600]"
        ))
    }
}

/// Runs the program. `env` looks an environment variable up. Returns what to print.
///
/// # Errors
///
/// A message for the person.
pub fn run(args: &Args, env: impl Fn(&str) -> Option<String>) -> Result<String, String> {
    if args.help {
        return Ok(format!("{USAGE}\n"));
    }
    if args.smoke_test {
        return smoke_test();
    }
    let dir = args
        .data_dir
        .clone()
        .or_else(|| default_data_dir(env))
        .ok_or("no data directory: give one with --data-dir")?;
    let runs = Store::new(&dir)
        .add_run()
        .map_err(|error| format!("cannot save to {}: {error}", dir.display()))?;
    Ok(format!("run {runs} (data in {})\n", dir.display()))
}

/// Test helpers.
#[cfg(test)]
mod tests {
    use super::*;

    /// An empty directory of its own under the system's temporary directory.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("skeleton-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn args(list: &[&str]) -> Result<Args, String> {
        Args::parse(list.iter().map(|&arg| arg.to_owned()))
    }

    fn no_env(_: &str) -> Option<String> {
        None
    }

    #[test]
    fn the_arguments_are_read() {
        assert_eq!(args(&[]).unwrap(), Args::default());
        let all = args(&["--smoke-test", "--data-dir", "d", "-h"]).unwrap();
        assert!(all.smoke_test && all.help);
        assert_eq!(all.data_dir, Some(PathBuf::from("d")));
        assert_eq!(
            args(&["--data-dir"]).unwrap_err(),
            "--data-dir needs a directory"
        );
        assert_eq!(args(&["--fast"]).unwrap_err(), "unknown argument --fast");
    }

    #[test]
    fn the_default_data_dir_follows_the_environment() {
        let env = |pairs: &'static [(&str, &str)]| {
            move |name: &str| {
                pairs
                    .iter()
                    .find(|(key, _)| *key == name)
                    .map(|(_, value)| (*value).to_owned())
            }
        };
        assert_eq!(default_data_dir(no_env), None);
        assert_eq!(
            default_data_dir(env(&[("HOME", "/h"), ("XDG_DATA_HOME", "/x")])),
            Some(PathBuf::from("/x").join(APP_DIR))
        );
        assert_eq!(
            default_data_dir(env(&[("HOME", "/h"), ("APPDATA", "/a")])),
            Some(PathBuf::from("/a").join(APP_DIR))
        );
        assert_eq!(
            default_data_dir(env(&[("HOME", "/h"), ("XDG_DATA_HOME", "")])),
            Some(Path::new("/h").join(".local").join("share").join(APP_DIR))
        );
    }

    #[test]
    fn the_store_counts_runs_and_creates_nothing_until_it_saves() {
        let dir = scratch("store");
        let store = Store::new(&dir);
        assert_eq!(store.runs(), 0);
        assert!(!dir.exists());
        assert_eq!(store.add_run().unwrap(), 1);
        assert_eq!(store.add_run().unwrap(), 2);
        assert_eq!(Store::new(&dir).runs(), 2);
        std::fs::write(dir.join("runs.txt"), "many").unwrap();
        assert_eq!(store.runs(), 0);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_smoke_test_passes_and_a_wrong_pipeline_would_not() {
        assert!(smoke_test().unwrap().starts_with("smoke test ok"));
        // The same script with a longer hold counts nothing.
        let mut source = Scripted::new([Some(0.0), Some(1.0), Some(1.0), Some(0.0)]);
        let patient = HoldConfig {
            hold_ms: 5000,
            ..HoldConfig::default()
        };
        assert_eq!(drive(&mut source, patient, 100), [0_u64; 0]);
    }

    #[test]
    fn running_saves_under_the_given_directory_only() {
        let dir = scratch("run");
        let given = Args {
            data_dir: Some(dir.clone()),
            ..Args::default()
        };
        assert!(run(&given, no_env).unwrap().starts_with("run 1 "));
        assert!(run(&given, no_env).unwrap().starts_with("run 2 "));
        std::fs::remove_dir_all(&dir).unwrap();

        // From the environment when no directory is given.
        let home = scratch("home");
        let lookup = {
            let home = home.clone();
            move |name: &str| (name == "XDG_DATA_HOME").then(|| home.display().to_string())
        };
        assert!(run(&Args::default(), lookup).unwrap().starts_with("run 1 "));
        assert!(home.join(APP_DIR).join("runs.txt").exists());
        std::fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn help_and_smoke_runs_save_nothing_and_errors_are_explained() {
        let dir = scratch("quiet");
        let quiet = |args: Args| run(&args, no_env).unwrap();
        let help = quiet(Args {
            help: true,
            data_dir: Some(dir.clone()),
            ..Args::default()
        });
        assert!(help.starts_with("usage: skeleton"));
        let smoke = quiet(Args {
            smoke_test: true,
            data_dir: Some(dir.clone()),
            ..Args::default()
        });
        assert!(smoke.starts_with("smoke test ok"));
        assert!(!dir.exists());

        assert!(
            run(&Args::default(), no_env)
                .unwrap_err()
                .contains("--data-dir")
        );
        // A file where the directory should be.
        std::fs::write(&dir, "in the way").unwrap();
        let blocked = Args {
            data_dir: Some(dir.clone()),
            ..Args::default()
        };
        assert!(
            run(&blocked, no_env)
                .unwrap_err()
                .starts_with("cannot save to")
        );
        std::fs::remove_file(&dir).unwrap();
    }
}
