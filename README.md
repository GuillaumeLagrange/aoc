# Advent of Code

Rust solutions, one crate per year. Each day is a module next to its git-ignored puzzle,
example and input:

```
2026/src/day01/
├── mod.rs
├── puzzle.md
├── example01.txt
└── input.txt
```

## Setup

```sh
nix develop                        # or `direnv allow`
cargo aoc login <session cookie>
```

## Daily flow

```sh
just new 5        # create src/day05/ with an empty example01.txt, register it in lib.rs, fetch puzzle and input
just test 5
just run 5
just fetch 5      # after part 1, to get part 2
just bench 5
```

Day defaults to today, year to `$AOC_YEAR`. Other year: `just year=2024 run 5`.

## Tests

```rust
#[test]
fn part1_input() {
    assert_eq!(part1(&aoc::read!("input.txt")), 936063);
}
```

## New year

`just new 1` creates the year crate if missing. Past year: `cargo aoc new 1 --year 2017`.
