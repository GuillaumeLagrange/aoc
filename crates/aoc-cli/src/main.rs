mod client;
mod date;
mod scaffold;

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand};

/// Advent of Code workspace helper. Run through `cargo aoc` or `just`.
#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Store the adventofcode.com session cookie
    Login { token: String },
    /// Scaffold a day (and its year crate if missing), then fetch its puzzle and input
    New(Target),
    /// Fetch puzzle, examples and input; re-run after solving part 1 to get part 2
    Fetch {
        #[command(flatten)]
        target: Target,
        /// Fetch every registered day instead of a single one
        #[arg(long, conflicts_with = "day")]
        all: bool,
    },
    /// Run solutions in release mode; all registered days when DAY is omitted
    Run {
        #[command(flatten)]
        target: OptTarget,
        #[arg(short, long)]
        part: Option<u8>,
    },
    /// Run tests, for one day or the whole year
    Test {
        #[command(flatten)]
        target: OptTarget,
        /// Test name prefix within the day, e.g. `part1` or `part1_example2`
        #[arg(requires = "day")]
        filter: Option<String>,
    },
    /// Run criterion benches, for one day or the whole year
    Bench(OptTarget),
}

#[derive(Args)]
struct Target {
    /// Defaults to today in December
    day: Option<u8>,
    /// Defaults to $AOC_YEAR, then the current event
    #[arg(short, long, env = "AOC_YEAR")]
    year: Option<u16>,
}

#[derive(Args)]
struct OptTarget {
    day: Option<u8>,
    #[arg(short, long, env = "AOC_YEAR")]
    year: Option<u16>,
}

fn root() -> PathBuf {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .canonicalize()
        .expect("workspace root")
}

fn year_dir(year: u16) -> PathBuf {
    root().join(year.to_string())
}

fn package(year: u16) -> String {
    format!("aoc{:02}", year % 100)
}

fn resolve_year(year: Option<u16>) -> u16 {
    year.unwrap_or_else(date::event_year)
}

fn resolve_day(day: Option<u8>) -> Result<u8> {
    let day = match day {
        Some(day) => day,
        None => date::event_day().context("not December 1-25, pass a DAY")?,
    };
    if !(1..=25).contains(&day) {
        bail!("day must be within 1..=25");
    }
    Ok(day)
}

fn cargo(args: &[String]) -> Result<()> {
    let status = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args(args)
        .current_dir(root())
        .status()?;
    if !status.success() {
        std::process::exit(status.code().unwrap_or(1));
    }
    Ok(())
}

fn ensure_year(year: u16) -> Result<()> {
    if !year_dir(year).exists() {
        bail!("no {year}/ crate yet, create it with `cargo aoc new <DAY> --year {year}`");
    }
    Ok(())
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Cmd::Login { token } => client::save_session(&token),
        Cmd::New(target) => {
            let year = resolve_year(target.year);
            let day = resolve_day(target.day)?;
            scaffold::new_day(year, day)?;
            if let Err(err) = client::fetch(year, day, true) {
                eprintln!("warning: fetch failed: {err:#}");
            }
            println!(
                "\nsolve in {year}/src/day{day:02}/mod.rs, puzzle in {year}/src/day{day:02}/puzzle.md\n\
                 then: just test {day} / just run {day}"
            );
            Ok(())
        }
        Cmd::Fetch { target, all } => {
            let year = resolve_year(target.year);
            ensure_year(year)?;
            if all {
                for day in scaffold::registered_days(year)? {
                    if let Err(err) = client::fetch(year, day, true) {
                        eprintln!("warning: {year} day {day}: {err:#}");
                    }
                }
                Ok(())
            } else {
                client::fetch(year, resolve_day(target.day)?, true)
            }
        }
        Cmd::Run { target, part } => {
            let year = resolve_year(target.year);
            ensure_year(year)?;
            let days = match target.day {
                Some(day) => vec![day],
                None => scaffold::registered_days(year)?,
            };
            for &day in &days {
                if !client::input_path(year, day).exists()
                    && let Err(err) = client::fetch(year, day, false)
                {
                    eprintln!("warning: {year} day {day}: {err:#}");
                }
            }
            let mut args = vec![
                "run".into(),
                "--release".into(),
                "-q".into(),
                "-p".into(),
                package(year),
                "--".into(),
            ];
            args.extend(target.day.map(|d| d.to_string()));
            if let Some(part) = part {
                args.extend(["--part".into(), part.to_string()]);
            }
            cargo(&args)
        }
        Cmd::Test { target, filter } => {
            let year = resolve_year(target.year);
            ensure_year(year)?;
            let mut args = vec!["test".into(), "-p".into(), package(year)];
            if let Some(day) = target.day {
                args.push(format!(
                    "day{day:02}::{}",
                    filter.map_or(String::new(), |f| format!("tests::{f}"))
                ));
            }
            cargo(&args)
        }
        Cmd::Bench(target) => {
            let year = resolve_year(target.year);
            ensure_year(year)?;
            let mut args = vec![
                "bench".into(),
                "-p".into(),
                package(year),
                "--bench".into(),
                "days".into(),
            ];
            if let Some(day) = target.day {
                args.extend(["--".into(), format!("day{day:02}/")]);
            }
            cargo(&args)
        }
    }
}
