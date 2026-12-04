use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};

use crate::{package, year_dir};

const YEAR_FILES: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        include_str!("../templates/year/Cargo.toml.tmpl"),
    ),
    ("src/lib.rs", include_str!("../templates/year/lib.rs")),
    ("src/main.rs", include_str!("../templates/year/main.rs")),
    ("benches/days.rs", include_str!("../templates/year/days.rs")),
];
const DAY_TEMPLATE: &str = include_str!("../templates/day.rs");
const DAYS_OPEN: &str = "pub const DAYS: &[aoc::Day] = &[";

fn create_year(year: u16) -> Result<()> {
    let dir = year_dir(year);
    for (path, template) in YEAR_FILES {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(&path, template.replace("aocYY", &package(year)))?;
    }
    println!("created {year}/ ({})", package(year));
    Ok(())
}

pub fn new_day(year: u16, day: u8) -> Result<()> {
    if !year_dir(year).exists() {
        create_year(year)?;
    }
    let module = format!("day{day:02}");
    let dir = year_dir(year).join("src").join(&module);
    let file = dir.join("mod.rs");
    if file.exists() {
        println!("{year}/src/{module}/mod.rs already exists");
    } else {
        fs::create_dir_all(&dir)?;
        fs::write(&file, DAY_TEMPLATE)?;
        fs::write(dir.join("example01.txt"), "")?;
        println!("created {year}/src/{module}/mod.rs and example01.txt");
    }
    register(&year_dir(year).join("src/lib.rs"), day)
}

/// Rewrites the `pub mod dayNN;` lines and the `DAYS` array of lib.rs to include `day`.
fn register(lib: &Path, day: u8) -> Result<()> {
    let source = fs::read_to_string(lib)?;
    let mut days = parse_days(&source);
    if days.contains(&day) {
        return Ok(());
    }
    days.push(day);
    days.sort_unstable();

    let source: String = source
        .lines()
        .filter(|line| !(line.starts_with("pub mod day") && line.ends_with(';')))
        .map(|line| format!("{line}\n"))
        .collect();
    let (before, rest) = source
        .split_once(DAYS_OPEN)
        .with_context(|| format!("no `{DAYS_OPEN}` in {}", lib.display()))?;
    let (_, after) = rest.split_once("];").context("unterminated DAYS array")?;

    let mods: String = days
        .iter()
        .map(|d| format!("pub mod day{d:02};\n"))
        .collect();
    let entries: String = days
        .iter()
        .map(|d| format!("    aoc::day!({d}, day{d:02}),\n"))
        .collect();
    let before = before.trim_end();
    let before = if before.is_empty() {
        String::new()
    } else {
        format!("{before}\n\n")
    };
    fs::write(
        lib,
        format!("{before}{mods}\n{DAYS_OPEN}\n{entries}];{after}"),
    )?;
    Ok(())
}

fn parse_days(lib: &str) -> Vec<u8> {
    lib.split("aoc::day!(")
        .skip(1)
        .filter_map(|entry| entry.split_once(',')?.0.trim().parse().ok())
        .collect()
}

pub fn registered_days(year: u16) -> Result<Vec<u8>> {
    let lib = fs::read_to_string(year_dir(year).join("src/lib.rs"))?;
    if !lib.contains(DAYS_OPEN) {
        bail!("no `{DAYS_OPEN}` in {year}/src/lib.rs");
    }
    Ok(parse_days(&lib))
}
