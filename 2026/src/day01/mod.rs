use std::collections::HashMap;

use itertools::Itertools;

pub fn part1(input: &str) -> u64 {
    let mut counts: HashMap<u64, u32> = HashMap::new();
    input.lines().for_each(|line| {
        let entry = counts.entry(line.parse::<u64>().unwrap()).or_default();
        *entry += 1;
    });

    let indexes = counts
        .keys()
        .sorted_unstable_by_key(|idx| counts.get(idx))
        .rev();

    let mut acc = 1;
    for index in indexes.take(3) {
        acc *= index;
    }

    acc
}

pub fn part2(input: &str) -> u64 {
    let mut counts: HashMap<u64, u32> = HashMap::new();
    input.lines().for_each(|line| {
        let entry = counts.entry(line.parse::<u64>().unwrap()).or_default();
        *entry += 1;
    });

    let indexes = counts.keys().sorted_unstable_by_key(|idx| counts.get(idx));

    let mut acc = 1;
    for index in indexes.take(3) {
        acc *= index;
    }

    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    // `example` is data/DD/example-1.txt, `example(2)` example-2.txt, `input` input.txt.
    #[test]
    fn part1_example() {
        assert_eq!(part1(&aoc::read!("example1.txt")), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&aoc::read!("example1.txt")), 193050);
    }
}
