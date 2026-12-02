# Recipes default to $AOC_YEAR (set by the flake to the current event); override with `year=2024`.
year := env("AOC_YEAR", "")
year_flag := if year == "" { "" } else { "--year " + year }

default:
    @just --list

# Scaffold a day (and its year crate if missing), fetch puzzle, examples and input
new day="":
    cargo aoc new {{day}} {{year_flag}}

# Refresh puzzle and examples (run again after part 1 to get part 2)
fetch day="":
    cargo aoc fetch {{day}} {{year_flag}}

# Run one day, or every day of the year
run day="" *args:
    cargo aoc run {{day}} {{year_flag}} {{args}}

# Test one day, or the whole year; optional test name prefix, e.g. `just test 2 part1`
test day="" filter="":
    cargo aoc test {{day}} {{filter}} {{year_flag}}

# Criterion benches for one day, or the whole year
bench day="":
    cargo aoc bench {{day}} {{year_flag}}

lint:
    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
