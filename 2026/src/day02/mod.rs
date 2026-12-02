// red
// orange
// yellow
// green
// blue
// violet

fn color_index(c: char) -> u64 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!(),
    }
}

fn distance(from: char, to: char) -> u64 {
    let from_index = color_index(from);
    let to_index = color_index(to);

    if from_index < to_index {
        to_index - from_index
    } else {
        6 + to_index - from_index
    }
}

pub fn part1(input: &str) -> u64 {
    let mut cur = 'r';
    let mut total_distance = 0;
    input.trim().chars().for_each(|next| {
        total_distance += distance(cur, next);
        cur = next;
    });

    total_distance
}

pub fn part2(input: &str) -> u64 {
    let mut chars: Vec<char> = input.trim().chars().collect();
    chars.sort_unstable_by_key(|c| {
        let index = match color_index(*c) {
            0 => 6,
            c => c,
        };
        std::cmp::Reverse(index)
    });

    let mut current = 'r';
    let mut total_distance = 0;
    for next in chars.into_iter() {
        total_distance += distance(current, next);
        current = next;
    }

    total_distance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&aoc::read!("example1_part1.txt")), 16);
    }
    #[test]
    fn part1_example2() {
        assert_eq!(part1(&aoc::read!("example2_part1.txt")), 11);
    }
    #[test]
    fn part1_example3() {
        assert_eq!(part1(&aoc::read!("example3_part1.txt")), 30);
    }
    #[test]
    fn part1_example4() {
        assert_eq!(part1(&aoc::read!("example4_part1.txt")), 35);
    }

    #[test]
    fn part2_example1() {
        assert_eq!(part2(&aoc::read!("example1_part2.txt")), 32);
    }
    #[test]
    fn part2_example2() {
        assert_eq!(part2(&aoc::read!("example2_part2.txt")), 33);
    }
    #[test]
    fn part2_example3() {
        assert_eq!(part2(&aoc::read!("example3_part2.txt")), 55);
    }
    #[test]
    fn part2_example4() {
        assert_eq!(part2(&aoc::read!("example4_part2.txt")), 103);
    }
}
