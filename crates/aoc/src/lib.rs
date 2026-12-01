use std::path::Path;
use std::time::Instant;

#[cfg(feature = "bench")]
pub mod bench;

pub struct Day {
    pub number: u8,
    /// Absolute path to `src/dayNN/input.txt`.
    pub input: &'static str,
    pub part1: fn(&str) -> String,
    pub part2: fn(&str) -> String,
    pub bench_part1: fn(&str),
    pub bench_part2: fn(&str),
}

/// `aoc::day!(1, day01)`: entry of a year's `DAYS` for module `day01`.
#[macro_export]
macro_rules! day {
    ($number:literal, $module:ident) => {
        $crate::Day {
            number: $number,
            input: concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/src/",
                stringify!($module),
                "/input.txt"
            ),
            part1: |input| $module::part1(input).to_string(),
            part2: |input| $module::part2(input).to_string(),
            bench_part1: |input| {
                ::core::hint::black_box($module::part1(::core::hint::black_box(input)));
            },
            bench_part2: |input| {
                ::core::hint::black_box($module::part2(::core::hint::black_box(input)));
            },
        }
    };
}

/// `aoc::read!("input.txt")`: reads a file relative to the source file calling it.
#[macro_export]
macro_rules! read {
    ($path:literal) => {
        $crate::read_relative(env!("CARGO_MANIFEST_DIR"), file!(), $path)
    };
}

#[doc(hidden)]
#[track_caller]
pub fn read_relative(crate_dir: &str, source_file: &str, path: &str) -> String {
    // `file!()` is relative to the workspace root, an ancestor of the crate directory.
    let source = Path::new(crate_dir)
        .ancestors()
        .map(|dir| dir.join(source_file))
        .find(|candidate| candidate.exists())
        .unwrap_or_else(|| panic!("cannot locate {source_file}"));
    let path = source.parent().unwrap().join(path);
    match std::fs::read_to_string(&path) {
        Ok(data) => data,
        Err(err) => panic!(
            "{}: {err} (fetch it with `cargo aoc fetch`)",
            path.display()
        ),
    }
}

/// Entry point of each year crate's binary: `<bin> [DAY] [--part 1|2]`.
pub fn run(days: &[Day]) {
    let mut day_filter = None;
    let mut part_filter = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-p" | "--part" => part_filter = args.next().and_then(|p| p.parse::<u8>().ok()),
            _ => match arg.parse::<u8>() {
                Ok(day) => day_filter = Some(day),
                Err(_) => {
                    eprintln!("usage: [DAY] [--part 1|2]");
                    std::process::exit(2);
                }
            },
        }
    }

    let selected: Vec<&Day> = days
        .iter()
        .filter(|d| day_filter.is_none_or(|n| d.number == n))
        .collect();
    if selected.is_empty() {
        eprintln!("day {} is not registered", day_filter.unwrap_or_default());
        std::process::exit(1);
    }

    let total = Instant::now();
    for day in selected {
        let Ok(input) = std::fs::read_to_string(day.input) else {
            eprintln!("day {:02}: missing {}", day.number, day.input);
            continue;
        };
        println!("day {:02}", day.number);
        for (part, solve) in [(1, day.part1), (2, day.part2)] {
            if part_filter.is_some_and(|p| p != part) {
                continue;
            }
            let start = Instant::now();
            let answer = solve(&input);
            println!("  part {part}: {answer} ({:.2?})", start.elapsed());
        }
    }
    if day_filter.is_none() {
        println!("total: {:.2?}", total.elapsed());
    }
}
